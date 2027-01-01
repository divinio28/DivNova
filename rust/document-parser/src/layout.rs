//! From positioned characters to lines, columns and blocks.
//!
//! Steps: characters → rows → segments (split at wide gaps) → columns (a
//! vertical gutter crossed by nothing) → lines → blocks. All thresholds are
//! relative to the character size, so they do not depend on the page format.

use crate::fractions::{self, Bar};
use crate::structure::{is_contents_entry, is_formula, is_list_item, statement_start, title_form, TitleForm};
use crate::titles::{self, Bookmark};
use divcore::outline::{numbered_title, Series};
use divcore::{BBox, Block, BlockKind, Line, Page, PageIssue, Span};
use std::collections::HashMap;
use text_engine::fold;

/// Character with its position in points, origin at the top left.
#[derive(Debug, Clone, PartialEq)]
pub struct Glyph {
    /// Text of the character (several letters for a ligature).
    pub text: String,
    /// Left edge.
    pub x: f64,
    /// Baseline.
    pub y: f64,
    /// Advance width.
    pub width: f64,
    /// Font size.
    pub size: f64,
    /// The text is a whole fraction or root, put together by [`crate::fractions`].
    pub composed: bool,
}

/// Raw content of a page.
#[derive(Debug, Clone, Default)]
pub struct RawPage {
    /// Page width in points.
    pub width: f64,
    /// Page height in points.
    pub height: f64,
    /// Characters in file order.
    pub glyphs: Vec<Glyph>,
    /// Thin horizontal lines: fraction bars, underlines, borders.
    pub bars: Vec<Bar>,
    /// Number of pictures.
    pub images: u32,
    /// Number of rotated characters left out.
    pub rotated: usize,
    /// Why reading stopped early, if it did.
    pub failure: Option<String>,
}

#[derive(Debug, Clone)]
struct Segment {
    text: String,
    x0: f64,
    x1: f64,
    y: f64,
    size: f64,
    /// Holds a formula that may be misread, see [`crate::doubt`].
    doubt: bool,
}

/// One line after column separation. `cells` > 1 means wide gaps remain in it.
#[derive(Debug, Clone)]
pub(crate) struct Row {
    pub(crate) text: String,
    pub(crate) starts: Vec<f64>,
    pub(crate) x0: f64,
    pub(crate) x1: f64,
    pub(crate) y: f64,
    pub(crate) size: f64,
    pub(crate) column: usize,
    /// Holds a formula that may be misread, see [`crate::doubt`].
    pub(crate) doubt: bool,
}

/// Page whose characters have become lines. Much smaller than [`RawPage`].
pub struct Draft {
    /// What is left of the page: its size, its bars and what was noticed, without characters.
    page: RawPage,
    rows: Vec<Row>,
    multi: bool,
}

impl Draft {
    /// Puts the characters of a page into lines and columns.
    pub fn new(mut page: RawPage) -> Self {
        one_euro(&mut page.glyphs);
        crate::doubt::unnamed(&mut page.glyphs);
        crate::accents::place(&mut page.glyphs);
        let (glyphs, bars) = fractions::join(std::mem::take(&mut page.glyphs), &page.bars);
        page.bars = bars;
        let mut segments = segments(&glyphs);
        // Headers and footers would otherwise be mistaken for column content.
        segments.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x0.total_cmp(&b.x0)));
        let mut rows = Vec::new();
        let mut columns = 0;
        order(segments, 0, &mut columns, &mut rows);
        Self {
            page,
            rows,
            multi: columns > 0,
        }
    }

    /// Length of its text.
    pub fn text_bytes(&self) -> usize {
        self.rows.iter().map(|r| r.text.len()).sum()
    }
}

/// Builds all pages from their characters.
pub fn build_pages(raw: Vec<RawPage>, bookmarks: &[Bookmark]) -> Vec<Page> {
    finish(raw.into_iter().map(Draft::new).collect(), bookmarks)
}

/// Last steps: document-wide statistics (body size, repeated headers) need all the pages
/// together.
pub fn finish(drafts: Vec<Draft>, bookmarks: &[Bookmark]) -> Vec<Page> {
    let mut raw = Vec::with_capacity(drafts.len());
    let mut rows = Vec::with_capacity(drafts.len());
    let mut multi = Vec::with_capacity(drafts.len());
    for draft in drafts {
        raw.push(draft.page);
        rows.push(draft.rows);
        multi.push(draft.multi);
    }
    crate::decimals::close(&mut rows);
    for (rows, page) in rows.iter_mut().zip(&raw) {
        crate::doubt::crowded(rows);
        crate::doubt::unused_bars(rows, &page.bars);
    }
    let body = body_size(&rows);
    let furniture = furniture(&rows, &raw);
    // A footer read between two columns would cut a sentence: it goes last.
    let mut content: Vec<Vec<Row>> = Vec::with_capacity(raw.len());
    let mut kept: Vec<Vec<bool>> = Vec::with_capacity(raw.len());
    for ((page, rows), flags) in raw.iter().zip(rows).zip(furniture) {
        let split = |(row, flag): (Row, bool)| match statement(&row).filter(|_| !flag) {
            Some((title, text)) => vec![(title, false), (text, false)],
            None => vec![(row, flag)],
        };
        let (mut rows, footer): (Vec<_>, Vec<_>) = rows
            .into_iter()
            .zip(flags)
            .flat_map(split)
            .partition(|(r, f)| !*f || r.y < page.height / 2.0);
        rows.extend(footer);
        let (rows, flags): (Vec<Row>, Vec<bool>) = rows.into_iter().unzip();
        content.push(rows);
        kept.push(flags.into_iter().map(|f| !f).collect());
    }
    let tables: Vec<Vec<bool>> = content.iter().map(|rows| table_rows(rows)).collect();
    let prose: Vec<Vec<bool>> = kept
        .iter()
        .zip(&tables)
        .map(|(k, t)| k.iter().zip(t).map(|(k, t)| *k && !*t).collect())
        .collect();
    let levels = titles::find(&content, &prose, body, bookmarks);
    let mut pages: Vec<Page> = raw
        .iter()
        .enumerate()
        .map(|(i, page)| {
            let mut built = blocks(&content[i], page, body, &levels[i], &tables[i], &kept[i]);
            issues(&mut built, page, multi[i]);
            built
        })
        .collect();
    close_level_gaps(&mut pages);
    pages
}

/// A € drawn as two bars over a C is one sign, not two.
fn one_euro(glyphs: &mut Vec<Glyph>) {
    let covers =
        |e: &Glyph, c: &Glyph| c.text == "C" && (e.y - c.y).abs() < 0.3 * c.size && (e.x - c.x).abs() < 0.6 * c.size;
    let mut extra = Vec::new();
    for (i, g) in glyphs.iter().enumerate().filter(|(_, g)| g.text == "€") {
        let around = [i.checked_sub(1), Some(i + 1)];
        extra.extend(
            around
                .into_iter()
                .flatten()
                .filter(|j| glyphs.get(*j).is_some_and(|c| covers(g, c)))
                .take(1),
        );
    }
    for i in extra.into_iter().rev() {
        glyphs.remove(i);
    }
}

/// Cuts "PROBLEME 3 : Un marchand achète…" into its title and its text.
fn statement(row: &Row) -> Option<(Row, Row)> {
    if row.starts.len() > 1 {
        return None;
    }
    let at = statement_start(&row.text, &numbered_title(&row.text)?)?;
    let title = row.text[..at]
        .trim_end_matches(|c: char| c.is_whitespace() || ":-–—.".contains(c))
        .to_string();
    let share = title.chars().count() as f64 / row.text.chars().count() as f64;
    let middle = row.x0 + share * (row.x1 - row.x0);
    let text = row.text[at..].to_string();
    Some((
        Row {
            text: title,
            x1: middle,
            ..row.clone()
        },
        Row {
            text,
            x0: middle,
            starts: vec![middle],
            ..row.clone()
        },
    ))
}

/// Renumbers heading levels so that a document never jumps from 1 to 3.
pub(crate) fn close_level_gaps(pages: &mut [Page]) {
    let mut used = std::collections::BTreeSet::new();
    for block in pages.iter().flat_map(|p| &p.blocks) {
        if let BlockKind::Heading { level } = block.kind {
            used.insert(level);
        }
    }
    for block in pages.iter_mut().flat_map(|p| &mut p.blocks) {
        if let BlockKind::Heading { level } = &mut block.kind {
            *level = used.range(..=*level).count() as u8;
        }
    }
}

fn issues(page: &mut Page, raw: &RawPage, multi: bool) {
    let letters = page.text.chars().filter(|c| c.is_alphanumeric()).count();
    if let Some(why) = &raw.failure {
        page.issues.push(PageIssue::ExtractionFailed(why.clone()));
    } else if letters < 20 && raw.images > 0 {
        page.issues.push(PageIssue::LikelyScanned);
    } else if letters == 0 && raw.rotated == 0 {
        page.issues.push(PageIssue::NoText);
    }
    if multi {
        page.issues.push(PageIssue::MultiColumn);
    }
    if raw.images > 0 {
        page.issues.push(PageIssue::ImagesNotAnalyzed(raw.images));
    }
    if raw.rotated > 0 {
        page.issues.push(PageIssue::RotatedTextSkipped);
    }
}

/// Groups characters by baseline, then cuts each row at wide gaps.
fn segments(glyphs: &[Glyph]) -> Vec<Segment> {
    let mut order: Vec<&Glyph> = glyphs.iter().collect();
    order.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    // The tolerance is strict on purpose: neighbouring columns often have
    // baselines a few points apart and must not be interleaved.
    let mut rows: Vec<Vec<&Glyph>> = Vec::new();
    for g in order {
        match rows.last_mut() {
            Some(row) if (g.y - row[0].y).abs() < 0.12 * g.size.min(row[0].size) => row.push(g),
            _ => rows.push(vec![g]),
        }
    }
    for row in &mut rows {
        row.sort_by(|a, b| a.x.total_cmp(&b.x));
    }
    attach_scripts(rows)
        .into_iter()
        .filter(|r| !r.is_empty())
        .flat_map(cut)
        .collect()
}

/// Text of some characters that belong to one line, written at the given height.
pub(crate) fn line_text(glyphs: &[&Glyph], baseline: f64) -> String {
    let mut row = glyphs.to_vec();
    row.sort_by(|a, b| a.x.total_cmp(&b.x));
    let parts: Vec<String> = cut_at(row, Some(baseline)).into_iter().map(|s| s.text).collect();
    parts.join(" ").trim().to_string()
}

/// Moves exponents and indices to the row of the character they touch.
fn attach_scripts(mut rows: Vec<Vec<&Glyph>>) -> Vec<Vec<&Glyph>> {
    for i in 0..rows.len() {
        let mut runs: Vec<Vec<&Glyph>> = Vec::new();
        for g in std::mem::take(&mut rows[i]) {
            match runs.last_mut() {
                Some(run) if run.last().is_some_and(|p| g.x - (p.x + p.width) < 0.3 * g.size) => run.push(g),
                _ => runs.push(vec![g]),
            }
        }
        for run in runs {
            let first = run[0];
            // Rows are sorted by height, so only a few neighbours can be close enough.
            let near = i.saturating_sub(6)..(i + 7).min(rows.len());
            let host = near.filter(|j| *j != i).find(|j| {
                rows[*j].iter().any(|h| {
                    let gap = first.x - (h.x + h.width);
                    // An exponent that holds a fraction stands higher than a digit.
                    let reach = match run.iter().any(|g| g.composed) {
                        // Above a large bracket, an exponent goes higher still.
                        true if h.text.ends_with([')', ']', '}']) => 2.0,
                        true => 1.1,
                        false => 0.6,
                    };
                    first.size < 0.85 * h.size
                        && (first.y - h.y).abs() < reach * h.size
                        && (-0.15 * h.size..0.3 * h.size).contains(&gap)
                        && !h.text.trim().is_empty()
                })
            });
            rows[host.unwrap_or(i)].extend(run);
        }
    }
    rows
}

/// Characters of a row from left to right.
///
/// Sorting them one by one is wrong when the file declares false widths, which many
/// real files do: two words printed one after the other then overlap, and their letters
/// mix. The file prints a word in order, so whole runs are sorted instead. A run ends
/// at a gap or at a step back; a small step back is only kerning.
fn left_to_right(mut row: Vec<&Glyph>) -> Vec<&Glyph> {
    // They all come from one slice, so their addresses give the order of the file.
    row.sort_by_key(|g| std::ptr::from_ref::<Glyph>(g));
    let kept = without_fake_bold(&row);
    let mut runs: Vec<Vec<&Glyph>> = Vec::new();
    for g in kept {
        let follows = runs.last().and_then(|r| r.last()).is_some_and(|p| {
            let gap = g.x - (p.x + p.width);
            gap < 0.17 * p.size && g.x > p.x - 0.3 * p.size
        });
        match runs.last_mut() {
            Some(run) if follows => run.push(g),
            _ => runs.push(vec![g]),
        }
    }
    runs.sort_by(|a, b| a[0].x.total_cmp(&b[0].x));
    runs.concat()
}

/// Fake bold prints a word twice with a tiny shift: keeps the first one. A single
/// letter that falls on another by chance is no sign of it, so its neighbours in the
/// file must be printed twice too.
fn without_fake_bold<'a>(row: &[&'a Glyph]) -> Vec<&'a Glyph> {
    let mut by_place: Vec<usize> = (0..row.len()).collect();
    by_place.sort_by(|a, b| row[*a].x.total_cmp(&row[*b].x));
    let same_text = |a: Option<usize>, b: Option<usize>| match (a, b) {
        (Some(a), Some(b)) => match (row.get(a), row.get(b)) {
            (Some(a), Some(b)) => a.text == b.text,
            // Both words end with the row.
            (None, None) => true,
            _ => false,
        },
        (None, None) => true,
        _ => false,
    };
    let mut double = vec![false; row.len()];
    for (place, &i) in by_place.iter().enumerate() {
        for &j in by_place[place + 1..].iter().take(4) {
            let (first, second) = (i.min(j), i.max(j));
            let (p, g) = (row[first], row[second]);
            let close = (g.x - p.x).abs() < 0.12 * g.size && g.width > 0.2 * g.size;
            if p.text == g.text && close && !g.text.trim().is_empty() {
                let letter_twice = second == first + 1;
                let after = same_text(Some(first + 1), Some(second + 1));
                let before = same_text(first.checked_sub(1), second.checked_sub(1));
                double[second] |= letter_twice || after || before;
            }
        }
    }
    row.iter().zip(double).filter(|(_, d)| !d).map(|(g, _)| *g).collect()
}

fn cut(row: Vec<&Glyph>) -> Vec<Segment> {
    cut_at(row, None)
}

fn cut_at(row: Vec<&Glyph>, baseline: Option<f64>) -> Vec<Segment> {
    let row = left_to_right(row);
    let size = row.iter().map(|g| g.size).fold(0.0, f64::max);
    let full: Vec<f64> = row.iter().filter(|g| g.size > 0.85 * size).map(|g| g.y).collect();
    let baseline = baseline.unwrap_or_else(|| median(full));
    let word_gap = word_gap(&row, size);
    let mut out: Vec<Segment> = Vec::new();
    let mut space = false;
    // Last place of an exponent that holds a fraction, while it is written.
    let mut raised: Option<usize> = None;
    let doubts = crate::doubt::signs(&row, size, baseline);
    for (i, g) in row.iter().copied().enumerate() {
        if g.text.trim().is_empty() {
            space = true;
            if let Some(s) = out.last_mut().filter(|s| g.x - s.x1 < 0.8 * size) {
                s.doubt |= doubts[i];
            }
            continue;
        }
        // "e" with "−t²/2" above it: brackets show where the exponent ends.
        if raised.is_some_and(|end| i > end) {
            raised = None;
            if let Some(s) = out.last_mut() {
                s.text.push(')');
            }
        }
        let high = |g: &Glyph| g.size < 0.85 * size && (baseline - g.y).abs() > 0.1 * size;
        let opens = raised.is_none() && i > 0 && high(g) && {
            let run = row[i..].iter().take_while(|g| high(g) || g.text.trim().is_empty());
            let (mut last, mut fraction) = (i, false);
            for (k, g) in run.enumerate() {
                if !g.text.trim().is_empty() {
                    last = i + k;
                    fraction |= g.composed;
                }
            }
            raised = fraction.then_some(last);
            fraction
        };
        let text = if raised.is_some() || g.composed {
            let plain: String = g.text.chars().filter(|c| !c.is_control()).collect();
            if opens {
                let sign = if g.y < baseline { '^' } else { '_' };
                format!("{sign}({}", plain.trim_start())
            } else {
                plain
            }
        } else {
            positioned(g, size, baseline)
        };
        let gap = out.last().map_or(0.0, |s| g.x - s.x1);
        match out.last_mut() {
            Some(s) if gap < 0.8 * size => {
                // "0, 92": the thin space that mathematics put after a comma is kept, for
                // [`decimals`] to tell a number from a list.
                let listed = gap > 0.08 * size
                    && s.text.ends_with(',')
                    && g.text.starts_with(|c: char| c.is_ascii_digit())
                    && s.text.chars().rev().nth(1).is_some_and(|c| c.is_ascii_digit());
                if (space || listed || gap > word_gap * size.min(1.3 * g.size)) && !s.text.ends_with(' ') {
                    s.text.push(' ');
                }
                if s.text.ends_with(' ') {
                    s.text.push_str(text.trim_start());
                } else {
                    s.text.push_str(&text);
                }
                s.x1 = s.x1.max(g.x + g.width);
                s.doubt |= doubts[i];
            }
            _ => out.push(Segment {
                text,
                x0: g.x,
                x1: g.x + g.width,
                y: baseline,
                size,
                doubt: doubts[i],
            }),
        }
        space = false;
    }
    if raised.is_some() {
        if let Some(s) = out.last_mut() {
            s.text.push(')');
        }
    }
    for s in &mut out {
        // A struck sign is drawn in two parts: "̸=" is ≠.
        for (two, one) in [
            ("\u{338}=", "≠"),
            ("\u{338}∈", "∉"),
            ("\u{338}⊂", "⊄"),
            ("\u{338}≡", "≢"),
        ] {
            if s.text.contains('\u{338}') {
                s.text = s
                    .text
                    .replace(&two.replace('\u{338}', "\u{338} "), one)
                    .replace(two, one);
            }
        }
    }
    out
}

/// Smallest gap between two words of a line, as a part of the character size.
///
/// A justified line can squeeze its words until their gaps look like those of letters
/// elsewhere. Within one line the two kinds stay apart: a clear step between them is
/// then a better limit than a fixed one.
fn word_gap(row: &[&Glyph], size: f64) -> f64 {
    const USUAL: f64 = 0.17;
    // Above this, a gap says nothing about a squeezed line.
    const WIDE: f64 = 0.25;
    let signs: Vec<&&Glyph> = row.iter().filter(|g| !g.text.trim().is_empty()).collect();
    if signs.len() < 20 {
        return USUAL;
    }
    let mut gaps: Vec<f64> = signs
        .windows(2)
        .map(|w| (w[1].x - w[0].x - w[0].width) / size)
        .filter(|g| (-0.3..0.8).contains(g))
        .collect();
    gaps.sort_by(f64::total_cmp);
    let step = gaps
        .windows(2)
        .filter(|w| w[0] < 0.07 && w[1] > 0.08 && w[1] <= USUAL)
        .find(|w| w[1] - w[0] > 0.05);
    let Some(step) = step else {
        return USUAL;
    };
    let limit = (step[0] + step[1]) / 2.0;
    let words = gaps.iter().filter(|g| **g > limit).count();
    // The whole line is squeezed, not one pair of letters, and words are longer than that.
    let squeezed = gaps.iter().filter(|g| **g > limit && **g <= WIDE).count();
    if squeezed >= 3 && 3 * squeezed > 2 * words && 3 * words < signs.len() {
        limit
    } else {
        USUAL
    }
}

/// Text of a character: ligatures opened, small raised or lowered digits turned
/// into their Unicode form so that `x²` and `H₂O` survive as text.
fn positioned(g: &Glyph, size: f64, baseline: f64) -> String {
    const SUP: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    let shift = baseline - g.y;
    // In the smallest size of a formula, an exponent is no smaller than its base.
    let small = g.size < 0.85 * size || shift > 0.3 * size;
    g.text
        .chars()
        .flat_map(|c| {
            let digit = c.to_digit(10).filter(|_| c.is_ascii_digit() && small);
            let s = match (c, digit) {
                (_, Some(d)) if shift > 0.15 * size => SUP[d as usize].to_string(),
                (_, Some(d)) if shift < -0.05 * size => char::from_u32(0x2080 + d).unwrap_or(c).to_string(),
                ('ﬁ', _) => "fi".into(),
                ('ﬂ', _) => "fl".into(),
                ('ﬀ', _) => "ff".into(),
                ('ﬃ', _) => "ffi".into(),
                ('ﬄ', _) => "ffl".into(),
                ('\u{a0}' | '\u{202f}', _) => " ".into(),
                (c, _) if c.is_control() => String::new(),
                (c, _) => c.to_string(),
            };
            s.chars().collect::<Vec<_>>()
        })
        .collect()
}

/// One row from the segments that share a baseline.
fn join(mut segments: Vec<Segment>, column: usize) -> Row {
    segments.sort_by(|a, b| a.x0.total_cmp(&b.x0));
    let first = &segments[0];
    let mut row = Row {
        text: first.text.trim_end().to_string(),
        starts: vec![first.x0],
        x0: first.x0,
        x1: first.x1,
        y: first.y,
        size: first.size,
        column,
        // Pieces that touch at different heights: an index whose size the file hides.
        doubt: segments.iter().any(|s| s.doubt)
            || segments.windows(2).any(|w| {
                let touch = w[1].x0 - w[0].x1 < 0.8 * w[1].size;
                let uneven = (w[1].y - w[0].y).abs() > 0.06 * w[1].size;
                // Scanned books set whole words unevenly.
                touch && uneven && !(crate::doubt::has_word(&w[0].text) && crate::doubt::has_word(&w[1].text))
            }),
    };
    for s in &segments[1..] {
        // A bullet or a number is far from its text without being a table cell.
        let marker = row.starts.len() == 1 && row.text.chars().count() <= 3;
        row.text.push(if marker { ' ' } else { '\t' });
        if !marker {
            row.starts.push(s.x0);
        }
        row.text.push_str(s.text.trim_end());
        row.x1 = row.x1.max(s.x1);
        row.size = row.size.max(s.size);
    }
    row
}

/// Reading order: recursively splits at a vertical gutter, reading full-width
/// segments between column groups in their place.
fn order(segments: Vec<Segment>, depth: usize, columns: &mut usize, out: &mut Vec<Row>) {
    let Some(gutter) = (depth < 3).then(|| find_gutter(&segments)).flatten() else {
        let column = *columns;
        let mut rows: Vec<Vec<Segment>> = Vec::new();
        for s in segments {
            match rows.last_mut() {
                Some(row) if (row[0].y - s.y).abs() < 0.3 * s.size => row.push(s),
                _ => rows.push(vec![s]),
            }
        }
        let rows = rows.into_iter().map(|row| join(row, column));
        out.extend(rows);
        return;
    };
    let (mut left, mut right) = (Vec::new(), Vec::new());
    let flush = |left: &mut Vec<Segment>, right: &mut Vec<Segment>, columns: &mut usize, out: &mut Vec<Row>| {
        for side in [std::mem::take(left), std::mem::take(right)] {
            if !side.is_empty() {
                *columns += 1;
                order(side, depth + 1, columns, out);
            }
        }
    };
    for s in segments {
        if s.x0 < gutter && s.x1 > gutter {
            flush(&mut left, &mut right, columns, out);
            *columns += 1;
            order(vec![s], 3, columns, out);
        } else if s.x1 <= gutter {
            left.push(s);
        } else {
            right.push(s);
        }
    }
    flush(&mut left, &mut right, columns, out);
}

/// Position of a gutter between two columns of prose. Tables also have gutters;
/// what tells them apart is that their cells are short.
fn find_gutter(segments: &[Segment]) -> Option<f64> {
    let x0 = segments.iter().map(|s| s.x0).fold(f64::MAX, f64::min);
    let x1 = segments.iter().map(|s| s.x1).fold(f64::MIN, f64::max);
    let mut candidates: Vec<f64> = segments.iter().map(|s| s.x0 - 1.0).collect();
    candidates.sort_by(f64::total_cmp);
    candidates.dedup_by(|a, b| (*a - *b).abs() < 2.0);
    let prose = |side: &[&Segment]| {
        let words: usize = side.iter().map(|s| s.text.split_whitespace().count()).sum();
        side.len() >= 4 && words >= side.len() * 7 / 2
    };
    candidates
        .into_iter()
        .filter(|x| (0.2..0.8).contains(&((x - x0) / (x1 - x0))))
        .filter_map(|x| {
            let left: Vec<&Segment> = segments.iter().filter(|s| s.x1 <= x).collect();
            let right: Vec<&Segment> = segments.iter().filter(|s| s.x0 >= x).collect();
            let crossing = segments.len() - left.len() - right.len();
            let bounds = |v: &[&Segment]| (v.first().map_or(0.0, |s| s.y), v.last().map_or(0.0, |s| s.y));
            let (l, r) = (bounds(&left), bounds(&right));
            let side_by_side = l.0 < r.1 && r.0 < l.1;
            // Columns share a left edge; scattered text does not.
            let aligned = right.iter().filter(|s| s.x0 - x < 3.0 * s.size).count() * 10 >= right.len() * 6;
            let ok = prose(&left) && prose(&right) && side_by_side && aligned && crossing * 4 <= segments.len();
            ok.then_some((crossing, x))
        })
        .min_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)))
        .map(|(_, x)| x)
}

fn median(mut values: Vec<f64>) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}

/// Size used by most characters.
fn body_size(rows: &[Vec<Row>]) -> f64 {
    let mut weight: HashMap<i64, usize> = HashMap::new();
    for r in rows.iter().flatten() {
        *weight.entry((r.size * 2.0).round() as i64).or_default() += r.text.chars().count();
    }
    weight
        .into_iter()
        .max_by_key(|(size, n)| (*n, -size))
        .map_or(10.0, |(size, _)| size as f64 / 2.0)
}

/// Lines repeated at the top or bottom of several pages, and lone page numbers.
fn furniture(rows: &[Vec<Row>], raw: &[RawPage]) -> Vec<Vec<bool>> {
    let edge = |r: &Row, p: &RawPage| r.y < 0.12 * p.height || r.y > 0.86 * p.height;
    // Same text, page numbers aside, at the same height.
    let masked = |text: &str, counts: bool, y: f64| {
        let digits_out: String = fold(text)
            .chars()
            .map(|c| if c.is_ascii_digit() && !counts { '#' } else { c })
            .collect();
        (digits_out, (y / 6.0).round() as i64)
    };
    let key = |r: &Row| {
        // "Page 3" repeats from page to page; "PROBLEME 3" does not, it counts.
        let counts = matches!(title_form(&r.text), Some(TitleForm::Numbered(t)) if matches!(t.series, Series::Word(_)));
        masked(&r.text, counts, r.y)
    };
    let mut seen: HashMap<(String, i64), usize> = HashMap::new();
    for (page, raw) in rows.iter().zip(raw) {
        for r in page.iter().filter(|r| edge(r, raw)) {
            *seen.entry(key(r)).or_default() += 1;
        }
    }
    // A running footer often names the chapter, which changes, beside the title of the
    // course, which does not: one part that comes back is enough, on the outermost line.
    let part = |text: &str, y: f64| {
        let long = text.chars().filter(|c| c.is_alphabetic()).count() >= 8;
        let (mut mask, y) = masked(text.trim(), false, y);
        // "Page 9" and "Page 10" are the same part.
        while mask.contains("##") {
            mask = mask.replace("##", "#");
        }
        long.then_some((mask, y))
    };
    let outermost =
        |page: &[Row], r: &Row| page.iter().all(|o| o.y <= r.y + 2.0) || page.iter().all(|o| o.y >= r.y - 2.0);
    let mut parts: HashMap<(String, i64), usize> = HashMap::new();
    for (page, raw) in rows.iter().zip(raw) {
        for r in page.iter().filter(|r| edge(r, raw) && outermost(page, r)) {
            for cell in r.text.split('\t').filter_map(|c| part(c, r.y)) {
                *parts.entry(cell).or_default() += 1;
            }
        }
    }
    let often = (rows.len() / 10).max(5);
    let runs = |r: &Row| {
        r.text.contains('\t')
            && r.text
                .split('\t')
                .filter_map(|c| part(c, r.y))
                .any(|k| parts.get(&k).is_some_and(|n| *n >= often))
    };
    let number = |r: &Row| {
        let core = r.text.trim_matches(|c: char| !c.is_alphanumeric());
        core.len() <= 4 && core.bytes().all(|b| b.is_ascii_digit()) && !core.is_empty()
    };
    rows.iter()
        .zip(raw)
        .map(|(page, raw)| {
            let top = page.iter().map(|r| r.y).fold(f64::MAX, f64::min);
            let bottom = page.iter().map(|r| r.y).fold(f64::MIN, f64::max);
            let alone = |r: &Row| number(r) && (r.y <= top || r.y >= bottom) && r.starts.len() == 1;
            page.iter()
                .map(|r| alone(r) || (edge(r, raw) && (seen[&key(r)] >= 3 || (outermost(page, r) && runs(r)))))
                .collect()
        })
        .collect()
}

fn blocks(rows: &[Row], raw: &RawPage, body: f64, levels: &[Option<u8>], table: &[bool], kept: &[bool]) -> Page {
    let mut page = Page::default();
    // Usual distance between lines of the same paragraph on this page.
    let spacing = median(
        rows.windows(2)
            .filter(|w| w[0].column == w[1].column && w[1].y > w[0].y && w[1].y - w[0].y < 2.2 * body)
            .map(|w| w[1].y - w[0].y)
            .collect(),
    )
    .max(body * 1.1);
    let mut left: HashMap<usize, f64> = HashMap::new();
    let mut right: HashMap<usize, f64> = HashMap::new();
    for r in rows {
        left.entry(r.column).and_modify(|x| *x = x.min(r.x0)).or_insert(r.x0);
        right.entry(r.column).and_modify(|x| *x = x.max(r.x1)).or_insert(r.x1);
    }
    let mut previous: Option<(usize, BlockKind)> = None;
    for (i, r) in rows.iter().enumerate() {
        let text = if table[i] {
            r.text.clone()
        } else {
            r.text.replace('\t', " ")
        };
        let kind = if !kept[i] {
            BlockKind::Furniture
        } else if table[i] {
            BlockKind::TableCandidate
        } else if is_contents_entry(&text) || (levels[i].is_some() && titles::is_contents_title(&text)) {
            BlockKind::ContentsEntry
        } else if let Some(level) = levels[i] {
            BlockKind::Heading { level }
        } else if is_formula(&text) {
            BlockKind::FormulaCandidate
        } else if is_list_item(&text) {
            BlockKind::ListItem
        } else {
            BlockKind::Paragraph
        };
        let continues = previous.is_some_and(|(p, last)| {
            let before = &rows[p];
            let gap = r.y - before.y;
            let near = before.column == r.column && gap > 0.0 && gap < spacing * 1.35 * (r.size / body).max(1.0);
            let same_size = (before.size - r.size).abs() < 0.08 * r.size;
            // A column change in the middle of a sentence keeps the paragraph open.
            let flows = before.column != r.column && same_size && !before.text.ends_with(['.', '!', '?', ':', ';']);
            let short_end =
                before.text.ends_with(['.', '!', '?', ':']) && before.x1 < right[&before.column] - 4.0 * r.size;
            let indented = r.x0 > left[&r.column] + 0.8 * r.size && before.x0 < left[&r.column] + 0.4 * r.size;
            match (last, kind) {
                (BlockKind::Heading { level: a }, BlockKind::Heading { level: b }) => {
                    // A long title goes on; two titles of a series do not merge.
                    a == b
                        && ((near && same_size) || titles::announces(&before.text))
                        && !matches!(title_form(&text), Some(TitleForm::Numbered(_)))
                }
                (BlockKind::TableCandidate, BlockKind::TableCandidate) => before.column == r.column,
                (BlockKind::Paragraph, BlockKind::Paragraph) => (near && same_size && !short_end && !indented) || flows,
                (BlockKind::ListItem, BlockKind::Paragraph) => near && same_size && r.x0 > before.x0 + 1.0,
                _ => false,
            }
        });
        if !page.text.is_empty() {
            page.text.push_str(if continues { "\n" } else { "\n\n" });
        }
        let start = page.text.len();
        page.text.push_str(&text);
        let span = Span::new(start, page.text.len());
        if r.doubt && start < page.text.len() {
            page.doubtful.push(span);
        }
        let fraction = |v: f64, total: f64| {
            if total > 0.0 {
                (v / total).clamp(0.0, 1.0) as f32
            } else {
                0.0
            }
        };
        page.lines.push(Line {
            span,
            bbox: Some(BBox {
                x0: fraction(r.x0, raw.width),
                y0: fraction(r.y - 0.8 * r.size, raw.height),
                x1: fraction(r.x1, raw.width),
                y1: fraction(r.y + 0.25 * r.size, raw.height),
            }),
        });
        match page.blocks.last_mut().filter(|_| continues) {
            Some(block) => {
                block.span.end = span.end;
                previous = Some((i, block.kind));
            }
            None => {
                page.blocks.push(Block { kind, span });
                previous = Some((i, kind));
            }
        }
    }
    page
}

/// Rows that belong to at least three consecutive rows sharing cell positions.
fn table_rows(rows: &[Row]) -> Vec<bool> {
    let linked = |a: &Row, b: &Row| {
        let shared = b
            .starts
            .iter()
            .skip(1)
            .filter(|x| a.starts.iter().skip(1).any(|y| (*x - y).abs() < 1.5 * b.size))
            .count();
        a.column == b.column && shared >= 1 && shared * 2 >= a.starts.len().max(b.starts.len()) - 1
    };
    let mut table = vec![false; rows.len()];
    let mut start = 0;
    for i in 1..=rows.len() {
        if i == rows.len() || !linked(&rows[i - 1], &rows[i]) {
            if i - start >= 3 {
                table[start..i].fill(true);
            }
            start = i;
        }
    }
    table
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes a string with a fixed-width font of 0.5 em.
    fn write(page: &mut RawPage, x: f64, y: f64, size: f64, text: &str) {
        for (i, c) in text.chars().enumerate() {
            page.glyphs.push(Glyph {
                text: c.to_string(),
                x: x + i as f64 * 0.5 * size,
                y,
                width: 0.5 * size,
                size,
                composed: false,
            });
        }
    }

    fn sheet() -> RawPage {
        RawPage {
            width: 600.0,
            height: 800.0,
            ..RawPage::default()
        }
    }

    #[test]
    fn exponents_and_indices_become_unicode() {
        let mut p = sheet();
        write(&mut p, 50.0, 100.0, 10.0, "H");
        write(&mut p, 55.0, 102.0, 7.0, "2");
        write(&mut p, 58.5, 100.0, 10.0, "O x");
        write(&mut p, 73.5, 96.0, 7.0, "2");
        assert_eq!(build_pages(vec![p], &[])[0].text, "H₂O x²");
    }

    /// Gaps measured on a real course, in parts of the character size: 0.16 to 0.19.
    #[test]
    fn words_of_a_squeezed_line_stay_apart() {
        let words = ["alors", "que", "la", "longueur", "est", "le", "rayon", "du", "cercle"];
        let mut p = sheet();
        let mut x = 50.0;
        for (word, gap) in words.iter().zip([1.7, 1.9, 1.6, 1.7, 1.9, 1.6, 1.8, 1.7, 0.0]) {
            write(&mut p, x, 100.0, 10.0, word);
            x += 5.0 * word.len() as f64 + gap;
        }
        assert_eq!(build_pages(vec![p], &[])[0].text, words.join(" "));
    }

    /// Same as [`write`], but the file declares widths `factor` times too large or small.
    fn write_with_false_widths(page: &mut RawPage, x: f64, size: f64, text: &str, factor: f64) {
        let mut at = x;
        for c in text.chars() {
            page.glyphs.push(Glyph {
                text: c.to_string(),
                x: at,
                y: 100.0,
                width: 0.5 * size * factor,
                size,
                composed: false,
            });
            at += 0.5 * size * factor;
        }
    }

    #[test]
    fn words_that_overlap_because_of_false_widths_do_not_mix() {
        // Each word is placed right, but its letters are spread too far.
        let mut p = sheet();
        write_with_false_widths(&mut p, 50.0, 10.0, "Remember:", 2.0);
        write_with_false_widths(&mut p, 96.0, 10.0, " Article 13", 2.0);
        assert_eq!(build_pages(vec![p], &[])[0].text, "Remember: Article 13");
        // The two r fall on the same place, and both are kept.
        let mut p = sheet();
        write_with_false_widths(&mut p, 50.0, 10.0, "Remember", 2.0);
        write_with_false_widths(&mut p, 109.5, 10.0, " Protect", 2.0);
        assert_eq!(build_pages(vec![p], &[])[0].text, "Remember Protect");
        // Letters too close together, and a kerning that steps back over one of them.
        let mut p = sheet();
        write_with_false_widths(&mut p, 50.0, 10.0, "cour", 0.2);
        write_with_false_widths(&mut p, 52.5, 10.0, "ant", 0.2);
        assert_eq!(build_pages(vec![p], &[])[0].text, "courant");
    }

    #[test]
    fn a_word_printed_after_the_line_around_it_finds_its_place() {
        let mut p = sheet();
        write(&mut p, 50.0, 100.0, 10.0, "The");
        write(&mut p, 95.0, 100.0, 10.0, "lives");
        write(&mut p, 70.0, 100.0, 10.0, "cell");
        // Fake bold: the same word again, a hair further.
        write(&mut p, 70.3, 100.0, 10.0, "cell");
        assert_eq!(build_pages(vec![p], &[])[0].text, "The cell lives");
    }

    #[test]
    fn columns_are_read_one_after_the_other() {
        let mut p = sheet();
        write(
            &mut p,
            50.0,
            80.0,
            10.0,
            "Une introduction qui occupe toute la largeur de la page du cours de biologie ici.",
        );
        for i in 0..5 {
            write(
                &mut p,
                50.0,
                110.0 + 12.0 * i as f64,
                10.0,
                &format!("gauche ligne {i} du texte"),
            );
            write(
                &mut p,
                320.0,
                110.0 + 12.0 * i as f64,
                10.0,
                &format!("droite ligne {i} du texte"),
            );
        }
        let page = &build_pages(vec![p], &[])[0];
        assert!(page.issues.contains(&PageIssue::MultiColumn));
        let at = |s: &str| page.text.find(s).unwrap();
        assert!(at("introduction") < at("gauche ligne 0"));
        assert!(at("gauche ligne 4") < at("droite ligne 0"));
    }

    #[test]
    fn tables_keep_rows_and_are_not_columns() {
        let mut p = sheet();
        for (i, (a, b)) in [
            ("Organe", "Fonction"),
            ("Coeur", "Pompe"),
            ("Rein", "Filtre"),
            ("Foie", "Stocke"),
        ]
        .iter()
        .enumerate()
        {
            write(&mut p, 50.0, 100.0 + 14.0 * i as f64, 10.0, a);
            write(&mut p, 300.0, 100.0 + 14.0 * i as f64, 10.0, b);
        }
        let page = &build_pages(vec![p], &[])[0];
        assert_eq!(page.text, "Organe\tFonction\nCoeur\tPompe\nRein\tFiltre\nFoie\tStocke");
        assert_eq!(page.blocks.len(), 1);
        assert_eq!(page.blocks[0].kind, BlockKind::TableCandidate);
    }

    /// The chapter changes, the title of the course and its year do not.
    #[test]
    fn a_footer_that_names_the_chapter_is_furniture() {
        let chapters = ["Les nombres", "Les fractions", "Les angles"];
        let pages: Vec<RawPage> = (1..=12)
            .map(|n| {
                let mut p = sheet();
                write(&mut p, 50.0, 200.0, 10.0, &format!("En {} le roi abdique.", 1800 + n));
                let (left, right) = (format!("{n} - Cours complet (2022-2023)"), chapters[n / 5]);
                write(&mut p, 50.0, 780.0, 9.0, &left);
                write(&mut p, 350.0, 780.0, 9.0, right);
                p
            })
            .collect();
        for page in build_pages(pages, &[]) {
            let kinds: Vec<BlockKind> = page.blocks.iter().map(|b| b.kind).collect();
            assert_eq!(kinds, [BlockKind::Paragraph, BlockKind::Furniture], "{:?}", page.blocks);
        }
    }

    #[test]
    fn repeated_headers_and_page_numbers_are_furniture() {
        let pages: Vec<RawPage> = (1..=3)
            .map(|n| {
                let mut p = sheet();
                write(&mut p, 50.0, 30.0, 9.0, "Cours de SVT");
                write(&mut p, 50.0, 200.0, 10.0, &format!("Contenu propre a la page {n}."));
                write(&mut p, 300.0, 780.0, 9.0, &n.to_string());
                p
            })
            .collect();
        for page in build_pages(pages, &[]) {
            let kinds: Vec<BlockKind> = page.blocks.iter().map(|b| b.kind).collect();
            assert_eq!(
                kinds,
                [BlockKind::Furniture, BlockKind::Paragraph, BlockKind::Furniture]
            );
        }
    }

    #[test]
    fn scans_and_blank_pages_are_reported() {
        let scan = RawPage { images: 1, ..sheet() };
        let pages = build_pages(vec![scan, sheet()], &[]);
        assert!(pages[0].issues.contains(&PageIssue::LikelyScanned));
        assert_eq!(pages[1].issues, [PageIssue::NoText]);
    }
}
