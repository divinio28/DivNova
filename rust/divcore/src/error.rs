//! Errors of the engine.

use std::fmt;

/// Everything that can go wrong, in terms a caller can act on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DivError {
    /// The file is larger than the accepted limit.
    TooLarge {
        /// Accepted limit in bytes.
        limit: u64,
    },
    /// Reading it would take more memory or time than a phone can give. Says which limit.
    TooComplex(String),
    /// The learner stopped the work.
    Cancelled,
    /// Not a format DivCore reads.
    UnsupportedFormat,
    /// The file is damaged or not what it claims to be.
    Malformed(String),
    /// The PDF needs a password.
    PasswordProtected,
    /// The document holds no text at all (for instance a scan without OCR).
    NoText,
    /// The file could not be read.
    Io(String),
    /// A caller passed an invalid value.
    InvalidArgument(String),
    /// A result failed its own provenance check. Always a bug in DivCore or in a
    /// plugged-in model; the result is withheld rather than shown.
    Integrity(String),
}

impl fmt::Display for DivError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge { limit } => write!(f, "file larger than {limit} bytes"),
            Self::TooComplex(what) => write!(f, "document over the limit of {what}"),
            Self::Cancelled => write!(f, "stopped on request"),
            Self::UnsupportedFormat => write!(f, "unsupported format"),
            Self::Malformed(why) => write!(f, "malformed document: {why}"),
            Self::PasswordProtected => write!(f, "password-protected document"),
            Self::NoText => write!(f, "the document contains no text"),
            Self::Io(why) => write!(f, "cannot read the file: {why}"),
            Self::InvalidArgument(why) => write!(f, "invalid argument: {why}"),
            Self::Integrity(why) => write!(f, "provenance check failed: {why}"),
        }
    }
}

impl std::error::Error for DivError {}
