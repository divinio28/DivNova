//! Puts stacked fractions back into their sentence: `3` over a bar over `4` becomes `3/4`.
//!
//! A fraction is nothing special in a PDF: some characters, a thin line, other characters.
//! Underlined words, tables and sums written in columns look much the same, so a line is a
//! fraction bar only when what is above and below is as wide as it, and stops with it.

use crate::layout::{line_text, Glyph};

/// A thin horizontal line, in points from the top left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bar {
    /// Left end.
    pub x0: f64,
    /// Right end.
    pub x1: f64,
    /// Height on the page.
    pub y: f64,
}

/// Longest fraction read, in characters, above or below the bar.
const MOST_SIGNS: usize = 120;

/// Replaces every stacked fraction by one sign holding its text. The second value holds
/// the bars that made neither a fraction nor a root.
pub(crate) fn join(mut glyphs: Vec<Glyph>, bars: &[Bar]) -> (Vec<Glyph>, Vec<Bar>) {
    let bars = candidates(bars);
    // Before, for the sums inside a fraction; after, for the brackets around one.
    settle(&mut glyphs, true);
    if bars.is_empty() || glyphs.is_empty() {
        return (glyphs, bars);
    }
    let mut left = Vec::new();
    let mut glyphs: Vec<Option<Glyph>> = glyphs.into_iter().map(Some).collect();
    // Small bars first: a fraction can be inside another one.
    for bar in &bars {
        if let Some(found) = root(&glyphs, *bar, &bars) {
            replace(&mut glyphs, found);
            continue;
        }
        let Some(found) = read(&glyphs, *bar, &bars) else {
            left.push(*bar);
            continue;
        };
        replace(&mut glyphs, found);
    }
    let mut glyphs: Vec<Glyph> = glyphs.into_iter().flatten().collect();
    settle(&mut glyphs, false);
    (glyphs, left)
}

fn replace(glyphs: &mut [Option<Glyph>], found: Found) {
    for i in &found.used {
        glyphs[*i] = None;
    }
    glyphs[found.used[0]] = Some(found.glyph);
}

/// A root: its sign, then a bar over what it covers.
fn root(glyphs: &[Option<Glyph>], bar: Bar, bars: &[Bar]) -> Option<Found> {
    let (place, sign) = glyphs.iter().enumerate().find_map(|(i, g)| {
        let g = g.as_ref().filter(|g| !g.composed && g.text.contains('√'))?;
        let fits = |b: &Bar| {
            let joined = (b.x0 - (g.x + g.width)).abs() < 0.25 * g.size;
            joined && (-1.7 * g.size..0.35 * g.size).contains(&(b.y - g.y))
        };
        // The bar of a fraction on the line above can start at the same place.
        let closer = |b: &Bar| fits(b) && (b.y - g.y).abs() < (bar.y - g.y).abs();
        (fits(&bar) && !bars.iter().any(closer)).then_some((i, g))
    })?;
    let under = |g: &Glyph| {
        let middle = g.x + g.width / 2.0;
        middle > bar.x0 && middle < bar.x1 + 0.1 * g.size && is_written(g)
    };
    let reach = |g: &Glyph| (0.45 * g.size..2.6 * g.size).contains(&(g.y - bar.y));
    let inside = || glyphs.iter().enumerate().filter_map(|(i, g)| Some((i, g.as_ref()?)));
    // The first line under the bar, with its powers; the next one may be larger.
    let first = inside()
        .filter(|(_, g)| under(g) && reach(g))
        .min_by(|a, b| a.1.y.total_cmp(&b.1.y))
        .map(|(_, g)| g.y + 0.9 * g.size)?;
    let reach = |g: &Glyph| reach(g) && g.y < first;
    let size = inside()
        .filter(|(_, g)| under(g) && reach(g))
        .map(|(_, g)| g.size)
        .fold(0.0, f64::max);
    let baseline = inside()
        .filter(|(_, g)| under(g) && reach(g) && g.size > 0.85 * size)
        .map(|(_, g)| g.y)
        .min_by(f64::total_cmp)?;
    let in_line = |g: &Glyph| (baseline - 0.8 * size..=baseline + 0.35 * size).contains(&g.y) && g.y > bar.y;
    let places: Vec<usize> = inside()
        .filter(|(_, g)| under(g) && in_line(g))
        .map(|(i, _)| i)
        .collect();
    if places.is_empty() || places.len() > MOST_SIGNS {
        return None;
    }
    let chosen: Vec<&Glyph> = places.iter().filter_map(|i| glyphs[*i].as_ref()).collect();
    let text = line_text(&chosen, baseline);
    let simple = is_number(&text) || text.chars().count() == 1 || enclosed(&text);
    let (x, mut used) = (sign.x, places);
    used.push(place);
    used.sort_unstable();
    Some(Found {
        used,
        glyph: Glyph {
            text: if simple {
                format!("√{text}")
            } else {
                format!("√({text})")
            },
            x,
            y: baseline,
            width: bar.x1 - x,
            size,
            composed: true,
        },
    })
}

/// Large brackets, sums and integrals hang from their top: puts them on their line.
fn settle(glyphs: &mut Vec<Glyph>, sums_only: bool) {
    const OPEN: [char; 15] = [
        '(', '[', '{', '⌊', '⌈', '∑', '∏', '∫', '∮', '⋃', '⋂', '√', '|', '∣', '∥',
    ];
    const CLOSE: [char; 8] = [')', ']', '}', '⌋', '⌉', '|', '∣', '∥'];
    let one = |g: &Glyph| (!g.composed).then(|| g.text.chars().next()).flatten();
    let large = |g: &Glyph| one(g).is_some_and(|c| OPEN.contains(&c) || CLOSE.contains(&c));
    let sum = |g: &Glyph| one(g).is_some_and(|c| "∑∏∫∮⋃⋂".contains(c));
    let level = |a: &Glyph, b: &Glyph| (a.y - b.y).abs() < 0.12 * a.size;
    let mut moves: Vec<(usize, f64)> = Vec::new();
    for (i, g) in glyphs
        .iter()
        .enumerate()
        .filter(|(_, g)| if sums_only { sum(g) } else { large(g) })
    {
        let others = || {
            glyphs
                .iter()
                .enumerate()
                .filter(move |(j, h)| *j != i && is_written(h))
                .map(|(_, h)| h)
        };
        let gap = |h: &Glyph| (h.x - (g.x + g.width)).max(g.x - (h.x + h.width));
        // Already on a line of text.
        if others().any(|h| !large(h) && level(g, h) && gap(h) < 4.0 * g.size && h.size > 0.85 * g.size) {
            continue;
        }
        let below =
            |h: &&Glyph| (0.35 * g.size..2.3 * g.size).contains(&(h.y - g.y)) && h.size > 0.85 * g.size && !large(h);
        // The next line of text is also below: the closest counts, in both directions.
        let away = |h: &Glyph| gap(h).max(0.0) + (h.y - g.y);
        let opens = one(g).is_some_and(|c| OPEN.contains(&c));
        let closes = one(g).is_some_and(|c| CLOSE.contains(&c));
        let right = others()
            .filter(below)
            .filter(|h| h.x > g.x && gap(h) < 3.5 * g.size)
            .min_by(|a, b| away(a).total_cmp(&away(b)));
        let left = others()
            .filter(below)
            .filter(|h| h.x < g.x && gap(h) < 1.5 * g.size)
            .min_by(|a, b| away(a).total_cmp(&away(b)));
        let host = match (opens, closes) {
            (true, false) => right.or(left),
            (false, true) => left.or(right),
            _ => left.or(right),
        };
        if let Some(h) = host {
            moves.push((i, h.y));
        }
    }
    for (i, y) in &moves {
        glyphs[*i].y = *y;
    }
    // A tall bracket is made of pieces set one above the other: one is enough.
    let mut extra: Vec<usize> = Vec::new();
    for (n, (i, _)) in moves.iter().enumerate() {
        let twin = moves[..n].iter().any(|(j, _)| {
            let (a, b) = (&glyphs[*i], &glyphs[*j]);
            a.text == b.text && level(a, b) && (a.x - b.x).abs() < 0.1 * a.size
        });
        if twin {
            extra.push(*i);
        }
    }
    extra.sort_unstable();
    for i in extra.into_iter().rev() {
        glyphs.remove(i);
    }
}

/// Neither a blank nor a piece of a horizontal brace.
fn is_written(g: &Glyph) -> bool {
    let brace = |c: char| matches!(c, '\u{fe30}'..='\u{fe4f}' | '⏞' | '⏟' | '⏜' | '⏝');
    !g.text.trim().is_empty() && !g.text.chars().all(brace)
}

/// Bars that stand alone, the shortest first.
fn candidates(bars: &[Bar]) -> Vec<Bar> {
    let mut bars: Vec<Bar> = bars.iter().copied().filter(|b| b.x1 - b.x0 > 1.5).collect();
    bars.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x0.total_cmp(&b.x0)));
    // The same line is sometimes drawn twice.
    bars.dedup_by(|b, a| (a.y - b.y).abs() < 0.8 && (a.x0 - b.x0).abs() < 0.8 && (a.x1 - b.x1).abs() < 0.8);
    // Lines that touch end to end are the border of a table.
    let touches =
        |a: &Bar, b: &Bar| (a.y - b.y).abs() < 0.8 && ((a.x1 - b.x0).abs() < 0.8 || (b.x1 - a.x0).abs() < 0.8);
    let alone: Vec<Bar> = bars
        .iter()
        .enumerate()
        .filter(|(i, a)| {
            let near = bars[..*i].iter().rev().take_while(|b| a.y - b.y < 0.8);
            let after = bars[i + 1..].iter().take_while(|b| b.y - a.y < 0.8);
            !near.chain(after).any(|b| touches(a, b))
        })
        .map(|(_, b)| *b)
        .collect();
    let mut alone = alone;
    alone.sort_by(|a, b| (a.x1 - a.x0).total_cmp(&(b.x1 - b.x0)));
    alone
}

struct Found {
    /// Places of the characters replaced, in file order.
    used: Vec<usize>,
    glyph: Glyph,
}

/// Characters of one side of the bar.
struct Side {
    places: Vec<usize>,
    x0: f64,
    x1: f64,
    size: f64,
    text: String,
}

fn read(glyphs: &[Option<Glyph>], bar: Bar, bars: &[Bar]) -> Option<Found> {
    let above = side(glyphs, bar, bars, true)?;
    let below = side(glyphs, bar, bars, false)?;
    let size = above.size.max(below.size);
    if above.size.min(below.size) < 0.6 * size {
        return None;
    }
    // The bar is as wide as the wider side, and both are centred on it.
    let wider = (above.x1 - above.x0).max(below.x1 - below.x0);
    let width = bar.x1 - bar.x0;
    if width < 0.8 * wider || width > wider + 0.9 * size {
        return None;
    }
    let middle = (bar.x0 + bar.x1) / 2.0;
    let centred = |s: &Side| ((s.x0 + s.x1) / 2.0 - middle).abs() < 0.22 * size + 0.02 * width;
    if !centred(&above) || !centred(&below) {
        return None;
    }
    let mut used: Vec<usize> = above.places.iter().chain(&below.places).copied().collect();
    used.sort_unstable();
    // The sentence goes on at the level of the bar: a quarter of a character below it.
    let host = glyphs
        .iter()
        .enumerate()
        .filter(|(i, _)| used.binary_search(i).is_err())
        .filter_map(|(_, g)| g.as_ref())
        .filter(|g| !g.text.trim().is_empty() && g.size > 0.95 * size)
        .filter(|g| (0.05 * g.size..0.55 * g.size).contains(&(g.y - bar.y)))
        .map(|g| ((bar.x0 - (g.x + g.width)).max(g.x - bar.x1).max(0.0), g))
        // A small fraction belongs to the line of larger signs, even a little further.
        .filter(|(gap, g)| *gap < if g.size > 1.2 * size { 8.0 } else { 3.0 } * g.size)
        .min_by(|a, b| {
            let small = |g: &Glyph| g.size <= 1.2 * size;
            small(a.1).cmp(&small(b.1)).then(a.0.total_cmp(&b.0))
        })
        .map(|(_, g)| g);
    let (y, size) = host.map_or((bar.y + 0.25 * size, size), |g| (g.y, g.size));
    let beside = |left: bool| {
        glyphs.iter().enumerate().any(|(i, g)| {
            let Some(g) = g.as_ref().filter(|_| used.binary_search(&i).is_err()) else {
                return false;
            };
            let gap = if left { bar.x0 - (g.x + g.width) } else { g.x - bar.x1 };
            (g.y - y).abs() < 0.12 * size
                && (-0.1 * size..0.5 * size).contains(&gap)
                && g.text.chars().any(char::is_alphanumeric)
        })
    };
    // "2 3/4" must not become "23/4".
    let text = format!(
        "{}{}/{}{}",
        if beside(true) { " " } else { "" },
        numerator(&above.text),
        denominator(&below.text),
        if beside(false) { " " } else { "" }
    );
    Some(Found {
        used,
        glyph: Glyph {
            text,
            x: bar.x0,
            y,
            width,
            size,
            composed: true,
        },
    })
}

/// The line of characters just above or just below the bar, with its exponents.
fn side(glyphs: &[Option<Glyph>], bar: Bar, bars: &[Bar], up: bool) -> Option<Side> {
    let over = |g: &Glyph, bar: &Bar| {
        let middle = g.x + g.width / 2.0;
        middle > bar.x0 - 0.1 * g.size && middle < bar.x1 + 0.1 * g.size
    };
    let within = |g: &Glyph| over(g, &bar);
    // A large bracket hangs from the level of the numerator without belonging to it.
    let bracket = |g: &Glyph| !g.composed && g.text.chars().all(|c| "()[]{}⌊⌋⌈⌉|∣∥∑∏∫∮".contains(c));
    // Two fractions side by side: the characters next door have a bar of their own.
    let next_door = |g: &Glyph| {
        bars.iter()
            .any(|b| *b != bar && (b.y - bar.y).abs() < 0.8 && over(g, b))
    };
    // Distance from the bar to the baseline.
    let far = |g: &Glyph| if up { bar.y - g.y } else { g.y - bar.y };
    // Under its bar, a root covers a whole sum.
    let tall = |g: &Glyph| g.composed && g.text.starts_with("√(");
    let reach = |g: &Glyph| {
        let (least, most) = match (up, g.composed) {
            (true, false) => (-0.05, 1.0),
            (true, true) => (-0.05, 1.6),
            (false, false) => (0.55, 1.3),
            (false, true) => (0.55, if tall(g) { 2.4 } else { 1.8 }),
        };
        (least * g.size..most * g.size).contains(&far(g))
    };
    let near = || {
        let all = glyphs.iter().flatten();
        all.filter(|g| is_written(g) && within(g) && reach(g) && !bracket(g))
    };
    // The closest line counts: the one after it may be the sentence above or below.
    let closest = near().map(far).min_by(f64::total_cmp)?;
    let line = || near().filter(|g| far(g) <= closest + 0.5 * g.size);
    let size = line().map(|g| g.size).fold(0.0, f64::max);
    let baseline = line()
        .filter(|g| g.size > 0.85 * size)
        .min_by(|a, b| far(a).total_cmp(&far(b)))?
        .y;
    let in_line = |g: &Glyph| (baseline - 0.7 * size..=baseline + 0.35 * size).contains(&g.y);
    // Tall bars and brackets start from their top, or are made of pieces.
    let hanging = |g: &Glyph| {
        let free = if up { g.y < bar.y } else { g.y > bar.y - 0.1 * size };
        let upright = !g.composed && matches!(g.text.as_str(), "|" | "∣" | "∥");
        upright && within(g) && free && (baseline - 1.6 * size..=baseline + 0.8 * size).contains(&g.y)
    };
    let mut places = Vec::new();
    let mut chosen: Vec<Glyph> = Vec::new();
    let (mut x0, mut x1) = (f64::MAX, f64::MIN);
    for (i, g) in glyphs.iter().enumerate() {
        let Some(g) = g.as_ref().filter(|g| is_written(g) || g.text.trim().is_empty()) else {
            continue;
        };
        let level = (g.y - baseline).abs() < 0.05 * size;
        if hanging(g) && !level {
            places.push(i);
            let twin = |c: &Glyph| c.text == g.text && (c.x - g.x).abs() < 0.1 * size;
            if !chosen.iter().any(twin) {
                (x0, x1) = (x0.min(g.x), x1.max(g.x + g.width));
                chosen.push(Glyph {
                    y: baseline,
                    ..g.clone()
                });
            }
        } else if !in_line(g) {
            continue;
        } else if within(g) {
            let crossed = if up {
                g.y > bar.y + 0.05 * size
            } else {
                g.y - 0.5 * g.size < bar.y
            };
            if !crossed {
                places.push(i);
                chosen.push(g.clone());
                if !g.text.trim().is_empty() {
                    (x0, x1) = (x0.min(g.x), x1.max(g.x + g.width));
                }
            }
        } else if level && !g.text.trim().is_empty() && !next_door(g) && !bracket(g) {
            // The line goes on past the end of the bar: underlined text, or a cell.
            let gap = (bar.x0 - (g.x + g.width)).max(g.x - bar.x1);
            if gap < 0.3 * size {
                return None;
            }
        }
    }
    if chosen.is_empty() || places.len() > MOST_SIGNS || x0 > x1 {
        return None;
    }
    let chosen: Vec<&Glyph> = chosen.iter().collect();
    if in_columns(&chosen, size) {
        return None;
    }
    let text = line_text(&chosen, baseline);
    // Some files declare false widths, so two words in a row need a clear end.
    let is_word = |w: &str| w.chars().filter(|c| c.is_alphabetic()).count() > 1;
    let parts: Vec<&str> = text.split_whitespace().collect();
    if parts.windows(2).any(|w| is_word(w[0]) && is_word(w[1])) {
        let goes_on = glyphs.iter().flatten().any(|g| {
            let gap = (bar.x0 - (g.x + g.width)).max(g.x - bar.x1);
            is_written(g) && !within(g) && (g.y - baseline).abs() < 0.05 * size && gap < 1.2 * size
        });
        if goes_on {
            return None;
        }
    }
    is_side(&text).then_some(Side {
        places,
        x0,
        x1,
        size,
        text,
    })
}

/// Digits set wide apart belong to a sum written in columns.
fn in_columns(glyphs: &[&Glyph], size: f64) -> bool {
    let mut digits: Vec<&&Glyph> = glyphs.iter().filter(|g| !g.text.trim().is_empty()).collect();
    digits.sort_by(|a, b| a.x.total_cmp(&b.x));
    let only_digits = digits
        .iter()
        .all(|g| g.text.chars().all(|c| c.is_ascii_digit() || ",.+-−×".contains(c)));
    let wide = digits
        .windows(2)
        .filter(|w| w[1].x - (w[0].x + w[0].width) > 0.3 * size)
        .count();
    only_digits
        && digits.len() > 1
        && 2 * wide >= digits.len() - 1
        && digits.iter().filter(|g| !g.text.contains(['+', '-', '−', '×'])).count() > 1
        && digits.iter().all(|g| !g.text.contains(['+', '×']))
}

/// Brackets are needed around a sum above the bar, and around a product below it:
/// `1/2πRC` would read as half of πRC.
fn numerator(text: &str) -> String {
    let product = |t: &str| {
        let mut previous = ' ';
        t.chars().all(|c| {
            // A minus sign that opens the text belongs to the number.
            let sign = matches!(c, '-' | '−' | '–') && previous == ' ';
            previous = c;
            sign || !"+-−–±∓/÷<>≤≥,;:".contains(c)
        })
    };
    if is_number(text) || enclosed(text) || (product(text) && text.split_whitespace().count() <= 2) {
        text.to_string()
    } else {
        format!("({text})")
    }
}

fn denominator(text: &str) -> String {
    // A prime, an index or an exponent changes nothing: x₁², y′.
    let mark =
        |c: &char| !matches!(c, '′' | '\'' | '’' | '*' | '\u{2217}' | '²' | '³' | '¹' | '⁰' | '⁴'..='⁹' | '₀'..='₉');
    let letters: String = text.chars().filter(mark).collect();
    let one = letters.chars().count() == 1;
    // "dt" is one thing, like the word "total".
    let differential = letters.chars().count() == 2 && letters.starts_with(['d', '∂']);
    let word = letters.chars().count() > 3 && letters.chars().all(|c| c.is_lowercase() && c.is_alphabetic());
    if is_number(text) || enclosed(text) || one || differential || word {
        text.to_string()
    } else {
        format!("({text})")
    }
}

fn is_number(text: &str) -> bool {
    text.chars().all(|c| c.is_ascii_digit() || matches!(c, ' ' | ',' | '.'))
}

/// The first bracket closes at the very end.
fn enclosed(text: &str) -> bool {
    let mut depth = 0;
    let last = text.chars().count().saturating_sub(1);
    text.starts_with('(')
        && text.chars().enumerate().all(|(i, c)| {
            depth += i32::from(c == '(') - i32::from(c == ')');
            depth > 0 || i == last
        })
        && depth == 0
}

/// A relation or a numbered step is never one side of a fraction: it is a cell, or the
/// conditions written around the arrow of a reaction.
fn is_side(text: &str) -> bool {
    let step = text.trim_start_matches('(').chars().take(2).collect::<Vec<_>>();
    let numbered = matches!(step[..], [d, ')'] if d.is_ascii_digit());
    // "Préparation, cor-" is a cell of a table.
    let cell = text.ends_with('-')
        || text
            .split(", ")
            .skip(1)
            .any(|w| w.chars().take_while(|c| c.is_alphabetic()).count() > 2);
    !text.is_empty() && !numbered && !cell && !text.contains(['=', '≈', '≃', '≤', '≥', '→', '⇌', '⇒'])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(page: &mut Vec<Glyph>, x: f64, y: f64, size: f64, text: &str) -> f64 {
        let mut at = x;
        for c in text.chars() {
            if c != ' ' {
                page.push(Glyph {
                    text: c.to_string(),
                    x: at,
                    y,
                    width: 0.5 * size,
                    size,
                    composed: false,
                });
            }
            at += if c == ' ' { 0.28 * size } else { 0.5 * size };
        }
        at
    }

    /// Draws a fraction the way typesetters do, and gives its end.
    fn fraction(page: &mut Vec<Glyph>, bars: &mut Vec<Bar>, x: f64, y: f64, size: f64, sides: [&str; 2]) -> f64 {
        let wide = |t: &str| {
            t.chars()
                .map(|c| if c == ' ' { 0.28 * size } else { 0.5 * size })
                .sum::<f64>()
        };
        let width = wide(sides[0]).max(wide(sides[1]));
        write(
            page,
            x + (width - wide(sides[0])) / 2.0,
            y - 0.68 * size,
            size,
            sides[0],
        );
        write(
            page,
            x + (width - wide(sides[1])) / 2.0,
            y + 0.69 * size,
            size,
            sides[1],
        );
        bars.push(Bar {
            x0: x,
            x1: x + width,
            y: y - 0.25 * size,
        });
        x + width
    }

    fn read_line(page: Vec<Glyph>, bars: &[Bar]) -> String {
        let (joined, _) = join(page, bars);
        line_text(&joined.iter().collect::<Vec<_>>(), 100.0)
    }

    #[test]
    fn a_fraction_returns_to_its_sentence() {
        let (mut page, mut bars) = (Vec::new(), Vec::new());
        let x = write(&mut page, 50.0, 100.0, 10.0, "La fraction ");
        let x = fraction(&mut page, &mut bars, x, 100.0, 10.0, ["3", "4"]);
        write(&mut page, x + 2.8, 100.0, 10.0, "vaut 0,75.");
        assert_eq!(read_line(page, &bars), "La fraction 3/4 vaut 0,75.");
    }

    #[test]
    fn a_whole_number_before_a_fraction_stays_apart() {
        let (mut page, mut bars) = (Vec::new(), Vec::new());
        let x = write(&mut page, 50.0, 100.0, 10.0, "x = 2");
        let x = fraction(&mut page, &mut bars, x + 1.0, 100.0, 10.0, ["3", "4"]);
        write(&mut page, x + 1.0, 100.0, 10.0, "y");
        assert_eq!(read_line(page, &bars), "x = 2 3/4 y");
    }

    #[test]
    fn brackets_keep_the_meaning() {
        for (above, below, expected) in [
            ("a + b", "c − d", "(a + b)/(c − d)"),
            ("1", "2πRC", "1/(2πRC)"),
            ("RT", "nF", "RT/(nF)"),
            ("dv", "dt", "dv/dt"),
            ("−3", "4", "−3/4"),
            ("21 327", "125", "21 327/125"),
            ("2,5", "0,01", "2,5/0,01"),
            ("masse", "volume", "masse/volume"),
            ("(a + b)(c + d)", "2", "((a + b)(c + d))/2"),
            ("⋆", "■", "⋆/■"),
        ] {
            let (mut page, mut bars) = (Vec::new(), Vec::new());
            fraction(&mut page, &mut bars, 50.0, 100.0, 10.0, [above, below]);
            assert_eq!(read_line(page, &bars), expected);
        }
    }

    #[test]
    fn a_fraction_inside_another() {
        let (mut page, mut bars) = (Vec::new(), Vec::new());
        // 1 over (1 + 2/3)
        let x = write(&mut page, 60.0, 112.0, 10.0, "1 + ");
        let end = fraction(&mut page, &mut bars, x, 112.0, 10.0, ["2", "3"]);
        write(&mut page, (60.0 + end) / 2.0 - 2.5, 93.0, 10.0, "1");
        bars.push(Bar {
            x0: 60.0,
            x1: end,
            y: 98.0,
        });
        assert_eq!(read_line(page, &bars), "1/(1 + 2/3)");
    }

    #[test]
    fn what_looks_like_a_fraction_is_left_alone() {
        let draw = |above: (f64, &str), below: (f64, &str), bar: (f64, f64)| {
            let mut page = Vec::new();
            write(&mut page, above.0, 100.0, 10.0, above.1);
            write(&mut page, below.0, 112.0, 10.0, below.1);
            let bars = [Bar {
                x0: bar.0,
                x1: bar.1,
                y: 102.0,
            }];
            let count = page.len();
            join(page, &bars).0.len() == count
        };
        // An underlined word inside a sentence.
        assert!(draw(
            (50.0, "un mot important ici"),
            (50.0, "une autre ligne du texte"),
            (60.6, 75.6)
        ));
        // A sum written in columns, aligned on the right.
        assert!(draw((60.0, "7"), (50.0, "123"), (50.0, 65.0)));
        // A wide border between two cells.
        assert!(draw((60.0, "12"), (60.0, "15"), (40.0, 95.0)));
        // Conditions around the arrow of a reaction.
        assert!(draw((50.0, "1) LiAlH"), (50.0, "2) HO Br"), (50.0, 88.0)));
        // Nothing above: a mean or a root.
        assert!(join(vec![], &[]).0.is_empty());
    }

    #[test]
    fn two_fractions_side_by_side() {
        let (mut page, mut bars) = (Vec::new(), Vec::new());
        let x = fraction(&mut page, &mut bars, 50.0, 100.0, 10.0, ["1", "y"]);
        let x = fraction(&mut page, &mut bars, x + 2.4, 100.0, 10.0, ["dy", "dt"]);
        write(&mut page, x + 2.8, 100.0, 10.0, "= 2");
        assert_eq!(read_line(page, &bars), "1/y dy/dt = 2");
    }

    #[test]
    fn a_fraction_in_an_exponent() {
        let (mut page, mut bars) = (Vec::new(), Vec::new());
        let x = write(&mut page, 50.0, 100.0, 10.0, "y = Ce");
        let x = write(&mut page, x, 95.0, 6.0, "−");
        let x = fraction(&mut page, &mut bars, x, 95.0, 6.0, ["t", "2"]);
        write(&mut page, x + 2.8, 100.0, 10.0, "+ 1");
        let pages = crate::layout::build_pages(
            vec![crate::layout::RawPage {
                width: 595.0,
                height: 842.0,
                glyphs: page,
                bars,
                ..Default::default()
            }],
            &[],
        );
        assert_eq!(pages[0].text, "y = Ce^(−t/2) + 1");
    }

    #[test]
    fn borders_that_touch_are_a_table() {
        let bar = |x0: f64, x1: f64| Bar { x0, x1, y: 100.0 };
        assert!(candidates(&[bar(50.0, 80.0), bar(80.0, 110.0)]).is_empty());
        assert_eq!(candidates(&[bar(50.0, 80.0), bar(95.0, 110.0)]).len(), 2);
        // Drawn twice, kept once.
        assert_eq!(candidates(&[bar(50.0, 80.0), bar(50.0, 80.0)]).len(), 1);
    }
}
