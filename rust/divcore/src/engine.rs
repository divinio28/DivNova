//! Analysis pipeline.

use crate::knowledge::{concept, definition, relation};
use crate::model::{run_checked, RuleClassifier, SentenceClassifier};
use crate::{BlockKind, Definition, DivError, Document, KnowledgeBase, Language, Section, Sentence, SourceRef, Watch};
use std::sync::Arc;
use text_engine::{detect_language, split_sentences, stem, textrank, TfIdf, TokenKind};

/// Analyses documents. Holds a classifier and no document state, so one engine
/// can be shared between threads.
#[derive(Clone)]
pub struct Engine {
    classifier: Arc<dyn SentenceClassifier>,
}

impl Default for Engine {
    fn default() -> Self {
        Self {
            classifier: Arc::new(RuleClassifier),
        }
    }
}

impl Engine {
    /// Engine using another sentence classifier, such as a neural one.
    pub fn with_classifier(classifier: Arc<dyn SentenceClassifier>) -> Self {
        Self { classifier }
    }

    /// Builds the knowledge base of a document. The language is detected unless
    /// given; text too short to tell is treated as French, the main language of
    /// the project.
    pub fn analyze(&self, document: &Document, language: Option<Language>) -> Result<KnowledgeBase, DivError> {
        self.analyze_with(document, language, &Watch::default())
    }

    /// Same as [`Self::analyze`], stopped between two steps when `watch` says so.
    pub fn analyze_with(
        &self,
        document: &Document,
        language: Option<Language>,
        watch: &Watch,
    ) -> Result<KnowledgeBase, DivError> {
        let language = language.or_else(|| detect(document)).unwrap_or(Language::French);
        let (sections, mut sentences) = segment(document);
        let raws: Vec<&str> = sentences
            .iter()
            .map(|s| {
                document
                    .raw(s.source)
                    .ok_or_else(|| DivError::Integrity("sentence outside its page".into()))
            })
            .collect::<Result<_, _>>()?;

        watch.check()?;
        let texts: Vec<&str> = sentences.iter().map(|s| s.text.as_str()).collect();
        let labels = run_checked(self.classifier.as_ref(), &texts, language)?;
        for (sentence, label) in sentences.iter_mut().zip(labels) {
            sentence.kind = label.kind;
            sentence.confidence = label.confidence;
        }

        watch.check()?;
        let definitions: Vec<Definition> = raws
            .iter()
            .enumerate()
            .filter_map(|(i, raw)| {
                let span = definition::find(raw, language)?;
                let source = sentences[i].source;
                let term_source = SourceRef {
                    page: source.page,
                    span: span.shift(source.span.start),
                };
                Some(Definition {
                    term: document.quote(term_source)?,
                    term_source,
                    sentence: i,
                })
            })
            .collect();

        let analyzed: Vec<concept::Analyzed> = raws.iter().map(|r| concept::analyze(r, language)).collect();
        watch.check()?;
        // Numbers are searchable but are not concepts.
        let stems: Vec<Vec<String>> = analyzed
            .iter()
            .map(|a| {
                a.tokens
                    .iter()
                    .zip(&a.stems)
                    .filter_map(|(t, s)| {
                        s.clone()
                            .or_else(|| (t.kind == TokenKind::Number).then(|| stem(&t.folded, language)))
                    })
                    .collect()
            })
            .collect();
        watch.check()?;
        let concepts = concept::extract(&sentences, &raws, &analyzed, &sections, &definitions, language, watch)?;
        watch.check()?;
        let relations = relation::extract(&sentences, &analyzed, &concepts, language);
        watch.check()?;
        let index = TfIdf::fit(&stems);
        let vectors: Vec<_> = stems.iter().map(|s| index.transform(s)).collect();
        watch.check()?;
        // Centrality says what the text keeps coming back to. For a learner a
        // definition matters more, an illustration less.
        let importance: Vec<f64> = textrank(&vectors)
            .into_iter()
            .zip(&sentences)
            .map(|(score, s)| match s.kind {
                crate::SentenceKind::Definition => score * 1.5,
                crate::SentenceKind::Example => score * 0.6,
                _ => score,
            })
            .collect();

        watch.check()?;
        let knowledge = KnowledgeBase {
            language,
            classifier: self.classifier.info().method(),
            sections,
            sentences,
            definitions,
            concepts,
            relations,
            importance,
            index,
            vectors,
            stems,
        };
        knowledge.verify(document)?;
        Ok(knowledge)
    }
}

fn detect(document: &Document) -> Option<Language> {
    let mut sample = String::new();
    for page in document.pages() {
        sample.push_str(&page.text);
        sample.push('\n');
        if sample.len() > 40_000 {
            break;
        }
    }
    detect_language(&sample)
}

/// Sections and sentences in reading order. Formulas, tables and page furniture
/// are not prose and stay out of the language analysis.
fn segment(document: &Document) -> (Vec<Section>, Vec<Sentence>) {
    let mut sections: Vec<Section> = Vec::new();
    let mut sentences = Vec::new();
    for (index, page) in document.pages().iter().enumerate() {
        let number = index as u32 + 1;
        for block in &page.blocks {
            let source = SourceRef {
                page: number,
                span: block.span,
            };
            match block.kind {
                BlockKind::Heading { level } => {
                    if let Some(title) = document.quote(source) {
                        sections.push(Section {
                            title: Some((title, source)),
                            level,
                            page: number,
                            missing_before: Vec::new(),
                        });
                    }
                }
                BlockKind::Paragraph | BlockKind::ListItem => {
                    if sections.is_empty() {
                        sections.push(Section {
                            title: None,
                            level: 0,
                            page: number,
                            missing_before: Vec::new(),
                        });
                    }
                    let Some(text) = document.raw(source) else { continue };
                    for span in split_sentences(text) {
                        let source = SourceRef {
                            page: number,
                            span: span.shift(block.span.start),
                        };
                        sentences.push(Sentence {
                            text: document.quote(source).unwrap_or_default(),
                            source,
                            section: sections.len() - 1,
                            kind: crate::SentenceKind::Statement,
                            confidence: None,
                            doubtful: document.is_doubtful(source),
                        });
                    }
                }
                BlockKind::FormulaCandidate
                | BlockKind::TableCandidate
                | BlockKind::ContentsEntry
                | BlockKind::Furniture => {}
            }
        }
    }
    let plan: Vec<(u8, Option<&str>)> = sections
        .iter()
        .map(|s| (s.level, s.title.as_ref().map(|t| t.0.as_str())))
        .collect();
    let missing = crate::outline::missing_numbers(&plan);
    for (section, missing) in sections.iter_mut().zip(missing) {
        section.missing_before = missing;
    }
    (sections, sentences)
}
