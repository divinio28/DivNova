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
    /// What to remember of it.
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
                activity: ActivityInfo::of(f),
            })
            .collect()
    }
}
