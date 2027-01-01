//! Lines whose formulas may be misread.
//!
//! Rebuilding a formula from its pieces succeeds about nine times out of ten, which is
//! not enough to question a learner on it. This module does not read better: it says
//! where the text cannot be trusted. Whatever stands on more than one level is doubtful,
//! as is a sign the file gives no text for. Plain powers such as `x²` are not.

use crate::fractions::Bar;
use crate::layout::{Glyph, Row};

/// Stands for the signs of a formula whose text the file does not give.
pub(crate) const UNREAD: char = '\u{fffd}';

/// Names the signs that the file passes off as spaces.
///
/// Some versions of Word write every sign of a formula as a space. The signs keep their
/// widths, which no row of spaces has: `P = −mg` is a run of wide and narrow "spaces".
pub(crate) fn unnamed(glyphs: &mut Vec<Glyph>) {
    let blank = |g: &Glyph| g.text.chars().all(|c| c == ' ' || c == '\u{a0}');
    let em = |g: &Glyph| g.width / g.size;
    let mut out: Vec<Glyph> = Vec::with_capacity(glyphs.len());
    let mut i = 0;
    while i < glyphs.len() {
        let end = i + glyphs[i..].iter().take_while(|g| blank(g)).count();
        if end == i {
            out.push(glyphs[i].clone());
            i += 1;
            continue;
        }
        let run = &glyphs[i..end];
        // Ordinary spaces stay below 0.4 em; those of a typewriter font are all alike.
        let wide: Vec<&Glyph> = run.iter().filter(|g| em(g) > 0.4).collect();
        let differs = |g: &Glyph| (em(g) - em(wide[0])).abs() > 0.03;
        // A space set off the line on both sides, as a small numerator is.
        let around = [glyphs[..i].last(), glyphs.get(end)];
        let off = |g: &Glyph| {
            around.iter().flatten().count() == 2
                && around
                    .iter()
                    .flatten()
                    .all(|n| (n.y - g.y).abs() > 0.1 * n.size && g.size < 0.85 * n.size)
        };
        let signs = wide.len() > 1 && wide.iter().any(|g| differs(g));
        if !signs && !wide.iter().any(|g| off(g)) {
            out.extend_from_slice(run);
        } else {
            // One mark for each line of the formula.
            let mut lines: Vec<Glyph> = Vec::new();
            for g in wide.into_iter().filter(|g| signs || off(g)) {
                match lines
                    .iter_mut()
                    .find(|l| (l.y - g.y).abs() < 0.3 * g.size && g.x - (l.x + l.width) < 2.0 * g.size)
                {
                    Some(l) => {
                        let end = (l.x + l.width).max(g.x + g.width);
                        l.x = l.x.min(g.x);
                        l.width = end - l.x;
                    }
                    None => lines.push(Glyph {
                        text: UNREAD.to_string(),
                        ..g.clone()
                    }),
                }
            }
            out.extend(run.iter().filter(|g| em(g) <= 0.4 || !(signs || off(g))).cloned());
            out.extend(lines);
        }
        i = end;
    }
    *glyphs = out;
}

/// For each character of a line, whether it makes the line doubtful.
pub(crate) fn signs(row: &[&Glyph], size: f64, baseline: f64) -> Vec<bool> {
    let shifted = |g: &Glyph| g.size < 0.85 * size && (baseline - g.y).abs() > 0.1 * size;
    let letter = |g: &Glyph| g.text.chars().any(char::is_alphabetic);
    let mut out = vec![false; row.len()];
    for (i, g) in row.iter().enumerate() {
        out[i] = g.composed || g.text.chars().any(|c| unread(c, i == 0)) || (g.text.is_empty() && g.width > 0.0);
        if !shifted(g) || (i > 0 && letter(row[i - 1]) && shifted(row[i - 1])) {
            continue;
        }
        // A letter or a minus set higher or lower comes down on the line: "eˣ" is read "ex".
        let run: String = row[i..]
            .iter()
            .take_while(|g| shifted(g) && letter(g))
            .map(|g| g.text.as_str())
            .collect();
        let before = row[..i].iter().rev().find(|g| !g.text.trim().is_empty());
        let before = before.and_then(|g| g.text.chars().next_back());
        // "R₊", "10⁻⁵" and "C^∞", but not the star or the dagger of a note.
        let digit = g.text.chars().all(|c| c.is_ascii_digit());
        let sign = matches!(g.text.as_str(), "−" | "-" | "–" | "+" | "∞" | "×" | "/") || (g.y > baseline && !digit);
        out[i] |= sign || (!run.is_empty() && !(g.y < baseline && is_written_high(&run, before)));
    }
    out
}

/// Pieces of large signs, signs with bounds, and characters the file does not name.
fn unread(c: char, first: bool) -> bool {
    match c {
        '√' | '∑' | '∏' | '∫' | '∬' | '∭' | '∮' | '\u{fffd}' => true,
        '\u{239b}'..='\u{23b3}' => true,
        // Word processors name their bullets this way, at the start of a line.
        '\u{e000}'..='\u{f8ff}' => !first,
        _ => c.is_control() && !c.is_whitespace(),
    }
}

/// "1er", "XXe", "2nd", "Mme", "n°": letters that prose writes high.
fn is_written_high(run: &str, before: Option<char>) -> bool {
    const ENDINGS: [&str; 27] = [
        "er", "ers", "re", "res", "ère", "e", "es", "ème", "èmes", "eme", "nd", "nde", "d", "de", "st", "th", "rd",
        "me", "mes", "lle", "lles", "r", "gr", "TM", "MD", "a", "b",
    ];
    match before {
        Some(c) if c.is_ascii_digit() || c.is_uppercase() => ENDINGS.contains(&run),
        Some('n' | 'N') => ["o", "os"].contains(&run),
        // A call for a note, after a whole word or a stop.
        Some('.' | ',' | ';' | ')' | '»' | '”') | None => run.chars().count() == 1,
        _ => run == "TM",
    }
}

/// Whether a text holds an ordinary word, which a piece of a formula does not.
pub(crate) fn has_word(text: &str) -> bool {
    text.split(|c: char| !c.is_alphabetic()).any(|w| w.chars().count() > 2)
}

/// Lines closer than any text is set: one is the numerator, the power or the bound of the
/// other, and could not be put back in its place.
pub(crate) fn crowded(rows: &mut [Row]) {
    for i in 1..rows.len() {
        for j in i.saturating_sub(3)..i {
            let (a, b) = (&rows[j], &rows[i]);
            let size = a.size.max(b.size);
            let close = a.column == b.column && (b.y - a.y).abs() < 0.9 * size;
            let over = a.x0 < b.x1 + 0.5 * size && b.x0 < a.x1 + 0.5 * size;
            // Scanned books also set two lines of prose too close.
            let prose = |r: &Row| has_word(&r.text) && !r.text.contains(['=', '+', '−', '×', '/', UNREAD]);
            if close && over && !(prose(a) && prose(b)) {
                rows[j].doubt = true;
                rows[i].doubt = true;
            }
        }
    }
}

/// Bars that made neither a fraction nor a root, with a piece of a formula above or below:
/// the fraction is there, but could not be read.
pub(crate) fn unused_bars(rows: &mut [Row], bars: &[Bar]) {
    for bar in bars.iter().filter(|b| b.x1 - b.x0 < 200.0) {
        let near = |r: &Row, from: f64, to: f64| {
            r.x0 < bar.x1 && r.x1 > bar.x0 && (from * r.size..to * r.size).contains(&(r.y - bar.y))
        };
        let above: Vec<usize> = (0..rows.len()).filter(|i| near(&rows[*i], -1.1, 0.0)).collect();
        let below: Vec<usize> = (0..rows.len()).filter(|i| near(&rows[*i], 0.55, 1.5)).collect();
        // A bar just over a few signs, far under the line above: a mean, a vector, "not a".
        let lined = |r: &Row| {
            let drop = (r.y - bar.y) / r.size;
            (0.6..1.1).contains(&drop) && r.x0 <= bar.x0 + 1.0 && r.x1 >= bar.x1 - 1.0 && bar.x1 - bar.x0 < 4.0 * r.size
        };
        let underlined = rows.iter().any(|r| near(r, -0.35, 0.05));
        if !underlined {
            rows.iter_mut().filter(|r| lined(r)).for_each(|r| r.doubt = true);
        }
        let piece = |i: &usize| !has_word(&rows[*i].text);
        if above.is_empty() || below.is_empty() || !above.iter().chain(&below).any(piece) {
            continue;
        }
        // What stands at the level of the bar, on either side: "s² =".
        let level: Vec<usize> = (0..rows.len())
            .filter(|i| {
                let r = &rows[*i];
                let gap = (bar.x0 - r.x1).max(r.x0 - bar.x1);
                (0.0..0.55 * r.size).contains(&(r.y - bar.y)) && gap < 2.0 * r.size
            })
            .collect();
        for i in above.into_iter().chain(below).chain(level) {
            rows[i].doubt = true;
        }
    }
}
