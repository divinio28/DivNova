//! Lexical search: finds passages that share words with a question.

use super::{Coverage, KnowledgeBase, SearchHit, SearchResult, SentenceKind};
use std::collections::BTreeSet;
use text_engine::{cosine, is_stopword, stem, tokenize, TokenKind};

// Words of the question itself, never expected in the answer.
const QUESTION_WORDS: &[&str] = &[
    "definir",
    "definis",
    "definition",
    "expliquer",
    "explique",
    "expliquez",
    "signifie",
    "est-ce",
    "role",
    "sert",
    "servent",
    "quoi",
    "define",
    "explain",
    "meaning",
    "mean",
    "describe",
    "decrire",
];

impl KnowledgeBase {
    /// Best passages for a question or a few words. The search is lexical:
    /// synonyms are not recognised, which is why [`Coverage`] speaks about words
    /// and never claims that the course does not cover a subject.
    pub fn search(&self, question: &str, limit: usize) -> SearchResult {
        let mut query: Vec<(String, String)> = Vec::new();
        for t in tokenize(question) {
            let useful = t.kind != TokenKind::Symbol
                && !is_stopword(&t.folded, self.language)
                && !QUESTION_WORDS.contains(&t.folded.as_str());
            let key = stem(&t.folded, self.language);
            if useful && !query.iter().any(|(k, _)| *k == key) {
                query.push((key, t.folded));
            }
        }
        let known: BTreeSet<&str> = self.stems.iter().flatten().map(String::as_str).collect();
        let unknown_words = query
            .iter()
            .filter(|(k, _)| !known.contains(k.as_str()))
            .map(|(_, w)| w.clone())
            .collect();
        let keys: Vec<&String> = query.iter().map(|(k, _)| k).collect();
        let vector = self.index.transform(&keys);
        let mut best = 0;
        let mut hits: Vec<SearchHit> = Vec::new();
        for (i, stems) in self.stems.iter().enumerate() {
            let matched = keys.iter().filter(|k| stems.contains(k)).count();
            if matched == 0 {
                continue;
            }
            best = best.max(matched);
            let covered = matched as f64 / keys.len() as f64;
            let mut score = 0.6 * covered + 0.3 * cosine(&vector, &self.vectors[i]);
            if self
                .definitions
                .iter()
                .any(|d| d.sentence == i && key_in(&d.term, &keys, self))
            {
                score += 0.1;
            }
            if self.sentences[i].kind == SentenceKind::Question {
                score *= 0.5;
            }
            hits.push(SearchHit { sentence: i, score });
        }
        hits.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.sentence.cmp(&b.sentence)));
        hits.truncate(limit);
        let coverage = match best {
            0 => Coverage::None,
            n if n == keys.len() => Coverage::Full,
            _ => Coverage::Partial,
        };
        SearchResult {
            coverage,
            hits,
            unknown_words,
        }
    }
}

fn key_in(term: &str, keys: &[&String], kb: &KnowledgeBase) -> bool {
    super::concept::key_of(term, kb.language)
        .iter()
        .all(|k| keys.contains(&k))
}
