//! Exercises and solutions that a document already holds.
//!
//! An exam paper explains nothing: its value is in its questions and their answers.
//! They are quoted exactly, with their page. A solution is paired with an exercise only
//! when the document leaves no doubt; otherwise the exercise is kept without one, and
//! says so. Nothing is solved, corrected or rewritten here.

mod calculation;
mod check;
mod marker;
mod number;
mod variant;

pub use calculation::calculations;
pub use check::{compare, Check, Outcome};
pub use variant::{audit, variant, Variant};

use activity::{Activity, Kind};
use divcore::{BlockKind, Document, SourceRef, Span};
use marker::{Marker, Role};
use std::collections::HashMap;

/// Longest text shown above a question.
const LONGEST_CONTEXT: usize = 3_000;

/// Several exact parts of the document, in reading order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Passage {
    /// Places, each one on a single page.
    pub places: Vec<SourceRef>,
    /// What they say, one line for each place.
    pub text: String,
}

impl Passage {
    fn add(&mut self, document: &Document, place: SourceRef) {
        let Some(text) = document.quote(place).filter(|t| !t.trim().is_empty()) else {
            return;
        };
        if !self.text.is_empty() {
            self.text.push('\n');
        }
        self.text.push_str(text.trim());
        self.places.push(place);
    }

    fn is_empty(&self) -> bool {
        self.places.is_empty()
    }

    /// Whether a formula that may be misread is in it.
    fn is_doubtful(&self, document: &Document) -> bool {
        self.places.iter().any(|p| document.is_doubtful(*p))
    }
}

/// An exercise written in the document.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    /// Stable name, from its text and its place.
    pub id: String,
    /// As the document calls it: "Question 4", "Exercice".
    pub label: String,
    /// Title of the part of the document it belongs to.
    pub section: Option<String>,
    /// Text or situation shared with other questions.
    pub context: Passage,
    /// What is asked.
    pub statement: Passage,
    /// The solution of the document, when there is one without doubt.
    pub solution: Option<Passage>,
    /// What can be marked without a teacher.
    pub check: Check,
    /// Whether the statement or the solution holds a formula that may be misread: the
    /// page must be shown.
    pub doubtful: bool,
}

impl Activity for Found {
    fn id(&self) -> String {
        self.id.clone()
    }

    /// The exercise itself is what has to be mastered: the document does not say more.
    fn skills(&self) -> Vec<String> {
        vec![self.id.clone()]
    }

    fn kind(&self) -> Kind {
        match self.check {
            Check::Choice { .. } => Kind::Choice,
            Check::TrueFalse { .. } => Kind::TrueFalse,
            Check::Number { .. } | Check::Compare => Kind::Recall,
        }
    }

    fn difficulty(&self) -> u8 {
        match self.check {
            Check::Choice { .. } | Check::TrueFalse { .. } => 2,
            Check::Number { .. } | Check::Compare => 4,
        }
    }

    /// Only the document justifies its answers; without a solution there is no proof.
    fn proof(&self) -> Vec<String> {
        self.solution.iter().map(|s| s.text.clone()).collect()
    }
}

/// A piece of the document, in reading order.
enum Piece {
    /// Title that is not an exercise.
    Title { text: String, level: u8, solutions: bool },
    /// Start of an exercise or of a solution; the rest of its block may follow.
    Mark { marker: Marker, place: Option<SourceRef> },
    /// Anything else.
    Text { place: SourceRef, kind: BlockKind },
}

fn pieces(document: &Document) -> Vec<Piece> {
    let mut out = Vec::new();
    for (i, page) in document.pages().iter().enumerate() {
        let number = i as u32 + 1;
        for block in &page.blocks {
            if matches!(block.kind, BlockKind::Furniture | BlockKind::ContentsEntry) {
                continue;
            }
            let place = |start: usize, end: usize| SourceRef {
                page: number,
                span: Span::new(start, end),
            };
            // An exercise can start on any line of a block.
            let text = &page.text[block.span.start..block.span.end];
            let mut starts: Vec<(usize, Marker)> = Vec::new();
            let mut at = 0;
            for line in text.split_inclusive('\n') {
                if let Some(m) = marker::read(line) {
                    starts.push((at, m));
                }
                at += line.len();
            }
            let first = starts.first().map_or(text.len(), |s| s.0);
            if first > 0 && !text[..first].trim().is_empty() {
                let whole = place(block.span.start, block.span.start + first);
                match block.kind {
                    // Plain text has no titles, but "Corrigés" alone on its line says enough.
                    _ if marker::announces_solutions(&text[..first]) => out.push(Piece::Title {
                        text: text[..first].trim().to_owned(),
                        level: match block.kind {
                            BlockKind::Heading { level } => level,
                            _ => 1,
                        },
                        solutions: true,
                    }),
                    BlockKind::Heading { level } => out.push(Piece::Title {
                        text: text[..first].trim().to_owned(),
                        level,
                        solutions: false,
                    }),
                    kind => out.push(Piece::Text { place: whole, kind }),
                }
            }
            for (k, (start, m)) in starts.iter().enumerate() {
                let end = starts.get(k + 1).map_or(text.len(), |next| next.0);
                let from = start + m.length;
                let rest = text.get(from..end).is_some_and(|t| !t.trim().is_empty());
                out.push(Piece::Mark {
                    marker: m.clone(),
                    place: rest.then(|| place(block.span.start + from, block.span.start + end)),
                });
            }
        }
    }
    out
}

/// What is being read.
struct Open {
    marker: Marker,
    solution: bool,
    section: Option<String>,
    context: Passage,
    body: Passage,
}

/// Longest exercise or solution. Beyond, the rest is on the page.
const LONGEST_BODY: usize = 6_000;

impl Open {
    /// Whether a paragraph that follows still belongs to it.
    ///
    /// "Exercice 3" goes on until the next title or exercise. "EXERCICE :" in the middle
    /// of a lesson is over with its sentence: what comes next may be the lesson again.
    fn goes_on(&self, document: &Document, place: SourceRef, kind: BlockKind) -> bool {
        if self.body.text.len() > LONGEST_BODY {
            return false;
        }
        if self.marker.number.is_some() || self.body.is_empty() || kind != BlockKind::Paragraph {
            return true;
        }
        let next = document.quote(place).unwrap_or_default();
        !self.body.text.ends_with(['.', '!', '?', '…']) || marker::is_part(&next)
    }
}

/// Exercises of a document, in reading order.
pub fn find(document: &Document) -> Vec<Found> {
    let mut exercises: Vec<Open> = Vec::new();
    let mut solutions: Vec<(Open, usize)> = Vec::new();
    let mut open: Option<Open> = None;
    let mut section: Option<String> = None;
    // Level of the title that announces solutions, while it lasts.
    let mut answers: Option<u8> = None;
    // Text read since the last title: a question may be about it.
    let mut before = Passage::default();
    // Situation given by a problem that is then cut into questions.
    let mut problem: Option<Passage> = None;

    let close = |open: &mut Option<Open>, exercises: &mut Vec<Open>, solutions: &mut Vec<(Open, usize)>| {
        if let Some(o) = open.take().filter(|o| !o.body.is_empty()) {
            if o.solution {
                solutions.push((o, exercises.len()));
            } else {
                exercises.push(o);
            }
        }
    };

    for piece in pieces(document) {
        match piece {
            Piece::Title {
                text,
                level,
                solutions: s,
            } => {
                close(&mut open, &mut exercises, &mut solutions);
                if s {
                    answers = Some(level);
                } else if answers.is_some_and(|l| level <= l) {
                    answers = None;
                }
                section = Some(text);
                before = Passage::default();
                problem = None;
            }
            Piece::Mark { marker, place } => {
                // "Exercice 4 : Correction" is the solution of exercise 4.
                let titled = place.is_some_and(|p| {
                    let text = document.quote(p).unwrap_or_default();
                    text.trim().lines().next().is_some_and(marker::announces_solutions)
                });
                let solution = marker.role == Role::Solution || answers.is_some() || titled;
                // A situation followed by questions is not an exercise of its own.
                if marker.role == Role::Question && !solution {
                    let parent = open.take_if(|o| !o.solution && o.marker.role != Role::Question);
                    if let Some(parent) = parent {
                        problem = Some(parent.body);
                    }
                } else if !solution {
                    problem = None;
                }
                close(&mut open, &mut exercises, &mut solutions);
                let context = match (&marker.role, &problem) {
                    (Role::Question, Some(p)) => p.clone(),
                    (Role::Question, None) if before.text.len() <= LONGEST_CONTEXT => before.clone(),
                    _ => Passage::default(),
                };
                let mut body = Passage::default();
                if let Some(p) = place {
                    body.add(document, p);
                }
                open = Some(Open {
                    marker,
                    solution,
                    section: section.clone(),
                    context,
                    body,
                });
            }
            Piece::Text { place, kind } => match &mut open {
                Some(o) if o.goes_on(document, place, kind) => o.body.add(document, place),
                Some(_) => close(&mut open, &mut exercises, &mut solutions),
                None if answers.is_none() => before.add(document, place),
                None => {}
            },
        }
    }
    close(&mut open, &mut exercises, &mut solutions);
    pair(document, exercises, solutions)
}

fn pair(document: &Document, exercises: Vec<Open>, solutions: Vec<(Open, usize)>) -> Vec<Found> {
    let mut answers: HashMap<usize, Passage> = HashMap::new();
    let mut by_number: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, e) in exercises.iter().enumerate() {
        if let Some(n) = &e.marker.number {
            by_number.entry(n).or_default().push(i);
        }
    }
    let mut numbered: HashMap<&str, Vec<&(Open, usize)>> = HashMap::new();
    for s in &solutions {
        match &s.0.marker.number {
            Some(n) => numbered.entry(n).or_default().push(s),
            // "Solution: …" right after an exercise is about it.
            None => {
                if let Some(last) = s.1.checked_sub(1).filter(|i| !answers.contains_key(i)) {
                    if exercises[last].section == s.0.section {
                        answers.insert(last, s.0.body.clone());
                    }
                }
            }
        }
    }
    for (number, found) in numbered {
        let asked = by_number.get(number).map_or(&[][..], Vec::as_slice);
        for (k, (solution, read)) in found.iter().enumerate() {
            // One of each, or as many solutions as exercises, in the same order. Else the
            // last exercise read before the solution, when numbers start again in each part.
            let target = if asked.len() == found.len() {
                asked.get(k).copied()
            } else {
                let close = asked.iter().rev().find(|i| **i < *read).copied();
                close.filter(|i| exercises[*i].section == solution.section)
            };
            if let Some(i) = target {
                answers.entry(i).or_insert_with(|| solution.body.clone());
            }
        }
    }
    let mut seen: HashMap<u64, u32> = HashMap::new();
    exercises
        .into_iter()
        .enumerate()
        // "Énoncé" is also the wording of a law: only its solution makes it an exercise.
        .filter(|(i, e)| !marker::needs_a_solution(&e.marker.label) || answers.contains_key(i))
        .collect::<Vec<_>>()
        .into_iter()
        .map(|(i, e)| {
            let solution = answers.remove(&i);
            let doubtful = e.body.is_doubtful(document) || solution.as_ref().is_some_and(|s| s.is_doubtful(document));
            let key = hash(&e.body.text);
            let copies = seen.entry(key).or_default();
            *copies += 1;
            Found {
                id: format!("sheet:{key:016x}:{copies}"),
                label: e.marker.label.clone(),
                section: e.section,
                check: check::of(&e.body.text, solution.as_ref().map(|s| s.text.as_str()), doubtful),
                context: e.context,
                statement: e.body,
                solution,
                doubtful,
            }
        })
        .collect()
}

/// FNV-1a on the letters and figures only, so that another layout keeps the name.
fn hash(text: &str) -> u64 {
    let kept = text
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase);
    kept.fold(0xcbf2_9ce4_8422_2325, |h, c| {
        (h ^ u64::from(c as u32)).wrapping_mul(0x0100_0000_01b3)
    })
}
