//! Timeline of a course, as seen by the application. See `chronology_engine`.

use crate::progress::attempts;
use crate::{AttemptRecord, Course, ExerciseKind, MasteryLevel, Quote, SentenceRole};
use chronology_engine as engine;
use progress_engine::study;

/// One event.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct TimeEvent {
    /// Stable name, kept in the answers.
    pub key: String,
    /// Text of the course without the date; `…` stands for it inside a sentence.
    pub label: String,
    /// The date as written; empty for a step without a date.
    pub date: String,
    /// Full sentence or title, and its place.
    pub quote: Quote,
    /// Start on the line, between 0 and 1. Distances are true.
    pub start: f64,
    /// End on the line.
    pub end: f64,
    /// Whether it lasted, with a beginning and an end in the text.
    pub period: bool,
    /// Whole years that surely separate it from the event before, 0 when there may be fewer.
    pub years_since_previous: u64,
}

/// How two events are linked, see `chronology_engine::LinkKind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
#[allow(missing_docs)]
pub enum TimeLinkKind {
    During,
    LedTo,
}

/// Link between two events, as indexes of `CourseTimeline::events`.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
#[allow(missing_docs)]
pub struct TimeLink {
    pub from: u32,
    pub kind: TimeLinkKind,
    pub to: u32,
}

/// Why a date is listed apart, see `chronology_engine::Why`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
#[allow(missing_docs)]
pub enum OpenDate {
    NoYear,
    DayOrMonth,
    Limit,
    Relative,
    Several,
    Unclear,
}

/// Sentence whose date the text does not settle.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct UnplacedDate {
    /// Dates as written.
    pub dates: Vec<String>,
    /// Reason.
    pub why: OpenDate,
    /// Full sentence and its place.
    pub quote: Quote,
    /// Event told just before, when the text refers to it.
    pub after: Option<u32>,
}

/// Steps that the course puts in order without dates.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
#[allow(missing_docs)]
pub struct TimeSequence {
    pub title: Option<String>,
    pub steps: Vec<TimeEvent>,
}

/// Everything about time in a course.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct CourseTimeline {
    /// Dated events, earliest first.
    pub events: Vec<TimeEvent>,
    /// Links between them.
    pub links: Vec<TimeLink>,
    /// Dates to read in the text.
    pub unplaced: Vec<UnplacedDate>,
    /// Ordered steps without dates.
    pub sequences: Vec<TimeSequence>,
    /// Whether exercises can be made: two events at least whose order is certain.
    pub exercises: bool,
}

/// What to do, see `chronology_engine::Task`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
#[allow(missing_docs)]
pub enum TimeTask {
    First,
    Order,
    Dates,
}

impl From<TimeTask> for engine::Task {
    fn from(task: TimeTask) -> Self {
        match task {
            TimeTask::First => Self::First,
            TimeTask::Order => Self::Order,
            TimeTask::Dates => Self::Dates,
        }
    }
}

/// Exercise about the order of events.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct TimeExercise {
    /// Stable name.
    pub id: String,
    /// What to do.
    pub task: TimeTask,
    /// Events, in the order to show them.
    pub items: Vec<TimeEvent>,
    /// Dates to give out; empty for the other tasks.
    pub dates: Vec<String>,
    /// Expected answer, see `chronology_engine::Exercise`.
    pub answer: Vec<u32>,
    /// From 1 to 4.
    pub difficulty: u8,
    /// Kind to store with the answer.
    pub kind: ExerciseKind,
    /// Whether the order comes from the text and not from dates.
    pub undated: bool,
    /// Position in the session, from 1.
    pub position: u32,
    /// Longest possible session.
    pub length: u32,
}

/// Two events put the wrong way round, as indexes of `TimeExercise::items`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct TimeGap {
    /// Comes first.
    pub earlier: u32,
    /// Comes after it.
    pub later: u32,
}

/// Correction, see `chronology_engine::Verdict`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
#[allow(missing_docs)]
pub struct TimeVerdict {
    pub right: bool,
    pub missed: Vec<u32>,
    pub gaps: Vec<TimeGap>,
}

/// Corrects an answer. Nothing when it is not complete.
#[uniffi::export]
pub fn check_time(task: TimeTask, answer: Vec<u32>, given: Vec<u32>) -> Option<TimeVerdict> {
    let indexes = |v: Vec<u32>| v.into_iter().map(|i| i as usize).collect::<Vec<_>>();
    let verdict = engine::correct(task.into(), &indexes(answer), &indexes(given))?;
    Some(TimeVerdict {
        right: verdict.right,
        missed: verdict.missed.into_iter().map(|i| i as u32).collect(),
        gaps: verdict
            .gaps
            .into_iter()
            .map(|g| TimeGap {
                earlier: g.earlier as u32,
                later: g.later as u32,
            })
            .collect(),
    })
}

impl Course {
    fn read_timeline(&self) -> &engine::Timeline {
        self.timeline
            .get_or_init(|| engine::timeline(&self.document, &self.knowledge))
    }

    fn event(&self, e: &engine::Event, (start, end): (f64, f64), years: u64) -> TimeEvent {
        TimeEvent {
            key: e.key.clone(),
            label: e.label.clone(),
            date: e.date.clone(),
            quote: match e.sentence {
                Some(s) => self.quote(s),
                None => Quote {
                    text: e.text.clone(),
                    source: self.source(e.source),
                    role: SentenceRole::Statement,
                    originals: Vec::new(),
                },
            },
            start,
            end,
            period: matches!(e.when, engine::When::Period(..)),
            years_since_previous: years,
        }
    }
}

#[uniffi::export]
impl Course {
    /// Dates, events and steps of the course.
    pub fn timeline(&self) -> CourseTimeline {
        let t = self.read_timeline();
        let nowhere = (0.0, 0.0);
        CourseTimeline {
            events: t
                .events
                .iter()
                .enumerate()
                .map(|(i, e)| {
                    let years = i.checked_sub(1).map_or(0, |before| t.years_between(before, i));
                    self.event(e, t.position(i), years)
                })
                .collect(),
            links: t
                .links
                .iter()
                .map(|l| TimeLink {
                    from: l.from as u32,
                    kind: match l.kind {
                        engine::LinkKind::During => TimeLinkKind::During,
                        engine::LinkKind::LedTo => TimeLinkKind::LedTo,
                    },
                    to: l.to as u32,
                })
                .collect(),
            unplaced: t
                .unplaced
                .iter()
                .map(|u| UnplacedDate {
                    dates: u.dates.clone(),
                    why: match u.why {
                        engine::Why::Date(engine::Doubt::NoYear) => OpenDate::NoYear,
                        engine::Why::Date(engine::Doubt::DayOrMonth) => OpenDate::DayOrMonth,
                        engine::Why::Date(engine::Doubt::Limit) => OpenDate::Limit,
                        engine::Why::Date(engine::Doubt::Relative) => OpenDate::Relative,
                        engine::Why::Several => OpenDate::Several,
                        engine::Why::Text => OpenDate::Unclear,
                    },
                    quote: Quote {
                        text: u.text.clone(),
                        source: self.source(u.source),
                        role: SentenceRole::Statement,
                        originals: Vec::new(),
                    },
                    after: u.after.map(|a| a as u32),
                })
                .collect(),
            sequences: t
                .sequences
                .iter()
                .map(|s| TimeSequence {
                    title: s.title.clone(),
                    steps: s.steps.iter().map(|e| self.event(e, nowhere, 0)).collect(),
                })
                .collect(),
            exercises: engine::next_step(t, &[], 0, 0, 1).is_some(),
        }
    }

    /// Level of each event of the timeline, in the same order, then of each step.
    pub fn time_levels(&self, records: Vec<AttemptRecord>) -> Vec<MasteryLevel> {
        let skills = study(&attempts(records));
        let t = self.read_timeline();
        t.events
            .iter()
            .chain(t.sequences.iter().flat_map(|s| &s.steps))
            .map(|e| skills.get(&e.key).cloned().unwrap_or_default().level().into())
            .collect()
    }

    /// Next exercise about time, or nothing when the session is over or when the
    /// course does not settle the order of enough events.
    pub fn time_exercise(
        &self,
        records: Vec<AttemptRecord>,
        answered: u32,
        now: i64,
        seed: u64,
    ) -> Option<TimeExercise> {
        let e = engine::next_step(self.read_timeline(), &attempts(records), answered as usize, now, seed)?;
        Some(TimeExercise {
            task: match e.task {
                engine::Task::First => TimeTask::First,
                engine::Task::Order => TimeTask::Order,
                engine::Task::Dates => TimeTask::Dates,
            },
            items: e.items.iter().map(|i| self.event(i, (0.0, 0.0), 0)).collect(),
            dates: e.dates,
            answer: e.answer.iter().map(|a| *a as u32).collect(),
            difficulty: e.difficulty,
            kind: match e.task {
                engine::Task::First => ExerciseKind::TrueFalse,
                _ => ExerciseKind::Matching,
            },
            undated: e.undated,
            position: e.position as u32,
            length: e.length as u32,
            id: e.id,
        })
    }
}
