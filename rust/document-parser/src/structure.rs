//! Clues about the role of a line, shared by all formats.

use text_engine::fold;

const HEADING_WORDS: &[&str] = &[
    "chapitre", "partie", "lecon", "section", "module", "unite", "chapter", "part", "lesson", "unit", "annexe",
    "appendix",
];

/// Level of a heading recognisable from its text alone: "Chapitre 2 : …" is 1,
/// "2.1 …" is 2. A lone "1." is ambiguous with a list item and is not accepted.
pub(crate) fn heading_level(line: &str) -> Option<u8> {
    let line = line.trim();
    if line.chars().count() > 120 || line.ends_with(['.', ';', ',']) {
        return None;
    }
    let mut words = line.split_whitespace();
    let first = words.next()?;
    let second = words.next();
    if HEADING_WORDS.contains(&fold(first).as_str()) {
        let number = second.unwrap_or("").trim_end_matches([':', '.', '-', '–']);
        let roman = !number.is_empty() && number.chars().all(|c| "IVXLC".contains(c));
        return (roman || number.parse::<u16>().is_ok()).then_some(1);
    }
    let parts: Vec<&str> = first.trim_end_matches('.').split('.').collect();
    let numbered = parts.len() >= 2
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.len() < 3 && p.bytes().all(|b| b.is_ascii_digit()));
    let titled = second.is_some_and(|w| w.starts_with(|c: char| c.is_uppercase()));
    (numbered && titled).then_some(parts.len().min(6) as u8)
}

/// Whether a line opens a list item.
pub(crate) fn is_list_item(line: &str) -> bool {
    let line = line.trim_start();
    let mut chars = line.chars();
    let Some(first) = chars.next() else { return false };
    if matches!(first, '•' | '●' | '▪' | '◦' | '‣' | '–' | '—' | '-' | '*' | '\u{f0b7}') {
        return chars.next().is_some_and(char::is_whitespace);
    }
    let marker: String = line.chars().take_while(|c| c.is_ascii_digit()).collect();
    let marker = if marker.is_empty() && first.is_ascii_lowercase() {
        first.to_string()
    } else {
        marker
    };
    let rest = &line[marker.len()..];
    !marker.is_empty()
        && marker.len() < 3
        && (rest.starts_with(") ") || (first.is_ascii_digit() && rest.starts_with(". ")))
}

/// Whether a line looks like a formula: a relation or an operator and almost no
/// ordinary words.
pub(crate) fn is_formula(line: &str) -> bool {
    let relation = line.chars().any(|c| "=≤≥≈≠∫∑√→⇌∝".contains(c));
    let words = line
        .split(|c: char| !c.is_alphabetic())
        .filter(|w| w.chars().count() >= 4)
        .count();
    relation && words <= 1 && line.chars().count() <= 120
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headings() {
        assert_eq!(heading_level("Chapitre 1 : L'énergie"), Some(1));
        assert_eq!(heading_level("Chapter IV"), Some(1));
        assert_eq!(heading_level("2.1 La membrane"), Some(2));
        assert_eq!(heading_level("2.1 m de long"), None);
        assert_eq!(heading_level("Partie du corps humain"), None);
        assert_eq!(heading_level("1. Respirer"), None);
    }

    #[test]
    fn list_items_and_formulas() {
        assert!(is_list_item("• le noyau") && is_list_item("2) la membrane") && is_list_item("a) oui"));
        assert!(!is_list_item("-3 degrés") && !is_list_item("1.5 m") && !is_list_item("a été"));
        assert!(is_formula("x² + 3x − 4 = 0") && is_formula("6 CO₂ + 6 H₂O → C₆H₁₂O₆ + 6 O₂"));
        assert!(!is_formula("La vitesse moyenne est notée v = d/t dans ce cours."));
    }
}
