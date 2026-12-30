//! Text normalisation.

use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

/// Comparison key: lower case, no accents, no ligatures, straight apostrophes.
/// Super- and subscript digits become plain digits, so `CO₂` equals `CO2`.
pub fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.nfkd().filter(|c| !is_combining_mark(*c)) {
        match c {
            '’' | 'ʼ' | '‘' => out.push('\''),
            '\u{ad}' => {}
            _ => {
                for l in c.to_lowercase() {
                    match l {
                        'œ' => out.push_str("oe"),
                        'æ' => out.push_str("ae"),
                        l => out.push(l),
                    }
                }
            }
        }
    }
    out
}

/// Readable version of an extracted passage: words cut at a line end are
/// joined again and runs of white space become one space. Nothing else changes.
pub fn clean(raw: &str) -> String {
    let chars: Vec<char> = raw.chars().filter(|c| *c != '\u{ad}').collect();
    let mut out = String::with_capacity(raw.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if let Some(next) = line_break_hyphen(&chars, i) {
            i = next;
            continue;
        }
        if c.is_whitespace() {
            if !out.is_empty() && !out.ends_with(' ') {
                out.push(' ');
            }
        } else {
            out.push(c);
        }
        i += 1;
    }
    out.truncate(out.trim_end().len());
    out
}

/// When `chars[i]` is a hyphen cutting a word at a line end, index of the
/// first character of the second half.
pub(crate) fn line_break_hyphen(chars: &[char], i: usize) -> Option<usize> {
    if !matches!(chars[i], '-' | '\u{2010}') || i == 0 || !chars[i - 1].is_lowercase() {
        return None;
    }
    let mut j = i + 1;
    let mut newline = false;
    while j < chars.len() && chars[j].is_whitespace() {
        newline |= chars[j] == '\n';
        j += 1;
    }
    (newline && j < chars.len() && chars[j].is_lowercase()).then_some(j)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folding_removes_case_accents_and_ligatures() {
        assert_eq!(fold("Énergie CELLULAIRE"), "energie cellulaire");
        assert_eq!(fold("Cœur, l’été"), "coeur, l'ete");
        assert_eq!(fold("CO₂ x²"), "co2 x2");
    }

    #[test]
    fn cleaning_joins_cut_words_only_at_line_ends() {
        assert_eq!(clean("la photo-\n  synthèse  est"), "la photosynthèse est");
        assert_eq!(clean("peut-être\nvrai "), "peut-être vrai");
        assert_eq!(clean("Jean-\nPaul"), "Jean- Paul");
    }
}
