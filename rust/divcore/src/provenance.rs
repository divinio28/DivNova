//! Where every piece of information comes from.

use crate::Span;

/// Exact place in a document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SourceRef {
    /// Page number, starting at 1.
    pub page: u32,
    /// Byte range in the text of that page.
    pub span: Span,
}

/// Non-empty list of places: a deduction without evidence cannot be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evidence(Vec<SourceRef>);

impl Evidence {
    /// Evidence made of one place.
    pub fn one(source: SourceRef) -> Self {
        Self(vec![source])
    }

    /// `None` when `sources` is empty.
    pub fn new(sources: Vec<SourceRef>) -> Option<Self> {
        (!sources.is_empty()).then_some(Self(sources))
    }

    /// The places, at least one.
    pub fn sources(&self) -> &[SourceRef] {
        &self.0
    }
}

/// Status of an information shown to a learner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Provenance {
    /// Written in the document at this place.
    Extracted(SourceRef),
    /// Deduced by DivCore from these passages with this method.
    Inferred {
        /// Stable identifier of the method, such as `relation-cue/v1`.
        method: String,
        /// Passages that support the deduction.
        evidence: Evidence,
    },
    /// Written by DivCore (an exercise, for instance) from these passages.
    Generated {
        /// Stable identifier of the generator.
        method: String,
        /// Passages the generated content relies on.
        evidence: Evidence,
    },
}

impl Provenance {
    /// Places in the document behind this information, at least one.
    pub fn sources(&self) -> &[SourceRef] {
        match self {
            Self::Extracted(source) => std::slice::from_ref(source),
            Self::Inferred { evidence, .. } | Self::Generated { evidence, .. } => evidence.sources(),
        }
    }
}
