//! The one rule that chooses what to ask, for every subject.
//!
//! Mistakes first, then what is about to be forgotten, then something new whose bases
//! are known, then a harder question on what is already known. A diagnostic only
//! measures: families take turns, and each answer makes the next question harder or
//! easier. What differs between a course and a catalogue of skills is stated by
//! [`Supply`], and nowhere else.

use crate::memory::{study, Level, Skill};
use crate::plan::{Mode, Reason};
use activity::Attempt;
use std::collections::BTreeMap;

/// Questions of a first diagnostic: enough to compare chapters, short enough to finish.
const DIAGNOSTIC_LENGTH: usize = 12;
/// Exercises of an ordinary session.
const SESSION_LENGTH: usize = 10;
/// New skills in one session. More would mostly be forgotten.
const NEW_PER_SESSION: usize = 4;
/// Exercises on something else before a missed skill comes back.
const PAUSE: usize = 2;
/// A diagnostic starts here, then goes up and down.
const MIDDLE: u8 = 2;

/// How urgent it is to see something again, most urgent first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Urgency {
    /// The last answer was wrong.
    Missed,
    /// It is about to be forgotten.
    Due,
    /// It was never met.
    New,
    /// It is known, and recent.
    Known,
}

impl Urgency {
    /// Urgency of a skill; `None` when it was never met.
    pub fn of(skill: Option<&Skill>, now: i64) -> Self {
        match skill.filter(|s| s.right + s.wrong > 0) {
            None => Self::New,
            Some(s) if s.is_weak() => Self::Missed,
            Some(s) if s.is_due(now) => Self::Due,
            Some(_) => Self::Known,
        }
    }
}

/// Difficulty after an answer: one step up when it was right, one step down when not.
pub fn step(answer: &Attempt) -> u8 {
    if answer.missed.is_empty() {
        answer.difficulty.saturating_add(1).clamp(1, 4)
    } else {
        answer.difficulty.saturating_sub(1).clamp(1, 4)
    }
}

/// Where the questions come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Supply {
    /// A course holds a few questions about each notion, and its notions may be
    /// explained by one another: the session ends when nothing useful is left, and a
    /// notion whose bases are unknown is better than nothing.
    Document,
    /// Exercises are made on demand and the bases are known for certain: the session
    /// always has its full length, and a skill waits for its bases.
    Catalogue,
}

/// Something that can be asked.
pub(crate) struct Item<'a> {
    /// Name kept in the answers.
    pub id: &'a str,
    /// Chapter or family, to share a diagnostic between them.
    pub family: usize,
    /// Importance within the family, for a diagnostic: smallest first.
    pub rank: usize,
    /// Names it relies on. Those that are not among the items are ignored.
    pub needs: Vec<&'a str>,
}

/// What was chosen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Pick {
    pub item: usize,
    pub difficulty: u8,
    pub reason: Reason,
    pub level: Level,
    /// Nothing shows that a missed skill was ever known: start from its explanation.
    pub explained: bool,
    pub position: usize,
    pub length: usize,
}

/// Next thing to ask, or `None` when the session is over. `items` are in the order to
/// learn them. `answered` says how many of the last answers belong to this session.
/// `available` gives the difficulty of the question that really exists closest to the
/// one wanted.
pub(crate) fn choose(
    items: &[Item],
    attempts: &[Attempt],
    answered: usize,
    mode: Mode,
    now: i64,
    supply: Supply,
    available: &dyn Fn(usize, u8) -> Option<u8>,
) -> Option<Pick> {
    let length = match mode {
        Mode::Diagnostic => DIAGNOSTIC_LENGTH.min(items.len()),
        Mode::Adaptive => SESSION_LENGTH,
    };
    if answered >= length || items.is_empty() {
        return None;
    }
    let (before, session) = attempts.split_at(attempts.len().saturating_sub(answered));
    let skills = study(attempts);
    let view = View {
        items,
        before,
        session,
        skills: &skills,
        none: Skill::default(),
        now,
    };
    let (item, reason, difficulty) = match mode {
        Mode::Diagnostic => view.diagnose()?,
        Mode::Adaptive => view.teach(supply, available)?,
    };
    Some(Pick {
        item,
        difficulty: difficulty.clamp(1, 4),
        reason,
        level: view.skill(item).level(),
        explained: reason == Reason::Mistake && view.unproved(item),
        position: answered + 1,
        length,
    })
}

struct View<'a> {
    items: &'a [Item<'a>],
    before: &'a [Attempt],
    session: &'a [Attempt],
    skills: &'a BTreeMap<String, Skill>,
    none: Skill,
    now: i64,
}

fn about(answer: &Attempt, id: &str) -> bool {
    answer.notions.iter().any(|n| n == id)
}

impl View<'_> {
    fn skill(&self, i: usize) -> &Skill {
        self.skills.get(self.items[i].id).unwrap_or(&self.none)
    }

    /// How many answers ago it was asked in this session.
    fn asked(&self, i: usize) -> Option<usize> {
        self.session.iter().rev().position(|a| about(a, self.items[i].id))
    }

    fn met(&self, i: usize) -> bool {
        self.skill(i).right + self.skill(i).wrong > 0
    }

    /// Whether the learner met it for the first time in this session.
    fn first_here(&self, i: usize) -> bool {
        self.asked(i).is_some() && !self.before.iter().any(|a| about(a, self.items[i].id))
    }

    /// One step above the hardest question answered.
    fn target(&self, i: usize) -> u8 {
        (self.skill(i).hardest + 1).clamp(1, 4)
    }

    /// Nothing shows it was ever known, and its last correction is not from this session.
    fn unproved(&self, i: usize) -> bool {
        self.skill(i).level() == Level::Discovery && self.asked(i).is_none()
    }

    fn diagnose(&self) -> Option<(usize, Reason, u8)> {
        let asked_in = |family: usize| {
            (0..self.items.len())
                .filter(|i| self.items[*i].family == family && self.asked(*i).is_some())
                .count()
        };
        let item = (0..self.items.len())
            .filter(|i| self.asked(*i).is_none())
            .min_by_key(|i| (asked_in(self.items[*i].family), self.items[*i].rank))?;
        // The family says best what to expect; before its first question, the session does.
        let same = |a: &&Attempt| {
            self.items
                .iter()
                .any(|t| t.family == self.items[item].family && about(a, t.id))
        };
        let last = self.session.iter().rev().find(same).or(self.session.last());
        Some((item, Reason::Diagnostic, last.map_or(MIDDLE, step)))
    }

    fn teach(&self, supply: Supply, available: &dyn Fn(usize, u8) -> Option<u8>) -> Option<(usize, Reason, u8)> {
        let all = || 0..self.items.len();
        // With one or two items there is nothing else to do in between.
        let pause = PAUSE.min(self.items.len() - 1);
        let rested = |i: usize| self.asked(i).is_none_or(|ago| ago >= pause);
        let least_sure = |keep: &dyn Fn(usize) -> bool| {
            all().filter(|i| keep(*i)).min_by(|a, b| {
                let sure = |i: usize| self.skill(i).retention(self.now);
                sure(*a)
                    .total_cmp(&sure(*b))
                    .then(self.items[*a].rank.cmp(&self.items[*b].rank))
            })
        };

        // 1. Mistakes, one easier step at a time.
        if let Some(i) = least_sure(&|i| self.skill(i).is_weak() && rested(i)) {
            let easier = if self.unproved(i) {
                1
            } else {
                self.skill(i).failed_at.saturating_sub(1)
            };
            return Some((i, Reason::Mistake, easier));
        }
        // 2. What is about to be forgotten.
        if let Some(i) = least_sure(&|i| self.skill(i).is_due(self.now) && self.asked(i).is_none()) {
            return Some((i, Reason::Review, self.target(i)));
        }
        // 3. Something new, unless several things are still fragile.
        let known = |id: &&str| match all().find(|i| self.items[*i].id == *id) {
            None => true,
            Some(i) => match supply {
                Supply::Document => self.met(i),
                Supply::Catalogue => self.skill(i).hardest >= 1,
            },
        };
        let fresh = |i: &usize| !self.met(*i);
        let next_new = all()
            .filter(fresh)
            .find(|i| self.items[*i].needs.iter().all(known))
            .or_else(|| all().find(fresh).filter(|_| supply == Supply::Document));
        let new_here = all().filter(|i| self.first_here(*i)).count();
        let unsteady = all()
            .filter(|i| self.first_here(*i) && self.skill(*i).hardest < 2 && rested(*i))
            .count();
        let room = new_here < NEW_PER_SESSION;
        if let Some(i) = next_new.filter(|_| room && unsteady < 2) {
            return Some((i, Reason::New, 1));
        }
        // 4. One step further on what is already known.
        let harder = |i: usize| available(i, self.target(i)).is_some_and(|d| d > self.skill(i).hardest);
        if let Some(i) = least_sure(&|i| self.met(i) && rested(i) && harder(i)) {
            return Some((i, Reason::Deepen, self.target(i)));
        }
        // 5. Nothing else to consolidate: no need to wait between new things.
        if let Some(i) = next_new.filter(|_| room) {
            return Some((i, Reason::New, 1));
        }
        if supply == Supply::Document {
            return None;
        }
        // Everything is answered at its hardest: keep it alive.
        least_sure(&|i| self.met(i) && rested(i))
            .map(|i| (i, Reason::Review, 4))
            .or(next_new.map(|i| (i, Reason::New, 1)))
    }
}
