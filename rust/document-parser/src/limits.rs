//! What reading one document may cost.

use std::time::Duration;

/// Limits of one reading. The default ones leave room above every real course measured:
/// see `docs/PDF_LIMITS.md`.
#[derive(Debug, Clone)]
pub struct Limits {
    /// Largest file, in bytes.
    pub file_bytes: u64,
    /// Largest number of pages.
    pub pages: usize,
    /// Largest number of objects of a PDF.
    pub objects: usize,
    /// Largest number of values inside these objects.
    pub values: usize,
    /// Largest table of contents of a PDF file once decompressed, in bytes.
    pub xref_bytes: usize,
    /// Largest decompressed size of all the object containers, in bytes.
    pub container_bytes: usize,
    /// Largest decompressed size of one drawing stream, in bytes.
    pub content_bytes: usize,
    /// Most memory the instructions of a page may take at once, in bytes.
    pub page_memory: usize,
    /// Largest decompressed size of one font file, in bytes.
    pub font_bytes: usize,
    /// Most codes one font may translate into letters.
    pub font_codes: usize,
    /// Deepest drawing inside another.
    pub nesting: usize,
    /// Longest text of a whole document, in bytes.
    pub text_bytes: usize,
    /// Longest reading and analysis.
    pub time: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            file_bytes: crate::MAX_FILE_BYTES,
            pages: crate::MAX_PAGES,
            objects: 400_000,
            values: 2_500_000,
            xref_bytes: 8 << 20,
            container_bytes: 64 << 20,
            content_bytes: 16 << 20,
            page_memory: 384 << 20,
            font_bytes: 16 << 20,
            font_codes: 200_000,
            nesting: 16,
            text_bytes: 6 << 20,
            time: Duration::from_secs(180),
        }
    }
}
