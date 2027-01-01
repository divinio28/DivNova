//! Files made to exhaust a phone. Each one is a few kilobytes. The memory really taken is
//! counted, because running out of it ends the application without any error to catch.

use divcore::{DivError, Document, PageIssue, Watch};
use document_parser::{parse_with, Limits};
use flate2::{write::ZlibEncoder, Compression};
use std::alloc::{GlobalAlloc, Layout, System};
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

struct Counting;
static NOW: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call is passed to the system as it is; only its size is counted.
#[allow(unsafe_code)]
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let now = NOW.fetch_add(layout.size(), Ordering::Relaxed) + layout.size();
        PEAK.fetch_max(now, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        NOW.fetch_sub(layout.size(), Ordering::Relaxed);
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static MEMORY: Counting = Counting;
static TURN: Mutex<()> = Mutex::new(());

const MB: usize = 1 << 20;

/// Tests take turns, so that the memory counted belongs to one of them.
fn alone() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Reads a file with the limits of the application and checks what it took.
fn read(name: &str, file: Vec<u8>) -> Result<Document, DivError> {
    let size = file.len();
    let before = NOW.load(Ordering::Relaxed);
    PEAK.store(before, Ordering::Relaxed);
    let start = Instant::now();
    let result = parse_with(file, &Limits::default(), &Watch::default());
    let (peak, time) = (PEAK.load(Ordering::Relaxed) - before, start.elapsed());
    println!("{name}: {} KB, peak {} MB, {time:?}", size / 1024, peak / MB);
    assert!(peak < 200 * MB, "{name} took {} MB", peak / MB);
    assert!(time < Duration::from_secs(60), "{name} took {time:?}");
    result
}

fn too_complex<T: std::fmt::Debug>(result: Result<T, DivError>) -> bool {
    matches!(result, Err(DivError::TooComplex(_)))
}

fn zip(data: &[u8]) -> Vec<u8> {
    let mut out = ZlibEncoder::new(Vec::new(), Compression::best());
    out.write_all(data).unwrap();
    out.finish().unwrap()
}

fn stream(dictionary: &str, data: &[u8]) -> Vec<u8> {
    let mut out = format!("<<{dictionary}/Length {}>>stream\n", data.len()).into_bytes();
    out.extend_from_slice(data);
    out.extend_from_slice(b"\nendstream");
    out
}

fn zipped(dictionary: &str, data: &[u8]) -> Vec<u8> {
    stream(&format!("{dictionary}/Filter/FlateDecode"), &zip(data))
}

/// File whose objects are numbered from 1, the first one being the catalog.
fn pdf(objects: &[Vec<u8>]) -> Vec<u8> {
    let (mut out, places) = body(objects);
    let start = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", places.len() + 1).as_bytes());
    for at in &places {
        out.extend_from_slice(format!("{at:010} 00000 n \n").as_bytes());
    }
    let size = places.len() + 1;
    out.extend_from_slice(format!("trailer<</Size {size}/Root 1 0 R>>\nstartxref\n{start}\n%%EOF").as_bytes());
    out
}

fn body(objects: &[Vec<u8>]) -> (Vec<u8>, Vec<usize>) {
    let mut out = b"%PDF-1.5\n".to_vec();
    let mut places = Vec::new();
    for (i, object) in objects.iter().enumerate() {
        places.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
        out.extend_from_slice(object);
        out.extend_from_slice(b"\nendobj\n");
    }
    (out, places)
}

const CATALOG: &[u8] = b"<</Type/Catalog/Pages 2 0 R>>";
const PAGES: &[u8] = b"<</Type/Pages/Kids[3 0 R]/Count 1>>";

/// One page: its instructions are object 4, the rest starts at 5.
fn one_page(resources: &str, content: Vec<u8>, rest: &[Vec<u8>]) -> Vec<u8> {
    let page = format!("<</Type/Page/Parent 2 0 R/MediaBox[0 0 600 800]/Resources<<{resources}>>/Contents 4 0 R>>");
    let mut objects = vec![CATALOG.to_vec(), PAGES.to_vec(), page.into_bytes(), content];
    objects.extend_from_slice(rest);
    pdf(&objects)
}

const FONT: &str = "/Font<</F<</Type/Font/Subtype/Type1/BaseFont/Helvetica/Encoding/WinAnsiEncoding>>>>";
const HELLO: &[u8] = b"BT /F 12 Tf 50 700 Td (Hello world) Tj ET ";

fn text(document: &Document) -> String {
    document.pages().iter().map(|p| p.text.as_str()).collect()
}

#[test]
fn a_plain_page_is_read() {
    let _turn = alone();
    let doc = read("plain", one_page(FONT, zipped("", HELLO), &[])).unwrap();
    assert_eq!(text(&doc), "Hello world");
}

/// The two files of the audit of 1 January 2027.
#[test]
fn compressed_instructions() {
    let _turn = alone();
    for size in [20_000_000, 100_000_000] {
        let content = b"q 1 0 0 1 0 0 cm Q ".repeat(size / 19);
        let file = one_page("", zipped("", &content), &[]);
        assert!(file.len() < 300 * 1024);
        drop(content);
        assert!(too_complex(read("compressed instructions", file)));
    }
}

#[test]
fn one_heavy_page_does_not_lose_the_others() {
    let _turn = alone();
    let bomb = zipped("", &b"q Q ".repeat(10 * MB));
    let page = |content: u32| {
        format!("<</Type/Page/Parent 2 0 R/MediaBox[0 0 600 800]/Resources<<{FONT}>>/Contents {content} 0 R>>")
            .into_bytes()
    };
    let doc = read(
        "one heavy page",
        pdf(&[
            CATALOG.to_vec(),
            b"<</Type/Pages/Kids[3 0 R 4 0 R]/Count 2>>".to_vec(),
            page(5),
            page(6),
            bomb,
            zipped("", HELLO),
        ]),
    )
    .unwrap();
    assert!(matches!(doc.pages()[0].issues[..], [PageIssue::ExtractionFailed(_)]));
    assert_eq!(doc.pages()[1].text, "Hello world");
}

#[test]
fn instructions_compressed_twice() {
    let _turn = alone();
    let once = zip(&b"q Q ".repeat(50 * MB));
    let file = one_page("", stream("/Filter[/FlateDecode/FlateDecode]", &zip(&once)), &[]);
    assert!(too_complex(read("compressed twice", file)));
}

#[test]
fn a_drawing_that_draws_itself() {
    let _turn = alone();
    let form = zipped("/Type/XObject/Subtype/Form/BBox[0 0 9 9]", b"/X Do ");
    let file = one_page("/XObject<</X 5 0 R>>", zipped("", b"/X Do "), &[form]);
    assert!(too_complex(read("draws itself", file)));
}

#[test]
fn drawings_that_draw_ten_others_each() {
    let _turn = alone();
    let forms: Vec<Vec<u8>> = (0..10)
        .map(|i| {
            let next = 6 + i;
            let inside = format!("/Type/XObject/Subtype/Form/BBox[0 0 9 9]/Resources<</XObject<</X {next} 0 R>>>>");
            zipped(&inside, &b"/X Do ".repeat(10))
        })
        .chain([zipped(
            "/Type/XObject/Subtype/Form/BBox[0 0 9 9]",
            &b"q Q ".repeat(1000),
        )])
        .collect();
    let file = one_page("/XObject<</X 5 0 R>>", zipped("", b"/X Do "), &forms);
    assert!(too_complex(read("ten others each", file)));
}

#[test]
fn a_font_with_four_billion_letters() {
    let _turn = alone();
    let map = b"1 beginbfrange <00000000> <FFFFFFFF> <0041> endbfrange";
    let fonts = "/Font<</F<</Type/Font/Subtype/Type1/BaseFont/Helvetica/Encoding/WinAnsiEncoding/ToUnicode 5 0 R>>>>";
    let file = one_page(fonts, zipped("", HELLO), &[zipped("", map)]);
    assert!(too_complex(read("huge font", file)));
}

/// Objects placed in a container; the cross-reference is a stream.
fn with_container(container: Vec<u8>, xref: &str, table: &[u8]) -> Vec<u8> {
    let (mut out, _) = body(&[container]);
    let start = out.len();
    let table = zipped(&format!("/Type/XRef/Root 1 0 R{xref}"), table);
    out.extend_from_slice(b"2 0 obj\n");
    out.extend_from_slice(&table);
    out.extend_from_slice(format!("\nendobj\nstartxref\n{start}\n%%EOF").as_bytes());
    out
}

#[test]
fn a_huge_container() {
    let _turn = alone();
    let mut inside = b"5 0 ".to_vec();
    inside.extend_from_slice(&b"[1 2 3] ".repeat(30 * MB));
    let container = zipped("/Type/ObjStm/N 1/First 4", &inside);
    drop(inside);
    let table = [0, 0, 0, 1, 9, 0, 2, 0, 0];
    let result = read("huge container", with_container(container, "/Size 3/W[1 1 1]", &table));
    assert!(too_complex(result));
}

#[test]
fn a_container_that_gives_one_object_many_times() {
    let _turn = alone();
    let many = 20_000;
    let mut index: String = (0..many).map(|i| format!("{} 0 ", i + 10)).collect();
    let first = index.len();
    index.push_str(&format!("[{}]", "1 ".repeat(50_000)));
    let container = zipped(&format!("/Type/ObjStm/N {many}/First {first}"), index.as_bytes());
    let table = [0, 0, 0, 1, 9, 0, 2, 0, 0];
    let result = read(
        "one object many times",
        with_container(container, "/Size 3/W[1 1 1]", &table),
    );
    assert!(too_complex(result));
}

#[test]
fn cross_references_without_end() {
    let _turn = alone();
    let empty = || zipped("/Type/ObjStm/N 0/First 0", b"");
    // Compressed to almost nothing.
    let file = with_container(empty(), "/Size 90000000/W[1 2 1]", &vec![1; 90 * MB]);
    assert!(too_complex(read("huge table", file)));
    // Entries that take no byte at all.
    let file = with_container(empty(), "/Size 9/Index[0 4000000000]/W[0 0 0]", b"");
    assert!(matches!(read("empty entries", file), Err(DivError::Malformed(_))));
    // The same, written in disguise.
    let file = with_container(empty(), "/Size 9/Index[0 4000000000]/#57 %x\n [0 0 0]", b"");
    assert!(matches!(read("disguised entries", file), Err(DivError::Malformed(_))));
    // Rows of three gigabytes.
    let wide = "/Size 9/W[1 1 1]/DecodeParms<</Predictor 12/Columns 3000000000>>";
    assert!(too_complex(read("wide rows", with_container(empty(), wide, &[0; 9]))));
}

#[test]
fn one_large_object_listed_many_times() {
    let _turn = alone();
    let (mut out, places) = body(&[CATALOG.to_vec(), stream("", &vec![b'x'; MB])]);
    let start = out.len();
    let many = 20_000;
    out.extend_from_slice(format!("xref\n0 {many}\n0000000000 65535 f \n").as_bytes());
    for _ in 1..many {
        out.extend_from_slice(format!("{:010} 00000 n \n", places[1]).as_bytes());
    }
    out.extend_from_slice(format!("trailer<</Size {many}/Root 1 0 R>>\nstartxref\n{start}\n%%EOF").as_bytes());
    assert!(too_complex(read("listed many times", out)));
}

#[test]
fn links_in_circles() {
    let _turn = alone();
    // A page without size, whose parent is its own child.
    let file = pdf(&[
        CATALOG.to_vec(),
        b"<</Type/Pages/Kids[3 0 R]/Count 1/Parent 5 0 R>>".to_vec(),
        b"<</Type/Page/Parent 2 0 R/Contents 4 0 R>>".to_vec(),
        zipped("", HELLO),
        b"<</Type/Pages/Parent 2 0 R>>".to_vec(),
    ]);
    assert!(too_complex(read("parents", file)));
    // Bookmarks that follow one another for ever: the text is still read.
    let next = |id: u32| format!("<</Title(a)/Dest[3 0 R/Fit]/Next {id} 0 R/First 6 0 R>>").into_bytes();
    let page = format!("<</Type/Page/Parent 2 0 R/MediaBox[0 0 600 800]/Resources<<{FONT}>>/Contents 4 0 R>>");
    let file = pdf(&[
        b"<</Type/Catalog/Pages 2 0 R/Outlines 5 0 R>>".to_vec(),
        PAGES.to_vec(),
        page.into_bytes(),
        zipped("", HELLO),
        b"<</First 6 0 R>>".to_vec(),
        next(7),
        next(6),
    ]);
    assert_eq!(text(&read("bookmarks", file).unwrap()), "Hello world");
}

/// A large scan is a normal course, not an attack: its picture is never opened.
#[test]
fn a_large_picture_is_not_opened() {
    let _turn = alone();
    let picture = zipped(
        "/Type/XObject/Subtype/Image/Width 12000/Height 12000/ColorSpace/DeviceRGB/BitsPerComponent 8",
        &vec![255; 200 * MB],
    );
    let resources = format!("{FONT}/XObject<</X 5 0 R>>");
    let content = [b"q 600 0 0 800 0 0 cm /X Do Q ", HELLO].concat();
    let doc = read("large picture", one_page(&resources, zipped("", &content), &[picture])).unwrap();
    assert_eq!(text(&doc), "Hello world");
    assert!(doc.pages()[0].issues.contains(&PageIssue::LikelyScanned));
}

#[test]
fn a_page_full_of_letters_ends() {
    let _turn = alone();
    let mut content = b"BT /F 1 Tf ".to_vec();
    for i in 0..1000 {
        content.extend_from_slice(format!("1 0 0 1 {} {} Tm ({}) Tj ", i % 7, i % 11, "a b".repeat(33)).as_bytes());
    }
    content.extend_from_slice(b"ET");
    let _ = read("full page", one_page(FONT, zipped("", &content), &[]));
}

#[test]
fn encryption_hides_nothing() {
    let _turn = alone();
    let file = one_page(FONT, zipped("", HELLO), &[]);
    let at = file.windows(7).position(|w| w == b"trailer").unwrap();
    let mut file = file;
    file.splice(at + 9..at + 9, b"/#45ncrypt 9 0 R".iter().copied());
    assert!(matches!(
        read("disguised encryption", file),
        Err(DivError::Malformed(_))
    ));

    // A container that explodes, in a file encrypted without password.
    use pdf_extract::{Document as Pdf, EncryptionState, EncryptionVersion, Object, Permissions, Stream};
    let mut pdf = Pdf::load_mem(&one_page(FONT, zipped("", HELLO), &[])).unwrap();
    let mut inside = b"50 0 ".to_vec();
    inside.extend_from_slice(&b"[1 2 3] ".repeat(30 * MB));
    let dictionary = pdf_extract::dictionary! { "Type" => "ObjNot", "N" => 1, "First" => 5, "Filter" => "FlateDecode" };
    pdf.add_object(Stream::new(dictionary, zip(&inside)));
    drop(inside);
    let id = Object::string_literal(vec![7u8; 16]);
    pdf.trailer.set("ID", Object::Array(vec![id.clone(), id]));
    let state = EncryptionState::try_from(EncryptionVersion::V2 {
        document: &pdf,
        owner_password: "owner",
        user_password: "",
        key_length: 128,
        permissions: Permissions::all(),
    })
    .unwrap();
    pdf.encrypt(&state).unwrap();
    let mut file = Vec::new();
    pdf.save_to(&mut file).unwrap();
    // The library does not save containers, so this one gets its name afterwards.
    let at = file.windows(6).position(|w| w == b"ObjNot").unwrap();
    file[at..at + 6].copy_from_slice(b"ObjStm");
    assert!(too_complex(read("encrypted container", file)));
}

#[test]
fn reading_stops_on_request_and_on_time() {
    let _turn = alone();
    let file = one_page(FONT, zipped("", HELLO), &[]);
    let watch = Watch::default();
    watch.stop();
    assert_eq!(
        parse_with(file.clone(), &Limits::default(), &watch).err(),
        Some(DivError::Cancelled)
    );
    let hurried = Limits {
        time: Duration::ZERO,
        ..Limits::default()
    };
    assert_eq!(
        parse_with(file, &hurried, &Watch::default()).err(),
        Some(DivError::TooComplex("time".into()))
    );
}

/// The memory of a page is estimated before it is read: the estimate must never be far
/// below what the library then takes, whatever the instructions.
#[test]
fn the_estimate_covers_what_is_taken() {
    let _turn = alone();
    let limits = Limits {
        page_memory: 48 * MB,
        ..Limits::default()
    };
    for pattern in [
        "q ",
        "q Q ",
        "1 0 0 1 0 0 cm ",
        "1 2 m 3 4 l S ",
        "(a) Tj ",
        "[(a)1(b)2(c)]TJ ",
        "[1 2 3 4 5] 0 d ",
        "/G sh ",
        "/P<</A 1/B[1 2]>>BDC EMC ",
        "1 2 3 4 5 6 7 8 9 x ",
        "<41> <42> x ",
    ] {
        let file = |times: usize| {
            one_page(
                FONT,
                zipped("", &[HELLO, pattern.repeat(times).as_bytes()].concat()),
                &[],
            )
        };
        let is_read = |times| {
            let result = parse_with(file(times), &limits, &Watch::default());
            !too_complex(result)
        };
        // The longest page accepted.
        assert!(is_read(1), "{pattern}");
        let (mut low, mut high) = (1, 16 * MB / pattern.len());
        while high - low > high / 20 + 1 {
            let middle = (low + high) / 2;
            *(if is_read(middle) { &mut low } else { &mut high }) = middle;
        }
        let page = file(low);
        let before = NOW.load(Ordering::Relaxed);
        PEAK.store(before, Ordering::Relaxed);
        let _ = parse_with(page, &limits, &Watch::default());
        let peak = (PEAK.load(Ordering::Relaxed) - before) / MB;
        println!("estimate for {pattern:?}: {low} times, {peak} MB for 48");
        assert!(peak <= 60, "{pattern:?} took {peak} MB for 48");
    }
}
