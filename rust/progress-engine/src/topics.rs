//! Next exercise when the questions do not come from a document.
//!
//! Calculation and diagrams have a known list of skills, each relying on others, and as
//! many exercises as needed. The rule is the one of [`crate::choose`].

use crate::choose::{choose, Item, Supply};
use crate::memory::Level;
use crate::plan::{Mode, Reason};
use activity::Attempt;

/// One skill of a list, in the order to learn them.
#[derive(Debug, Clone, Copy)]
pub struct Topic<'a> {
    /// Name kept in the answers.
    pub id: &'a str,
    /// Family, to share a diagnostic between them.
    pub family: usize,
    /// Topics it relies on.
    pub needs: &'a [&'a str],
    /// Difficulty of its hardest exercise, from 1 to 4.
    pub hardest: u8,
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
    /// Whether to explain the topic before the question: it is new, or it was missed
    /// and nothing shows that it was ever known.
    pub explain: bool,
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
    let open: Vec<usize> = (0..topics.len()).filter(|i| wanted(&topics[*i])).collect();
    let items: Vec<Item> = open
        .iter()
        .map(|i| Item {
            id: topics[*i].id,
            family: topics[*i].family,
            rank: *i,
            needs: topics[*i].needs.to_vec(),
        })
        .collect();
    let hardest = |i: usize| topics[open[i]].hardest;
    let available = |i: usize, wanted: u8| Some(wanted.min(hardest(i)));
    let pick = choose(&items, attempts, answered, mode, now, Supply::Catalogue, &available)?;
    Some(Choice {
        topic: open[pick.item],
        difficulty: pick.difficulty.min(hardest(pick.item)),
        reason: pick.reason,
        level: pick.level,
        explain: pick.reason == Reason::New || (pick.reason == Reason::Mistake && pick.level <= Level::Discovery),
        position: pick.position,
        length: pick.length,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use activity::Kind;

    const DAY: i64 = 86_400_000;
    const TOPICS: &[Topic] = &[
        Topic {
            id: "a",
            family: 0,
            needs: &[],
            hardest: 4,
        },
        Topic {
            id: "b",
            family: 0,
            needs: &["a"],
            hardest: 4,
        },
        Topic {
            id: "c",
            family: 1,
            needs: &[],
            hardest: 4,
        },
        Topic {
            id: "d",
            family: 1,
            needs: &["c"],
            hardest: 4,
        },
        Topic {
            id: "e",
            family: 2,
            needs: &["b", "d"],
            hardest: 4,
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
        assert_eq!(
            steps[1].difficulty, 3,
            "a new family starts from what the session shows"
        );
        assert_eq!(steps[4].difficulty, 2, "easier after a mistake");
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
    fn a_topic_is_never_asked_harder_than_it_can_be() {
        let short = [
            Topic {
                hardest: 2,
                ..TOPICS[0]
            },
            TOPICS[2],
        ];
        let mut past = Vec::new();
        while let Some(c) = next_topic(&short, |_| true, &past, past.len(), Mode::Adaptive, 0) {
            assert!(c.difficulty <= short[c.topic].hardest);
            past.push(Attempt {
                exercise: past.len().to_string(),
                notions: vec![short[c.topic].id.into()],
                missed: vec![],
                kind: Some(Kind::Recall),
                difficulty: c.difficulty,
                diagnostic: false,
                at: 0,
            });
        }
        assert_eq!(past.len(), 10, "the session still has its full length");
    }

    #[test]
    fn nothing_wanted_gives_nothing() {
        assert_eq!(next_topic(TOPICS, |_| false, &[], 0, Mode::Adaptive, 0), None);
        assert_eq!(next_topic(&[], |_| true, &[], 0, Mode::Adaptive, 0), None);
    }
}
