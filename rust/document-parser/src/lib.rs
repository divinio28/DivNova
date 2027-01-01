//! Readers that turn files into [`divcore::Document`].
//!
//! Files come from anywhere, so they are treated as hostile. What a PDF would take once
//! decompressed is measured before the PDF library sees it, see [`Limits`]; a panic of
//! that library is contained and reported as an error.

mod accents;
mod decimals;
mod doubt;
mod fonts;
pub mod fractions;
mod guard;
pub mod layout;
mod limits;
mod pdf;
mod structure;
mod text;
pub mod titles;

pub use limits::Limits;

use divcore::{DivError, Document, Watch};
use std::path::Path;

/// Largest accepted file.
pub const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;
/// Largest accepted number of pages.
pub const MAX_PAGES: usize = 2000;

/// Reads a file from local storage.
pub fn parse_file(path: &Path) -> Result<Document, DivError> {
    parse_file_with(path, &Limits::default(), &Watch::default())
}

/// Reads a file within some limits. `watch` can stop the reading from another thread.
pub fn parse_file_with(path: &Path, limits: &Limits, watch: &Watch) -> Result<Document, DivError> {
    let io = |e: std::io::Error| DivError::Io(e.to_string());
    if std::fs::metadata(path).map_err(io)?.len() > limits.file_bytes {
        return Err(DivError::TooLarge {
            limit: limits.file_bytes,
        });
    }
    parse_with(std::fs::read(path).map_err(io)?, limits, watch)
}

/// Reads a document held in memory. The format comes from the content, never
/// from a file name.
pub fn parse_bytes(bytes: &[u8]) -> Result<Document, DivError> {
    parse_with(bytes.to_vec(), &Limits::default(), &Watch::default())
}

/// Same as [`parse_bytes`], within some limits. The bytes are released as soon as possible.
pub fn parse_with(mut bytes: Vec<u8>, limits: &Limits, watch: &Watch) -> Result<Document, DivError> {
    if bytes.len() as u64 > limits.file_bytes {
        return Err(DivError::TooLarge {
            limit: limits.file_bytes,
        });
    }
    let watch = watch.limited(limits.time);
    // Some producers write a few bytes before the PDF header.
    let head = &bytes[..bytes.len().min(1024)];
    if let Some(start) = head.windows(5).position(|w| w == b"%PDF-") {
        bytes.drain(..start);
        return pdf::parse(bytes, limits, &watch);
    }
    text::parse(&bytes, limits)
}
