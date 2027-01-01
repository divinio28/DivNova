//! PDF: collects positioned characters; [`crate::layout`] does the rest.

use crate::fractions::Bar;
use crate::guard;
use crate::layout::{finish, Draft, Glyph, RawPage};
use crate::limits::Limits;
use crate::titles::Bookmark;
use divcore::{DivError, Document, Format, Watch};
use pdf_extract::content::Content;
use pdf_extract::{output_doc_page, ColorSpace, MediaBox, OutputDev, OutputError, Path, PathOp, Transform};
use std::panic::{catch_unwind, AssertUnwindSafe};

// Deeply nested files can exhaust a small stack; Android worker threads have 1 MB.
const STACK_BYTES: usize = 32 * 1024 * 1024;
/// More than twice the fullest page met in 3,232 real courses (20,754 bytes of text).
const MAX_GLYPHS_PER_PAGE: usize = 50_000;
const MAX_BARS_PER_PAGE: usize = 2_000;
/// Thickest line taken for a bar, in points.
const THICKEST_BAR: f64 = 1.8;

/// How often a long page is asked whether it must stop, in characters or lines drawn.
const CHECK_EVERY: usize = 2_048;

pub(crate) fn parse(bytes: Vec<u8>, limits: &Limits, watch: &Watch) -> Result<Document, DivError> {
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .name("divcore-pdf".into())
            .stack_size(STACK_BYTES)
            .spawn_scoped(scope, || read(bytes, limits, watch))
            .map_err(|e| DivError::Io(e.to_string()))?
            .join()
            .unwrap_or_else(|_| Err(DivError::Malformed("the PDF reader failed".into())))
    })
}

fn read(bytes: Vec<u8>, limits: &Limits, watch: &Watch) -> Result<Document, DivError> {
    let mut pdf = guard::open(bytes, limits, watch)?;
    crate::fonts::repair(&mut pdf);
    let ids = pdf.get_pages();
    if ids.is_empty() {
        return Err(DivError::Malformed("no pages".into()));
    }
    if ids.len() > limits.pages {
        return Err(DivError::TooComplex("pages".into()));
    }
    let mut check = guard::Pages::new(&pdf, limits);
    let mut drafts = Vec::with_capacity(ids.len());
    let (mut text, mut refused) = (0, false);
    for (number, id) in ids {
        watch.check()?;
        let page = if check.fits(id) {
            page(&pdf, number, id, watch)
        } else {
            refused = true;
            RawPage {
                failure: Some("too heavy".into()),
                ..RawPage::default()
            }
        };
        // Characters are turned into lines at once: a page at a time is in memory.
        let draft = Draft::new(page);
        text += draft.text_bytes();
        if text > limits.text_bytes {
            return Err(DivError::TooComplex("text".into()));
        }
        drafts.push(draft);
    }
    watch.check()?;
    let bookmarks = bookmarks(&pdf);
    drop(pdf);
    match Document::new(Format::Pdf, true, finish(drafts, &bookmarks)) {
        // Nothing could be read because it was refused, not because it is empty.
        Err(DivError::NoText) if refused => Err(DivError::TooComplex("memory".into())),
        other => other,
    }
}

fn page(pdf: &pdf_extract::Document, number: u32, id: pdf_extract::ObjectId, watch: &Watch) -> RawPage {
    let mut collector = Collector {
        page: RawPage::default(),
        origin: (0.0, 0.0),
        drawn: 0,
        watch,
    };
    let outcome = catch_unwind(AssertUnwindSafe(|| output_doc_page(pdf, &mut collector, number)));
    let (origin, mut page) = (collector.origin, collector.page);
    let others = catch_unwind(AssertUnwindSafe(|| other_bars(pdf, id))).unwrap_or_default();
    page.bars.extend(others.into_iter().map(|b| Bar {
        x0: b.x0 - origin.0,
        x1: b.x1 - origin.0,
        y: origin.1 - b.y,
    }));
    page.bars.truncate(MAX_BARS_PER_PAGE);
    page.failure = match outcome {
        Ok(Ok(())) => None,
        Ok(Err(e)) => Some(e.to_string()),
        Err(_) => Some("unsupported content".to_string()),
    };
    page.images = catch_unwind(AssertUnwindSafe(|| pdf.get_page_images(id).map_or(0, |i| i.len()))).unwrap_or(0) as u32;
    page
}

/// Bookmarks of the file, or nothing when it has none or they are damaged.
fn bookmarks(pdf: &pdf_extract::Document) -> Vec<Bookmark> {
    if !guard::bookmarks_end(pdf) {
        return Vec::new();
    }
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

/// Lines the library leaves out. Heights go up here.
///
/// Word fills its fraction bars with the even-odd rule (`f*`), which the library skips, as
/// it does shapes filled and stroked at once. Some converters draw each line as a picture
/// of one dot, stretched.
fn other_bars(pdf: &pdf_extract::Document, id: pdf_extract::ObjectId) -> Vec<Bar> {
    let Some(content) = pdf.get_page_content(id).ok().and_then(|c| Content::decode(&c).ok()) else {
        return Vec::new();
    };
    let mut bars = Vec::new();
    // Scale and place only: a turned picture is no fraction bar.
    let mut now = Transform::identity();
    let mut saved = Vec::new();
    let mut boxes: Vec<[f64; 4]> = Vec::new();
    for op in content.operations {
        let n: Vec<f64> = match op.operator.as_str() {
            "cm" | "re" => op
                .operands
                .iter()
                .map(|o| o.as_float().map_or(0.0, f64::from))
                .collect(),
            _ => Vec::new(),
        };
        let flat = now.m12.abs() < 1e-6 && now.m21.abs() < 1e-6;
        let mut add = |[x, y, w, h]: [f64; 4]| {
            let (a, b) = (now.m31 + x * now.m11, now.m31 + (x + w) * now.m11);
            let height = (h * now.m22).abs();
            if flat && height <= THICKEST_BAR && (a - b).abs() > 2.0 * height {
                bars.push(Bar {
                    x0: a.min(b),
                    x1: a.max(b),
                    y: now.m32 + (y + h / 2.0) * now.m22,
                });
            }
        };
        match op.operator.as_str() {
            "re" if n.len() == 4 => boxes.push([n[0], n[1], n[2], n[3]]),
            "f*" | "B" | "B*" | "b" | "b*" => boxes.drain(..).for_each(add),
            "f" | "F" | "S" | "s" | "n" => boxes.clear(),
            "BI" => add([0.0, 0.0, 1.0, 1.0]),
            "q" => saved.push(now),
            "Q" => now = saved.pop().unwrap_or(now),
            "cm" if n.len() == 6 => {
                now = Transform::row_major(n[0], n[1], n[2], n[3], n[4], n[5]).post_transform(&now);
            }
            _ => {}
        }
        if bars.len() >= MAX_BARS_PER_PAGE {
            break;
        }
    }
    bars
}

struct Collector<'a> {
    page: RawPage,
    origin: (f64, f64),
    /// Characters and shapes met so far.
    drawn: usize,
    watch: &'a Watch,
}

impl Collector<'_> {
    /// Ends the page when the whole reading has to stop.
    fn step(&mut self) -> Result<(), OutputError> {
        self.drawn += 1;
        if self.drawn.is_multiple_of(CHECK_EVERY) {
            let stop = |e: DivError| OutputError::IoError(std::io::Error::other(e.to_string()));
            self.watch.check().map_err(stop)?;
        }
        Ok(())
    }

    /// Keeps a shape between two opposite corners when it is a thin horizontal line.
    fn bar(&mut self, ctm: &Transform, a: (f64, f64), b: (f64, f64)) {
        let place = |(x, y): (f64, f64)| (ctm.m11 * x + ctm.m21 * y + ctm.m31, ctm.m12 * x + ctm.m22 * y + ctm.m32);
        let (a, b) = (place(a), place(b));
        let bar = Bar {
            x0: a.0.min(b.0) - self.origin.0,
            x1: a.0.max(b.0) - self.origin.0,
            y: self.origin.1 - (a.1 + b.1) / 2.0,
        };
        let thin = (a.1 - b.1).abs() <= THICKEST_BAR && bar.x1 - bar.x0 > 2.0 * (a.1 - b.1).abs();
        let finite = bar.x0.is_finite() && bar.x1.is_finite() && bar.y.is_finite();
        if thin && finite && self.page.bars.len() < MAX_BARS_PER_PAGE {
            self.page.bars.push(bar);
        }
    }
}

impl OutputDev for Collector<'_> {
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
        self.step()?;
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
            composed: false,
        };
        let finite = [glyph.x, glyph.y, glyph.width, glyph.size]
            .iter()
            .all(|v| v.is_finite());
        if finite && glyph.size > 0.5 && self.page.glyphs.len() < MAX_GLYPHS_PER_PAGE {
            self.page.glyphs.push(glyph);
        }
        Ok(())
    }

    fn stroke(&mut self, ctm: &Transform, _: &ColorSpace, _: &[f64], path: &Path) -> Result<(), OutputError> {
        self.step()?;
        let mut from = None;
        for op in &path.ops {
            match op {
                PathOp::MoveTo(x, y) => from = Some((*x, *y)),
                PathOp::LineTo(x, y) => {
                    if let Some(a) = from.replace((*x, *y)) {
                        self.bar(ctm, a, (*x, *y));
                    }
                }
                PathOp::Rect(x, y, w, h) => self.bar(ctm, (*x, *y), (x + w, y + h)),
                _ => from = None,
            }
        }
        Ok(())
    }

    fn fill(&mut self, ctm: &Transform, _: &ColorSpace, _: &[f64], path: &Path) -> Result<(), OutputError> {
        self.step()?;
        let mut points = Vec::new();
        for op in &path.ops {
            match op {
                PathOp::Rect(x, y, w, h) => self.bar(ctm, (*x, *y), (x + w, y + h)),
                PathOp::MoveTo(x, y) | PathOp::LineTo(x, y) => points.push((*x, *y)),
                // A curve is no bar.
                PathOp::CurveTo(..) => return Ok(()),
                PathOp::Close => {}
            }
        }
        if (4..=5).contains(&points.len()) {
            let low = points
                .iter()
                .fold((f64::MAX, f64::MAX), |m, p| (m.0.min(p.0), m.1.min(p.1)));
            let high = points
                .iter()
                .fold((f64::MIN, f64::MIN), |m, p| (m.0.max(p.0), m.1.max(p.1)));
            self.bar(ctm, low, high);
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
