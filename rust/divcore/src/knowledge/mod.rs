//! Structured knowledge extracted from a document.

pub mod concept;
pub mod definition;
mod identity;
pub mod relation;
mod search;

pub use identity::NotionTrace;

use crate::{DivError, Document, Provenance, SourceRef};
use text_engine::{clean, Language, TfIdf};

/// Pedagogical role of a sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SentenceKind {
    /// Says what something is.
    Definition,
    /// Gives an example.
    Example,
    /// States a cause or a consequence.
    Causal,
    /// States an obligation or a prohibition.
    Rule,
    /// Asks something.
    Question,
    /// Anything else.
    Statement,
}

/// Part of a document opened by a heading.
#[derive(Debug, Clone, PartialEq)]
pub struct Section {
    /// Title; `None` for text placed before the first heading.
    pub title: Option<(String, SourceRef)>,
    /// Depth from 1; 0 for the untitled part.
    pub level: u8,
    /// First page of the section.
    pub page: u32,
    /// Numbers of the same series that should stand before this title and were not found.
    pub missing_before: Vec<u32>,
}

/// Sentence of the document.
#[derive(Debug, Clone, PartialEq)]
pub struct Sentence {
    /// Readable text, equal to `document.quote(source)`.
    pub text: String,
    /// Exact place.
    pub source: SourceRef,
    /// Index into [`KnowledgeBase::sections`].
    pub section: usize,
    /// Role given by the classifier.
    pub kind: SentenceKind,
    /// Confidence of the classifier, when it has one.
    pub confidence: Option<f32>,
    /// It holds a formula that may be misread: it can be shown beside the picture of the
    /// page, never turned into a question.
    pub doubtful: bool,
}

/// Definition written in the document.
#[derive(Debug, Clone, PartialEq)]
pub struct Definition {
    /// Defined term as written.
    pub term: String,
    /// Place of the term.
    pub term_source: SourceRef,
    /// Index of the sentence that defines it.
    pub sentence: usize,
}

/// Notion that matters in the document.
#[derive(Debug, Clone, PartialEq)]
pub struct Concept {
    /// Most frequent written form.
    pub label: String,
    /// Stems that identify it.
    pub key: Vec<String>,
    /// Ranking value, only comparable inside one document.
    pub score: f64,
    /// Where it is mentioned, with the matching sentence index. Never empty.
    pub mentions: Vec<(usize, SourceRef)>,
    /// Indexes into [`KnowledgeBase::definitions`].
    pub definitions: Vec<usize>,
}

/// Kind of link between two concepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RelationKind {
    /// "A is a B".
    IsA,
    /// "A contains B".
    Contains,
    /// "A produces B".
    Produces,
    /// "A causes B".
    Causes,
    /// "A uses B".
    Uses,
    /// "A requires B".
    Requires,
}

/// Link between two concepts, deduced from one sentence.
#[derive(Debug, Clone, PartialEq)]
pub struct Relation {
    /// Index of the subject concept.
    pub from: usize,
    /// Kind of link.
    pub kind: RelationKind,
    /// Index of the object concept.
    pub to: usize,
    /// Index of the sentence.
    pub sentence: usize,
    /// Always [`Provenance::Inferred`].
    pub provenance: Provenance,
}

/// Everything known about a concept, in the order a learner needs it.
#[derive(Debug, Clone, PartialEq)]
pub struct ConceptSheet {
    /// Index of the concept.
    pub concept: usize,
    /// Sentences that define it.
    pub definitions: Vec<usize>,
    /// Other sentences about it, most important first.
    pub key_sentences: Vec<usize>,
    /// Sentences that give an example of it.
    pub examples: Vec<usize>,
    /// Indexes into [`KnowledgeBase::relations`].
    pub relations: Vec<usize>,
    /// Concepts found in the same sentences, with the number of such sentences.
    pub related: Vec<(usize, usize)>,
}

/// How well the words of a question are covered by the document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coverage {
    /// One passage contains all the meaningful words.
    Full,
    /// The best passage contains only some of them.
    Partial,
    /// No passage contains any: the document does not use these words.
    None,
}

/// Passage found by a search.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchHit {
    /// Index of the sentence.
    pub sentence: usize,
    /// Ranking value between 0 and 1.
    pub score: f64,
}

/// Result of a search.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchResult {
    /// Quality of the best match.
    pub coverage: Coverage,
    /// Passages, best first.
    pub hits: Vec<SearchHit>,
    /// Words of the question that appear nowhere in the document.
    pub unknown_words: Vec<String>,
}

/// Knowledge extracted from one document.
#[derive(Debug, Clone)]
pub struct KnowledgeBase {
    pub(crate) language: Language,
    pub(crate) classifier: String,
    pub(crate) sections: Vec<Section>,
    pub(crate) sentences: Vec<Sentence>,
    pub(crate) definitions: Vec<Definition>,
    pub(crate) concepts: Vec<Concept>,
    pub(crate) relations: Vec<Relation>,
    pub(crate) importance: Vec<f64>,
    pub(crate) index: TfIdf,
    pub(crate) vectors: Vec<text_engine::SparseVector>,
    pub(crate) stems: Vec<Vec<String>>,
}

impl KnowledgeBase {
    /// Language used for the analysis.
    pub fn language(&self) -> Language {
        self.language
    }

    /// Method that labelled the sentences.
    pub fn classifier(&self) -> &str {
        &self.classifier
    }

    /// Subject recognised from the titles and sentences of the document. `title`
    /// is the name of the course or of its file; it may be empty.
    pub fn subject(&self, title: &str) -> crate::Recognition {
        let titles = self
            .sections
            .iter()
            .filter_map(|s| s.title.as_ref().map(|t| t.0.as_str()));
        let text: Vec<&str> = titles.chain(self.sentences.iter().map(|s| s.text.as_str())).collect();
        crate::subject::recognize(title, &text.join("\n"), self.language)
    }

    /// Sections in reading order.
    pub fn sections(&self) -> &[Section] {
        &self.sections
    }

    /// Sections covered by a title: itself and everything below it.
    pub fn section_range(&self, section: usize) -> std::ops::Range<usize> {
        let Some(first) = self.sections.get(section) else {
            return 0..0;
        };
        let below = |s: &&Section| first.title.is_some() && s.level > first.level;
        section..section + 1 + self.sections[section + 1..].iter().take_while(below).count()
    }

    /// Sentences in reading order.
    pub fn sentences(&self) -> &[Sentence] {
        &self.sentences
    }

    /// Definitions in reading order.
    pub fn definitions(&self) -> &[Definition] {
        &self.definitions
    }

    /// Concepts, most important first.
    pub fn concepts(&self) -> &[Concept] {
        &self.concepts
    }

    /// Relations in reading order.
    pub fn relations(&self) -> &[Relation] {
        &self.relations
    }

    /// Extractive summary: the most central sentences (TextRank), in reading
    /// order. Returns sentence indexes; nothing is rewritten.
    pub fn summary(&self, section: Option<usize>, max_sentences: usize) -> Vec<usize> {
        let mut candidates: Vec<usize> = (0..self.sentences.len())
            .filter(|i| section.is_none_or(|s| self.sentences[*i].section == s))
            .filter(|i| self.sentences[*i].kind != SentenceKind::Question && self.stems[*i].len() >= 3)
            .collect();
        self.sort_by_importance(&mut candidates);
        // Skip near-duplicates, frequent in courses that repeat themselves.
        let mut picked: Vec<usize> = Vec::new();
        for i in candidates {
            if picked.len() == max_sentences {
                break;
            }
            if picked
                .iter()
                .all(|p| text_engine::cosine(&self.vectors[*p], &self.vectors[i]) < 0.8)
            {
                picked.push(i);
            }
        }
        picked.sort_unstable();
        picked
    }

    /// Stems of the meaningful words of a sentence, in order.
    pub fn stems(&self, sentence: usize) -> &[String] {
        &self.stems[sentence]
    }

    /// How central a sentence is, for ranking only.
    pub fn importance(&self, sentence: usize) -> f64 {
        self.importance[sentence]
    }

    /// Weighted vector of a list of stems, comparable with [`text_engine::cosine`].
    pub fn vector(&self, stems: &[String]) -> text_engine::SparseVector {
        self.index.transform(stems)
    }

    /// Study sheet of a concept.
    pub fn concept_sheet(&self, concept: usize) -> Option<ConceptSheet> {
        let c = self.concepts.get(concept)?;
        let mut mentioned: Vec<usize> = c.mentions.iter().map(|m| m.0).collect();
        mentioned.dedup();
        let definitions: Vec<usize> = c.definitions.iter().map(|d| self.definitions[*d].sentence).collect();
        let (examples, mut key_sentences): (Vec<usize>, Vec<usize>) = mentioned
            .iter()
            .copied()
            .filter(|s| !definitions.contains(s) && self.sentences[*s].kind != SentenceKind::Question)
            .partition(|s| self.sentences[*s].kind == SentenceKind::Example);
        self.sort_by_importance(&mut key_sentences);
        let relations = (0..self.relations.len())
            .filter(|r| self.relations[*r].from == concept || self.relations[*r].to == concept);
        let mut related: Vec<(usize, usize)> = self
            .concepts
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != concept)
            .map(|(i, other)| {
                let mut shared: Vec<usize> = other
                    .mentions
                    .iter()
                    .map(|m| m.0)
                    .filter(|s| mentioned.contains(s))
                    .collect();
                shared.dedup();
                (i, shared.len())
            })
            .filter(|(_, n)| *n > 0)
            .collect();
        related.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        Some(ConceptSheet {
            concept,
            definitions,
            key_sentences,
            examples,
            relations: relations.collect(),
            related,
        })
    }

    fn sort_by_importance(&self, sentences: &mut [usize]) {
        sentences.sort_by(|a, b| self.importance[*b].total_cmp(&self.importance[*a]).then(a.cmp(b)));
    }

    /// Checks that everything presented as extracted is really in the document
    /// at the announced place. The engine runs it on every analysis.
    pub fn verify(&self, document: &Document) -> Result<(), DivError> {
        let check = |text: &str, source: SourceRef| {
            if document.quote(source).as_deref() == Some(text) {
                Ok(())
            } else {
                Err(DivError::Integrity(format!(
                    "\"{text}\" is not on page {} as announced",
                    source.page
                )))
            }
        };
        for s in &self.sentences {
            check(&s.text, s.source)?;
        }
        for d in &self.definitions {
            check(&d.term, d.term_source)?;
        }
        for (title, source) in self.sections.iter().filter_map(|s| s.title.as_ref()) {
            check(title, *source)?;
        }
        for c in &self.concepts {
            for (_, source) in &c.mentions {
                let raw = document.raw(*source).map(clean).unwrap_or_default();
                if concept::key_of(&raw, self.language) != c.key {
                    return Err(DivError::Integrity(format!(
                        "mention \"{raw}\" does not match \"{}\"",
                        c.label
                    )));
                }
            }
        }
        Ok(())
    }
}
