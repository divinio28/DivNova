//! Opens a PDF without letting it take more than its share.
//!
//! The PDF library decompresses whatever a file asks for, and follows links without
//! counting. A few kilobytes can then ask for gigabytes, which ends the whole application:
//! running out of memory cannot be caught. So everything is measured here first, piece by
//! piece, and what is too large never reaches the library.
//!
//! 1. Before loading: the cross-reference streams, which the library opens at once.
//! 2. While loading: each object is counted; pictures, never read, are dropped.
//! 3. After loading: the object containers, opened one by one, here.
//! 4. Before each page: its instructions, the drawings inside it, and its fonts.

use crate::limits::Limits;
use divcore::{DivError, Watch};
use flate2::read::{DeflateDecoder, ZlibDecoder};
use pdf_extract::{Dictionary, Document, LoadOptions, Object, ObjectId, ObjectStream, Stream};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Read;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Name given to object containers while loading, so that the library leaves them closed.
const HELD: &[u8] = b"DivHeld";
/// Name given to the key that says a file is encrypted, for the same reason.
const ENCRYPT: &[u8] = b"/Encrypt";
const HIDDEN: &[u8] = b"/Divrypt";
/// Widest row of a table compressed with differences between rows, in bytes.
const WIDEST_ROW: i64 = 1 << 20;
/// Longest chain of parents, or of bookmarks inside one another.
const LONGEST_CHAIN: usize = 64;
const MOST_BOOKMARKS: usize = 20_000;

fn over(what: &str) -> DivError {
    DivError::TooComplex(what.into())
}

fn damaged(why: &str) -> DivError {
    DivError::Malformed(why.into())
}

/// Loads a PDF, decrypted when it needs no password.
pub(crate) fn open(mut bytes: Vec<u8>, limits: &Limits, watch: &Watch) -> Result<Document, DivError> {
    check_cross_references(&bytes, limits, watch)?;
    let encrypted = hide_encryption(&mut bytes)?;
    let mut pdf = load(&bytes, limits, watch, encrypted)?;
    drop(bytes);
    if encrypted {
        if let Some(key) = pdf.trailer.remove(&HIDDEN[1..]) {
            pdf.trailer.set("Encrypt", key);
            if !pdf.is_encrypted() {
                return Err(DivError::PasswordProtected);
            }
            pdf.decrypt("").map_err(|_| DivError::PasswordProtected)?;
            pdf.objects.values_mut().for_each(drop_unread);
        }
    }
    open_containers(&mut pdf, limits, watch)?;
    Ok(pdf)
}

// ---------------------------------------------------------------- before loading

/// Cross-reference streams are decompressed as soon as the library starts.
fn check_cross_references(bytes: &[u8], limits: &Limits, watch: &Watch) -> Result<(), DivError> {
    for at in find_all(bytes, b"stream") {
        if bytes[..at].ends_with(b"end") {
            continue;
        }
        let before = &bytes[at.saturating_sub(1 << 16)..at];
        let Some(start) = before.windows(3).rposition(|w| w == b"obj") else {
            continue;
        };
        let dictionary = plain_names(&before[start..]);
        let Some(widths) = integers_after(&dictionary, b"/W") else {
            continue;
        };
        watch.check()?;
        if widths.len() < 3 || widths.iter().any(|w| !(0..=8).contains(w)) || widths.iter().sum::<i64>() == 0 {
            return Err(damaged("cross-reference table"));
        }
        let has = |name: &[u8]| find_all(&dictionary, name).count();
        let filters = has(b"FlateDecode");
        if filters > 1 || has(b"LZWDecode") + has(b"ASCII85Decode") > 0 {
            return Err(damaged("cross-reference table"));
        }
        let number = |name: &[u8]| integer_after(&dictionary, name).unwrap_or(1).max(1);
        check_row(number(b"/Columns"), number(b"/Colors"), number(b"/BitsPerComponent"))?;
        if filters == 1 {
            let data = &bytes[at + b"stream".len()..];
            let data = data.strip_prefix(b"\r").unwrap_or(data);
            let data = data.strip_prefix(b"\n").unwrap_or(data);
            let size = inflate(data, limits.xref_bytes).ok_or_else(|| over("objects"))?.len();
            let width = widths.iter().sum::<i64>() as usize;
            if size / width > limits.objects {
                return Err(over("objects"));
            }
        }
    }
    Ok(())
}

/// The library opens an encrypted file in a way that cannot be watched. Without that key it
/// opens it as any other one, and [`open`] puts the key back.
fn hide_encryption(bytes: &mut [u8]) -> Result<bool, DivError> {
    let mut places = Vec::new();
    for at in find_all(bytes, b"/") {
        let name = name_at(bytes, at);
        if name.contains(&b'#') && plain_names(name) == ENCRYPT {
            // No software writes it in disguise.
            return Err(damaged("encryption"));
        }
        if name == ENCRYPT {
            places.push(at);
        }
    }
    for at in &places {
        bytes[*at..at + HIDDEN.len()].copy_from_slice(HIDDEN);
    }
    Ok(!places.is_empty())
}

fn find_all<'a>(bytes: &'a [u8], wanted: &'a [u8]) -> impl Iterator<Item = usize> + 'a {
    let first = wanted[0];
    let mut from = 0;
    std::iter::from_fn(move || loop {
        let at = from + bytes.get(from..)?.iter().position(|b| *b == first)?;
        from = at + 1;
        if bytes[at..].starts_with(wanted) {
            return Some(at);
        }
    })
}

fn is_regular(b: u8) -> bool {
    !b.is_ascii_whitespace() && b != 0 && !b"()<>[]{}/%".contains(&b)
}

/// The name that starts at a slash.
fn name_at(bytes: &[u8], at: usize) -> &[u8] {
    let rest = &bytes[at + 1..];
    let end = rest.iter().take(128).position(|b| !is_regular(*b));
    &bytes[at..at + 1 + end.unwrap_or_else(|| rest.len().min(128))]
}

/// A name may write any letter as `#` and its code.
fn plain_names(bytes: &[u8]) -> Vec<u8> {
    let hex = |b: Option<&u8>| b.and_then(|b| char::from(*b).to_digit(16));
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match (bytes[i], hex(bytes.get(i + 1)), hex(bytes.get(i + 2))) {
            (b'#', Some(a), Some(b)) => {
                out.push((a * 16 + b) as u8);
                i += 3;
            }
            (b, ..) => {
                out.push(b);
                i += 1;
            }
        }
    }
    out
}

/// Where the value of a key starts.
fn value_of<'a>(dictionary: &'a [u8], key: &'a [u8]) -> impl Iterator<Item = &'a [u8]> {
    find_all(dictionary, key)
        .map(move |at| &dictionary[at + key.len()..])
        .filter(|rest| rest.first().is_some_and(|b| !is_regular(*b)))
        .map(without_space)
}

fn without_space(mut rest: &[u8]) -> &[u8] {
    loop {
        match rest.first() {
            Some(b) if b.is_ascii_whitespace() || *b == 0 => rest = &rest[1..],
            Some(b'%') => {
                let end = rest.iter().position(|b| b"\r\n".contains(b));
                rest = &rest[end.unwrap_or(rest.len())..];
            }
            _ => return rest,
        }
    }
}

fn integer(rest: &[u8]) -> Option<(i64, &[u8])> {
    let end = rest
        .iter()
        .position(|b| !b.is_ascii_digit() && !b"+-".contains(b))
        .unwrap_or(rest.len());
    Some((std::str::from_utf8(&rest[..end]).ok()?.parse().ok()?, &rest[end..]))
}

/// List of integers written for a key, or nothing when the key holds something else.
fn integers_after(dictionary: &[u8], key: &[u8]) -> Option<Vec<i64>> {
    let mut rest = value_of(dictionary, key).find_map(|v| v.strip_prefix(b"["))?;
    let mut out = Vec::new();
    loop {
        rest = without_space(rest);
        if rest.first() == Some(&b']') || out.len() > 8 {
            return Some(out);
        }
        // Anything but a number there is no table the library accepts: refused as such.
        let Some((n, after)) = integer(rest) else {
            return Some(Vec::new());
        };
        out.push(n);
        rest = after;
    }
}

fn integer_after(dictionary: &[u8], key: &[u8]) -> Option<i64> {
    value_of(dictionary, key)
        .filter_map(|v| integer(v).map(|(n, _)| n))
        .max()
}

fn check_row(columns: i64, colors: i64, bits: i64) -> Result<(), DivError> {
    let row = [columns, colors, bits.max(8)]
        .into_iter()
        .try_fold(1i64, |a, b| a.checked_mul(b.max(1)));
    match row {
        Some(row) if row / 8 <= WIDEST_ROW => Ok(()),
        _ => Err(over("memory")),
    }
}

// ---------------------------------------------------------------- while loading

/// The library calls a plain function for each object, from several threads: what it
/// counts has to live here. [`TURN`] keeps one loading at a time.
static TURN: Mutex<()> = Mutex::new(());
static RULES: Mutex<Option<(Limits, Watch, bool)>> = Mutex::new(None);
static OBJECTS: AtomicUsize = AtomicUsize::new(0);
static VALUES: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
static MOST_OBJECTS: AtomicUsize = AtomicUsize::new(0);
static MOST_VALUES: AtomicUsize = AtomicUsize::new(0);
static MOST_BYTES: AtomicUsize = AtomicUsize::new(0);
static ENCRYPTED: AtomicUsize = AtomicUsize::new(0);

/// Carried by the panic that stops the library.
struct Stop(DivError);

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn load(bytes: &[u8], limits: &Limits, watch: &Watch, encrypted: bool) -> Result<Document, DivError> {
    let _turn = lock(&TURN);
    *lock(&RULES) = Some((limits.clone(), watch.clone(), encrypted));
    for counter in [&OBJECTS, &VALUES, &BYTES] {
        counter.store(0, Ordering::Relaxed);
    }
    MOST_OBJECTS.store(limits.objects, Ordering::Relaxed);
    MOST_VALUES.store(limits.values, Ordering::Relaxed);
    // An object may be listed twice; a file that repeats itself many times is no course.
    MOST_BYTES.store(bytes.len().saturating_mul(2).saturating_add(1 << 20), Ordering::Relaxed);
    ENCRYPTED.store(usize::from(encrypted), Ordering::Relaxed);
    watch.check()?;
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        Document::load_mem_with_options(bytes, LoadOptions::with_filter(count))
    }));
    *lock(&RULES) = None;
    match outcome {
        Ok(Ok(pdf)) => Ok(pdf),
        Ok(Err(e)) => {
            let why = e.to_string();
            let lower = why.to_lowercase();
            Err(if lower.contains("password") || lower.contains("decrypt") {
                DivError::PasswordProtected
            } else {
                DivError::Malformed(why)
            })
        }
        Err(panic) => Err(match panic.downcast::<Stop>() {
            Ok(stop) => stop.0,
            Err(_) => damaged("the PDF reader failed"),
        }),
    }
}

/// Counts an object, closes containers and drops what is never read.
fn count(id: ObjectId, object: &mut Object) -> Option<(ObjectId, Object)> {
    let stop = |why| resume_unwind(Box::new(Stop(why)));
    let objects = OBJECTS.fetch_add(1, Ordering::Relaxed);
    if objects >= MOST_OBJECTS.load(Ordering::Relaxed) {
        stop(over("objects"));
    }
    let values = values(object);
    if VALUES.fetch_add(values, Ordering::Relaxed) + values > MOST_VALUES.load(Ordering::Relaxed) {
        stop(over("objects"));
    }
    if ENCRYPTED.load(Ordering::Relaxed) == 0 {
        drop_unread(object);
    }
    if let Object::Stream(stream) = object {
        let size = stream.content.len();
        if BYTES.fetch_add(size, Ordering::Relaxed) + size > MOST_BYTES.load(Ordering::Relaxed) {
            stop(over("memory"));
        }
        if stream.dict.has_type(b"ObjStm") {
            stream.dict.set("Type", Object::Name(HELD.to_vec()));
        }
    }
    if objects.is_multiple_of(256) {
        let checked = lock(&RULES).as_ref().map_or(Ok(()), |(_, watch, _)| watch.check());
        if let Err(why) = checked {
            stop(why);
        }
    }
    // Only whether there is something is looked at; the object itself stays in place.
    Some((id, Object::Null))
}

/// Number of values held by an object, itself included.
fn values(object: &Object) -> usize {
    let inside = |d: &Dictionary| d.iter().map(|(_, v)| values(v)).sum::<usize>();
    1 + match object {
        Object::Array(a) => a.iter().map(values).sum(),
        Object::Dictionary(d) => inside(d),
        Object::Stream(s) => inside(&s.dict),
        _ => 0,
    }
}

/// Pictures, colour profiles, colour functions, attached files and descriptions of the file
/// are never read: only that they exist matters. The library would decompress some of them,
/// and even read pictures as if they were instructions.
fn drop_unread(object: &mut Object) {
    let Object::Stream(stream) = object else { return };
    let is = |key: &[u8], name: &[u8]| {
        let value = stream.dict.get(key).and_then(Object::as_name);
        value.is_ok_and(|n| n == name)
    };
    let profile = stream.dict.get(b"N").is_ok() && stream.dict.get(b"Type").is_err();
    if is(b"Subtype", b"Image")
        || is(b"Type", b"EmbeddedFile")
        || is(b"Type", b"Metadata")
        || stream.dict.get(b"FunctionType").is_ok()
        || profile
    {
        stream.dict.remove(b"Filter");
        stream.dict.remove(b"DecodeParms");
        // Not empty: the library would read an empty one again from the file.
        stream.content = vec![b' '];
    }
}

// ---------------------------------------------------------------- after loading

fn open_containers(pdf: &mut Document, limits: &Limits, watch: &Watch) -> Result<(), DivError> {
    use pdf_extract::xref::XrefEntry;
    let held: Vec<ObjectId> = pdf
        .objects
        .iter()
        .filter(|(_, o)| o.as_stream().is_ok_and(|s| s.dict.has_type(HELD)))
        .map(|(id, _)| *id)
        .collect();
    // A file kept in several versions says which container holds the current one.
    let home: HashMap<u32, u32> = pdf
        .reference_table
        .entries
        .iter()
        .filter_map(|(id, e)| match e {
            XrefEntry::Compressed { container, .. } => Some((*id, *container)),
            _ => None,
        })
        .collect();
    let mut left = limits.container_bytes;
    let mut total = pdf.objects.values().map(values).sum::<usize>();
    for id in held {
        watch.check()?;
        let Some(Object::Stream(mut stream)) = pdf.objects.remove(&id) else {
            continue;
        };
        if let Some(content) = plain(&stream, left)? {
            left -= content.len();
            check_container(&stream.dict, &content)?;
            stream.set_plain_content(content);
        }
        let Ok(opened) = ObjectStream::new(&mut stream) else {
            continue;
        };
        for (key, object) in opened.objects {
            total += values(&object);
            if total > limits.values || pdf.objects.len() >= limits.objects {
                return Err(over("objects"));
            }
            if home.get(&key.0).is_none_or(|c| *c == id.0) {
                pdf.objects.entry(key).or_insert(object);
            }
        }
    }
    Ok(())
}

/// Two objects of a container cannot share their text: read again and again, a small one
/// would fill the memory.
fn check_container(dictionary: &Dictionary, content: &[u8]) -> Result<(), DivError> {
    let first = dictionary.get(b"First").and_then(Object::as_i64).unwrap_or(0);
    let Some(index) = usize::try_from(first).ok().and_then(|f| content.get(..f)) else {
        return Ok(());
    };
    let Ok(index) = std::str::from_utf8(index) else {
        return Ok(());
    };
    let mut starts: Vec<usize> = index
        .split_ascii_whitespace()
        .skip(1)
        .step_by(2)
        .filter_map(|n| n.parse::<u32>().ok())
        .map(|n| index.len() + n as usize)
        .filter(|at| *at < content.len())
        .collect();
    starts.sort_unstable();
    // Text read by each object: up to the end of the list or dictionary it starts in.
    let mut read = 0usize;
    let mut open = 0usize;
    let mut waiting = 0usize;
    let mut next = starts.into_iter().peekable();
    let mut at = index.len();
    while at < content.len() {
        let end = match content[at] {
            b'%' => at + content[at..].iter().position(|b| b"\r\n".contains(b)).unwrap_or(1),
            b'(' => string_end(content, at),
            _ => at + 1,
        };
        match content[at] {
            b'[' | b'<' => open += 1,
            b']' | b'>' => open = open.saturating_sub(1),
            _ => {}
        }
        for step in at..end.min(content.len()) {
            while next.next_if_eq(&step).is_some() {
                waiting += 1;
            }
        }
        // While a list is open, every object started in it is still being read.
        read += waiting * (end - at);
        if read > 8 * content.len() + (1 << 20) {
            return Err(over("objects"));
        }
        if open == 0 {
            waiting = 0;
        }
        at = end;
    }
    Ok(())
}

/// Where a string between brackets ends. Brackets go in pairs inside it, unless marked.
fn string_end(content: &[u8], start: usize) -> usize {
    let mut open = 0usize;
    let mut i = start;
    while i < content.len() {
        match content[i] {
            b'\\' => i += 1,
            b'(' => open += 1,
            b')' => open -= 1,
            _ => {}
        }
        i += 1;
        if open == 0 {
            break;
        }
    }
    i.min(content.len())
}

/// Decompressed content of a stream, or nothing when the library could not read it either.
/// An error when it is larger than `limit`.
fn plain(stream: &Stream, limit: usize) -> Result<Option<Vec<u8>>, DivError> {
    let params = stream.dict.get(b"DecodeParms").and_then(Object::as_dict).ok();
    let number = |key: &[u8]| params.and_then(|p| p.get(key).and_then(Object::as_i64).ok());
    let rows = number(b"Predictor").is_some_and(|p| p > 1);
    if rows {
        let value = |key: &[u8]| number(key).unwrap_or(1);
        check_row(value(b"Columns"), value(b"Colors"), value(b"BitsPerComponent"))?;
    }
    let Ok(filters) = stream.filters() else {
        return Ok((stream.content.len() <= limit).then(|| stream.content.clone()));
    };
    // The library undoes the differences after each step: one step only, then.
    if filters.len() > 2 || (rows && filters.len() > 1) {
        return Err(over("memory"));
    }
    let mut content = std::borrow::Cow::Borrowed(stream.content.as_slice());
    for filter in &filters {
        content = match *filter {
            b"FlateDecode" => inflate(&content, limit).ok_or_else(|| over("memory"))?.into(),
            b"LZWDecode" => lzw(&content, number(b"EarlyChange") != Some(0), limit)
                .ok_or_else(|| over("memory"))?
                .into(),
            b"ASCII85Decode" => {
                // Four bytes for one at most.
                if content.len() > limit / 4 {
                    return Err(over("memory"));
                }
                let mut one = Stream::new(Dictionary::new(), content.into_owned());
                one.dict.set("Filter", "ASCII85Decode");
                match one.decompressed_content() {
                    Ok(content) => content.into(),
                    Err(_) => return Ok(None),
                }
            }
            // Unknown to the library, which then takes the stream as it is.
            _ => return Ok(None),
        };
    }
    if rows {
        // Never larger than what was just measured.
        return Ok(stream.decompressed_content().ok());
    }
    Ok(Some(content.into_owned()))
}

/// Same reading as the library, which accepts a damaged end, but never beyond `limit`.
fn inflate(data: &[u8], limit: usize) -> Option<Vec<u8>> {
    let read = |source: &mut dyn Read| {
        let mut out = Vec::new();
        let _ = source.take(limit as u64 + 1).read_to_end(&mut out);
        out
    };
    let mut out = read(&mut ZlibDecoder::new(data));
    if out.is_empty() && data.len() > 2 {
        out = read(&mut DeflateDecoder::new(&data[2..]));
    }
    (out.len() <= limit).then_some(out)
}

fn lzw(data: &[u8], early: bool, limit: usize) -> Option<Vec<u8>> {
    use weezl::{decode::Decoder, BitOrder, LzwStatus};
    let mut decoder = if early {
        Decoder::with_tiff_size_switch(BitOrder::Msb, 8)
    } else {
        Decoder::new(BitOrder::Msb, 8)
    };
    let mut out = Vec::new();
    let mut buffer = vec![0; 64 << 10];
    let mut left = data;
    loop {
        let step = decoder.decode_bytes(left, &mut buffer);
        left = &left[step.consumed_in..];
        out.extend_from_slice(&buffer[..step.consumed_out]);
        if out.len() > limit {
            return None;
        }
        match step.status {
            Ok(LzwStatus::Ok) if step.consumed_in + step.consumed_out > 0 => {}
            _ => return Some(out),
        }
    }
}

// ---------------------------------------------------------------- before each page

/// What drawing something takes: memory at the worst moment, and work in total.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Cost {
    memory: usize,
    work: usize,
}

/// Checks the pages of one document. Fonts and drawings shared by pages are measured once.
pub(crate) struct Pages<'a> {
    pdf: &'a Document,
    limits: &'a Limits,
    fonts: HashMap<ObjectId, bool>,
    drawings: HashMap<ObjectId, Option<Cost>>,
}

impl<'a> Pages<'a> {
    pub(crate) fn new(pdf: &'a Document, limits: &'a Limits) -> Self {
        Self {
            pdf,
            limits,
            fonts: HashMap::new(),
            drawings: HashMap::new(),
        }
    }

    /// Whether the library can read this page within the limits.
    pub(crate) fn fits(&mut self, page: ObjectId) -> bool {
        let Ok(dictionary) = self.pdf.get_dictionary(page) else {
            return true;
        };
        // Resources may come from a parent. A chain without end would never stop.
        let mut resources = None;
        let mut node = Some(dictionary);
        for depth in 0.. {
            let Some(d) = node else { break };
            if depth > LONGEST_CHAIN {
                return false;
            }
            resources = resources.or_else(|| self.dictionary(d, b"Resources"));
            let parent = d.get(b"Parent").and_then(Object::as_reference);
            node = parent.and_then(|id| self.pdf.get_dictionary(id)).ok();
        }
        let mut content = Vec::new();
        for id in self.pdf.get_page_contents(page) {
            let Ok(stream) = self.pdf.get_object(id).and_then(Object::as_stream) else {
                continue;
            };
            match plain(stream, self.limits.content_bytes.saturating_sub(content.len())) {
                Ok(Some(part)) => content.extend(part),
                Ok(None) => content.extend_from_slice(&stream.content),
                Err(_) => return false,
            }
            content.push(b'\n');
        }
        // Two copies of the content exist while the page is put together.
        let extra = 2 * content.len();
        let cost = self.cost(&content, resources, 0, &mut Vec::new());
        cost.is_some_and(|c| {
            c.memory + extra <= self.limits.page_memory && c.work <= self.limits.page_memory.saturating_mul(4)
        })
    }

    fn dictionary(&self, d: &'a Dictionary, key: &[u8]) -> Option<&'a Dictionary> {
        self.pdf.get_dict_in_dict(d, key).ok()
    }

    /// Cost of some instructions, or nothing when they have no end or a font is too large.
    fn cost(
        &mut self,
        content: &[u8],
        resources: Option<&'a Dictionary>,
        depth: usize,
        path: &mut Vec<ObjectId>,
    ) -> Option<Cost> {
        if depth > self.limits.nesting {
            return None;
        }
        if let Some(fonts) = resources.and_then(|r| self.dictionary(r, b"Font")) {
            for (_, font) in fonts {
                if !self.font_fits(font) {
                    return None;
                }
            }
        }
        let (own, drawn) = instructions(content);
        let mut cost = Cost { memory: own, work: own };
        let objects = resources.and_then(|r| self.dictionary(r, b"XObject"));
        for (name, times) in drawn {
            let Some(id) = objects.and_then(|o| o.get(&name).and_then(Object::as_reference).ok()) else {
                continue;
            };
            let inner = self.drawing(id, resources, depth, path)?;
            cost.memory = cost.memory.max(own.saturating_add(inner.memory));
            cost.work = cost.work.saturating_add(inner.work.saturating_mul(times));
        }
        Some(cost)
    }

    fn drawing(
        &mut self,
        id: ObjectId,
        outer: Option<&'a Dictionary>,
        depth: usize,
        path: &mut Vec<ObjectId>,
    ) -> Option<Cost> {
        let pdf = self.pdf;
        let Ok(stream) = pdf.get_object(id).and_then(Object::as_stream) else {
            return Some(Cost::default());
        };
        // It draws itself: that never ends.
        if path.contains(&id) {
            return None;
        }
        let own = self.dictionary(&stream.dict, b"Resources");
        if own.is_some() {
            if let Some(known) = self.drawings.get(&id) {
                return *known;
            }
        }
        path.push(id);
        let cost = match plain(stream, self.limits.content_bytes) {
            Ok(Some(content)) => self.cost(&content, own.or(outer), depth + 1, path),
            Ok(None) => self.cost(&stream.content, own.or(outer), depth + 1, path),
            Err(_) => None,
        };
        path.pop();
        // At the limit of depth, the answer depends on where it is drawn.
        if own.is_some() && (cost.is_some() || depth == 0) {
            self.drawings.insert(id, cost);
        }
        cost
    }

    fn font_fits(&mut self, font: &'a Object) -> bool {
        let pdf = self.pdf;
        let id = font.as_reference().ok();
        if let Some(known) = id.and_then(|id| self.fonts.get(&id)) {
            return *known;
        }
        let fits = match id.map_or(Ok(font), |id| pdf.get_object(id)).and_then(Object::as_dict) {
            Ok(font) => self.measure_font(font),
            Err(_) => true,
        };
        if let Some(id) = id {
            self.fonts.insert(id, fits);
        }
        fits
    }

    fn measure_font(&self, font: &Dictionary) -> bool {
        let object = |d: &Dictionary, key: &[u8]| match d.get(key) {
            Ok(Object::Reference(id)) => self.pdf.get_object(*id).ok().cloned(),
            Ok(o) => Some(o.clone()),
            Err(_) => None,
        };
        for key in [&b"ToUnicode"[..], b"Encoding"] {
            if let Some(Object::Stream(s)) = object(font, key) {
                match plain(&s, self.limits.font_bytes / 8) {
                    Ok(Some(map)) if codes(&map) <= self.limits.font_codes => {}
                    Ok(None) if codes(&s.content) <= self.limits.font_codes => {}
                    _ => return false,
                }
            }
        }
        if let Some(Object::Dictionary(descriptor)) = object(font, b"FontDescriptor") {
            for key in [&b"FontFile"[..], b"FontFile2", b"FontFile3"] {
                if let Some(Object::Stream(s)) = object(&descriptor, key) {
                    if plain(&s, self.limits.font_bytes).is_err() {
                        return false;
                    }
                }
            }
        }
        true
    }
}

/// Memory the library takes for some instructions, in bytes, and the drawings they call by
/// name. Counted from above: it keeps one structure for each instruction and each value.
fn instructions(content: &[u8]) -> (usize, Vec<(Vec<u8>, usize)>) {
    const VALUE: usize = std::mem::size_of::<Object>() + 16;
    const INSTRUCTION: usize = 48 + 32;
    /// Settings saved by `q` until the matching `Q`.
    const SAVED: usize = 2_400;
    let (mut saved, mut deepest) = (0usize, 0usize);
    let mut memory = 0usize;
    let mut drawn: BTreeMap<Vec<u8>, usize> = BTreeMap::new();
    let (mut pending, mut depth) = (0usize, 0usize);
    let mut last_name: &[u8] = b"";
    let mut picture = false;
    let mut i = 0;
    while i < content.len() {
        let b = content[i];
        match b {
            b'%' => {
                let end = content[i..].iter().position(|b| b"\r\n".contains(b));
                i += end.unwrap_or(content.len() - i);
                continue;
            }
            b'(' => {
                let end = string_end(content, i);
                memory += end - i;
                i = end;
                pending += 1;
                continue;
            }
            b'[' | b'<' => {
                depth += 1;
                pending += 1;
                if b == b'[' {
                    // A list inside the list of values has its own room.
                    memory += 4 * VALUE;
                }
            }
            b']' | b'>' => depth = depth.saturating_sub(1),
            b'/' => {
                let name = name_at(content, i);
                last_name = &name[1..];
                pending += 1;
                memory += name.len();
                i += name.len();
                continue;
            }
            b if is_regular(b) => {
                let end = content[i..].iter().position(|b| !is_regular(*b));
                let word = &content[i..i + end.unwrap_or(content.len() - i)];
                i += word.len();
                let value = depth > 0
                    || !(b.is_ascii_alphabetic() || b == b'\'' || b == b'"')
                    || matches!(word, b"true" | b"false" | b"null");
                if value {
                    pending += 1;
                    continue;
                }
                // Lists are made for four values, even empty, and grow by doubling.
                let room = pending.next_power_of_two().max(4);
                // Letters stuck together make one instruction each at worst.
                memory += INSTRUCTION * word.len().div_ceil(2) + room * VALUE;
                pending = 0;
                match word {
                    b"q" => {
                        saved += 1;
                        deepest = deepest.max(saved);
                    }
                    b"Q" => saved = saved.saturating_sub(1),
                    b"Do" => *drawn.entry(plain_names(last_name)).or_default() += 1,
                    b"BI" => picture = true,
                    b"ID" if picture => {
                        picture = false;
                        // Bytes of a picture, until a lone "EI".
                        let rest = &content[i..];
                        let end = rest.windows(4).position(|w| {
                            w[0].is_ascii_whitespace() && &w[1..3] == b"EI" && w[3].is_ascii_whitespace()
                        });
                        let skipped = end.unwrap_or(0);
                        // If the library does not see the same picture, it reads these bytes.
                        memory += skipped * VALUE / 2;
                        i += skipped;
                    }
                    _ => {}
                }
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    memory += pending.next_power_of_two() * VALUE + deepest * SAVED;
    (memory, drawn.into_iter().collect())
}

/// How many codes the ranges of a font map cover.
fn codes(map: &[u8]) -> usize {
    let mut total = 0usize;
    for at in find_all(map, b"beginbfrange") {
        let mut rest = &map[at..];
        let end = find_all(rest, b"endbfrange").next().unwrap_or(rest.len());
        rest = &rest[..end];
        while let Some((low, high, after)) = range(rest) {
            total = total.saturating_add((high.saturating_sub(low) as usize).saturating_add(1));
            rest = after;
        }
    }
    total
}

/// Next two codes written one after the other, `<0041> <005A>`, and what follows their target.
fn range(text: &[u8]) -> Option<(u32, u32, &[u8])> {
    let code = |text: &'_ [u8]| -> Option<(u32, usize)> {
        let start = text.iter().position(|b| *b == b'<')? + 1;
        let end = start + text[start..].iter().position(|b| *b == b'>')?;
        let value = text[start..end]
            .iter()
            .filter_map(|b| char::from(*b).to_digit(16))
            .fold(0u32, |v, d| (v << 4) | d);
        Some((value, end + 1))
    };
    let (low, a) = code(text)?;
    let (high, b) = code(&text[a..])?;
    let mut rest = without_space(&text[a + b..]);
    // The target is one code, or a list of them.
    let close = if rest.first() == Some(&b'[') { b']' } else { b'>' };
    if let Some(end) = rest.iter().position(|b| *b == close) {
        rest = &rest[end + 1..];
    }
    Some((low, high, rest))
}

/// Whether the bookmarks and the named places of a file form trees that end.
pub(crate) fn bookmarks_end(pdf: &Document) -> bool {
    let Ok(catalog) = pdf.catalog() else { return false };
    let mut seen: HashSet<ObjectId> = HashSet::new();
    let mut stack: Vec<(ObjectId, usize)> = Vec::new();
    let follow = |d: &Dictionary, keys: &[&[u8]], depth: usize, stack: &mut Vec<(ObjectId, usize)>| {
        for key in keys {
            match d.get(key) {
                Ok(Object::Reference(id)) => stack.push((*id, depth + usize::from(*key != b"Next"))),
                Ok(Object::Array(kids)) => {
                    stack.extend(kids.iter().filter_map(|k| Some((k.as_reference().ok()?, depth + 1))));
                }
                _ => {}
            }
        }
    };
    let places = |d: &Dictionary| {
        // A place that is a link to a link may turn in circles.
        let action = pdf.get_dict_in_dict(d, b"A").ok();
        let place = d.get(b"Dest").ok().or_else(|| action.and_then(|a| a.get(b"D").ok()));
        match place {
            Some(Object::Reference(id)) => !matches!(pdf.objects.get(id), Some(Object::Reference(_))),
            _ => true,
        }
    };
    let keys: [&[u8]; 7] = [b"Outlines", b"Dests", b"Names", b"First", b"Next", b"Kids", b"Dests"];
    follow(catalog, &keys[..3], 0, &mut stack);
    while let Some((id, depth)) = stack.pop() {
        if !seen.insert(id) || depth > LONGEST_CHAIN || seen.len() > MOST_BOOKMARKS {
            return false;
        }
        if let Ok(d) = pdf.get_dictionary(id) {
            if !places(d) {
                return false;
            }
            follow(d, &keys[3..], depth, &mut stack);
        }
    }
    true
}
