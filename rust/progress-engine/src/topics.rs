//! Next exercise when the questions do not come from a document.
//!
//! Calculation has a known list of skills, each relying on others, and as many
//! exercises as needed. The rules are those of [`crate::plan`]: mistakes first, then
//! what is about to be forgotten, then something new whose bases are known, then a
//! harder question.

use crate::memory::{study, Attempt, Level, Skill};
use crate::plan::{Mode, Reason, DIAGNOSTIC_LENGTH, NEW_PER_SESSION, PAUSE, SESSION_LENGTH};
use std::collections::BTreeMap;

/// One skill of a list, in the order to learn them.
#[derive(Debug, Clone, Copy)]
pub struct Topic<'a> {
    /// Name kept in the answers.
    pub id: &'a str,
    /// Family, to share a diagnostic between them.
    pub family: usize,
    /// Topics it relies on.
    pub needs: &'a [&'a str],
}

/// What to ask next.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Choice {
    /// Position in the list of topics.
    pub topic: usize,
    /// From 1 to 4.
    pub difficulty: u8,
    /// Why.
    pub reason: Reason,
    /// Level before the answer.
    pub level: Level,
    /// Position in the session, from 1.
    pub position: usize,
    /// Expected length.
    pub length: usize,
}

/// Next question for a learner, or `None` when the session is over.
///
/// `wanted` keeps only some topics, `answered` says how many of the last answers
/// belong to this session.
pub fn next_topic(
    topics: &[Topic],
    wanted: impl Fn(&Topic) -> bool,
    attempts: &[Attempt],
    answered: usize,
    mode: Mode,
    now: i64,
) -> Option<Choice> {
    let skills: BTreeMap<String, Skill> = study(attempts);
    let none = Skill::default();
    let skill = |i: usize| skills.get(topics[i].id).unwrap_or(&none);
    let session = &attempts[attempts.len().saturating_sub(answered)..];
    let asked = |i: usize| {
        session
            .iter()
            .rev()
            .position(|a| a.notions.iter().any(|n| n == topics[i].id))
    };
    let open: Vec<usize> = (0..topics.len()).filter(|i| wanted(&topics[*i])).collect();
    let length = match mode {
        Mode::Diagnostic => DIAGNOSTIC_LENGTH.min(open.len()),
        Mode::Adaptive => SESSION_LENGTH,
    };
    if answered >= length || open.is_empty() {
        return None;
    }
    let choice = |topic: usize, reason: Reason, difficulty: u8| {
        Some(Choice {
            topic,
            difficulty: difficulty.clamp(1, 4),
            reason,
            level: skill(topic).level(),
            position: answered + 1,
            length,
        })
    };

    if mode == Mode::Diagnostic {
        // Families take turns; in each one, topics are asked in the order to learn them.
        let family_count = |f: usize| {
            open.iter()
                .filter(|i| topics[**i].family == f && asked(**i).is_some())
                .count()
        };
        let topic = open
            .iter()
            .copied()
            .filter(|i| asked(*i).is_none())
            .min_by_key(|i| (family_count(topics[*i].family), *i))?;
        // Within a family, the last answer says whether to go up or down.
        let last = session.iter().rev().find(|a| {
            topics
                .iter()
                .any(|t| t.family == topics[topic].family && a.notions.iter().any(|n| n == t.id))
        });
        let difficulty = last.map_or(2, |a| {
            if a.missed.is_empty() {
                a.difficulty + 1
            } else {
                a.difficulty.saturating_sub(1)
            }
        });
        return choice(topic, Reason::Diagnostic, difficulty);
    }

    // With one or two topics there is nothing else to do in between.
    let pause = PAUSE.min(open.len() - 1);
    let rested = |i: &usize| asked(*i).is_none_or(|ago| ago >= pause);
    let least_sure = |found: Vec<usize>| {
        found.into_iter().min_by(|a, b| {
            skill(*a)
                .retention(now)
                .total_cmp(&skill(*b).retention(now))
                .then(a.cmp(b))
        })
    };
    let met = |i: &usize| skill(*i).right + skill(*i).wrong > 0;
    let pick = |keep: &dyn Fn(&usize) -> bool| least_sure(open.iter().copied().filter(|i| keep(i)).collect());

    if let Some(i) = pick(&|i| skill(*i).is_weak() && rested(i)) {
        return choice(i, Reason::Mistake, skill(i).failed_at.saturating_sub(1));
    }
    if let Some(i) = pick(&|i| skill(*i).is_due(now) && asked(*i).is_none()) {
        return choice(i, Reason::Review, skill(i).hardest);
    }
    let first_here = |i: &usize| {
        let before = &attempts[..attempts.len() - session.len()];
        asked(*i).is_some() && !before.iter().any(|a| a.notions.iter().any(|n| n == topics[*i].id))
    };
    let new_here = open.iter().filter(|i| first_here(i)).count();
    let unsteady = open
        .iter()
        .filter(|i| first_here(i) && skill(**i).hardest < 2 && rested(i))
        .count();
    let known = |id: &str| skills.get(id).is_some_and(|s| s.hardest >= 1);
    // A topic chosen by the learner is never refused for lack of its bases.
    let ready = |i: &usize| {
        !met(i)
            && topics[*i]
                .needs
                .iter()
                .all(|n| known(n) || !open.iter().any(|o| topics[*o].id == *n))
    };
    let next_new = open.iter().copied().find(|i| ready(i));
    if let Some(i) = next_new.filter(|_| new_here < NEW_PER_SESSION && unsteady < 2) {
        return choice(i, Reason::New, 1);
    }
    if let Some(i) = pick(&|i| met(i) && rested(i) && skill(*i).hardest < 4) {
        return choice(i, Reason::Deepen, skill(i).hardest + 1);
    }
    // Everything has been answered at the hardest level: keep it alive.
    if let Some(i) = pick(&|i| met(i) && rested(i)) {
        return choice(i, Reason::Review, 4);
    }
    next_new.and_then(|i| choice(i, Reason::New, 1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use exercise_engine::Kind;

    const DAY: i64 = 86_400_000;
    const TOPICS: &[Topic] = &[
        Topic {
            id: "a",
            family: 0,
            needs: &[],
        },
        Topic {
            id: "b",
            family: 0,
            needs: &["a"],
        },
        Topic {
            id: "c",
            family: 1,
            needs: &[],
        },
        Topic {
            id: "d",
            family: 1,
            needs: &["c"],
        },
        Topic {
            id: "e",
            family: 2,
            needs: &["b", "d"],
        },
    ];

    /// Plays a session; `right` says whether the learner answers a choice well.
    fn play(
        past: &mut Vec<Attempt>,
        mode: Mode,
        now: i64,
        only: Option<&str>,
        right: impl Fn(&Choice) -> bool,
    ) -> Vec<Choice> {
        let mut out = Vec::new();
        while let Some(c) = next_topic(TOPICS, |t| only.is_none_or(|o| o == t.id), past, out.len(), mode, now) {
            let id = TOPICS[c.topic].id.to_string();
            past.push(Attempt {
                exercise: format!("{}", past.len()),
                missed: if right(&c) { vec![] } else { vec![id.clone()] },
                notions: vec![id],
                kind: Some(Kind::Recall),
                difficulty: c.difficulty,
                diagnostic: mode == Mode::Diagnostic,
                at: now + out.len() as i64 * 60_000,
            });
            out.push(c);
        }
        out
    }

    #[test]
    fn a_diagnostic_sees_every_family_and_follows_the_answers() {
        let mut past = Vec::new();
        let steps = play(&mut past, Mode::Diagnostic, 0, None, |c| TOPICS[c.topic].family == 0);
        assert_eq!(steps.len(), 5, "each topic once");
        let ids: Vec<&str> = steps.iter().map(|c| TOPICS[c.topic].id).collect();
        assert_eq!(ids, ["a", "c", "e", "b", "d"]);
        assert_eq!(steps[3].difficulty, 3, "harder after a right answer");
        assert_eq!(steps[4].difficulty, 1, "easier after a mistake");
    }

    #[test]
    fn a_new_topic_waits_for_its_bases() {
        let mut past = Vec::new();
        let steps = play(&mut past, Mode::Adaptive, 0, None, |c| TOPICS[c.topic].id != "a");
        assert_eq!(steps.len(), 10);
        assert!(
            steps.iter().all(|c| !["b", "e"].contains(&TOPICS[c.topic].id)),
            "{steps:?}"
        );
        assert!(steps
            .iter()
            .any(|c| c.reason == Reason::Mistake && TOPICS[c.topic].id == "a"));
        // Right answers raise the difficulty.
        assert!(steps.iter().any(|c| TOPICS[c.topic].id == "c" && c.difficulty >= 2));
    }

    #[test]
    fn a_topic_can_be_practised_alone_at_any_time() {
        let mut past = Vec::new();
        let steps = play(&mut past, Mode::Adaptive, 0, Some("e"), |c| c.difficulty < 3);
        assert_eq!(steps.len(), 10);
        let levels: Vec<u8> = steps.iter().map(|c| c.difficulty).collect();
        assert_eq!(
            &levels[..5],
            [1, 2, 3, 2, 3],
            "up after a success, down after a mistake"
        );
    }

    #[test]
    fn what_was_learned_comes_back_when_it_is_due() {
        let mut past = Vec::new();
        play(&mut past, Mode::Adaptive, 0, None, |_| true);
        let later = play(&mut past.clone(), Mode::Adaptive, 60 * DAY, None, |_| true);
        assert_eq!(later[0].reason, Reason::Review);
        // The same answers at the same time always give the same choice.
        assert_eq!(later, play(&mut past.clone(), Mode::Adaptive, 60 * DAY, None, |_| true));
    }

    #[test]
    fn nothing_wanted_gives_nothing() {
        assert_eq!(next_topic(TOPICS, |_| false, &[], 0, Mode::Adaptive, 0), None);
        assert_eq!(next_topic(&[], |_| true, &[], 0, Mode::Adaptive, 0), None);
    }
}
