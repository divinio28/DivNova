//! Relations between two concepts of the same clause, found with verb cues.

use super::{Concept, Relation, RelationKind, Sentence};
use crate::knowledge::concept::Analyzed;
use crate::{Evidence, Language, Provenance, Span};

/// Method recorded with every relation.
pub const METHOD: &str = "relation-cue/v1";

type Cue = (RelationKind, &'static [&'static str]);

const FRENCH: &[Cue] = &[
    (RelationKind::IsA, &["est", "un"]),
    (RelationKind::IsA, &["est", "une"]),
    (RelationKind::IsA, &["sont", "des"]),
    (RelationKind::Contains, &["contient"]),
    (RelationKind::Contains, &["contiennent"]),
    (RelationKind::Contains, &["comprend"]),
    (RelationKind::Contains, &["comprennent"]),
    (RelationKind::Contains, &["est", "compose", "de"]),
    (RelationKind::Contains, &["est", "composee", "de"]),
    (RelationKind::Contains, &["est", "constitue", "de"]),
    (RelationKind::Contains, &["est", "constituee", "de"]),
    (RelationKind::Produces, &["produit"]),
    (RelationKind::Produces, &["produisent"]),
    (RelationKind::Produces, &["fabrique"]),
    (RelationKind::Produces, &["fabriquent"]),
    (RelationKind::Causes, &["provoque"]),
    (RelationKind::Causes, &["provoquent"]),
    (RelationKind::Causes, &["entraine"]),
    (RelationKind::Causes, &["entrainent"]),
    (RelationKind::Uses, &["utilise"]),
    (RelationKind::Uses, &["utilisent"]),
    (RelationKind::Requires, &["necessite"]),
    (RelationKind::Requires, &["necessitent"]),
];

const ENGLISH: &[Cue] = &[
    (RelationKind::IsA, &["is", "a"]),
    (RelationKind::IsA, &["is", "an"]),
    (RelationKind::Contains, &["contains"]),
    (RelationKind::Contains, &["contain"]),
    (RelationKind::Contains, &["consists", "of"]),
    (RelationKind::Contains, &["is", "made", "of"]),
    (RelationKind::Produces, &["produces"]),
    (RelationKind::Produces, &["produce"]),
    (RelationKind::Causes, &["causes"]),
    (RelationKind::Causes, &["leads", "to"]),
    (RelationKind::Uses, &["uses"]),
    (RelationKind::Uses, &["use"]),
    (RelationKind::Requires, &["requires"]),
    (RelationKind::Requires, &["require"]),
];

const BOUNDARIES: &[&str] = &[
    "lequel",
    "laquelle",
    "lesquels",
    "lesquelles",
    "dont",
    "where",
    "when",
    "quand",
    "si",
    "if",
    "car",
    "because",
    ",",
    ";",
    ":",
    ".",
    "(",
    ")",
    "qui",
    "que",
    "qu'",
    "mais",
    "which",
    "that",
    "but",
];
const NEGATIONS: &[&str] = &["ne", "n'", "pas", "jamais", "sans", "not", "never", "no"];
const PRONOUNS: &[&str] = &[
    "il", "elle", "ils", "elles", "ce", "c'", "cela", "ceci", "on", "it", "they", "this", "we", "he", "she",
];

pub(crate) fn extract(
    sentences: &[Sentence],
    analyzed: &[Analyzed],
    concepts: &[Concept],
    language: Language,
) -> Vec<Relation> {
    let cues = if language == Language::French { FRENCH } else { ENGLISH };
    let mut by_sentence: Vec<Vec<(Span, usize)>> = vec![Vec::new(); sentences.len()];
    for (c, concept) in concepts.iter().enumerate() {
        for (s, source) in &concept.mentions {
            let offset = sentences[*s].source.span.start;
            by_sentence[*s].push((Span::new(source.span.start - offset, source.span.end - offset), c));
        }
    }
    let mut relations: Vec<Relation> = Vec::new();
    for (s, a) in analyzed.iter().enumerate() {
        let words: Vec<&str> = a.tokens.iter().map(|t| t.folded.as_str()).collect();
        for i in 0..words.len() {
            let Some((kind, cue)) = cues.iter().find(|(_, cue)| words[i..].starts_with(cue)) else {
                continue;
            };
            let after = i + cue.len();
            let start = (0..i)
                .rev()
                .find(|k| BOUNDARIES.contains(&words[*k]))
                .map_or(0, |k| k + 1);
            let end = (after..words.len())
                .find(|k| BOUNDARIES.contains(&words[*k]))
                .unwrap_or(words.len());
            let window = &words[start..end];
            // "est produit par" is passive; "it produces" has an unknown subject.
            if window.iter().any(|w| NEGATIONS.contains(w))
                || (start < i && PRONOUNS.contains(&words[start]))
                || words.get(after).is_some_and(|w| ["par", "by"].contains(w))
                || (i > 0
                    && [
                        "est", "sont", "l'", "le", "la", "les", "un", "is", "are", "the", "a", "to",
                    ]
                    .contains(&words[i - 1]))
            {
                continue;
            }
            // Both ends must be the first content word of their side. "Une réserve
            // d'eau" is not water, and "la vitesse de la réaction" is not a reaction:
            // when the head noun is not a known concept, no relation is claimed.
            let head = |from: usize, to: usize| {
                let first = (from..to).find(|k| a.stems[*k].is_some())?;
                let start = a.tokens[first].span.start;
                let limit = a.tokens[to - 1].span.end;
                by_sentence[s]
                    .iter()
                    .filter(|(m, _)| m.start == start && m.end <= limit)
                    .max_by_key(|(m, _)| m.end)
                    .map(|(_, c)| *c)
            };
            if let (Some(from), Some(to)) = (head(start, i), head(after, end)) {
                let duplicate = relations
                    .iter()
                    .any(|r| r.from == from && r.to == to && r.kind == *kind && r.sentence == s);
                if from != to && !duplicate {
                    let provenance = Provenance::Inferred {
                        method: METHOD.to_string(),
                        evidence: Evidence::one(sentences[s].source),
                    };
                    relations.push(Relation {
                        from,
                        kind: *kind,
                        to,
                        sentence: s,
                        provenance,
                    });
                }
            }
        }
    }
    relations
}
