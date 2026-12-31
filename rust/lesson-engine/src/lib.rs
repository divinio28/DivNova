//! Progressive lessons.
//!
//! A lesson takes the notions of a chapter in an order that can be followed: a
//! notion comes after those its definition relies on. For each one it gathers
//! what the document says (definition, what kind of thing it is, what sets it
//! apart, what to know first, facts, examples, links), then checks that it was
//! understood. The whole text of the chapter follows, so nothing is hidden.
//!
//! The engine arranges the words of the document. It does not rephrase them.

use divcore::knowledge::definition::decompose;
use divcore::{Document, KnowledgeBase, SentenceKind};
use exercise_engine::{is_self_contained, pool, Exercise, Kind};
use std::collections::HashSet;
use text_engine::Span;

const MAX_NEEDS: usize = 2;
const MAX_FACTS: usize = 3;
const MAX_EXAMPLES: usize = 2;
const MAX_UNDEFINED: usize = 3;
/// Beyond this a lesson is too long to follow; the rest stays in the reading part.
const MAX_NOTIONS: usize = 12;
const READING_SIZE: usize = 4;
const RECAP_POINTS: usize = 3;
const RECAP_QUESTIONS: usize = 3;

/// Two exact parts of a definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parts {
    /// What kind of thing it is: "un cours d'eau".
    pub category: String,
    /// What sets it apart: "qui se jette dans la mer".
    pub detail: String,
}

/// Everything about one notion, in the order to present it. Numbers are sentence
/// indexes unless said otherwise.
#[derive(Debug, Clone, PartialEq)]
pub struct Notion {
    /// Index of the concept.
    pub concept: usize,
    /// Sentence that defines it, when the document has one.
    pub definition: Option<usize>,
    /// The definition in two parts, when it is built that way.
    pub parts: Option<Parts>,
    /// Notions to know first: concept and the sentence that defines it.
    pub needs: Vec<(usize, usize)>,
    /// What else the chapter says about it.
    pub facts: Vec<usize>,
    /// Examples given by the document.
    pub examples: Vec<usize>,
    /// Indexes into the relations of the knowledge base.
    pub links: Vec<usize>,
    /// Question on this notion, when the document guarantees an answer.
    pub check: Option<Exercise>,
}

/// Step of a lesson.
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    /// Notions of the lesson, as concept indexes, in order.
    Overview(Vec<usize>),
    /// One notion explained.
    Notion(Box<Notion>),
    /// Part of the chapter, in the order of the document.
    Reading {
        /// Sentences.
        sentences: Vec<usize>,
        /// Position from 1.
        part: usize,
        /// Number of parts.
        parts: usize,
    },
    /// What to remember, then questions on the whole chapter.
    Recap {
        /// Most central sentences.
        sentences: Vec<usize>,
        /// Questions different from those already asked.
        questions: Vec<Exercise>,
    },
}

/// Lesson about a section and what is under it.
pub fn lesson(document: &Document, kb: &KnowledgeBase, section: usize, seed: u64) -> Vec<Step> {
    let range = kb.section_range(section);
    let inside: Vec<usize> = (0..kb.sentences().len())
        .filter(|s| range.contains(&kb.sentences()[*s].section))
        .collect();
    if inside.is_empty() {
        return Vec::new();
    }
    let here: HashSet<usize> = inside.iter().copied().collect();
    let (exercises, _) = pool(document, kb, seed);
    let mut asked: HashSet<String> = HashSet::new();

    let concepts = ordered(kb, &here);
    let mut steps = Vec::new();
    if concepts.len() > 1 {
        steps.push(Step::Overview(concepts.clone()));
    }
    for concept in concepts {
        let mut notion = explain(kb, concept, &here);
        // The question must bear on this notion alone; choosing among several terms
        // shows more than a yes or no.
        notion.check = [Kind::Choice, Kind::TrueFalse]
            .iter()
            .find_map(|k| {
                exercises
                    .iter()
                    .find(|e| e.kind() == *k && e.concepts == [concept] && !asked.contains(&e.id))
            })
            .cloned();
        asked.extend(notion.check.iter().map(|e| e.id.clone()));
        steps.push(Step::Notion(Box::new(notion)));
    }

    let parts = inside.len().div_ceil(READING_SIZE);
    for (i, sentences) in inside.chunks(READING_SIZE).enumerate() {
        steps.push(Step::Reading {
            sentences: sentences.to_vec(),
            part: i + 1,
            parts,
        });
    }

    let in_chapter = |e: &&Exercise| e.evidence().iter().all(|s| here.contains(s)) && !asked.contains(&e.id);
    let mut questions: Vec<Exercise> = Vec::new();
    for kind in [Kind::FillBlanks, Kind::Matching, Kind::TrueFalse, Kind::Choice] {
        questions.extend(exercises.iter().filter(in_chapter).find(|e| e.kind() == kind).cloned());
    }
    questions.truncate(RECAP_QUESTIONS);
    let points = summary(kb, &inside);
    if inside.len() > READING_SIZE || !questions.is_empty() {
        steps.push(Step::Recap {
            sentences: points,
            questions,
        });
    }
    steps
}

/// Central sentences that can be read alone, in reading order.
fn summary(kb: &KnowledgeBase, inside: &[usize]) -> Vec<usize> {
    let mut best: Vec<usize> = inside
        .iter()
        .copied()
        .filter(|s| is_self_contained(&kb.sentences()[*s].text))
        .collect();
    best.sort_by(|a, b| kb.importance(*b).total_cmp(&kb.importance(*a)).then(a.cmp(b)));
    best.truncate(RECAP_POINTS);
    best.sort_unstable();
    best
}

fn definition_of(kb: &KnowledgeBase, concept: usize) -> Option<usize> {
    kb.concepts()[concept]
        .definitions
        .first()
        .map(|d| kb.definitions()[*d].sentence)
}

/// Defined notions that the definition of `concept` mentions.
pub fn needs(kb: &KnowledgeBase, concept: usize) -> Vec<(usize, usize)> {
    let Some(definition) = definition_of(kb, concept) else {
        return Vec::new();
    };
    let key = &kb.concepts()[concept].key;
    (0..kb.concepts().len())
        .filter(|c| *c != concept && !kb.concepts()[*c].key.iter().any(|w| key.contains(w)))
        .filter(|c| kb.concepts()[*c].mentions.iter().any(|m| m.0 == definition))
        .filter_map(|c| Some((c, definition_of(kb, c)?)))
        // Two notions defined by each other cannot both come first.
        .filter(|(c, sentence)| !kb.concepts()[concept].mentions.iter().any(|m| m.0 == *sentence) || *c < concept)
        .collect()
}

/// Notions of the chapter, each after the ones it relies on.
fn ordered(kb: &KnowledgeBase, here: &HashSet<usize>) -> Vec<usize> {
    let mut defined: Vec<(usize, usize)> = (0..kb.concepts().len())
        .filter_map(|c| Some((definition_of(kb, c).filter(|s| here.contains(s))?, c)))
        .collect();
    // Concepts are ranked by importance, so the lowest indexes are the ones to keep.
    defined.sort_unstable_by_key(|d| d.1);
    defined.truncate(MAX_NOTIONS);
    defined.sort_unstable();
    let few = defined.len() < 2;
    let mut waiting: Vec<usize> = defined.into_iter().map(|d| d.1).collect();

    // Notions the chapter speaks about without defining them, if it says enough.
    let mut undefined: Vec<(usize, usize)> = (0..kb.concepts().len())
        .filter(|c| few && kb.concepts()[*c].definitions.is_empty())
        .filter_map(|c| {
            let said: Vec<usize> = facts(kb, c, here);
            (said.len() >= 2).then(|| (said[0], c))
        })
        .take(MAX_UNDEFINED)
        .collect();
    undefined.sort_unstable();

    let mut out: Vec<usize> = Vec::new();
    while !waiting.is_empty() {
        let ready = waiting
            .iter()
            .position(|c| needs(kb, *c).iter().all(|(n, _)| !waiting.contains(n)))
            // A circle: follow the document.
            .unwrap_or(0);
        out.push(waiting.remove(ready));
    }
    out.extend(undefined.into_iter().map(|u| u.1));
    out
}

/// Sentences of the chapter about a concept, except its definition and examples.
fn facts(kb: &KnowledgeBase, concept: usize, here: &HashSet<usize>) -> Vec<usize> {
    let c = &kb.concepts()[concept];
    let definitions: Vec<usize> = c.definitions.iter().map(|d| kb.definitions()[*d].sentence).collect();
    let mut found: Vec<usize> = c.mentions.iter().map(|m| m.0).collect();
    found.dedup();
    found.retain(|s| {
        let sentence = &kb.sentences()[*s];
        here.contains(s)
            && !definitions.contains(s)
            && !matches!(sentence.kind, SentenceKind::Example | SentenceKind::Question)
            && is_self_contained(&sentence.text)
    });
    found
}

/// Everything the document says about one notion, wherever it says it.
pub fn notion(kb: &KnowledgeBase, concept: usize) -> Notion {
    explain(kb, concept, &(0..kb.sentences().len()).collect())
}

fn explain(kb: &KnowledgeBase, concept: usize, here: &HashSet<usize>) -> Notion {
    let c = &kb.concepts()[concept];
    let definition = definition_of(kb, concept).filter(|s| here.contains(s));
    let parts = definition.and_then(|s| {
        let text = &kb.sentences()[s].text;
        let term = divcore::knowledge::definition::find(text, kb.language())?;
        let cut = decompose(text, term)?;
        let quote = |span: Span| span.slice(text).map(str::to_string);
        Some(Parts {
            category: quote(cut.category)?,
            detail: quote(cut.detail)?,
        })
    });
    let mut facts = facts(kb, concept, here);
    facts.sort_by(|a, b| kb.importance(*b).total_cmp(&kb.importance(*a)).then(a.cmp(b)));
    facts.truncate(MAX_FACTS);
    facts.sort_unstable();
    let mut examples: Vec<usize> = c.mentions.iter().map(|m| m.0).collect();
    examples.dedup();
    examples.retain(|s| kb.sentences()[*s].kind == SentenceKind::Example);
    examples.truncate(MAX_EXAMPLES);
    let mut needed = needs(kb, concept);
    needed.truncate(MAX_NEEDS);
    let links = (0..kb.relations().len())
        .filter(|r| {
            let r = &kb.relations()[*r];
            // A link already told by the definition teaches nothing more.
            (r.from == concept || r.to == concept) && Some(r.sentence) != definition
        })
        .collect();
    Notion {
        concept,
        definition,
        parts,
        needs: needed,
        facts,
        examples,
        links,
        check: None,
    }
}
