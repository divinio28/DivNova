//! Chooses what to do next.
//!
//! One exercise at a time, so that each answer changes what follows. Every choice
//! has a [`Reason`] that the learner can read.

use crate::choose::{choose, Item, Supply};
use crate::memory::{overall, study, Level, Skill};
use activity::Attempt;
use divcore::{Document, KnowledgeBase};
use exercise_engine::{pool, Exercise, Kind};
use lesson_engine::{needs, notion, Notion};
use std::collections::{BTreeMap, HashMap, HashSet};

/// What the session is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Find out what is already known.
    Diagnostic,
    /// Learn, consolidate and review.
    Adaptive,
}

/// Why an exercise was chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reason {
    /// To find out whether the notion is known.
    Diagnostic,
    /// The last answer about it was wrong.
    Mistake,
    /// It is about to be forgotten.
    Review,
    /// It has not been met yet, and what it relies on has.
    New,
    /// It is known at one level: here is a harder question.
    Deepen,
}

/// How much of the course to show around an exercise.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Support {
    /// Read before the question. Never holds the answer of a question that tests memory.
    pub before: Option<Notion>,
    /// Read after the correction, to go further.
    pub after: Option<Notion>,
}

/// Next thing to do.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    /// Exercise.
    pub exercise: Exercise,
    /// Notion it was chosen for, as a concept index.
    pub concept: usize,
    /// Why.
    pub reason: Reason,
    /// Level of the notion before the answer.
    pub level: Level,
    /// What to show with it.
    pub support: Support,
    /// Position in the session, from 1.
    pub position: usize,
    /// Expected length of the session.
    pub length: usize,
}

/// Answers of one learner, and the moment.
#[derive(Debug, Clone, Copy)]
pub struct Learner<'a> {
    /// Answers about this course, oldest first.
    pub attempts: &'a [Attempt],
    /// Now, in milliseconds.
    pub now: i64,
}

/// What the learner asks for.
#[derive(Debug, Clone, Copy)]
pub struct Request {
    /// Purpose.
    pub mode: Mode,
    /// Section to work on, with everything under it. `None` for the whole course.
    pub section: Option<usize>,
    /// How many of the last answers belong to this session.
    pub answered: usize,
    /// Changes the order and the wrong answers.
    pub seed: u64,
}

/// One notion, for the learner.
#[derive(Debug, Clone, PartialEq)]
pub struct SkillReport {
    /// Concept index.
    pub concept: usize,
    /// Section of its definition.
    pub section: usize,
    /// What the answers prove.
    pub skill: Skill,
}

/// Where the learner stands in a course.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Progress {
    /// Notions that can be checked, in the order of the document.
    pub notions: Vec<SkillReport>,
}

impl Progress {
    /// How many notions are at each level, not started first, in a range of sections.
    pub fn counts(&self, sections: Option<std::ops::Range<usize>>) -> [u32; 6] {
        let mut counts = [0; 6];
        for n in &self.notions {
            if sections.as_ref().is_none_or(|s| s.contains(&n.section)) {
                counts[n.skill.level() as usize] += 1;
            }
        }
        counts
    }

    /// Level of a range of sections, see [`overall`].
    pub fn level(&self, sections: Option<std::ops::Range<usize>>) -> Level {
        overall(&self.counts(sections))
    }
}

/// Place in the document of a notion that can be checked: section and first sentence.
fn places(kb: &KnowledgeBase, exercises: &[Exercise]) -> BTreeMap<usize, (usize, usize)> {
    let mut places: BTreeMap<usize, (usize, usize)> = BTreeMap::new();
    for concept in exercises.iter().flat_map(|e| &e.concepts) {
        let c = &kb.concepts()[*concept];
        let sentence = match c.definitions.first() {
            Some(d) => kb.definitions()[*d].sentence,
            None => c.mentions.first().map_or(0, |m| m.0),
        };
        places.insert(*concept, (kb.sentences()[sentence].section, sentence));
    }
    places
}

fn skill_of(kb: &KnowledgeBase, skills: &BTreeMap<String, Skill>, concept: usize) -> Skill {
    skills.get(&kb.concepts()[concept].label).cloned().unwrap_or_default()
}

/// Where a learner stands, for every notion the document can check.
pub fn progress(document: &Document, kb: &KnowledgeBase, attempts: &[Attempt]) -> Progress {
    let (exercises, _) = pool(document, kb, 1);
    let skills = study(attempts);
    let mut notions: Vec<(usize, SkillReport)> = places(kb, &exercises)
        .into_iter()
        .map(|(concept, (section, sentence))| {
            let skill = skill_of(kb, &skills, concept);
            (
                sentence,
                SkillReport {
                    concept,
                    section,
                    skill,
                },
            )
        })
        .collect();
    notions.sort_by_key(|(sentence, n)| (*sentence, n.concept));
    Progress {
        notions: notions.into_iter().map(|n| n.1).collect(),
    }
}

/// Next exercise of a session, or `None` when it is over: the length is reached, or
/// nothing useful is left today. See [`crate::choose`] for the rule.
pub fn next_step(document: &Document, kb: &KnowledgeBase, learner: Learner, request: &Request) -> Option<Step> {
    let (exercises, _) = pool(document, kb, request.seed);
    let places = places(kb, &exercises);
    let range = request.section.map(|s| kb.section_range(s));
    let mut concepts: Vec<usize> = places
        .iter()
        .filter(|(_, (section, _))| range.as_ref().is_none_or(|r| r.contains(section)))
        .map(|(c, _)| *c)
        .collect();
    concepts.sort_by_key(|c| (places[c].1, *c));
    let items: Vec<Item> = concepts
        .iter()
        .map(|c| Item {
            id: &kb.concepts()[*c].label,
            family: places[c].0,
            // The notions the course speaks most about come first in the list.
            rank: *c,
            needs: needs(kb, *c)
                .iter()
                .map(|(n, _)| kb.concepts()[*n].label.as_str())
                .collect(),
        })
        .collect();
    let skills = study(learner.attempts);
    let situation = Situation {
        exercises: &exercises,
        met: concepts
            .iter()
            .filter(|c| skills.contains_key(&kb.concepts()[**c].label))
            .copied()
            .collect(),
        session: &learner.attempts[learner.attempts.len().saturating_sub(request.answered)..],
        attempts: learner.attempts,
    };
    let available = |i: usize, wanted: u8| situation.exercise(concepts[i], wanted).map(|e| e.difficulty);
    let pick = choose(
        &items,
        learner.attempts,
        request.answered,
        request.mode,
        learner.now,
        Supply::Document,
        &available,
    )?;
    let concept = concepts[pick.item];
    Some(Step {
        support: support(kb, concept, pick.reason, pick.level, pick.explained),
        exercise: situation.exercise(concept, pick.difficulty)?.clone(),
        concept,
        reason: pick.reason,
        level: pick.level,
        position: pick.position,
        length: pick.length,
    })
}

struct Situation<'a> {
    exercises: &'a [Exercise],
    /// Notions of the request already met.
    met: HashSet<usize>,
    session: &'a [Attempt],
    attempts: &'a [Attempt],
}

impl Situation<'_> {
    /// Closest exercise to a difficulty, an easier one rather than a harder one: about
    /// this notion, alone if possible, and not one the learner has just seen.
    fn exercise(&self, concept: usize, difficulty: u8) -> Option<&Exercise> {
        let here: HashSet<&str> = self.session.iter().map(|a| a.exercise.as_str()).collect();
        let seen: HashMap<&str, usize> = self.attempts.iter().fold(HashMap::new(), |mut seen, a| {
            *seen.entry(a.exercise.as_str()).or_default() += 1;
            seen
        });
        let recent: Vec<Option<Kind>> = self.session.iter().rev().take(2).map(|a| a.kind).collect();
        self.exercises
            .iter()
            .filter(|e| e.concepts.contains(&concept))
            // The other notions of a shared exercise must have been met.
            .filter(|e| e.concepts.len() == 1 || e.concepts.iter().all(|c| *c == concept || self.met.contains(c)))
            .min_by_key(|e| {
                (
                    here.contains(e.id.as_str()),
                    // 0, then one easier, two easier, one harder…
                    match e.difficulty {
                        d if d <= difficulty => difficulty - d,
                        d => 2 + d - difficulty,
                    },
                    seen.get(e.id.as_str()).copied().unwrap_or(0),
                    recent.contains(&Some(e.kind())),
                    e.concepts.len(),
                )
            })
    }
}

/// The less a notion is known, the more is explained, and the sooner.
fn support(kb: &KnowledgeBase, concept: usize, reason: Reason, level: Level, explained: bool) -> Support {
    let all = notion(kb, concept);
    let empty = Notion {
        concept,
        definition: None,
        parts: None,
        needs: Vec::new(),
        facts: Vec::new(),
        examples: Vec::new(),
        links: Vec::new(),
        check: None,
    };
    let useful = |n: Notion| (Notion { ..n.clone() } != empty).then_some(n);
    match (reason, level) {
        // A diagnostic measures; it must not teach first, nor slow down.
        (Reason::Diagnostic, _) => Support::default(),
        (Reason::New, _) => Support {
            before: useful(Notion {
                facts: Vec::new(),
                links: Vec::new(),
                ..all.clone()
            }),
            after: None,
        },
        (Reason::Mistake, _) if explained => Support {
            before: useful(Notion {
                facts: Vec::new(),
                links: Vec::new(),
                ..all.clone()
            }),
            after: useful(Notion {
                facts: all.facts,
                links: all.links,
                ..empty.clone()
            }),
        },
        // What it relies on is reminded first; the whole explanation comes after.
        (Reason::Mistake, _) => Support {
            before: useful(Notion {
                needs: all.needs.clone(),
                ..empty.clone()
            }),
            after: useful(all),
        },
        (_, Level::NotStarted | Level::Discovery) => Support {
            before: None,
            after: useful(Notion {
                facts: Vec::new(),
                links: Vec::new(),
                ..all
            }),
        },
        (_, Level::Basics) => Support {
            before: None,
            after: useful(Notion {
                facts: all.facts,
                examples: all.examples,
                ..empty.clone()
            }),
        },
        (_, Level::Intermediate) => Support {
            before: None,
            after: useful(Notion {
                facts: all.facts,
                links: all.links,
                ..empty.clone()
            }),
        },
        (_, Level::Advanced | Level::Expert) => Support::default(),
    }
}
