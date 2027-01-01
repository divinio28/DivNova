//! Exercises about the order of events, and their correction.
//!
//! Two events are only compared when no reading of their dates could reverse them:
//! "in 1789" and "on 14 July 1789" are never asked together.

use crate::timeline::{hash, Event, Timeline};
use progress_engine::{step, study, Activity, Attempt, Kind, Urgency};
use std::collections::HashSet;

/// Exercises of one session.
const LENGTH: usize = 8;
/// Longest text to compare with others on a phone.
const MAX_TEXT: usize = 180;

/// What the learner does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Task {
    /// Says which of two events came first.
    First,
    /// Puts events back in order.
    Order,
    /// Gives each event its date.
    Dates,
}

impl Task {
    /// Closest kind of course exercise, to weigh what luck alone would give.
    pub fn kind(self) -> Kind {
        match self {
            Self::First => Kind::TrueFalse,
            Self::Order | Self::Dates => Kind::Matching,
        }
    }
}

/// Exercise with everything needed to correct it.
#[derive(Debug, Clone, PartialEq)]
pub struct Exercise {
    /// Stable name.
    pub id: String,
    /// What to do.
    pub task: Task,
    /// Events, in the order shown to the learner.
    pub items: Vec<Event>,
    /// Dates to give out, in the order shown; empty for the other tasks.
    pub dates: Vec<String>,
    /// Expected answer: indexes of `items` from first to last, or for
    /// [`Task::Dates`] the index in `dates` of each item.
    pub answer: Vec<usize>,
    /// From 1 to 4.
    pub difficulty: u8,
    /// Whether the order comes from the text and not from dates.
    pub undated: bool,
    /// Position in the session, from 1.
    pub position: usize,
    /// Longest possible session.
    pub length: usize,
}

impl Activity for Exercise {
    fn id(&self) -> String {
        self.id.clone()
    }

    fn skills(&self) -> Vec<String> {
        self.items.iter().map(|e| e.key.clone()).collect()
    }

    fn kind(&self) -> Kind {
        self.task.kind()
    }

    fn difficulty(&self) -> u8 {
        self.difficulty
    }

    /// The text of the course, from the first event to the last.
    fn proof(&self) -> Vec<String> {
        let mut events: Vec<&Event> = self.items.iter().collect();
        if self.task == Task::Dates {
            events.sort_by_key(|e| e.span().map(|s| s.first));
        } else {
            events = self.answer.iter().map(|i| &self.items[*i]).collect();
        }
        events.iter().map(|e| e.text.clone()).collect()
    }
}

/// One thing to understand about a wrong answer. Both numbers are indexes of `items`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gap {
    /// Comes first.
    pub earlier: usize,
    /// Comes after it, although it was put before.
    pub later: usize,
}

/// Correction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    /// Whether everything is right.
    pub right: bool,
    /// Items that are misplaced: the fewest to move, or those with a wrong date.
    pub missed: Vec<usize>,
    /// What to explain, for an order.
    pub gaps: Vec<Gap>,
}

/// Small repeatable draw.
struct Draw(u64);

impl Draw {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z ^ (z >> 27)
    }

    fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            items.swap(i, (self.next() % (i as u64 + 1)) as usize);
        }
    }
}

/// Next exercise, or `None` when the session is over or the course does not hold
/// enough events whose order is certain.
///
/// `answered` says how many of the last attempts belong to this session.
pub fn next_step(timeline: &Timeline, attempts: &[Attempt], answered: usize, now: i64, seed: u64) -> Option<Exercise> {
    if answered >= LENGTH {
        return None;
    }
    let skills = study(attempts);
    let session = &attempts[attempts.len().saturating_sub(answered)..];
    let difficulty = attempts.last().map_or(1, step);
    let seen: HashSet<&str> = session.iter().map(|a| a.exercise.as_str()).collect();
    let mut draw = Draw(seed ^ (answered as u64) << 32);
    let groups: Vec<(&[Event], bool)> = std::iter::once((&timeline.events[..], false))
        .chain(timeline.sequences.iter().map(|s| (&s.steps[..], true)))
        .collect();
    for attempt in 0..12 {
        // Dated events and steps take turns.
        let (events, undated) = groups[(answered + attempt) % groups.len()];
        // Missed first, then forgotten or never met, then the rest.
        let mut order: Vec<(Urgency, u64, usize)> = (0..events.len())
            .filter(|i| events[*i].clear && events[*i].label.chars().count() <= MAX_TEXT)
            .map(|i| {
                let rank = Urgency::of(skills.get(&events[i].key), now);
                (rank, draw.next(), i)
            })
            .collect();
        order.sort_unstable();
        let mut candidates: Vec<usize> = order.into_iter().map(|o| o.2).collect();
        if !candidates.is_empty() {
            // Already asked in this session: keep some of the same events, bring in others.
            let turn = attempt / groups.len() % candidates.len();
            candidates.rotate_left(turn);
        }
        // An easier exercise when there are too few events for this difficulty.
        for level in (1..=difficulty).rev() {
            if let Some(mut e) = build(events, undated, &candidates, level, &mut draw) {
                if !seen.contains(e.id.as_str()) {
                    e.position = answered + 1;
                    e.length = LENGTH;
                    return Some(e);
                }
            }
        }
    }
    None
}

fn build(events: &[Event], undated: bool, candidates: &[usize], difficulty: u8, draw: &mut Draw) -> Option<Exercise> {
    let (task, wanted, least) = match difficulty {
        1 => (Task::First, 2, 2),
        2 => (Task::Order, 3, 3),
        3 if undated => (Task::Order, 4, 4),
        3 => (Task::Dates, 4, 3),
        _ => (Task::Order, 6, 4),
    };
    let mut chosen: Vec<usize> = Vec::new();
    for &c in candidates {
        if chosen.len() == wanted {
            break;
        }
        let compatible = chosen.iter().all(|o| {
            let (a, b) = (&events[*o], &events[c]);
            let ordered = undated || a.is_before(b) || b.is_before(a);
            ordered && a.label != b.label
        });
        if compatible {
            chosen.push(c);
        }
    }
    if chosen.len() < least {
        return None;
    }
    // Events are kept in the order of time, and steps in the order of the text.
    chosen.sort_unstable();
    let mut shown = chosen.clone();
    let mut tries = 0;
    while shown == chosen && tries < 20 {
        draw.shuffle(&mut shown);
        tries += 1;
        if task != Task::Order {
            break;
        }
    }
    let place = |e: &usize| shown.iter().position(|s| s == e).unwrap_or(0);
    let (dates, answer) = if task == Task::Dates {
        let mut dates: Vec<String> = chosen.iter().map(|c| events[*c].date.clone()).collect();
        let distinct: HashSet<&String> = dates.iter().collect();
        if distinct.len() != dates.len() {
            return None;
        }
        draw.shuffle(&mut dates);
        let answer = shown
            .iter()
            .map(|s| dates.iter().position(|d| *d == events[*s].date).unwrap_or(0))
            .collect();
        (dates, answer)
    } else {
        (Vec::new(), chosen.iter().map(place).collect())
    };
    let keys: Vec<&str> = chosen.iter().map(|c| events[*c].key.as_str()).collect();
    Some(Exercise {
        id: format!("time:{task:?}:{:016x}", hash(&keys.join("|"))),
        task,
        items: shown.iter().map(|s| events[*s].clone()).collect(),
        dates,
        answer,
        difficulty,
        undated,
        position: 0,
        length: 0,
    })
}

/// Corrects an answer, or returns `None` when it is not a complete one.
///
/// For [`Task::First`], the answer is the single item said to come first.
pub fn check(exercise: &Exercise, given: &[usize]) -> Option<Verdict> {
    correct(exercise.task, &exercise.answer, given)
}

/// Same as [`check`], from the expected answer alone.
pub fn correct(task: Task, answer: &[usize], given: &[usize]) -> Option<Verdict> {
    let n = answer.len();
    if task == Task::Dates {
        let complete = given.len() == n && given.iter().all(|d| *d < n);
        let missed: Vec<usize> = (0..n.min(given.len())).filter(|i| given[*i] != answer[*i]).collect();
        return complete.then_some(Verdict {
            right: missed.is_empty(),
            missed,
            gaps: Vec::new(),
        });
    }
    let given: Vec<usize> = match (task, given) {
        (Task::First, [one]) if *one < n => vec![*one, 1 - *one],
        (Task::First, _) => return None,
        _ => given.to_vec(),
    };
    let distinct: HashSet<usize> = given.iter().copied().collect();
    if distinct.len() != n || given.len() != n || given.iter().any(|i| *i >= n) {
        return None;
    }
    // Place in time of each item, in the order the learner gave.
    let rank = |item: usize| answer.iter().position(|a| *a == item).unwrap_or(0);
    let ranks: Vec<usize> = given.iter().map(|i| rank(*i)).collect();
    let kept = longest_rising(&ranks);
    let missed = if task == Task::First && ranks[0] > ranks[1] {
        vec![0, 1]
    } else {
        (0..n).filter(|i| !kept.contains(i)).map(|i| given[i]).collect()
    };
    let gaps = given
        .windows(2)
        .filter(|w| rank(w[0]) > rank(w[1]))
        .map(|w| Gap {
            earlier: w[1],
            later: w[0],
        })
        .collect();
    Some(Verdict {
        right: missed.is_empty(),
        missed,
        gaps,
    })
}

/// Positions of a longest rising part: everything else is what had to move.
fn longest_rising(values: &[usize]) -> HashSet<usize> {
    let mut best: Vec<(usize, Option<usize>)> = Vec::new();
    for i in 0..values.len() {
        let before = (0..i).filter(|j| values[*j] < values[i]).max_by_key(|j| best[*j].0);
        best.push((before.map_or(1, |j| best[j].0 + 1), before));
    }
    let mut at = (0..values.len()).max_by_key(|i| best[*i].0);
    let mut out = HashSet::new();
    while let Some(i) = at {
        out.insert(i);
        at = best[i].1;
    }
    out
}
