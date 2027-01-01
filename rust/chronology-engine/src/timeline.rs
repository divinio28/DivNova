//! Events of a course, in the order of time.

use crate::dates::{dates, year_of, Doubt, Interval, Mention, Precision, When};
use divcore::{Document, KnowledgeBase, SentenceKind, SourceRef};
use std::collections::HashSet;
use std::ops::Range;
use text_engine::{fold, Language};

/// Longest text of an event shown as one card.
const MAX_LABEL: usize = 260;
/// Steps without a date: fewer would not be a sequence.
const MIN_STEPS: usize = 3;

/// Something that happened, told by one sentence or one title.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// Stable name, from its text and its place in the course.
    pub key: String,
    /// Text of the course without the date, which would give the answer away.
    /// Every part is exact; `…` stands for the date in the middle of a sentence.
    pub label: String,
    /// The date as written.
    pub date: String,
    /// When.
    pub when: When,
    /// How precise the date is.
    pub precision: Precision,
    /// Full text, with the date.
    pub text: String,
    /// Exact place.
    pub source: SourceRef,
    /// Section of the course.
    pub section: usize,
    /// Sentence it comes from; `None` for a title.
    pub sentence: Option<usize>,
    /// Whether the text can be understood alone: "It ended" needs the sentence before.
    pub clear: bool,
}

impl Event {
    /// Everything the event covers.
    pub fn span(&self) -> Option<Interval> {
        match self.when {
            When::Moment(i) => Some(i),
            When::Period(a, b) => Some(Interval {
                first: a.first,
                last: b.last,
            }),
            When::Open(_) => None,
        }
    }

    /// Whether the dates prove that this event ended before the other one started.
    pub fn is_before(&self, other: &Self) -> bool {
        matches!((self.span(), other.span()), (Some(a), Some(b)) if a.is_before(b))
    }

    /// Whether the dates prove that this event took place within the other one.
    pub fn is_during(&self, other: &Self) -> bool {
        match (self.span(), other.when) {
            (Some(own), When::Period(start, end)) => own.first >= start.last && own.last <= end.first,
            _ => false,
        }
    }
}

/// Why a sentence with a date is listed apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Why {
    /// The text does not settle the date.
    Date(Doubt),
    /// Several dates: which one belongs to what cannot be told for sure.
    Several,
    /// A clear date, but too few words, too many, or other numbers around it.
    Text,
}

/// Sentence to read in the course rather than on the timeline.
#[derive(Debug, Clone, PartialEq)]
pub struct Unplaced {
    /// Dates as written.
    pub dates: Vec<String>,
    /// Reason.
    pub why: Why,
    /// Full text.
    pub text: String,
    /// Exact place.
    pub source: SourceRef,
    /// Section of the course.
    pub section: usize,
    /// The event told just before, when the text refers to it: "two years later".
    pub after: Option<usize>,
}

/// How two events are linked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LinkKind {
    /// The first one took place within the second one; the dates prove it.
    During,
    /// The course says that the first one led to the second one.
    LedTo,
}

/// Link between two events of a timeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    /// Index of the first event.
    pub from: usize,
    /// Kind.
    pub kind: LinkKind,
    /// Index of the second event.
    pub to: usize,
    /// Sentence that says it, when it does not come from the dates.
    pub evidence: Option<SourceRef>,
}

/// Steps that the course puts in order without dating them.
#[derive(Debug, Clone, PartialEq)]
pub struct Sequence {
    /// Title of the section, when it has one.
    pub title: Option<String>,
    /// Steps, first to last.
    pub steps: Vec<Event>,
}

/// Everything about time in a course.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Timeline {
    /// Dated events, earliest first.
    pub events: Vec<Event>,
    /// Links between them.
    pub links: Vec<Link>,
    /// Dates that need to be read in the text.
    pub unplaced: Vec<Unplaced>,
    /// Ordered steps without dates.
    pub sequences: Vec<Sequence>,
}

impl Timeline {
    /// Whether the course says nothing about time.
    pub fn is_empty(&self) -> bool {
        self.events.is_empty() && self.unplaced.is_empty() && self.sequences.is_empty()
    }

    /// Place of an event between the first and the last one, both between 0 and 1.
    /// Distances are true: ten years are always ten times one year.
    pub fn position(&self, event: usize) -> (f64, f64) {
        let spans: Vec<Interval> = self.events.iter().filter_map(Event::span).collect();
        let first = spans.iter().map(|s| s.first).min().unwrap_or(0);
        let last = spans.iter().map(|s| s.last).max().unwrap_or(1);
        let width = (last - first).max(1) as f64;
        match self.events.get(event).and_then(Event::span) {
            Some(s) => ((s.first - first) as f64 / width, (s.last - first) as f64 / width),
            None => (0.0, 0.0),
        }
    }

    /// Whole years that surely separate two events in a row, 0 when there may be fewer.
    /// From 10,000 years on, the distance between the middles of the two dates.
    pub fn years_between(&self, earlier: usize, later: usize) -> u64 {
        let span = |i: usize| self.events.get(i).and_then(Event::span);
        match (span(earlier), span(later)) {
            (Some(a), Some(b)) if a.is_before(b) => {
                let surely = year_of(b.first) - year_of(a.last);
                let middle = |s: Interval| s.first + (s.last - s.first) / 2;
                // "66 million years ago" is itself rounded: its middle is what the text says.
                let gap = if surely < 10_000 {
                    surely
                } else {
                    year_of(middle(b)) - year_of(middle(a))
                };
                u64::try_from(gap).unwrap_or(0)
            }
            _ => 0,
        }
    }
}

/// FNV-1a: small, stable between versions and platforms.
pub(crate) fn hash(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Reads the timeline of a course.
pub fn timeline(document: &Document, kb: &KnowledgeBase) -> Timeline {
    let language = kb.language();
    let mut events: Vec<Event> = Vec::new();
    let mut unplaced = Vec::new();
    // Event told by the sentence just before, to follow "two years later".
    let mut previous: Option<(usize, usize)> = None;
    let mut led_to: Vec<(usize, usize, SourceRef)> = Vec::new();
    let titles = kb.sections().iter().enumerate().filter_map(|(i, s)| {
        let (title, source) = s.title.as_ref()?;
        Some((i, title.as_str(), *source))
    });
    for (section, title, source) in titles {
        // "La Révolution française (1789-1799)": the title names the event.
        let found = dates(title, language);
        if let [only] = &found[..] {
            if let Some(e) = event(title, only, &[], source, section, None).filter(|_| document.quote(source).is_some())
            {
                events.push(e);
            }
        }
    }
    for (index, sentence) in kb.sentences().iter().enumerate() {
        let follows = previous.filter(|(s, _)| s + 1 == index && kb.sentences()[*s].section == sentence.section);
        let text = sentence.text.as_str();
        let mut found = dates(text, language);
        if found.is_empty() || sentence.doubtful || sentence.kind == SentenceKind::Question || is_reference(text) {
            continue;
        }
        // "Victor Hugo (1802-1885) publie…": the life of someone, not the event.
        let mut lives = Vec::new();
        if found.len() > 1 && found.iter().any(|m| !m.aside) {
            found.retain(|m| {
                let life = m.aside && matches!(m.when, When::Period(..));
                if life {
                    lives.push(m.span.clone());
                }
                !life
            });
        }
        let place = |m: &Mention, text: &str, lives: &[Range<usize>]| {
            event(text, m, lives, sentence.source, sentence.section, Some(index))
        };
        let mut told = Vec::new();
        match &found[..] {
            [only] => {
                if let Some(e) = place(only, text, &lives) {
                    told.push(e);
                }
            }
            _ => {
                for part in clauses(text, &found, language) {
                    let inside: Vec<Mention> = dates(&text[part.clone()], language);
                    if let ([only], true) = (&inside[..], lives.is_empty()) {
                        if let Some(e) = place(only, &text[part], &[]) {
                            told.push(Event {
                                text: text.to_string(),
                                ..e
                            });
                        }
                    }
                }
                // All or nothing: a date left aside would be a silent loss.
                if told.len() != found.len() {
                    told.clear();
                }
            }
        }
        if told.is_empty() {
            // "1 déc." in a drawing or a table says nothing to read.
            if text
                .split_whitespace()
                .filter(|w| w.chars().filter(|c| c.is_alphabetic()).count() > 1)
                .count()
                < 4
            {
                continue;
            }
            let open = found.iter().find_map(|m| match m.when {
                When::Open(d) => Some(d),
                _ => None,
            });
            let why = match open {
                Some(d) if found.len() == 1 => Why::Date(d),
                _ if found.len() > 1 => Why::Several,
                _ => Why::Text,
            };
            unplaced.push(Unplaced {
                dates: found.iter().map(|m| text[m.span.clone()].to_string()).collect(),
                why,
                text: text.to_string(),
                source: sentence.source,
                section: sentence.section,
                after: follows.map(|(_, e)| e).filter(|_| why == Why::Date(Doubt::Relative)),
            });
            continue;
        }
        let first = events.len();
        if let (Some((_, cause)), true) = (follows, says_consequence(text, language)) {
            led_to.push((cause, first, sentence.source));
        }
        events.append(&mut told);
        previous = Some((index, events.len() - 1));
    }
    finish(events, unplaced, led_to, sequences(kb))
}

/// Sorts the events and moves every index accordingly.
fn finish(
    events: Vec<Event>,
    mut unplaced: Vec<Unplaced>,
    led_to: Vec<(usize, usize, SourceRef)>,
    sequences: Vec<Sequence>,
) -> Timeline {
    let mut seen = HashSet::new();
    let mut order: Vec<usize> = (0..events.len())
        .filter(|i| seen.insert(events[*i].key.clone()))
        .collect();
    order.sort_by_key(|i| {
        let s = events[*i].span().unwrap_or(Interval { first: 0, last: 0 });
        (s.first, s.last, *i)
    });
    let place = |old: usize| order.iter().position(|i| *i == old);
    for u in &mut unplaced {
        u.after = u.after.and_then(place);
    }
    let sorted: Vec<Event> = order.iter().map(|i| events[*i].clone()).collect();
    let mut links: Vec<Link> = led_to
        .into_iter()
        .filter_map(|(a, b, evidence)| {
            let (from, to) = (place(a)?, place(b)?);
            // The dates must not contradict what the sentence seems to say.
            (!sorted[to].is_before(&sorted[from])).then_some(Link {
                from,
                kind: LinkKind::LedTo,
                to,
                evidence: Some(evidence),
            })
        })
        .collect();
    for (from, inner) in sorted.iter().enumerate() {
        // The shortest period around it says the most.
        let around = (0..sorted.len())
            .filter(|to| *to != from && inner.is_during(&sorted[*to]))
            .min_by_key(|to| sorted[*to].span().map_or(i64::MAX, |s| s.last - s.first));
        links.extend(around.map(|to| Link {
            from,
            kind: LinkKind::During,
            to,
            evidence: None,
        }));
    }
    Timeline {
        events: sorted,
        links,
        unplaced,
        sequences,
    }
}

/// The event told by a text around its only date, when there is enough to say.
///
/// `without` holds other parts to leave out of the label, such as the life of someone.
fn event(
    text: &str,
    date: &Mention,
    without: &[Range<usize>],
    source: SourceRef,
    section: usize,
    sentence: Option<usize>,
) -> Option<Event> {
    if matches!(date.when, When::Open(_)) {
        return None;
    }
    let trim = |s: &str| {
        s.trim_matches(|c: char| {
            c.is_whitespace() || matches!(c, ',' | ':' | ';' | '–' | '—' | '-' | '•' | '▪' | '●' | '·' | '→' | '*')
        })
        .to_string()
    };
    let kept = |range: Range<usize>| -> String {
        let mut out = String::new();
        let mut at = range.start;
        for w in without.iter().filter(|w| w.start >= range.start && w.end <= range.end) {
            out.push_str(text[at..w.start].trim_end());
            at = w.end;
        }
        out + &text[at..range.end]
    };
    let mut before = trim(&kept(0..date.span.start));
    if sentence.is_none() {
        // "II. La République": the number belongs to the plan.
        if let Some((number, rest)) = before.split_once(['.', ')']) {
            if number.chars().count() <= 4 && !rest.trim().is_empty() {
                before = trim(rest);
            }
        }
    }
    let after = trim(kept(date.span.end..text.len()).trim_start_matches(['.', ')']));
    let after = after.trim_end_matches('.').to_string();
    // "Le 14", "1." at the start of a line is a number, not a text.
    let words = |s: &str| {
        s.split_whitespace()
            .filter(|w| w.chars().filter(|c| c.is_alphabetic()).count() > 1)
            .count()
    };
    let label = match (words(&before), words(&after)) {
        (0, _) => after,
        (_, 0) => before,
        _ => format!("{before} … {after}"),
    };
    let long_enough = words(&label) >= 2;
    let short_enough = label.chars().count() <= MAX_LABEL;
    // Another number that looks like a year would hint at the answer or confuse it.
    let year_left = label
        .split(|c: char| !c.is_ascii_digit())
        .any(|n| n.len() == 4 && matches!(n.parse(), Ok(1000..=2100)));
    // A row of a table or a question is not the account of an event.
    let sentence_like = !label.contains(['|', '?', '\t']);
    (long_enough && short_enough && !year_left && sentence_like).then(|| Event {
        key: format!(
            "t:{:016x}",
            hash(&format!("{}|{}", fold(&label), fold(&text[date.span.clone()])))
        ),
        date: text[date.span.clone()].trim_matches(['(', ')', '[', ']']).to_string(),
        when: date.when,
        precision: date.precision,
        text: text.to_string(),
        source,
        section,
        sentence,
        clear: !date.adjective && stands_alone(&label) && !text.starts_with(char::is_lowercase),
        label,
    })
}

/// Whether a text names what it speaks of, instead of pointing at the sentence before.
fn stands_alone(label: &str) -> bool {
    const POINTERS: &[&str] = &[
        "il", "elle", "ils", "elles", "cela", "ceci", "ce", "cet", "cette", "ces", "celui-ci", "celle-ci", "ceux-ci",
        "son", "sa", "ses", "leur", "leurs", "it", "he", "she", "they", "this", "these", "that", "those", "his", "her",
        "its", "their", "another", "both",
    ];
    const SUBJECTS: &[&str] = &["il", "elle", "ils", "elles", "he", "she", "they"];
    let words: Vec<&str> = label
        .split(|c: char| !c.is_alphanumeric() && c != '-')
        .filter(|w| !w.is_empty())
        .collect();
    let Some(first) = words.first() else { return false };
    // Boxes, captions and drawings read as one sentence: the date is right, the text is not
    // the account of one event.
    let balanced = label.matches('(').count() == label.matches(')').count();
    if !balanced || label.contains(['·', '•', '→', '▼', '①', '②', '③', '④', '⑤', '|', '■', '▪']) {
        return false;
    }
    // "Premier ministre, il refuse…" does not say who; "Pétain signe…, il gouverne" does.
    let subject = words.iter().position(|w| SUBJECTS.contains(&fold(w).as_str()));
    let named = |end: usize| words[1..end].iter().any(|w| w.starts_with(char::is_uppercase));
    !POINTERS.contains(&fold(first).as_str()) && subject.is_none_or(|s| s > 0 && named(s))
}

/// Parts of a sentence that hold one date each: "X in 1802; Y in 1885".
fn clauses(text: &str, found: &[Mention], language: Language) -> Vec<Range<usize>> {
    let links: &[&str] = match language {
        Language::French => &[
            "; ",
            ", puis ",
            ", et ",
            ", alors que ",
            ", tandis que ",
            " tandis que ",
        ],
        Language::English => &["; ", ", then ", ", and ", ", while ", " while "],
    };
    let mut cuts = vec![0];
    for pair in found.windows(2) {
        let gap = &text[pair[0].span.end..pair[1].span.start];
        // One link only between two dates: with more, the cut would be a guess.
        let places: Vec<usize> = links
            .iter()
            .flat_map(|l| gap.match_indices(l).map(|(i, m)| i + m.len()))
            .collect();
        match places[..] {
            [one] => cuts.push(pair[0].span.end + one),
            // The second date may open its own part: ", et en 1885 il meurt".
            _ => {
                let opening = links.iter().find(|l| gap.trim_end() == l.trim_end());
                match opening {
                    Some(_) => cuts.push(pair[1].span.start),
                    None => return Vec::new(),
                }
            }
        }
    }
    cuts.push(text.len());
    cuts.windows(2).map(|w| w[0]..w[1]).collect()
}

/// Line of a bibliography or of a copyright notice: its year dates a book.
fn is_reference(text: &str) -> bool {
    let folded = fold(text);
    [
        "isbn", "doi:", "doi.org", "http", "www.", "©", "(ed.)", "(eds", "et al", "ibid", "op. cit",
    ]
    .iter()
    .any(|m| folded.contains(m) || text.contains(m))
}

fn says_consequence(text: &str, language: Language) -> bool {
    let start = fold(text);
    let openings: &[&str] = match language {
        Language::French => &[
            "en consequence",
            "par consequent",
            "c'est pourquoi",
            "cela provoque",
            "cela entraine",
            "cette crise provoque",
            "cette defaite",
            "il en resulte",
            "a la suite de cet",
            "a la suite de ce",
        ],
        Language::English => &[
            "as a result",
            "consequently",
            "therefore",
            "this led to",
            "this caused",
            "this triggered",
            "in response",
        ],
    };
    openings.iter().any(|o| start.starts_with(o))
}

/// First words that open, continue and close a series of steps.
struct Connectors {
    first: &'static [&'static str],
    next: &'static [&'static str],
    last: &'static [&'static str],
    step: &'static [&'static str],
}

fn connectors(language: Language) -> Connectors {
    match language {
        Language::French => Connectors {
            first: &[
                "d'abord",
                "tout d'abord",
                "au debut",
                "dans un premier temps",
                "pour commencer",
            ],
            next: &[
                "ensuite",
                "puis",
                "apres cela",
                "dans un deuxieme temps",
                "dans un second temps",
                "alors",
            ],
            last: &["enfin", "finalement", "pour finir", "pour terminer", "en dernier lieu"],
            step: &["etape", "phase", "stade"],
        },
        Language::English => Connectors {
            first: &[
                "first",
                "at first",
                "to begin with",
                "to start with",
                "in the first step",
            ],
            next: &["then", "next", "after that", "afterwards"],
            last: &["finally", "lastly", "in the end", "at the end"],
            step: &["step", "phase", "stage"],
        },
    }
}

/// Text after one of these openings, exactly as written.
fn after_opening<'a>(text: &'a str, openings: &[&str]) -> Option<&'a str> {
    openings
        .iter()
        .filter_map(|o| {
            let mut end = 0;
            // Folding keeps one character for one character here: only plain letters are compared.
            for wanted in o.chars() {
                let c = text[end..].chars().next()?;
                if fold(&c.to_string()) != wanted.to_string() {
                    return None;
                }
                end += c.len_utf8();
            }
            let rest = &text[end..];
            let apart = rest.chars().next().is_none_or(|c| !c.is_alphanumeric());
            apart.then(|| rest.trim_start_matches([',', ':', ' ', '\u{a0}', '–', '-', '.']))
        })
        .max_by_key(|rest| text.len() - rest.len())
}

/// "Étape 2 : …" gives 2 and the rest.
fn numbered<'a>(text: &'a str, words: &[&str]) -> Option<(u32, &'a str)> {
    let rest = after_opening(text, words)?;
    let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let number = rest[..digits].parse().ok()?;
    let rest = &rest[digits..];
    let marked = rest.trim_start().starts_with([':', '.', '–', '-', '—', ')']);
    marked.then(|| {
        (
            number,
            rest.trim_start_matches([':', '.', ' ', '\u{a0}', '–', '-', '—', ')']),
        )
    })
}

/// Steps in the order the course gives, never deduced from anything else.
fn sequences(kb: &KnowledgeBase) -> Vec<Sequence> {
    let words = connectors(kb.language());
    let sentences = kb.sentences();
    let title = |section: usize| kb.sections()[section].title.as_ref().map(|t| t.0.clone());
    let step = |index: Option<usize>, source: SourceRef, section: usize, text: &str, label: &str| Event {
        key: format!("s:{:016x}", hash(&fold(text))),
        label: label.trim_end_matches('.').trim().to_string(),
        clear: true,
        date: String::new(),
        when: When::Open(Doubt::Relative),
        precision: Precision::Age,
        text: text.to_string(),
        source,
        section,
        sentence: index,
    };
    let mut out: Vec<Sequence> = Vec::new();
    let mut keep = |title: Option<String>, steps: Vec<Event>| {
        let labels: HashSet<&str> = steps.iter().map(|s| s.label.as_str()).collect();
        let readable = steps
            .iter()
            .all(|s| !s.label.is_empty() && s.label.chars().count() <= MAX_LABEL);
        if steps.len() >= MIN_STEPS && labels.len() == steps.len() && readable {
            out.push(Sequence { title, steps });
        }
    };

    // "Phase 1 : …", in sentences then in titles.
    let mut run: Vec<Event> = Vec::new();
    for (i, s) in sentences.iter().enumerate() {
        match numbered(&s.text, words.step) {
            Some((n, rest)) if n as usize == run.len() + 1 && run.last().is_none_or(|e| e.section == s.section) => {
                run.push(step(Some(i), s.source, s.section, &s.text, rest));
            }
            Some((1, rest)) => {
                let done = std::mem::take(&mut run);
                keep(done.first().and_then(|e| title(e.section)), done);
                run.push(step(Some(i), s.source, s.section, &s.text, rest));
            }
            _ => {}
        }
    }
    keep(run.first().and_then(|e| title(e.section)), run);
    let mut run: Vec<Event> = Vec::new();
    for (section, s) in kb.sections().iter().enumerate() {
        let Some((text, source)) = &s.title else { continue };
        if let Some((n, rest)) = numbered(text, words.step) {
            if n == 1 {
                keep(None, std::mem::take(&mut run));
            }
            if n as usize == run.len() + 1 {
                run.push(step(None, *source, section, text, rest));
            }
        }
    }
    keep(None, run);

    // "D'abord… Ensuite… Enfin…", one sentence after the other.
    let mut i = 0;
    while i < sentences.len() {
        let section = sentences[i].section;
        let Some(rest) = after_opening(&sentences[i].text, words.first) else {
            i += 1;
            continue;
        };
        let mut steps = vec![step(Some(i), sentences[i].source, section, &sentences[i].text, rest)];
        let mut j = i + 1;
        while j < sentences.len() && sentences[j].section == section {
            let text = &sentences[j].text;
            let (rest, last) = match (after_opening(text, words.next), after_opening(text, words.last)) {
                (_, Some(rest)) => (rest, true),
                (Some(rest), _) => (rest, false),
                _ => break,
            };
            steps.push(step(Some(j), sentences[j].source, section, text, rest));
            j += 1;
            if last {
                break;
            }
        }
        keep(title(section), steps);
        i = j;
    }
    out
}
