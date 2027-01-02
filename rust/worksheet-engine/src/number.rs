//! Numbers of a text: where they are, what they are worth, how they are written.

use math_engine::Ratio;

/// How a number is written, to write another one the same way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Style {
    /// Between thousands.
    pub thousands: Option<char>,
    /// Before decimals.
    pub mark: char,
    /// Number of decimals.
    pub decimals: usize,
    /// Written a/b, with this denominator.
    pub over: Option<i128>,
}

/// A number in a text.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Written {
    pub start: usize,
    pub end: usize,
    pub value: Ratio,
    pub style: Style,
    /// First word after it: its unit, most often.
    pub unit: String,
}

fn is_gap(c: char) -> bool {
    matches!(c, ' ' | '\u{a0}' | '\u{202f}')
}

/// Every number of a text. `None` when one cannot be read without doubt: "1,200" is a
/// thousand for some and a little more than one for others.
pub(crate) fn read(text: &str) -> Option<Vec<Written>> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let digit = |i: usize| chars.get(i).is_some_and(|c| c.1.is_ascii_digit());
    let mut out: Vec<Written> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !digit(i) {
            i += 1;
            continue;
        }
        let first = i;
        while digit(i) {
            i += 1;
        }
        let mut thousands = None;
        // Groups of exactly three figures.
        while i - first <= 15
            && chars.get(i).is_some_and(|c| is_gap(c.1))
            && (1..=3).all(|k| digit(i + k))
            && !digit(i + 4)
        {
            let lead = chars[first..i]
                .iter()
                .rev()
                .take_while(|c| c.1.is_ascii_digit())
                .count();
            if lead > 3 || (thousands.is_some() && lead != 3) {
                break;
            }
            thousands = Some(chars[i].1);
            i += 4;
        }
        let (mut mark, mut decimals) = ('.', 0);
        if chars.get(i).is_some_and(|c| ",.".contains(c.1)) && digit(i + 1) {
            mark = chars[i].1;
            let from = i + 1;
            i += 1;
            while digit(i) {
                i += 1;
            }
            decimals = i - from;
            if thousands.is_none() && decimals == 3 && chars[first].1 != '0' {
                return None;
            }
            // "1.2.3" is the name of a section.
            if chars.get(i).is_some_and(|c| ",.".contains(c.1)) && digit(i + 1) {
                return None;
            }
        }
        let (start, end) = (chars[first].0, chars.get(i).map_or(text.len(), |c| c.0));
        // "H2O", "E1", "x2": part of a name.
        let glued = first > 0 && (chars[first - 1].1.is_alphabetic() || "_^₀₁₂".contains(chars[first - 1].1));
        let figures: String = text[start..end]
            .chars()
            .filter(|c| !is_gap(*c))
            .map(|c| if c == ',' { '.' } else { c })
            .collect();
        let value = Ratio::read(&figures)?;
        if glued {
            continue;
        }
        let unit = text[end..]
            .trim_start_matches(is_gap)
            .chars()
            .take_while(|c| c.is_alphabetic() || "%€$°/²³".contains(*c))
            .collect::<String>()
            .to_lowercase();
        let style = Style {
            thousands,
            mark,
            decimals,
            over: None,
        };
        out.push(Written {
            start,
            end,
            value,
            style,
            unit,
        });
    }
    Some(join_fractions(text, out))
}

/// "2/6" without spaces is one number; "400 / 50" is a division.
fn join_fractions(text: &str, numbers: Vec<Written>) -> Vec<Written> {
    let mut out: Vec<Written> = Vec::new();
    for n in numbers {
        let joined = out.last().and_then(|top| {
            let whole = |w: &Written| w.style.decimals == 0 && w.style.thousands.is_none() && w.style.over.is_none();
            let small = |w: &Written| w.value.numerator() <= 1_000;
            let fits = text[top.end..n.start] == *"/" && whole(top) && whole(&n) && small(top) && small(&n);
            let value = Ratio::new(top.value.numerator(), n.value.numerator()).filter(|_| fits)?;
            Some(Written {
                start: top.start,
                end: n.end,
                value,
                style: Style {
                    over: Some(n.value.numerator()),
                    ..top.style
                },
                unit: n.unit.clone(),
            })
        });
        if let Some(j) = joined {
            out.pop();
            out.push(j);
        } else {
            out.push(n);
        }
    }
    out
}

/// Writes a number like another one, or `None` when that style cannot hold it exactly.
pub(crate) fn write(value: Ratio, style: Style) -> Option<String> {
    if value.numerator() < 0 {
        return None;
    }
    if let Some(over) = style.over {
        let scale = Ratio::new(over, value.denominator()).filter(|s| s.is_whole())?;
        return Some(format!("{}/{over}", value.numerator() * scale.numerator()));
    }
    let scaled = value * Ratio::new(10i128.pow(style.decimals as u32), 1)?;
    if !scaled.is_whole() {
        return None;
    }
    let figures = format!("{:0>width$}", scaled.numerator(), width = style.decimals + 1);
    let (whole, part) = figures.split_at(figures.len() - style.decimals);
    let mut text = String::new();
    for (i, c) in whole.chars().enumerate() {
        if let Some(gap) = style.thousands.filter(|_| i > 0 && (whole.len() - i) % 3 == 0) {
            text.push(gap);
        }
        text.push(c);
    }
    if style.decimals > 0 {
        text.push(style.mark);
        text.push_str(part);
    }
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_written_back_is_the_same() {
        let text = "12 sacs à 45 000 ariary, 0,5 kg, 3/4 du total, 1 234,50 € et 400 / 50.";
        let found = read(text).unwrap();
        let back: Vec<String> = found.iter().map(|n| write(n.value, n.style).unwrap()).collect();
        assert_eq!(back, ["12", "45 000", "0,5", "3/4", "1 234,50", "400", "50"]);
        assert!(found.iter().zip(&back).all(|(n, b)| text[n.start..n.end] == **b));
        assert_eq!(found[1].unit, "ariary");
    }

    #[test]
    fn a_doubt_refuses_the_text() {
        assert!(read("It costs 1,200 dollars.").is_none());
        assert!(read("See 1.2.3").is_none());
        assert_eq!(read("H2O and E1").unwrap(), []);
    }
}
