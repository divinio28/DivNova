//! Extension point for models, including a future small neural network.
//!
//! A model labels sentences. It never writes text and never produces a source
//! reference, so whatever it gets wrong, quotations stay exact. The engine
//! checks its output before using it.

use crate::{DivError, Language, SentenceKind};
use text_engine::{fold, tokenize};

/// Identity of a model, stored with each label it gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelInfo {
    /// Stable name.
    pub id: String,
    /// Version of the rules or of the weights.
    pub version: String,
}

impl ModelInfo {
    /// `id/version`.
    pub fn method(&self) -> String {
        format!("{}/{}", self.id, self.version)
    }
}

/// Label of a sentence.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Classification {
    /// Pedagogical role.
    pub kind: SentenceKind,
    /// Probability between 0 and 1. `None` for methods that have none: rules must
    /// not invent a confidence.
    pub confidence: Option<f32>,
}

/// Gives a pedagogical role to sentences.
pub trait SentenceClassifier: Send + Sync {
    /// Identity of the model.
    fn info(&self) -> ModelInfo;

    /// Labels a batch, one result per sentence in the same order. Batches let a
    /// neural implementation share matrix operations.
    fn classify(&self, sentences: &[&str], language: Language) -> Result<Vec<Classification>, DivError>;
}

/// Runs a classifier and refuses output that breaks the contract.
pub(crate) fn run_checked(
    model: &dyn SentenceClassifier,
    sentences: &[&str],
    language: Language,
) -> Result<Vec<Classification>, DivError> {
    let labels = model.classify(sentences, language)?;
    let valid = labels
        .iter()
        .all(|l| l.confidence.is_none_or(|c| (0.0..=1.0).contains(&c)));
    if labels.len() != sentences.len() || !valid {
        return Err(DivError::Integrity(format!(
            "model {} broke its contract",
            model.info().method()
        )));
    }
    Ok(labels)
}

/// Default classifier: cue words, no training, no confidence.
#[derive(Debug, Default, Clone, Copy)]
pub struct RuleClassifier;

const CUES: &[(SentenceKind, &[&str], &[&str])] = &[
    (
        SentenceKind::Example,
        &[
            "par exemple",
            "exemple :",
            "ex :",
            "tel que",
            "tels que",
            "telle que",
            "telles que",
            "comme par exemple",
        ],
        &["for example", "for instance", "such as", "example :", "e . g"],
    ),
    (
        SentenceKind::Rule,
        &[
            "il faut",
            "doit",
            "doivent",
            "ne jamais",
            "toujours",
            "obligatoirement",
            "interdit",
        ],
        &["must", "should", "never", "always", "has to", "have to"],
    ),
    (
        SentenceKind::Causal,
        &[
            "parce qu' ",
            "parce que",
            "car",
            "donc",
            "grace a",
            "en raison de",
            "provoque",
            "provoquent",
            "entraine",
            "entrainent",
            "a cause de",
            "c' est pourquoi",
            "par consequent",
        ],
        &[
            "because",
            "therefore",
            "causes",
            "leads to",
            "lead to",
            "due to",
            "as a result",
            "thus",
        ],
    ),
];

impl SentenceClassifier for RuleClassifier {
    fn info(&self) -> ModelInfo {
        ModelInfo {
            id: "rules".into(),
            version: "v1".into(),
        }
    }

    fn classify(&self, sentences: &[&str], language: Language) -> Result<Vec<Classification>, DivError> {
        let label = |sentence: &&str| {
            let kind = if sentence.trim_end().ends_with('?') {
                SentenceKind::Question
            } else if crate::knowledge::definition::find(sentence, language).is_some() {
                SentenceKind::Definition
            } else {
                let words: Vec<String> = tokenize(sentence).into_iter().map(|t| t.folded).collect();
                let padded = format!(" {} ", words.join(" "));
                CUES.iter()
                    .find(|(_, fr, en)| {
                        let list = if language == Language::French { fr } else { en };
                        list.iter()
                            .any(|cue| padded.contains(&format!(" {} ", fold(cue.trim()))))
                    })
                    .map_or(SentenceKind::Statement, |(kind, _, _)| *kind)
            };
            Classification { kind, confidence: None }
        };
        Ok(sentences.iter().map(label).collect())
    }
}
