//! The contract shared by every exercise of DivNova.
//!
//! A question about a course, a calculation, a timeline and a diagram have nothing in
//! common on the screen. They must still feed the same progress, so each one says, in
//! the same words: which skills it practises, how hard it is, how it is answered, and
//! what proves its answer. An engine that implements [`Activity`] and passes
//! [`defects`] can be followed by the progress without any other change.

use std::collections::BTreeSet;

/// How an exercise is answered. It tells what luck alone would give.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    /// One right answer among several.
    Choice,
    /// True or false, or one of two.
    TrueFalse,
    /// Sentences to complete with a list of words.
    FillBlanks,
    /// Things to link or to put in order, or one to find among many.
    Matching,
    /// Answer produced without a list to choose from.
    Recall,
}

/// One answer, about one or several skills.
#[derive(Debug, Clone, PartialEq)]
pub struct Attempt {
    /// Exercise answered.
    pub exercise: String,
    /// Skills practised: notions of a course, or skills of a catalogue.
    pub notions: Vec<String>,
    /// Those the learner got wrong. Empty when everything was right.
    pub missed: Vec<String>,
    /// Kind of exercise; `None` for answers older than this record.
    pub kind: Option<Kind>,
    /// From 1 (recognise) to 4 (produce without help).
    pub difficulty: u8,
    /// Whether it was asked to find out what the learner already knew.
    pub diagnostic: bool,
    /// When, in milliseconds.
    pub at: i64,
}

/// An exercise of any subject.
pub trait Activity {
    /// Stable name: the same exercise always has the same one.
    fn id(&self) -> String;

    /// Skills practised, by their stable names. Never empty.
    fn skills(&self) -> Vec<String>;

    /// How it is answered.
    fn kind(&self) -> Kind;

    /// 1 recognise, 2 tell apart, 3 place in context, 4 produce without help.
    fn difficulty(&self) -> u8;

    /// What shows that the expected answer is right, in the words of the learner.
    /// Never empty: an exercise that cannot be justified must not be asked.
    fn proof(&self) -> Vec<String>;

    /// What to remember of an answer. `missed` names the skills that were wrong; when
    /// the answer is wrong and nothing more is known, all of them are to see again.
    fn attempt(&self, right: bool, missed: &[String], diagnostic: bool, at: i64) -> Attempt {
        let mut notions = self.skills();
        let mut wrong: Vec<String> = Vec::new();
        if !right {
            wrong = if missed.is_empty() {
                notions.clone()
            } else {
                missed.to_vec()
            };
            // A mistake can show a weakness the exercise did not aim at.
            for m in &wrong {
                if !notions.contains(m) {
                    notions.push(m.clone());
                }
            }
        }
        Attempt {
            exercise: self.id(),
            notions,
            missed: wrong,
            kind: Some(self.kind()),
            difficulty: self.difficulty(),
            diagnostic,
            at,
        }
    }
}

/// Everything that breaks the contract. Every engine is tested against this list.
pub fn defects(activity: &dyn Activity) -> Vec<&'static str> {
    let skills = activity.skills();
    let proof = activity.proof();
    // Names are stored one per line.
    let bad = |s: &String| s.trim().is_empty() || s.contains('\n');
    let id = activity.id();
    [
        (bad(&id), "no usable name"),
        (skills.is_empty(), "no skill"),
        (skills.iter().any(bad), "a skill without a usable name"),
        (
            skills.iter().collect::<BTreeSet<_>>().len() != skills.len(),
            "the same skill twice",
        ),
        (!(1..=4).contains(&activity.difficulty()), "difficulty out of range"),
        (
            proof.is_empty() || proof.iter().any(|p| p.trim().is_empty()),
            "no proof of the answer",
        ),
    ]
    .into_iter()
    .filter_map(|(broken, why)| broken.then_some(why))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Plain(Vec<&'static str>, u8);

    impl Activity for Plain {
        fn id(&self) -> String {
            "plain".into()
        }
        fn skills(&self) -> Vec<String> {
            self.0.iter().map(|s| s.to_string()).collect()
        }
        fn kind(&self) -> Kind {
            Kind::Matching
        }
        fn difficulty(&self) -> u8 {
            self.1
        }
        fn proof(&self) -> Vec<String> {
            vec!["because".into()]
        }
    }

    #[test]
    fn an_answer_says_what_is_to_see_again() {
        let a = Plain(vec!["a", "b"], 2);
        let text = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(a.attempt(true, &text(&["a"]), false, 5).missed, text(&[]));
        assert_eq!(a.attempt(false, &text(&["b"]), false, 5).missed, text(&["b"]));
        assert_eq!(a.attempt(false, &[], true, 5).missed, text(&["a", "b"]));
        let wider = a.attempt(false, &text(&["c"]), false, 5);
        assert_eq!(wider.notions, text(&["a", "b", "c"]), "what was missed was practised");
        assert_eq!((wider.kind, wider.difficulty, wider.at), (Some(Kind::Matching), 2, 5));
    }

    #[test]
    fn defects_are_named() {
        assert!(defects(&Plain(vec!["a"], 1)).is_empty());
        assert_eq!(defects(&Plain(vec![], 0)), ["no skill", "difficulty out of range"]);
        assert_eq!(defects(&Plain(vec!["a", "a"], 1)), ["the same skill twice"]);
        assert_eq!(defects(&Plain(vec!["a\nb"], 1)), ["a skill without a usable name"]);
    }
}
