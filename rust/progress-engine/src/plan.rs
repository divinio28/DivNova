//! Chooses what to do next.
//!
//! One exercise at a time, so that each answer changes what follows. Every choice
//! has a [`Reason`] that the learner can read.

use crate::memory::{overall, study, Attempt, Level, Skill};
use divcore::{Document, KnowledgeBase};
use exercise_engine::{pool, Exercise, Kind};
use lesson_engine::{needs, notion, Notion};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Questions of a first diagnostic: enough to compare chapters, short enough to finish.
pub(crate) const DIAGNOSTIC_LENGTH: usize = 12;
/// Exercises of an ordinary session.
pub(crate) const SESSION_LENGTH: usize = 10;
/// New notions in one session. More would mostly be forgotten.
pub(crate) const NEW_PER_SESSION: usize = 4;
/// Exercises on something else before a missed notion comes back.
pub(crate) const PAUSE: usize = 2;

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
/// nothing useful is left today.
pub fn next_step(document: &Document, kb: &KnowledgeBase, learner: Learner, request: &Request) -> Option<Step> {
    let length = match request.mode {
        Mode::Diagnostic => DIAGNOSTIC_LENGTH,
        Mode::Adaptive => SESSION_LENGTH,
    };
    if request.answered >= length {
        return None;
    }
    let (exercises, _) = pool(document, kb, request.seed);
    let places = places(kb, &exercises);
    let range = request.section.map(|s| kb.section_range(s));
    let mut concepts: Vec<usize> = places
        .iter()
        .filter(|(_, (section, _))| range.as_ref().is_none_or(|r| r.contains(section)))
        .map(|(c, _)| *c)
        .collect();
    concepts.sort_by_key(|c| (places[c].1, *c));

    let skills = study(learner.attempts);
    let session = &learner.attempts[learner.attempts.len().saturating_sub(request.answered)..];
    let situation = Situation {
        kb,
        exercises: &exercises,
        places: &places,
        concepts: &concepts,
        skills: concepts.iter().map(|c| (*c, skill_of(kb, &skills, *c))).collect(),
        session,
        attempts: learner.attempts,
        now: learner.now,
    };
    let (concept, reason, difficulty) = match request.mode {
        Mode::Diagnostic => situation.diagnose()?,
        Mode::Adaptive => situation.teach()?,
    };
    let exercise = situation.exercise(concept, difficulty)?.clone();
    let level = situation.skills[&concept].level();
    let length = match request.mode {
        Mode::Diagnostic => length.min(concepts.len()),
        Mode::Adaptive => length,
    };
    Some(Step {
        support: support(kb, concept, reason, level, situation.explains(concept)),
        exercise,
        concept,
        reason,
        level,
        position: request.answered + 1,
        length,
    })
}

struct Situation<'a> {
    kb: &'a KnowledgeBase,
    exercises: &'a [Exercise],
    places: &'a BTreeMap<usize, (usize, usize)>,
    /// Notions of the request, in the order of the document.
    concepts: &'a [usize],
    skills: HashMap<usize, Skill>,
    session: &'a [Attempt],
    attempts: &'a [Attempt],
    now: i64,
}

impl Situation<'_> {
    fn label(&self, concept: usize) -> &String {
        &self.kb.concepts()[concept].label
    }

    /// How many answers ago a notion was asked in this session.
    fn asked(&self, concept: usize) -> Option<usize> {
        self.session
            .iter()
            .rev()
            .position(|a| a.notions.contains(self.label(concept)))
    }

    /// Chapters take turns; in each one, the notions the course speaks most about
    /// come first. A right answer raises the next question, a wrong one lowers it.
    fn diagnose(&self) -> Option<(usize, Reason, u8)> {
        let mut asked: HashMap<usize, usize> = HashMap::new();
        for c in self.concepts.iter().filter(|c| self.asked(**c).is_some()) {
            *asked.entry(self.places[c].0).or_default() += 1;
        }
        let concept = *self
            .concepts
            .iter()
            .filter(|c| self.asked(**c).is_none())
            .min_by_key(|c| {
                let section = self.places[c].0;
                (asked.get(&section).copied().unwrap_or(0), **c)
            })?;
        let mut difficulty = 2;
        for answer in self.session {
            difficulty = if answer.missed.is_empty() {
                (difficulty + 1).min(4)
            } else {
                (difficulty - 1).max(1)
            };
        }
        Some((concept, Reason::Diagnostic, difficulty))
    }

    fn teach(&self) -> Option<(usize, Reason, u8)> {
        let rested = |c: &&usize| self.asked(**c).is_none_or(|ago| ago >= PAUSE);
        let urgency = |c: &&usize| self.skills[*c].retention(self.now);
        let least_sure = |found: Vec<&usize>| {
            found
                .into_iter()
                .min_by(|a, b| urgency(a).total_cmp(&urgency(b)).then(a.cmp(b)))
                .copied()
        };

        // 1. Mistakes, one easier step at a time.
        let weak = self.concepts.iter().filter(|c| self.skills[c].is_weak());
        if let Some(c) = least_sure(weak.filter(rested).collect()) {
            let difficulty = if self.explains(c) {
                1
            } else {
                self.skills[&c].failed_at.saturating_sub(1).max(1)
            };
            return Some((c, Reason::Mistake, difficulty));
        }
        // 2. What is about to be forgotten.
        let due = self
            .concepts
            .iter()
            .filter(|c| self.skills[c].is_due(self.now) && self.asked(**c).is_none());
        if let Some(c) = least_sure(due.collect()) {
            return Some((c, Reason::Review, self.target(c)));
        }
        // 3. Something new, unless several notions are still fragile.
        let started = |c: usize| self.skills.get(&c).is_none_or(|s| s.right + s.wrong > 0);
        let introduced: Vec<&usize> = self.concepts.iter().filter(|c| self.asked(**c).is_some()).collect();
        let new_here = introduced.iter().filter(|c| self.first_asked_here(***c)).count();
        let fresh = |c: &&usize| !started(**c);
        let next_new = self
            .concepts
            .iter()
            .filter(fresh)
            // A notion comes after those its definition relies on.
            .find(|c| {
                needs(self.kb, **c)
                    .iter()
                    .all(|(n, _)| !self.skills.contains_key(n) || started(*n))
            })
            .or_else(|| self.concepts.iter().find(fresh))
            .copied();
        let unsteady = self
            .concepts
            .iter()
            .filter(|c| self.first_asked_here(**c) && self.skills[*c].hardest < 2)
            .filter(rested)
            .count();
        if new_here < NEW_PER_SESSION && unsteady < 2 {
            if let Some(c) = next_new {
                return Some((c, Reason::New, 1));
            }
        }
        // 4. One step further on what is already known.
        let deepen = self
            .concepts
            .iter()
            .filter(|c| started(**c) && self.skills[*c].hardest < 4)
            .filter(|c| {
                self.exercise(**c, self.target(**c))
                    .is_some_and(|e| e.difficulty > self.skills[*c].hardest)
            })
            .filter(rested);
        if let Some(c) = least_sure(deepen.collect()) {
            return Some((c, Reason::Deepen, self.target(c)));
        }
        // Nothing else to consolidate: the pause between new notions is not needed.
        next_new
            .filter(|_| new_here < NEW_PER_SESSION)
            .map(|c| (c, Reason::New, 1))
    }

    /// Whether a missed notion starts again from its explanation: nothing shows that it
    /// was ever known, and the last correction is not from this session.
    fn explains(&self, concept: usize) -> bool {
        self.skills[&concept].level() == Level::Discovery && self.asked(concept).is_none()
    }

    /// Whether the learner met this notion for the first time in this session.
    fn first_asked_here(&self, concept: usize) -> bool {
        let before = &self.attempts[..self.attempts.len() - self.session.len()];
        let label = self.label(concept);
        self.asked(concept).is_some() && !before.iter().any(|a| a.notions.contains(label))
    }

    /// One step above the hardest question answered.
    fn target(&self, concept: usize) -> u8 {
        (self.skills[&concept].hardest + 1).clamp(1, 4)
    }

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
            .filter(|e| {
                e.concepts.len() == 1
                    || e.concepts
                        .iter()
                        .all(|c| *c == concept || self.skills.get(c).is_some_and(|s| s.right + s.wrong > 0))
            })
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
