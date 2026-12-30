//! PDF: collects positioned characters; [`crate::layout`] does the rest.

use crate::layout::{build_pages, Glyph, RawPage};
use crate::titles::Bookmark;
use divcore::{DivError, Document, Format};
use pdf_extract::{output_doc_page, MediaBox, OutputDev, OutputError, Transform};
use std::panic::{catch_unwind, AssertUnwindSafe};

// Deeply nested files can exhaust a small stack; Android worker threads have 1 MB.
const STACK_BYTES: usize = 32 * 1024 * 1024;
const MAX_GLYPHS_PER_PAGE: usize = 100_000;

pub(crate) fn parse(bytes: &[u8]) -> Result<Document, DivError> {
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .name("divcore-pdf".into())
            .stack_size(STACK_BYTES)
            .spawn_scoped(scope, || read(bytes))
            .map_err(|e| DivError::Io(e.to_string()))?
            .join()
            .unwrap_or_else(|_| Err(DivError::Malformed("the PDF reader failed".into())))
    })
}

fn read(bytes: &[u8]) -> Result<Document, DivError> {
    let mut pdf = pdf_extract::Document::load_mem(bytes).map_err(|e| {
        let why = e.to_string();
        if why.to_lowercase().contains("password") || why.to_lowercase().contains("decrypt") {
            DivError::PasswordProtected
        } else {
            DivError::Malformed(why)
        }
    })?;
    if pdf.is_encrypted() {
        pdf.decrypt("").map_err(|_| DivError::PasswordProtected)?;
    }
    let ids = pdf.get_pages();
    if ids.is_empty() {
        return Err(DivError::Malformed("no pages".into()));
    }
    if ids.len() > crate::MAX_PAGES {
        return Err(DivError::Malformed(format!("more than {} pages", crate::MAX_PAGES)));
    }
    let mut pages = Vec::with_capacity(ids.len());
    for (number, id) in ids {
        let mut collector = Collector::default();
        let outcome = catch_unwind(AssertUnwindSafe(|| output_doc_page(&pdf, &mut collector, number)));
        let mut page = collector.page;
        page.failure = match outcome {
            Ok(Ok(())) => None,
            Ok(Err(e)) => Some(e.to_string()),
            Err(_) => Some("unsupported content".to_string()),
        };
        page.images =
            catch_unwind(AssertUnwindSafe(|| pdf.get_page_images(id).map_or(0, |i| i.len()))).unwrap_or(0) as u32;
        pages.push(page);
    }
    let bookmarks = bookmarks(&pdf);
    Document::new(Format::Pdf, true, build_pages(pages, &bookmarks))
}

/// Bookmarks of the file, or nothing when it has none or they are damaged.
fn bookmarks(pdf: &pdf_extract::Document) -> Vec<Bookmark> {
    let Ok(Ok(toc)) = catch_unwind(AssertUnwindSafe(|| pdf.get_toc())) else {
        return Vec::new();
    };
    toc.toc
        .into_iter()
        .take(crate::MAX_PAGES)
        .filter_map(|e| {
            Some(Bookmark {
                level: e.level.clamp(1, 6) as u8,
                title: e.title,
                page: e.page.checked_sub(1)?,
            })
        })
        .collect()
}

#[derive(Default)]
struct Collector {
    page: RawPage,
    origin: (f64, f64),
}

impl OutputDev for Collector {
    fn begin_page(&mut self, _: u32, media: &MediaBox, _: Option<(f64, f64, f64, f64)>) -> Result<(), OutputError> {
        self.origin = (media.llx, media.ury);
        self.page.width = media.urx - media.llx;
        self.page.height = media.ury - media.lly;
        Ok(())
    }

    fn end_page(&mut self) -> Result<(), OutputError> {
        Ok(())
    }

    fn output_character(
        &mut self,
        trm: &Transform,
        width: f64,
        _: f64,
        font_size: f64,
        text: &str,
    ) -> Result<(), OutputError> {
        // Horizontal text has no rotation terms and a positive scale.
        if trm.m12.abs() > 0.01 * trm.m11.abs() || trm.m11 <= 0.0 {
            self.page.rotated += 1;
            return Ok(());
        }
        let glyph = Glyph {
            text: text.to_string(),
            x: trm.m31 - self.origin.0,
            y: self.origin.1 - trm.m32,
            width: width * font_size * trm.m11,
            size: font_size * trm.m22.abs(),
        };
        let finite = [glyph.x, glyph.y, glyph.width, glyph.size]
            .iter()
            .all(|v| v.is_finite());
        if finite && glyph.size > 0.5 && self.page.glyphs.len() < MAX_GLYPHS_PER_PAGE {
            self.page.glyphs.push(glyph);
        }
        Ok(())
    }

    fn begin_word(&mut self) -> Result<(), OutputError> {
        Ok(())
    }

    fn end_word(&mut self) -> Result<(), OutputError> {
        Ok(())
    }

    fn end_line(&mut self) -> Result<(), OutputError> {
        Ok(())
    }
}
