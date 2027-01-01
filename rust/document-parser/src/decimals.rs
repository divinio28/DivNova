//! Tells the decimal number `0, 92` from the list `1, 2`.
//!
//! LaTeX puts a thin space after every comma of a formula, so that French courses often
//! print "0, 92" for 0,92. The same space separates the numbers of a list. Nothing in the
//! file says which one it is: the signs around do, and a doubtful case is left as printed.

use crate::layout::Row;
use text_engine::{detect_language, Language};

/// What can follow a measured number. One-letter names that are also words are left out.
const UNITS: [&str; 36] = [
    "%", "€", "°", "$", "°C", "K", "m", "cm", "mm", "km", "dm", "µm", "nm", "kg", "g", "mg", "t", "s", "ms", "min",
    "h", "L", "mL", "cL", "mol", "V", "mV", "kV", "A", "mA", "W", "kW", "J", "kJ", "N", "Hz",
];

/// Closes the decimal numbers of a document that writes them with a comma.
pub(crate) fn close(pages: &mut [Vec<Row>]) {
    let rows = || pages.iter().flatten();
    let spaced = |r: &Row| r.text.contains(", ");
    if !rows().any(spaced) {
        return;
    }
    // "1,5" is a French number; "1,500" may be an English one; "1.5" is English.
    let commas: usize = rows().map(|r| decimals(&r.text, ',')).sum();
    let points: usize = rows().map(|r| decimals(&r.text, '.')).sum();
    let french = {
        let some: Vec<&str> = rows().take(400).map(|r| r.text.as_str()).collect();
        detect_language(&some.join(" ")) == Some(Language::French)
    };
    // Section numbers look like English decimals, so the language comes first.
    let french = french || commas > points;
    for row in pages.iter_mut().flatten().filter(|r| r.text.contains(", ")) {
        row.text = join(&row.text, french);
    }
}

/// Numbers with one, two or more than three digits after `mark`.
fn decimals(text: &str, mark: char) -> usize {
    let c: Vec<char> = text.chars().collect();
    (1..c.len())
        .filter(|&i| c[i] == mark && c[i - 1].is_ascii_digit())
        .filter(|&i| {
            let after = c[i + 1..].iter().take_while(|c| c.is_ascii_digit()).count();
            let before = c[..i].iter().rev().find(|c| !c.is_ascii_digit());
            // 1,000,000 and 1.2.3 are no decimal numbers.
            let more = c.get(i + 1 + after) == Some(&mark) || before == Some(&mark);
            after > 0 && after != 3 && !more
        })
        .count()
}

fn join(text: &str, french: bool) -> String {
    let c: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < c.len() {
        out.push(c[i]);
        if c[i] == ',' && c.get(i + 1) == Some(&' ') && is_decimal(&c, i, french) {
            i += 1;
        }
        i += 1;
    }
    out
}

fn is_decimal(c: &[char], comma: usize, french: bool) -> bool {
    const SIGNS: &str = "=<>≤≥≈≃+-−–×·÷/±∓*";
    let whole = c[..comma].iter().rev().take_while(|c| c.is_ascii_digit()).count();
    let part = c[comma + 2..].iter().take_while(|c| c.is_ascii_digit()).count();
    if whole == 0 || part == 0 {
        return false;
    }
    let start = comma - whole;
    let before = c[..start].iter().rev().copied().find(|c| *c != ' ');
    let rest: Vec<char> = c[comma + 2 + part..]
        .iter()
        .copied()
        .skip_while(|c| *c == ' ')
        .collect();
    let after = rest.first().copied();
    // A third number, or a bracket opened just before: a list, a couple, an interval.
    let listed =
        matches!(before, Some(',' | ';' | '(' | '[' | '{' | ']' | '∣' | '|')) || matches!(after, Some(',' | '…'));
    // "41, 024.2": three digits, then a decimal point, can only be a thousand.
    if part == 3 && rest.first() == Some(&'.') && rest.get(1).is_some_and(char::is_ascii_digit) && !listed {
        return true;
    }
    if !french || listed || rest.starts_with(&['.', '.']) {
        return false;
    }
    let zero = whole == 1 && c[start] == '0';
    let sign = |s: Option<char>| s.is_some_and(|s| SIGNS.contains(s));
    let word: String = rest
        .iter()
        .take_while(|c| c.is_alphabetic() || matches!(c, '%' | '€' | '°' | '$'))
        .collect();
    let unit = UNITS.contains(&word.as_str());
    zero || unit || (sign(before) && (part >= 2 || sign(after)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_signs_around_tell_a_number_from_a_list() {
        for (printed, read) in [
            ("−0, 92 < α < −0, 91.", "−0,92 < α < −0,91."),
            ("ΔS = 2 × 277, 4 = +554,8", "ΔS = 2 × 277,4 = +554,8"),
            ("x ≈ 3, 14", "x ≈ 3,14"),
            ("P(A) = 0, 5", "P(A) = 0,5"),
            ("soit + 2, 5 %", "soit + 2,5 %"),
            ("une tension de 4, 32 V avec", "une tension de 4,32 V avec"),
            ("2[−41, 024.2 − 1]", "2[−41,024.2 − 1]"),
            // Lists, couples and doubtful cases stay as they are printed.
            ("le point A(4, 6)", "le point A(4, 6)"),
            ("[0, 1]", "[0, 1]"),
            ("n = 0, 1, 2", "n = 0, 1, 2"),
            ("x = 1, 2 ou 3", "x = 1, 2 ou 3"),
            ("les nombres 10, 25", "les nombres 10, 25"),
            ("{0, 1}", "{0, 1}"),
        ] {
            assert_eq!(join(printed, true), read);
        }
    }

    #[test]
    fn an_english_course_keeps_its_lists() {
        assert_eq!(join("for t = 0, 15 and 30", false), "for t = 0, 15 and 30");
        assert_eq!(join("2[−41, 024.2", false), "2[−41,024.2");
    }

    #[test]
    fn the_habit_of_the_document_is_seen() {
        assert_eq!(decimals("2,5 et 0,75 mais 1,000,000 et 12,500", ','), 2);
        assert_eq!(decimals("2.5 et 3.14159, section 1.2.3", '.'), 2);
    }
}
