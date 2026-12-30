//! Language-level algorithms used by DivCore: normalisation, tokenisation,
//! sentence segmentation, stemming, TF-IDF, cosine similarity and TextRank.
//!
//! Every position handed out by this crate is a byte range into the text that
//! was passed in, so callers can always go back to the original characters.

pub mod lang;
pub mod normalize;
pub mod sentence;
pub mod stem;
pub mod textrank;
pub mod token;
pub mod vector;

pub use lang::{detect_language, is_stopword, Language};
pub use normalize::{clean, fold};
pub use sentence::split_sentences;
pub use stem::stem;
pub use textrank::textrank;
pub use token::{content_stems, tokenize, Token, TokenKind};
pub use vector::{cosine, SparseVector, TfIdf};

/// Half-open byte range `[start, end)` into a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Span {
    /// First byte.
    pub start: usize,
    /// One past the last byte.
    pub end: usize,
}

impl Span {
    /// Builds a span; `start` must not exceed `end`.
    pub fn new(start: usize, end: usize) -> Self {
        debug_assert!(start <= end);
        Self { start, end }
    }

    /// Text covered by the span, or `None` when it does not fit `text`.
    pub fn slice(self, text: &str) -> Option<&str> {
        text.get(self.start..self.end)
    }

    /// Same span moved right by `offset` bytes.
    pub fn shift(self, offset: usize) -> Self {
        Self::new(self.start + offset, self.end + offset)
    }

    /// Whether the two spans share at least one byte.
    pub fn overlaps(self, other: Self) -> bool {
        self.start < other.end && other.start < self.end
    }
}
