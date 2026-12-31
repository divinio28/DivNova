//! Progress of a learner, as seen by the application. See `progress_engine`.

use crate::{Course, ExerciseItem, ExerciseKind, NotionLesson};
use exercise_engine::recall;
use progress_engine as engine;

/// Levels of mastery, lowest first. See `progress_engine::Level`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
#[allow(missing_docs)]
pub enum MasteryLevel {
    NotStarted,
    Discovery,
    Basics,
    Intermediate,
    Advanced,
    Expert,
}

impl From<engine::Level> for MasteryLevel {
    fn from(level: engine::Level) -> Self {
        match level {
            engine::Level::NotStarted => Self::NotStarted,
            engine::Level::Discovery => Self::Discovery,
            engine::Level::Basics => Self::Basics,
            engine::Level::Intermediate => Self::Intermediate,
            engine::Level::Advanced => Self::Advanced,
            engine::Level::Expert => Self::Expert,
        }
    }
}

/// Past answer, as the application stored it.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct AttemptRecord {
    /// Exercise answered.
    pub exercise: String,
    /// Notions practised.
    pub notions: Vec<String>,
    /// Those the learner got wrong.
    pub missed: Vec<String>,
    /// Kind; unknown for answers stored by older versions.
    pub kind: Option<ExerciseKind>,
    /// From 1 to 4.
    pub difficulty: u8,
    /// Whether it was part of a diagnostic.
    pub diagnostic: bool,
    /// When, in milliseconds since 1970.
    pub at: i64,
}

/// What a session is for, see `progress_engine::Mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
#[allow(missing_docs)]
pub enum SessionMode {
    Diagnostic,
    Adaptive,
}

/// Why an exercise was chosen, see `progress_engine::Reason`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
#[allow(missing_docs)]
pub enum StepReason {
    Diagnostic,
    Mistake,
    Review,
    New,
    Deepen,
}

impl From<SessionMode> for engine::Mode {
    fn from(mode: SessionMode) -> Self {
        match mode {
            SessionMode::Diagnostic => Self::Diagnostic,
            SessionMode::Adaptive => Self::Adaptive,
        }
    }
}

impl From<engine::Reason> for StepReason {
    fn from(reason: engine::Reason) -> Self {
        match reason {
            engine::Reason::Diagnostic => Self::Diagnostic,
            engine::Reason::Mistake => Self::Mistake,
            engine::Reason::Review => Self::Review,
            engine::Reason::New => Self::New,
            engine::Reason::Deepen => Self::Deepen,
        }
    }
}

/// Next exercise of a session, with the explanations that suit the learner.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct SessionStep {
    /// Exercise.
    pub exercise: ExerciseItem,
    /// Notion it was chosen for.
    pub notion: String,
    /// Why.
    pub reason: StepReason,
    /// Level of the notion before the answer.
    pub level: MasteryLevel,
    /// To read before the question.
    pub before: Option<NotionLesson>,
    /// To read after the correction.
    pub after: Option<NotionLesson>,
    /// Position in the session, from 1.
    pub position: u32,
    /// Expected length of the session.
    pub length: u32,
}

/// One notion.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct SkillItem {
    /// Written form.
    pub notion: String,
    /// Index to pass to `Course::concept`.
    pub concept: u32,
    /// Level proved by the answers.
    pub level: MasteryLevel,
    /// Whether the last answer was wrong.
    pub weak: bool,
    /// When to see it again, in milliseconds. Nothing if it was never met.
    pub next_review: Option<i64>,
    /// Right answers.
    pub right: u32,
    /// Wrong answers.
    pub wrong: u32,
}

/// One chapter.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ChapterProgress {
    /// Index of the chapter.
    pub chapter: u32,
    /// Level reached by most of its notions.
    pub level: MasteryLevel,
    /// Number of notions at each level, not started first.
    pub counts: Vec<u32>,
}

/// Where a learner stands in a course.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct CourseProgress {
    /// Level reached by most notions of the course.
    pub level: MasteryLevel,
    /// Number of notions at each level, not started first.
    pub counts: Vec<u32>,
    /// Notions whose review is due.
    pub due: u32,
    /// Every notion the course can check, in reading order.
    pub notions: Vec<SkillItem>,
    /// Chapters that hold such notions.
    pub chapters: Vec<ChapterProgress>,
}

/// How a written answer compares with the term, see `exercise_engine::recall`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
#[allow(missing_docs)]
pub enum RecallResult {
    Exact,
    Misspelt,
    Different,
}

/// Marks a written term.
#[uniffi::export]
pub fn check_recall(expected: String, written: String) -> RecallResult {
    match recall::check(&expected, &written) {
        recall::Match::Exact => RecallResult::Exact,
        recall::Match::Misspelt => RecallResult::Misspelt,
        recall::Match::Different => RecallResult::Different,
    }
}

/// Level of a group of notions, such as all the courses of a subject. `counts` gives
/// how many are at each level, not started first.
#[uniffi::export]
pub fn overall_level(counts: Vec<u32>) -> MasteryLevel {
    engine::overall(&counts).into()
}

pub(crate) fn attempts(records: Vec<AttemptRecord>) -> Vec<engine::Attempt> {
    records
        .into_iter()
        .map(|r| engine::Attempt {
            exercise: r.exercise,
            notions: r.notions,
            missed: r.missed,
            kind: r.kind.map(Into::into),
            difficulty: r.difficulty,
            diagnostic: r.diagnostic,
            at: r.at,
        })
        .collect()
}

#[uniffi::export]
impl Course {
    /// Where a learner stands, from every answer about this course, oldest first.
    pub fn progress(&self, records: Vec<AttemptRecord>, now: i64) -> CourseProgress {
        let progress = engine::progress(&self.document, &self.knowledge, &attempts(records));
        let label = |c: usize| self.knowledge.concepts()[c].label.clone();
        CourseProgress {
            level: progress.level(None).into(),
            counts: progress.counts(None).to_vec(),
            due: progress.notions.iter().filter(|n| n.skill.is_due(now)).count() as u32,
            notions: progress
                .notions
                .iter()
                .map(|n| SkillItem {
                    notion: label(n.concept),
                    concept: n.concept as u32,
                    level: n.skill.level().into(),
                    weak: n.skill.is_weak(),
                    next_review: (n.skill.right + n.skill.wrong > 0).then(|| n.skill.next_review()),
                    right: n.skill.right,
                    wrong: n.skill.wrong,
                })
                .collect(),
            chapters: (0..self.knowledge.sections().len())
                .map(|s| (s, self.knowledge.section_range(s)))
                .map(|(s, range)| (s, progress.counts(Some(range.clone())), progress.level(Some(range))))
                .filter(|(_, counts, _)| counts.iter().sum::<u32>() > 0)
                .map(|(s, counts, level)| ChapterProgress {
                    chapter: s as u32,
                    level: level.into(),
                    counts: counts.to_vec(),
                })
                .collect(),
        }
    }

    /// Next exercise of a session, or nothing when it is over. `answered` tells how
    /// many of the last answers belong to it.
    pub fn next_step(
        &self,
        mode: SessionMode,
        chapter: Option<u32>,
        records: Vec<AttemptRecord>,
        answered: u32,
        now: i64,
        seed: u64,
    ) -> Option<SessionStep> {
        let attempts = attempts(records);
        let request = engine::Request {
            mode: mode.into(),
            section: chapter.map(|c| c as usize),
            answered: answered as usize,
            seed,
        };
        let learner = engine::Learner {
            attempts: &attempts,
            now,
        };
        let step = engine::next_step(&self.document, &self.knowledge, learner, &request)?;
        Some(SessionStep {
            exercise: self.exercise(step.exercise),
            notion: self.knowledge.concepts()[step.concept].label.clone(),
            reason: step.reason.into(),
            level: step.level.into(),
            before: step.support.before.map(|n| self.notion(n)),
            after: step.support.after.map(|n| self.notion(n)),
            position: step.position as u32,
            length: step.length as u32,
        })
    }
}
