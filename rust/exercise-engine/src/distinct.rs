//! Could a wrong answer also be right? When the document gives any reason to
//! think so, the pair is refused.

use divcore::KnowledgeBase;
use std::collections::HashSet;
use text_engine::{cosine, SparseVector};

/// Definitions closer than this are too alike to tell their terms apart.
pub const MAX_SIMILARITY: f64 = 0.45;

/// Facts about pairs of concepts, computed once per document.
pub struct Pairs {
    linked: HashSet<(usize, usize)>,
    together: HashSet<(usize, usize)>,
    keys: Vec<Vec<String>>,
    /// For each defined concept, what its sentences say apart from it.
    contexts: Vec<Vec<(usize, SparseVector)>>,
}

impl Pairs {
    /// Reads the relations and the shared sentences.
    pub fn new(kb: &KnowledgeBase) -> Self {
        let mut linked = HashSet::new();
        for r in kb.relations() {
            linked.insert((r.from.min(r.to), r.from.max(r.to)));
        }
        let mut by_sentence: Vec<Vec<usize>> = vec![Vec::new(); kb.sentences().len()];
        for (c, concept) in kb.concepts().iter().enumerate() {
            for (s, _) in &concept.mentions {
                if by_sentence[*s].last() != Some(&c) {
                    by_sentence[*s].push(c);
                }
            }
        }
        let mut together = HashSet::new();
        for concepts in &by_sentence {
            for (i, a) in concepts.iter().enumerate() {
                together.extend(concepts[i + 1..].iter().map(|b| (*a.min(b), *a.max(b))));
            }
        }
        let contexts = kb
            .concepts()
            .iter()
            .map(|c| {
                if c.definitions.is_empty() {
                    return Vec::new();
                }
                let mut sentences: Vec<usize> = c.mentions.iter().map(|m| m.0).collect();
                sentences.dedup();
                let context = |s: usize| {
                    let words: Vec<String> = kb.stems(s).iter().filter(|w| !c.key.contains(w)).cloned().collect();
                    (s, kb.vector(&words))
                };
                sentences.into_iter().map(context).collect()
            })
            .collect();
        Self {
            linked,
            together,
            keys: kb.concepts().iter().map(|c| c.key.clone()).collect(),
            contexts,
        }
    }

    /// Whether the document never relates `a` and `b`: no common word, no
    /// relation, no sentence that mentions both.
    pub fn unrelated(&self, a: usize, b: usize) -> bool {
        let pair = (a.min(b), a.max(b));
        a != b
            && !self.keys[a].iter().any(|w| self.keys[b].contains(w))
            && !self.linked.contains(&pair)
            && !self.together.contains(&pair)
    }

    /// Whether the sentence `s`, once `hidden` is removed, could be completed by
    /// `other`: another sentence says much the same about it.
    pub fn could_complete(&self, s: usize, hidden: usize, other: usize) -> bool {
        let Some((_, context)) = self.contexts[hidden].iter().find(|c| c.0 == s) else {
            return true;
        };
        self.contexts[other]
            .iter()
            .any(|(m, said)| *m == s || cosine(context, said) >= MAX_SIMILARITY)
    }
}
