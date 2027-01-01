//! What an exercise is made of.

use crate::number::{fraction, show, Ratio};
use crate::say;
use crate::skill::Skill;
use activity::{Activity, Kind};
use text_engine::Language;

/// One line of a solution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    /// What is done, and why.
    pub rule: String,
    /// Equalities, or an equation. Every side is checked by [`crate::audit`].
    pub work: String,
}

/// Result that a known mistake gives, and what to say about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mistake {
    /// Wrong result.
    pub value: Ratio,
    /// Which mistake leads to it.
    pub why: String,
}

/// Expected answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// A number, in any exact writing.
    Number(Ratio),
    /// A fraction that must be written reduced.
    Reduced(Ratio),
    /// An equation that no number satisfies.
    NoSolution,
    /// An equation that every number satisfies.
    EveryNumber,
}

impl Answer {
    /// The number, when there is one.
    pub fn number(self) -> Option<Ratio> {
        match self {
            Self::Number(v) | Self::Reduced(v) => Some(v),
            _ => None,
        }
    }
}

/// One question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    /// What is asked.
    pub question: String,
    /// Expression or equation to work on, when the question has one.
    pub formula: Option<String>,
    /// Unit of the answer, shown next to the field.
    pub unit: Option<String>,
    /// First thing to do, without the result.
    pub hint: String,
    /// Expected answer.
    pub answer: Answer,
    /// Full solution.
    pub steps: Vec<Step>,
    /// Known mistakes. None gives the right answer, and no two give the same.
    pub mistakes: Vec<Mistake>,
}

impl Part {
    /// The answer written as it was asked for, without its unit.
    pub fn solution(&self, language: Language) -> String {
        match self.answer {
            Answer::Number(v) => show(v, language),
            Answer::Reduced(v) => fraction(v.numerator(), v.denominator()),
            Answer::NoSolution => say!(language, "aucune solution", "no solution"),
            Answer::EveryNumber => say!(language, "tous les nombres", "every number"),
        }
    }

    /// A question whose mistakes are all different from the answer.
    pub(crate) fn new(question: String, answer: Answer, steps: Vec<Step>, mistakes: Vec<Mistake>) -> Self {
        let mut kept: Vec<Mistake> = Vec::new();
        for m in mistakes {
            if Some(m.value) != answer.number() && kept.iter().all(|k| k.value != m.value) {
                kept.push(m);
            }
        }
        Self {
            question,
            formula: None,
            unit: None,
            hint: steps.first().map_or_else(String::new, |s| s.rule.clone()),
            answer,
            steps,
            mistakes: kept,
        }
    }

    pub(crate) fn formula(mut self, formula: String) -> Self {
        self.formula = Some(formula);
        self
    }

    pub(crate) fn unit(mut self, unit: &str) -> Self {
        self.unit = Some(unit.to_string());
        self
    }

    pub(crate) fn hint(mut self, hint: String) -> Self {
        self.hint = hint;
        self
    }
}

/// Exercise with everything needed to correct it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exercise {
    /// Gives back the same exercise, see [`crate::from_id`].
    pub id: String,
    /// Skill practised.
    pub skill: Skill,
    /// From 1 to 4.
    pub difficulty: u8,
    /// Language of the texts.
    pub language: Language,
    /// Situation of a problem.
    pub context: Option<String>,
    /// Questions, each one relying on those before.
    pub parts: Vec<Part>,
}

impl Activity for Exercise {
    fn id(&self) -> String {
        self.id.clone()
    }

    fn skills(&self) -> Vec<String> {
        vec![self.skill.id().to_owned()]
    }

    /// The result is written, so luck plays no part.
    fn kind(&self) -> Kind {
        Kind::Recall
    }

    fn difficulty(&self) -> u8 {
        self.difficulty
    }

    fn proof(&self) -> Vec<String> {
        let steps = self.parts.iter().flat_map(|p| &p.steps);
        steps
            .map(|s| format!("{} {}", s.rule, s.work).trim().to_owned())
            .collect()
    }
}
