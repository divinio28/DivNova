//! Chooses a set for one learner.

use crate::{pool, Exercise, Kind};
use divcore::{Document, KnowledgeBase};
use std::collections::{HashMap, HashSet};

/// What the learner asks for.
#[derive(Debug, Clone, Default)]
pub struct Request {
    /// Section to practise, with everything under it. `None` for the whole course.
    pub section: Option<usize>,
    /// One notion only.
    pub concept: Option<usize>,
    /// Accepted kinds; empty means all.
    pub kinds: Vec<Kind>,
    /// Largest number of exercises.
    pub count: usize,
    /// Notions the learner got wrong, as labels, asked first.
    pub weak: Vec<String>,
    /// Exercises already seen, used only when nothing else is left.
    pub seen: Vec<String>,
    /// Changes the order and the wrong answers.
    pub seed: u64,
}

/// Set of exercises.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
    /// Exercises, in the order to present them.
    pub exercises: Vec<Exercise>,
    /// How many the document supports for this request.
    pub available: usize,
}

/// Picks exercises: weak notions first, then varied notions and kinds, from easy
/// to hard.
pub fn select(document: &Document, kb: &KnowledgeBase, request: &Request) -> Selection {
    let (pool, _) = pool(document, kb, request.seed);
    let range = request.section.map(|s| kb.section_range(s));
    let inside = |e: &Exercise| {
        range
            .as_ref()
            .is_none_or(|r| e.evidence().iter().all(|s| r.contains(&kb.sentences()[*s].section)))
    };
    let mut candidates: Vec<Exercise> = pool
        .into_iter()
        .filter(|e| request.kinds.is_empty() || request.kinds.contains(&e.kind()))
        .filter(|e| request.concept.is_none_or(|c| e.concepts.contains(&c)))
        .filter(inside)
        .collect();
    let available = candidates.len();

    let weak: HashSet<Vec<String>> = request
        .weak
        .iter()
        .map(|l| divcore::knowledge::concept::key_of(l, kb.language()))
        .collect();
    let is_weak = |e: &Exercise| e.concepts.iter().any(|c| weak.contains(&kb.concepts()[*c].key));
    let mut picked: Vec<Exercise> = Vec::new();
    let mut notions: HashMap<usize, usize> = HashMap::new();
    let mut kinds: HashMap<Kind, usize> = HashMap::new();
    while picked.len() < request.count && !candidates.is_empty() {
        let best = (0..candidates.len())
            .min_by_key(|i| {
                let e = &candidates[*i];
                let repeated = e
                    .concepts
                    .iter()
                    .map(|c| notions.get(c).copied().unwrap_or(0))
                    .max()
                    .unwrap_or(0);
                let seen = request.seen.contains(&e.id);
                (
                    seen,
                    repeated,
                    !is_weak(e),
                    kinds.get(&e.kind()).copied().unwrap_or(0),
                    *i,
                )
            })
            .unwrap_or(0);
        let chosen = candidates.remove(best);
        chosen
            .concepts
            .iter()
            .for_each(|c| *notions.entry(*c).or_default() += 1);
        *kinds.entry(chosen.kind()).or_default() += 1;
        picked.push(chosen);
    }
    picked.sort_by_key(|e| e.difficulty);
    Selection {
        exercises: picked,
        available,
    }
}
