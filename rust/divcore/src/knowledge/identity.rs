//! Recognises the notions of a course from one analysis to the next.
//!
//! The label of a notion is its most frequent written form, so a better reading of the
//! course can change it. What a learner did must not be lost for that: each notion keeps
//! an identity, found again from what stays.

use super::concept::key_of;
use super::KnowledgeBase;
use text_engine::fold;

/// What is kept about a notion to recognise it later.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotionTrace {
    /// Written form.
    pub label: String,
    /// Stems of its words, separated by spaces.
    pub stems: String,
    /// Marks of the sentences that define it. They only depend on letters and digits.
    pub definitions: Vec<String>,
}

impl KnowledgeBase {
    /// Trace of a concept of this analysis.
    pub fn trace(&self, concept: usize) -> Option<NotionTrace> {
        let c = self.concepts.get(concept)?;
        let mut definitions: Vec<String> = c
            .definitions
            .iter()
            .map(|d| mark(&self.sentences[self.definitions[*d].sentence].text))
            .collect();
        definitions.dedup();
        Some(NotionTrace {
            label: c.label.clone(),
            stems: c.key.join(" "),
            definitions,
        })
    }

    /// For each concept of this analysis, the known notion it is, if any. Two concepts are
    /// never the same notion.
    ///
    /// From the surest sign to the least: same words, whatever their form; same defining
    /// sentence, when it leaves no choice; same label.
    pub fn recognise(&self, known: &[NotionTrace]) -> Vec<Option<usize>> {
        let now: Vec<NotionTrace> = (0..self.concepts.len()).filter_map(|c| self.trace(c)).collect();
        let mut found: Vec<Option<usize>> = vec![None; now.len()];
        let mut taken = vec![false; known.len()];
        let mut pass = |same: &dyn Fn(&NotionTrace, &NotionTrace) -> bool, only_choice: bool| {
            let free: Vec<usize> = (0..known.len()).filter(|k| !taken[*k]).collect();
            let choices: Vec<(usize, Vec<usize>)> = (0..now.len())
                .filter(|c| found[*c].is_none())
                .map(|c| (c, free.iter().copied().filter(|k| same(&now[c], &known[*k])).collect()))
                .collect();
            for (c, fits) in &choices {
                let Some(k) = fits.iter().copied().find(|k| !taken[*k]) else {
                    continue;
                };
                let shared = choices.iter().filter(|(_, other)| other.contains(&k)).count();
                if only_choice && (fits.len() > 1 || shared > 1) {
                    continue;
                }
                found[*c] = Some(k);
                taken[k] = true;
            }
        };
        pass(&|a, b| a.stems == b.stems && a.label == b.label, false);
        pass(&|a, b| a.stems == b.stems && !a.stems.is_empty(), false);
        pass(&|a, b| a.definitions.iter().any(|d| b.definitions.contains(d)), true);
        pass(&|a, b| fold(&a.label) == fold(&b.label), false);
        found
    }

    /// Concept written this way, or with the same words in another form.
    pub fn concept_named(&self, label: &str) -> Option<usize> {
        let position = |same: &dyn Fn(&super::Concept) -> bool| self.concepts.iter().position(same);
        position(&|c| c.label == label).or_else(|| {
            let key = key_of(label, self.language);
            position(&|c| !key.is_empty() && c.key == key)
        })
    }
}

/// Mark of a sentence, the same whatever its spaces, its accents and its signs.
fn mark(text: &str) -> String {
    let letters = fold(text);
    let hash = letters
        .bytes()
        .filter(u8::is_ascii_alphanumeric)
        .fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
    format!("{hash:016x}")
}
