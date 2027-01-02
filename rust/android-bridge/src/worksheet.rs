//! Exercises written in the document itself. See `worksheet_engine`.

use crate::{ActivityInfo, Course, Source};
use worksheet_engine as engine;

/// Exact text of the document, with every place it comes from.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct SheetText {
    /// Words of the document, one line for each place.
    pub text: String,
    /// Places, in reading order.
    pub sources: Vec<Source>,
}

/// What can be marked, see `worksheet_engine::Check`.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum SheetCheck {
    /// One of several choices.
    Choice {
        /// Choices, as written.
        options: Vec<String>,
        /// The one the solution names.
        correct: u32,
    },
    /// True or false.
    TrueFalse {
        /// Right answer, when the solution gives it.
        truth: Option<bool>,
    },
    /// A number.
    Number {
        /// As written in the solution.
        expected: String,
    },
    /// The learner compares with the solution.
    Compare,
}

/// Exercise written in the document.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct SheetExercise {
    /// As the document calls it.
    pub label: String,
    /// Title of the part it belongs to.
    pub section: Option<String>,
    /// Text or situation the question is about.
    pub context: Option<SheetText>,
    /// What is asked.
    pub statement: SheetText,
    /// Solution of the document. Nothing when there is none without doubt.
    pub solution: Option<SheetText>,
    /// What can be marked.
    pub check: SheetCheck,
    /// Whether a formula may have been misread: show the page.
    pub doubtful: bool,
    /// Whether `sheet_variant` can make others like it.
    pub variants: bool,
    /// What to remember of it.
    pub activity: ActivityInfo,
}

/// Result that a known mistake gives.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct SheetMistake {
    /// Wrong result, to compare with `same_number`.
    pub result: String,
    /// Why it is wrong.
    pub why: String,
}

/// An exercise of the document with other numbers, its solution worked out again.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct SheetVariant {
    /// Situation; empty when there is none.
    pub context: String,
    /// What is asked.
    pub statement: String,
    /// The steps of the document, with the new numbers.
    pub solution: String,
    /// Result, to compare with `same_number`.
    pub answer: String,
    /// Results of the usual mistakes, when they are known.
    pub mistakes: Vec<SheetMistake>,
    /// What to remember of it. It practises the exercise it comes from.
    pub activity: ActivityInfo,
}

/// Whether a written number is the one of the solution. `false` proves nothing: the
/// learner then compares with the solution.
#[uniffi::export]
pub fn same_number(expected: String, given: String) -> bool {
    engine::compare(&expected, &given) == engine::Outcome::Same
}

#[uniffi::export]
impl Course {
    /// The same exercise with other numbers. Nothing when its solution cannot be worked
    /// out again and checked. `exercise` is its position in `worksheet()`.
    pub fn sheet_variant(&self, exercise: u32, seed: u64) -> Option<SheetVariant> {
        let found = engine::find(&self.document);
        let original = found.get(exercise as usize)?;
        let v = engine::variant(original, seed)?;
        let activity = ActivityInfo {
            exercise: v.id,
            proof: vec![v.solution.clone()],
            ..ActivityInfo::of(original)
        };
        Some(SheetVariant {
            context: v.context,
            statement: v.statement,
            solution: v.solution,
            answer: v.answer,
            mistakes: v
                .mistakes
                .into_iter()
                .map(|(result, why)| SheetMistake { result, why })
                .collect(),
            activity,
        })
    }

    /// Exercises of the document, in reading order, with their solutions.
    pub fn worksheet(&self) -> Vec<SheetExercise> {
        let text = |p: &engine::Passage| SheetText {
            text: p.text.clone(),
            sources: p.places.iter().map(|s| self.source(*s)).collect(),
        };
        engine::find(&self.document)
            .iter()
            .map(|f| SheetExercise {
                label: f.label.clone(),
                section: f.section.clone(),
                context: (!f.context.text.is_empty()).then(|| text(&f.context)),
                statement: text(&f.statement),
                solution: f.solution.as_ref().map(text),
                check: match &f.check {
                    engine::Check::Choice { options, correct } => SheetCheck::Choice {
                        options: options.clone(),
                        correct: *correct as u32,
                    },
                    engine::Check::TrueFalse { truth } => SheetCheck::TrueFalse { truth: *truth },
                    engine::Check::Number { expected } => SheetCheck::Number {
                        expected: expected.clone(),
                    },
                    engine::Check::Compare => SheetCheck::Compare,
                },
                doubtful: f.doubtful,
                variants: engine::variant(f, 0).is_some(),
                activity: ActivityInfo::of(f),
            })
            .collect()
    }
}
