//! What past answers prove about a notion.
//!
//! Two things are followed. The *hardest question answered* says how the notion is
//! known: recognised in a list, then recalled without help. The *stability* says
//! for how many days it should be remembered: it grows when an answer is right after
//! a delay, hardly when the same thing is asked twice in a minute, and falls after a
//! mistake. The next review is due when that many days have passed.
//!
//! The shape follows published work on spaced repetition (a forgetting curve that
//! falls as `1 / (1 + t / 9S)`, reviews when about nine chances in ten are left).
//! The numbers below are choices of DivNova: they have not been fitted on learners.

use exercise_engine::Kind;
use std::collections::{BTreeMap, BTreeSet};

const DAY: f64 = 86_400_000.0;
/// Stability after a first right answer, by difficulty from 1 to 4, in days.
const FIRST: [f64; 4] = [1.0, 2.0, 3.0, 5.0];
/// Knowing before studying is worth more than answering just after a lesson.
const DIAGNOSTIC: f64 = 1.5;
/// How much stability a review done on time adds, as a multiple of what it was.
const GROWTH: f64 = 2.5;
/// A review done very late cannot count for more than this many on time.
const LATE: f64 = 2.0;
const LONGEST: f64 = 365.0;
const SHORTEST: f64 = 0.2;

/// Five levels, the same for every notion of every subject.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum Level {
    /// No answer yet.
    #[default]
    NotStarted,
    /// Met, not mastered.
    Discovery,
    /// Recognised, and remembered for a day.
    Basics,
    /// Told apart from close notions, and remembered for days.
    Intermediate,
    /// Placed in context, and remembered for more than a week.
    Advanced,
    /// Recalled without help several times, weeks apart.
    Expert,
}

impl Level {
    /// Every level, lowest first.
    pub const ALL: [Self; 6] = [
        Self::NotStarted,
        Self::Discovery,
        Self::Basics,
        Self::Intermediate,
        Self::Advanced,
        Self::Expert,
    ];
}

/// One answer, about one or several notions.
#[derive(Debug, Clone, PartialEq)]
pub struct Attempt {
    /// Exercise answered.
    pub exercise: String,
    /// Notions practised.
    pub notions: Vec<String>,
    /// Those the learner got wrong. Empty when everything was right.
    pub missed: Vec<String>,
    /// Kind of exercise; `None` for answers older than this record.
    pub kind: Option<Kind>,
    /// From 1 (recognise) to 4 (recall).
    pub difficulty: u8,
    /// Whether it was asked to find out what the learner already knew.
    pub diagnostic: bool,
    /// When, in milliseconds.
    pub at: i64,
}

/// What the answers say about one notion.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Skill {
    /// How many days it should be remembered.
    pub stability: f64,
    /// Hardest difficulty answered and not lost since.
    pub hardest: u8,
    /// Last answer, in milliseconds.
    pub last: i64,
    /// Whether the last answer was right.
    pub last_right: bool,
    /// Difficulty of the last mistake.
    pub failed_at: u8,
    /// Right answers.
    pub right: u32,
    /// Wrong answers.
    pub wrong: u32,
    /// Days with a right answer at difficulty 3 or more.
    strong_days: BTreeSet<i64>,
}

impl Skill {
    /// Level proved by the answers.
    pub fn level(&self) -> Level {
        let (days, hardest) = (self.stability, self.hardest);
        if self.right + self.wrong == 0 {
            Level::NotStarted
        } else if days >= 45.0 && hardest >= 4 && self.strong_days.len() >= 3 {
            Level::Expert
        } else if days >= 10.0 && hardest >= 3 {
            Level::Advanced
        } else if days >= 3.0 && hardest >= 2 {
            Level::Intermediate
        } else if days >= 1.0 && hardest >= 1 {
            Level::Basics
        } else {
            Level::Discovery
        }
    }

    /// Chances of remembering at a given time, between 0 and 1.
    pub fn retention(&self, now: i64) -> f64 {
        let days = ((now - self.last).max(0)) as f64 / DAY;
        1.0 / (1.0 + days / (9.0 * self.stability.max(SHORTEST)))
    }

    /// When to see it again, in milliseconds.
    pub fn next_review(&self) -> i64 {
        self.last + (self.stability * DAY) as i64
    }

    /// Whether it is time to see it again.
    pub fn is_due(&self, now: i64) -> bool {
        self.right + self.wrong > 0 && now >= self.next_review()
    }

    /// Whether the last answer was wrong.
    pub fn is_weak(&self) -> bool {
        self.right + self.wrong > 0 && !self.last_right
    }

    fn add(&mut self, attempt: &Attempt, right: bool) {
        let difficulty = attempt.difficulty.clamp(1, 4);
        // Part of the right answers that luck alone would give.
        let sure = 1.0
            - match attempt.kind {
                Some(Kind::TrueFalse) => 0.5,
                Some(Kind::Choice) | None => 0.25,
                Some(Kind::FillBlanks | Kind::Matching) => 0.1,
                Some(Kind::Recall) => 0.0,
            };
        let known = self.right + self.wrong > 0;
        if right {
            let first = FIRST[usize::from(difficulty) - 1] * sure * if attempt.diagnostic { DIAGNOSTIC } else { 1.0 };
            if known {
                // One on time, near zero when asked again at once.
                let wait = ((1.0 - self.retention(attempt.at)) / 0.1).min(LATE);
                self.stability += self.stability * GROWTH * wait * sure;
            }
            self.stability = self.stability.max(first).min(LONGEST);
            self.hardest = self.hardest.max(difficulty);
            self.right += 1;
            if difficulty >= 3 {
                self.strong_days.insert(attempt.at.div_euclid(DAY as i64));
            }
        } else {
            // Failing something much harder than usual says little about what was known.
            let stretch = known && difficulty > self.hardest + 1;
            self.stability = if stretch {
                self.stability * 0.7
            } else {
                (self.stability * 0.3).min(1.0)
            }
            .max(SHORTEST);
            self.hardest = self.hardest.min(difficulty - 1);
            self.failed_at = difficulty;
            self.wrong += 1;
        }
        self.last = attempt.at;
        self.last_right = right;
    }
}

/// Skill of each notion met, from answers in the order they were given.
pub fn study(attempts: &[Attempt]) -> BTreeMap<String, Skill> {
    let mut skills: BTreeMap<String, Skill> = BTreeMap::new();
    for attempt in attempts {
        for notion in attempt.notions.iter().collect::<BTreeSet<_>>() {
            let right = !attempt.missed.contains(notion);
            skills.entry(notion.clone()).or_default().add(attempt, right);
        }
    }
    skills
}

/// Level of a group of notions: the highest one that six notions in ten have
/// reached. `counts` gives how many are at each level, not started first.
///
/// Notions never met count, so one chapter known by heart does not make a course
/// known.
pub fn overall(counts: &[u32]) -> Level {
    let total: u32 = counts.iter().sum();
    let started: u32 = counts.iter().skip(1).sum();
    if started == 0 {
        return Level::NotStarted;
    }
    Level::ALL
        .into_iter()
        .enumerate()
        .skip(1)
        .rev()
        .find(|(i, _)| counts.iter().skip(*i).sum::<u32>() * 10 >= total * 6)
        .map_or(Level::Discovery, |(_, level)| level)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(day: f64, difficulty: u8, right: bool) -> Attempt {
        Attempt {
            exercise: "e".into(),
            notions: vec!["n".into()],
            missed: if right { vec![] } else { vec!["n".into()] },
            kind: Some(match difficulty {
                1 => Kind::TrueFalse,
                2 => Kind::Choice,
                3 => Kind::FillBlanks,
                _ => Kind::Recall,
            }),
            difficulty,
            diagnostic: false,
            at: (day * DAY) as i64,
        }
    }

    fn skill(answers: &[Attempt]) -> Skill {
        study(answers).remove("n").unwrap_or_default()
    }

    #[test]
    fn repeating_in_a_minute_proves_almost_nothing() {
        let once = skill(&[answer(0.0, 2, true)]);
        let ten: Vec<Attempt> = (0..10).map(|i| answer(f64::from(i) * 0.0005, 2, true)).collect();
        assert!(skill(&ten).stability < once.stability * 1.1);
        assert_eq!(skill(&ten).level(), once.level());
    }

    #[test]
    fn reviews_move_apart_when_answers_are_right() {
        let mut answers = vec![answer(0.0, 2, true)];
        let mut gaps = Vec::new();
        for _ in 0..4 {
            let s = skill(&answers);
            gaps.push(s.stability);
            answers.push(answer(s.next_review() as f64 / DAY, 3, true));
        }
        assert!(gaps.windows(2).all(|g| g[1] > g[0] * 1.5), "{gaps:?}");
    }

    #[test]
    fn the_five_levels_are_reached_in_order_and_take_time() {
        let mut answers = vec![answer(0.0, 1, true)];
        assert_eq!(skill(&answers).level(), Level::Discovery);
        let mut reached = vec![Level::Discovery];
        while skill(&answers).level() < Level::Expert && answers.len() < 30 {
            let s = skill(&answers);
            let difficulty = (s.hardest + 1).min(4);
            answers.push(answer(s.next_review() as f64 / DAY, difficulty, true));
            reached.push(skill(&answers).level());
        }
        assert!(reached.windows(2).all(|l| l[1] >= l[0]), "{reached:?}");
        reached.dedup();
        assert_eq!(reached.last(), Some(&Level::Expert));
        assert!(answers.last().unwrap().at as f64 / DAY > 20.0, "expertise takes weeks");
        // Perfect answers on one day never go past what one day can prove.
        let rushed: Vec<Attempt> = (0..20).map(|i| answer(f64::from(i) * 0.001, 4, true)).collect();
        assert!(skill(&rushed).level() <= Level::Intermediate);
    }

    #[test]
    fn a_mistake_brings_the_notion_back_soon() {
        let mut answers = vec![answer(0.0, 2, true), answer(2.0, 3, true), answer(9.0, 3, true)];
        let before = skill(&answers);
        answers.push(answer(30.0, 2, false));
        let after = skill(&answers);
        assert!(after.level() < before.level());
        assert!(after.is_weak() && after.stability <= 1.0);
        assert!(after.is_due(after.last + DAY as i64));
    }

    #[test]
    fn a_failed_stretch_costs_less_than_a_failed_basic() {
        let known = [answer(0.0, 1, true), answer(1.0, 1, true)];
        let stretch = skill(&[&known[..], &[answer(1.1, 4, false)]].concat());
        let basic = skill(&[&known[..], &[answer(1.1, 1, false)]].concat());
        assert!(stretch.stability > basic.stability);
    }

    #[test]
    fn luck_is_worth_less_than_recall() {
        let mut lucky = answer(0.0, 1, true);
        lucky.kind = Some(Kind::TrueFalse);
        let mut recalled = lucky.clone();
        recalled.kind = Some(Kind::Recall);
        assert!(skill(&[lucky]).stability < skill(&[recalled]).stability);
    }

    #[test]
    fn a_group_needs_most_of_its_notions() {
        assert_eq!(overall(&[10, 0, 0, 0, 0, 0]), Level::NotStarted);
        assert_eq!(overall(&[9, 0, 0, 0, 0, 1]), Level::Discovery);
        assert_eq!(overall(&[4, 0, 0, 6, 0, 0]), Level::Intermediate);
        assert_eq!(overall(&[0, 0, 4, 0, 6, 0]), Level::Advanced);
        assert_eq!(overall(&[]), Level::NotStarted);
    }

    #[test]
    fn only_the_missed_notions_of_an_exercise_are_marked_down() {
        let mut both = answer(0.0, 3, true);
        both.notions = vec!["a".into(), "b".into()];
        both.missed = vec!["b".into()];
        let skills = study(&[both]);
        assert!(!skills["a"].is_weak() && skills["b"].is_weak());
    }
}
