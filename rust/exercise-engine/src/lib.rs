//! Exercises made from a course.
//!
//! The principle is to ask only what the document answers without doubt:
//!
//! 1. a question is an exact sentence of the document with a term hidden, never a
//!    sentence written by DivCore;
//! 2. wrong answers are other notions of the document, refused as soon as the
//!    document suggests they could also be right ([`distinct`]);
//! 3. every exercise is checked again by [`audit`], written independently of the
//!    generator, and is thrown away if anything does not match.
//!
//! A sentence holding a formula that may be misread is never used.
//!
//! When the document does not hold enough, fewer exercises are returned, down to
//! none. That is a result, not a failure.

pub mod audit;
pub mod distinct;
mod generate;
pub mod recall;
pub mod select;

pub use activity::Kind;
pub use audit::{audit, Auditor};
pub use generate::{is_self_contained, pool};
pub use select::{select, Request, Selection};

/// Method recorded with every exercise.
pub const METHOD: &str = "exercise/v1";

/// Sentence of the document with a passage hidden.
/// `before + hidden + after` is exactly the sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Masked {
    /// Index of the sentence.
    pub sentence: usize,
    /// Text before the gap.
    pub before: String,
    /// Hidden text.
    pub hidden: String,
    /// Text after the gap.
    pub after: String,
}

/// Notion offered as an answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Term {
    /// Written form.
    pub label: String,
    /// Index of the concept.
    pub concept: usize,
    /// Sentence that defines it, shown when the learner picks it by mistake.
    pub definition: Option<usize>,
}

/// Content of an exercise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Body {
    /// Find the hidden term.
    Choice {
        /// Sentence to complete.
        clue: Masked,
        /// Possible answers.
        options: Vec<Term>,
        /// Index of the right one.
        correct: usize,
    },
    /// Does this definition belong to this term?
    TrueFalse {
        /// Definition without its term.
        clue: Masked,
        /// Term proposed to the learner.
        proposed: Term,
        /// Term really defined.
        answer: Term,
    },
    /// Put each word of the bank in its place; some words are not used.
    FillBlanks {
        /// Sentences, one gap each.
        clues: Vec<Masked>,
        /// Words to choose from.
        bank: Vec<String>,
        /// For each sentence, index of its word in the bank.
        answers: Vec<usize>,
    },
    /// Link each term with its definition.
    Matching {
        /// Terms.
        terms: Vec<Term>,
        /// Definitions, in another order.
        clues: Vec<Masked>,
        /// For each term, index of its definition.
        answers: Vec<usize>,
    },
    /// Write the hidden term.
    Recall {
        /// Definition without its term.
        clue: Masked,
        /// Term to write.
        answer: Term,
    },
}

/// Exercise ready to be shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exercise {
    /// Stable identifier: same document, same question, same id.
    pub id: String,
    /// Notions practised, as concept indexes.
    pub concepts: Vec<usize>,
    /// 1 (recognise), 2 (tell apart), 3 (place in context), 4 (recall without help).
    pub difficulty: u8,
    /// Content.
    pub body: Body,
}

impl Exercise {
    /// Kind of the exercise.
    pub fn kind(&self) -> Kind {
        match self.body {
            Body::Choice { .. } => Kind::Choice,
            Body::TrueFalse { .. } => Kind::TrueFalse,
            Body::FillBlanks { .. } => Kind::FillBlanks,
            Body::Matching { .. } => Kind::Matching,
            Body::Recall { .. } => Kind::Recall,
        }
    }

    /// Sentences that prove the answer, never empty.
    pub fn evidence(&self) -> Vec<usize> {
        match &self.body {
            Body::Choice { clue, .. } | Body::TrueFalse { clue, .. } | Body::Recall { clue, .. } => vec![clue.sentence],
            Body::FillBlanks { clues, .. } | Body::Matching { clues, .. } => clues.iter().map(|c| c.sentence).collect(),
        }
    }
}

/// An exercise with the course it comes from, which holds the names of its notions and
/// the sentences that prove its answer.
#[derive(Debug, Clone, Copy)]
pub struct CourseActivity<'a> {
    /// Exercise.
    pub exercise: &'a Exercise,
    /// Document it was made from.
    pub document: &'a divcore::Document,
    /// Its analysis.
    pub knowledge: &'a divcore::KnowledgeBase,
}

impl activity::Activity for CourseActivity<'_> {
    fn id(&self) -> String {
        self.exercise.id.clone()
    }

    fn skills(&self) -> Vec<String> {
        let label = |c: &usize| self.knowledge.concepts()[*c].label.clone();
        self.exercise.concepts.iter().map(label).collect()
    }

    fn kind(&self) -> Kind {
        self.exercise.kind()
    }

    fn difficulty(&self) -> u8 {
        self.exercise.difficulty
    }

    fn proof(&self) -> Vec<String> {
        let sentences = self.exercise.evidence().into_iter();
        sentences
            .filter_map(|s| self.document.quote(self.knowledge.sentences()[s].source))
            .collect()
    }
}

/// Small deterministic generator (SplitMix64): the same seed gives the same set.
#[derive(Debug, Clone)]
pub(crate) struct Random(pub u64);

impl Random {
    pub(crate) fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) % n.max(1) as u64) as usize
    }

    pub(crate) fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            items.swap(i, self.below(i + 1));
        }
    }
}

pub(crate) fn identifier(parts: &[&str]) -> String {
    let hash = parts
        .iter()
        .flat_map(|p| p.bytes().chain([0]))
        .fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
    format!("{hash:016x}")
}
