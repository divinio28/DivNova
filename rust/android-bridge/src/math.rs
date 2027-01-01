//! Exact calculation, as seen by the application. See `math_engine`.

use crate::training::choose;
use crate::{ActivityInfo, AttemptRecord, CourseLanguage, MasteryLevel, SessionMode, StepReason, TrainingArea};
use math_engine as engine;
use text_engine::Language;

impl From<CourseLanguage> for Language {
    fn from(language: CourseLanguage) -> Self {
        match language {
            CourseLanguage::French => Self::French,
            CourseLanguage::English => Self::English,
        }
    }
}

/// One line of a solution.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct MathStep {
    /// What is done, and why.
    pub rule: String,
    /// The calculation; empty when there is nothing to calculate.
    pub work: String,
}

/// One question.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct MathPart {
    /// What is asked.
    pub question: String,
    /// Expression or equation, if any.
    pub formula: Option<String>,
    /// Unit of the answer.
    pub unit: Option<String>,
    /// First thing to do, without the result.
    pub hint: String,
    /// Expected answer, as a learner would write it.
    pub solution: String,
    /// Full solution.
    pub steps: Vec<MathStep>,
}

/// Exercise of calculation.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct MathExercise {
    /// Gives back the same exercise.
    pub id: String,
    /// Stable name of the skill.
    pub skill: String,
    /// Name of the skill for the learner.
    pub skill_name: String,
    /// From 1 to 4.
    pub difficulty: u8,
    /// Situation of a problem.
    pub context: Option<String>,
    /// Questions, each one relying on those before.
    pub parts: Vec<MathPart>,
    /// Whether "no solution" and "every number" can be answered. True for a whole kind
    /// of exercise, so that it gives nothing away.
    pub special_answers: bool,
    /// What to remember of it.
    pub activity: ActivityInfo,
}

impl From<engine::Exercise> for MathExercise {
    fn from(e: engine::Exercise) -> Self {
        Self {
            activity: ActivityInfo::of(&e),
            skill: e.skill.id().to_string(),
            skill_name: e.skill.name(e.language).to_string(),
            difficulty: e.difficulty,
            special_answers: e.skill == engine::Skill::BothSides && e.difficulty == 4,
            parts: e
                .parts
                .iter()
                .map(|p| MathPart {
                    question: p.question.clone(),
                    formula: p.formula.clone(),
                    unit: p.unit.clone(),
                    hint: p.hint.clone(),
                    solution: p.solution(e.language),
                    steps: p
                        .steps
                        .iter()
                        .map(|s| MathStep {
                            rule: s.rule.clone(),
                            work: s.work.clone(),
                        })
                        .collect(),
                })
                .collect(),
            id: e.id,
            context: e.context,
        }
    }
}

/// Correction of one answer, see `math_engine::Verdict`.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
#[allow(missing_docs)]
pub enum MathVerdict {
    Right,
    /// Right value in another form: not counted as wrong.
    Almost {
        message: String,
    },
    Wrong {
        message: String,
    },
    /// Not a number: nothing is counted.
    Unreadable {
        message: String,
    },
}

/// Next exercise of a session.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct MathTurn {
    /// Exercise.
    pub exercise: MathExercise,
    /// Another exercise of the same kind with its solution, to read first. Only when
    /// the skill is new, or was missed and never mastered.
    pub example: Option<MathExercise>,
    /// Why this one.
    pub reason: StepReason,
    /// Level of the skill before the answer.
    pub level: MasteryLevel,
    /// Position in the session, from 1.
    pub position: u32,
    /// Expected length of the session.
    pub length: u32,
}

/// Next exercise, or nothing when the session is over. `skill` keeps to one skill.
#[uniffi::export]
pub fn math_next(
    skill: Option<String>,
    mode: SessionMode,
    records: Vec<AttemptRecord>,
    answered: u32,
    now: i64,
    seed: u64,
    language: CourseLanguage,
) -> Option<MathTurn> {
    let (choice, seen) = choose(
        TrainingArea::Calculation,
        skill.as_deref(),
        mode,
        records,
        answered,
        now,
    )?;
    let chosen = engine::Skill::ALL[choice.topic];
    // A new draw for each exercise; never one already answered in this session.
    let language: Language = language.into();
    let exercise = (0..50)
        .filter_map(|i| {
            let seed = seed.wrapping_add(u64::from(answered) * 1000 + i);
            engine::generate(chosen, choice.difficulty, seed, language)
        })
        .find(|e| !seen.contains(&e.id))?;
    Some(MathTurn {
        example: choice
            .explain
            .then(|| solved_example(&exercise, seed, language))
            .flatten()
            .map(Into::into),
        exercise: exercise.into(),
        reason: choice.reason.into(),
        level: choice.level.into(),
        position: choice.position as u32,
        length: choice.length as u32,
    })
}

/// A solved example. Its draw is far from the others, so that "similar exercise" never
/// gives back what has just been read with its solution.
fn solved_example(exercise: &engine::Exercise, seed: u64, language: Language) -> Option<engine::Exercise> {
    const FAR: u64 = 1 << 40;
    // The exercise itself and the next similar ones.
    let near: Vec<engine::Exercise> = std::iter::successors(Some(exercise.clone()), engine::similar)
        .take(6)
        .collect();
    let same = |a: &engine::Exercise, b: &engine::Exercise| {
        a.context == b.context
            && a.parts.len() == b.parts.len()
            && a.parts
                .iter()
                .zip(&b.parts)
                .all(|(a, b)| a.question == b.question && a.formula == b.formula)
    };
    (0..50)
        .filter_map(|i| {
            let seed = (seed ^ FAR).wrapping_add(i);
            engine::generate(exercise.skill, exercise.difficulty, seed, language)
        })
        .find(|e| !near.iter().any(|n| same(n, e)))
}

/// Another exercise of the same skill and difficulty, with other numbers.
#[uniffi::export]
pub fn math_similar(exercise: String) -> Option<MathExercise> {
    engine::similar(&engine::from_id(&exercise)?).map(Into::into)
}

/// Corrects the answer to one question. Nothing when the exercise does not exist.
#[uniffi::export]
pub fn math_check(exercise: String, part: u32, answer: String) -> Option<MathVerdict> {
    let e = engine::from_id(&exercise)?;
    Some(match engine::check(&e, part as usize, &answer) {
        engine::Verdict::Right => MathVerdict::Right,
        engine::Verdict::Almost(message) => MathVerdict::Almost { message },
        engine::Verdict::Wrong(message) => MathVerdict::Wrong { message },
        engine::Verdict::Unreadable(message) => MathVerdict::Unreadable { message },
    })
}
