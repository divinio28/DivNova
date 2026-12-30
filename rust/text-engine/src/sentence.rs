//! Sentence segmentation.

use crate::{fold, Span};

// Abbreviations that are never the last word of a sentence.
const ABBREVIATIONS: &[&str] = &[
    "m", "mm", "mme", "mlle", "dr", "pr", "st", "ste", "cf", "ex", "p", "pp", "fig", "art", "vol", "chap", "av", "apr",
    "env", "no", "mr", "mrs", "ms", "prof", "vs", "e.g", "i.e", "eq", "ref", "al",
];

/// Splits a paragraph into sentences. Line ends inside the paragraph are
/// treated as spaces. Returned spans exclude surrounding white space.
pub fn split_sentences(text: &str) -> Vec<Span> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut spans = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < chars.len() {
        if !matches!(chars[i].1, '.' | '!' | '?' | '…') {
            i += 1;
            continue;
        }
        let mark = i;
        while i < chars.len() && matches!(chars[i].1, '.' | '!' | '?' | '…') {
            i += 1;
        }
        // Closing quotes belong to the sentence; French puts a space before ».
        let mut end = i;
        let mut j = i;
        while j < chars.len() && (matches!(chars[j].1, '»' | '”' | '"' | ')' | ']') || chars[j].1.is_whitespace()) {
            if !chars[j].1.is_whitespace() {
                end = j + 1;
            }
            j += 1;
        }
        let next = chars.get(j).map(|c| c.1);
        let spaced = end >= chars.len() || chars[end].1.is_whitespace();
        let opens = next.is_none_or(|c| !c.is_lowercase() && !matches!(c, ',' | ';' | ':'));
        let single_dot = i == mark + 1 && chars[mark].1 == '.';
        if spaced && opens && !(single_dot && next.is_some() && is_abbreviation(&chars, start, mark)) {
            push(text, &chars, start, end, &mut spans);
            start = end;
            i = end;
        }
    }
    push(text, &chars, start, chars.len(), &mut spans);
    spans
}

fn push(text: &str, chars: &[(usize, char)], start: usize, end: usize, spans: &mut Vec<Span>) {
    let at = |i: usize| chars.get(i).map_or(text.len(), |c| c.0);
    let raw = &text[at(start)..at(end)];
    let trimmed = raw.trim();
    if trimmed.chars().any(char::is_alphanumeric) {
        let from = at(start) + raw.len() - raw.trim_start().len();
        spans.push(Span::new(from, from + trimmed.len()));
    }
}

fn is_abbreviation(chars: &[(usize, char)], sentence_start: usize, dot: usize) -> bool {
    let mut first = dot;
    while first > sentence_start && (chars[first - 1].1.is_alphanumeric() || chars[first - 1].1 == '.') {
        first -= 1;
    }
    let word: String = chars[first..dot].iter().map(|c| c.1).collect();
    let nothing_before = chars[sentence_start..first].iter().all(|c| !c.1.is_alphanumeric());
    if nothing_before && !word.is_empty() && word.chars().all(|c| c.is_ascii_digit()) {
        return true; // "1. Le noyau"
    }
    if ABBREVIATIONS.contains(&fold(&word).as_str()) && !(word.len() == 1 && word.chars().all(char::is_uppercase)) {
        return true;
    }
    // "J. Dupont" is an initial, "la vitamine C. Elle" is not.
    let single_capital = word.chars().count() == 1 && word.chars().all(char::is_uppercase);
    if !single_capital || (first > 0 && matches!(chars[first - 1].1, '-' | '.')) {
        return false;
    }
    let before: String = chars[sentence_start..first].iter().map(|c| c.1).collect();
    match before.split_whitespace().last() {
        None => true,
        Some(w) => {
            w.starts_with(char::is_uppercase) || matches!(fold(w).as_str(), "par" | "de" | "et" | "by" | "of" | "and")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn split(text: &str) -> Vec<&str> {
        split_sentences(text)
            .into_iter()
            .map(|s| s.slice(text).unwrap())
            .collect()
    }

    #[test]
    fn basic_and_line_wrapped() {
        assert_eq!(
            split("Une cellule\nvit. Elle meurt ! Pourquoi ?"),
            ["Une cellule\nvit.", "Elle meurt !", "Pourquoi ?"]
        );
    }

    #[test]
    fn abbreviations_initials_and_numbers() {
        assert_eq!(
            split("M. Dupont mesure 3.5 m (cf. Annexe). Fin."),
            ["M. Dupont mesure 3.5 m (cf. Annexe).", "Fin."]
        );
        assert_eq!(
            split("Découverte par R. Hooke. Elle date de 1665."),
            ["Découverte par R. Hooke.", "Elle date de 1665."]
        );
        assert_eq!(
            split("Elle contient la vitamine C. Elle est utile."),
            ["Elle contient la vitamine C.", "Elle est utile."]
        );
        assert_eq!(
            split("1. Le noyau. 2. La membrane."),
            ["1. Le noyau.", "2. La membrane."]
        );
        assert_eq!(
            split("Rome en 52 av. J.-C. Les Romains"),
            ["Rome en 52 av. J.-C.", "Les Romains"]
        );
    }

    #[test]
    fn quotes_ellipses_and_empty_input() {
        assert_eq!(
            split("Il dit : « Oui. » Puis il part… et revient."),
            ["Il dit : « Oui. »", "Puis il part… et revient."]
        );
        assert!(split(" \n ... ").is_empty());
    }
}
