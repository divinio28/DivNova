//! Parsed document: the only input of the engine.
//!
//! The text of a page is stored once. Blocks, lines and every later result only
//! point into it, which is what makes citations verifiable. New content kinds
//! (OCR text, table cells, formulas) are added as [`BlockKind`] values.

use crate::{DivError, SourceRef, Span};
use text_engine::clean;

/// File format of the source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// PDF with a text layer.
    Pdf,
    /// Plain text.
    Text,
}

/// Rectangle as fractions of the page (0 to 1), origin at the top left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BBox {
    /// Left.
    pub x0: f32,
    /// Top.
    pub y0: f32,
    /// Right.
    pub x1: f32,
    /// Bottom.
    pub y1: f32,
}

/// One printed line, used to highlight a passage on the page image.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    /// Range in the page text.
    pub span: Span,
    /// Position on the page, when the format has one.
    pub bbox: Option<BBox>,
}

/// Nature of a block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockKind {
    /// Title; level 1 is the highest.
    Heading {
        /// Depth, from 1.
        level: u8,
    },
    /// Running text.
    Paragraph,
    /// Item of a list.
    ListItem,
    /// Looks like a formula. Kept as is: the layout of fractions and roots may
    /// be lost, so nothing may be computed from it without a check.
    FormulaCandidate,
    /// Rows of aligned cells separated by tabs. Cell detection is approximate.
    TableCandidate,
    /// Line of a printed table of contents ("Chapitre 1 ........ 5"): not a title, not prose.
    ContentsEntry,
    /// Running header, footer or page number: ignored by the analysis.
    Furniture,
}

/// Block of a page.
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    /// Nature.
    pub kind: BlockKind,
    /// Range in the page text.
    pub span: Span,
}

/// Something the reader should know about how a page was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PageIssue {
    /// No text and at least one image: probably a scan, needs OCR.
    LikelyScanned,
    /// Blank page.
    NoText,
    /// Several columns were detected and read one after the other.
    MultiColumn,
    /// Pictures exist but their content is not analysed.
    ImagesNotAnalyzed(u32),
    /// Rotated text was left out.
    RotatedTextSkipped,
    /// The page could not be read.
    ExtractionFailed(String),
}

/// One page.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Page {
    /// Text in reading order.
    pub text: String,
    /// Printed lines, in text order.
    pub lines: Vec<Line>,
    /// Blocks, in text order, never overlapping.
    pub blocks: Vec<Block>,
    /// Reading problems.
    pub issues: Vec<PageIssue>,
}

/// Parsed document whose internal references have been checked.
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    format: Format,
    paginated: bool,
    pages: Vec<Page>,
}

impl Document {
    /// Checks every range and builds the document. `paginated` is false when the
    /// source has no real pages, in which case page numbers must not be shown.
    pub fn new(format: Format, paginated: bool, pages: Vec<Page>) -> Result<Self, DivError> {
        for (i, page) in pages.iter().enumerate() {
            let bad = |what: &str| DivError::Integrity(format!("page {}: invalid {what} range", i + 1));
            let mut previous = 0;
            for block in &page.blocks {
                if block.span.start < previous || block.span.slice(&page.text).is_none() {
                    return Err(bad("block"));
                }
                previous = block.span.end;
            }
            if page.lines.iter().any(|l| l.span.slice(&page.text).is_none()) {
                return Err(bad("line"));
            }
        }
        if !pages.iter().any(|p| p.text.chars().any(char::is_alphanumeric)) {
            return Err(DivError::NoText);
        }
        Ok(Self {
            format,
            paginated,
            pages,
        })
    }

    /// Source format.
    pub fn format(&self) -> Format {
        self.format
    }

    /// Whether page numbers are those of the source.
    pub fn is_paginated(&self) -> bool {
        self.paginated
    }

    /// All pages; index 0 is page 1.
    pub fn pages(&self) -> &[Page] {
        &self.pages
    }

    /// Page by number, starting at 1.
    pub fn page(&self, number: u32) -> Option<&Page> {
        self.pages.get((number as usize).checked_sub(1)?)
    }

    /// Exact characters at a place.
    pub fn raw(&self, source: SourceRef) -> Option<&str> {
        source.span.slice(&self.page(source.page)?.text)
    }

    /// Readable quotation of a place, see [`text_engine::clean`].
    pub fn quote(&self, source: SourceRef) -> Option<String> {
        self.raw(source).map(clean)
    }

    /// Rectangles of the lines touched by a place, for highlighting.
    pub fn regions(&self, source: SourceRef) -> Vec<BBox> {
        self.page(source.page)
            .into_iter()
            .flat_map(|p| &p.lines)
            .filter(|l| l.span.overlaps(source.span))
            .filter_map(|l| l.bbox)
            .collect()
    }
}
