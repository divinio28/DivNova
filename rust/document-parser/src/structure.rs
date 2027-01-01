//! Clues about the role of a line, shared by all formats.

use divcore::outline::{numbered_title, NumberedTitle};

/// How a line announces itself as a title.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum TitleForm {
    /// Starts with a number of a known series.
    Numbered(NumberedTitle),
    /// Written in capitals.
    Capitals,
}

/// Longest title, in characters.
pub(crate) const MAX_TITLE: usize = 120;

/// Form of a possible title, from its text alone.
pub(crate) fn title_form(line: &str) -> Option<TitleForm> {
    let line = line.trim();
    if is_contents_entry(line) {
        return None;
    }
    let short = line.chars().count() <= MAX_TITLE && !line.ends_with(['.', ';', ',']);
    if let Some(title) = numbered_title(line) {
        // "PROBLEME 3 : Un marchand achète…" is a title followed by its text.
        if short || statement_start(line, &title).is_some() {
            return Some(TitleForm::Numbered(title));
        }
        return None;
    }
    let letters = line.chars().filter(|c| c.is_alphabetic()).count();
    let capitals = letters >= 4 && !line.chars().any(char::is_lowercase) && line.chars().count() <= 80;
    let symbols = line
        .chars()
        .filter(|c| c.is_ascii_digit() || "=+×÷%/_".contains(*c))
        .count();
    (short && capitals && symbols * 3 < letters && !is_formula(line)).then_some(TitleForm::Capitals)
}

/// Byte where the statement starts when a task title and its text share a line.
pub(crate) fn statement_start(line: &str, title: &NumberedTitle) -> Option<usize> {
    let rest = line.get(title.rest..)?;
    let prose = rest.split_whitespace().count() >= 5 && rest.chars().any(char::is_lowercase);
    (title.series.is_task() && prose).then_some(title.rest)
}

/// Whether a line belongs to a printed table of contents.
pub(crate) fn is_contents_entry(line: &str) -> bool {
    let squeezed: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    let leaders = squeezed.contains("....") || squeezed.contains("……") || squeezed.contains("····");
    leaders && squeezed.ends_with(|c: char| c.is_ascii_digit())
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
    // A formula of a word processor that gives no text at all.
    if !line.is_empty() && line.chars().all(|c| c == crate::doubt::UNREAD || c.is_whitespace()) {
        return true;
    }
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
    fn title_forms() {
        let numbered = |l| matches!(title_form(l), Some(TitleForm::Numbered(_)));
        assert!(numbered("Chapitre 1 : L'énergie") && numbered("PROBLEME 3") && numbered("2.1 La membrane"));
        assert!(numbered("PROBLEME 3 : Un marchand achète 12 caisses de savon."));
        assert!(!numbered(
            "Chapitre 1 : L'énergie est une grandeur que l'on mesure en joules."
        ));
        assert_eq!(title_form("FACTURE"), Some(TitleForm::Capitals));
        assert_eq!(title_form("12 X 5 = 60"), None);
        assert_eq!(title_form("Chapitre 1 ............ 5"), None);
        assert!(is_contents_entry("La cellule . . . . . . . 12") && !is_contents_entry("Il attend... puis part"));
    }

    #[test]
    fn list_items_and_formulas() {
        assert!(is_list_item("• le noyau") && is_list_item("2) la membrane") && is_list_item("a) oui"));
        assert!(!is_list_item("-3 degrés") && !is_list_item("1.5 m") && !is_list_item("a été"));
        assert!(is_formula("x² + 3x − 4 = 0") && is_formula("6 CO₂ + 6 H₂O → C₆H₁₂O₆ + 6 O₂"));
        assert!(!is_formula("La vitesse moyenne est notée v = d/t dans ce cours."));
    }
}
