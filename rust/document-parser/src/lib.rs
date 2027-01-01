//! Readers that turn files into [`divcore::Document`].
//!
//! Files come from anywhere, so they are treated as hostile: sizes are bounded,
//! and a panic of the PDF library is contained and reported as an error.

mod accents;
mod decimals;
mod doubt;
mod fonts;
pub mod fractions;
pub mod layout;
mod pdf;
mod structure;
mod text;
pub mod titles;

use divcore::{DivError, Document};
use std::path::Path;

/// Largest accepted file.
pub const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;
/// Largest accepted number of pages.
pub const MAX_PAGES: usize = 2000;

/// Reads a file from local storage.
pub fn parse_file(path: &Path) -> Result<Document, DivError> {
    let io = |e: std::io::Error| DivError::Io(e.to_string());
    if std::fs::metadata(path).map_err(io)?.len() > MAX_FILE_BYTES {
        return Err(DivError::TooLarge { limit: MAX_FILE_BYTES });
    }
    parse_bytes(&std::fs::read(path).map_err(io)?)
}

/// Reads a document held in memory. The format comes from the content, never
/// from a file name.
pub fn parse_bytes(bytes: &[u8]) -> Result<Document, DivError> {
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(DivError::TooLarge { limit: MAX_FILE_BYTES });
    }
    // Some producers write a few bytes before the PDF header.
    let head = &bytes[..bytes.len().min(1024)];
    if let Some(start) = head.windows(5).position(|w| w == b"%PDF-") {
        return pdf::parse(&bytes[start..]);
    }
    text::parse(bytes)
}
