//! Puts an accent back on its letter.
//!
//! Older LaTeX files print "é" as two signs, an accent and an e set one over the other.
//! Read one after the other they give "gradu´ee", and the word is lost for the analysis.

use crate::layout::Glyph;

/// Accents printed alone, the same as combining characters, and the letters that exist
/// with them.
const ACCENTS: [(char, char, &str, &str); 8] = [
    ('´', '\u{301}', "aeiouyAEIOUYcnsz", "áéíóúýÁÉÍÓÚÝćńśź"),
    ('`', '\u{300}', "aeiouAEIOU", "àèìòùÀÈÌÒÙ"),
    ('ˆ', '\u{302}', "aeiouAEIOU", "âêîôûÂÊÎÔÛ"),
    ('^', '\u{302}', "aeiouAEIOU", "âêîôûÂÊÎÔÛ"),
    ('¨', '\u{308}', "aeiouyAEIOU", "äëïöüÿÄËÏÖÜ"),
    ('˜', '\u{303}', "anoANO", "ãñõÃÑÕ"),
    ('¸', '\u{327}', "cCsS", "çÇşŞ"),
    ('ˇ', '\u{30c}', "cszCSZ", "čšžČŠŽ"),
];

pub(crate) fn place(glyphs: &mut Vec<Glyph>) {
    let mut alone: Vec<usize> = Vec::new();
    for i in 0..glyphs.len() {
        let mut signs = glyphs[i].text.chars();
        let (Some(sign), None) = (signs.next(), signs.next()) else {
            continue;
        };
        let Some(accent) = ACCENTS.iter().find(|a| a.0 == sign) else {
            continue;
        };
        // The letter comes just before or just after in the file, and under the accent.
        let near = [Some(i + 1), i.checked_sub(1)];
        let letter = near
            .into_iter()
            .flatten()
            .find(|j| glyphs.get(*j).is_some_and(|l| covers(&glyphs[i], l)));
        if let Some(j) = letter {
            glyphs[j].text = with_accent(&glyphs[j].text, accent);
            alone.push(i);
        }
    }
    for i in alone.into_iter().rev() {
        glyphs.remove(i);
    }
}

fn covers(accent: &Glyph, letter: &Glyph) -> bool {
    let mut signs = letter.text.chars();
    let one = signs.next().is_some_and(char::is_alphabetic) && signs.next().is_none();
    let middle = accent.x + accent.width / 2.0;
    one && accent.size < 1.3 * letter.size
        && letter.size < 1.3 * accent.size
        && (accent.y - letter.y).abs() < 0.9 * letter.size
        && middle > letter.x - 0.05 * letter.size
        && middle < letter.x + letter.width + 0.1 * letter.size
}

fn with_accent(letter: &str, accent: &(char, char, &str, &str)) -> String {
    let base = match letter {
        "ı" => "i",
        "ȷ" => "j",
        other => other,
    };
    let known = accent
        .2
        .chars()
        .zip(accent.3.chars())
        .find(|(plain, _)| base.starts_with(*plain));
    known.map_or_else(|| format!("{base}{}", accent.1), |(_, whole)| whole.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn glyph(text: &str, x: f64) -> Glyph {
        Glyph {
            text: text.into(),
            x,
            y: 100.0,
            width: 5.0,
            size: 10.0,
            composed: false,
        }
    }

    fn read(signs: &[(&str, f64)]) -> String {
        let mut glyphs: Vec<Glyph> = signs.iter().map(|(t, x)| glyph(t, *x)).collect();
        place(&mut glyphs);
        glyphs.into_iter().map(|g| g.text).collect()
    }

    #[test]
    fn an_accent_returns_to_its_letter() {
        assert_eq!(read(&[("u", 0.0), ("´", 5.0), ("e", 5.0), ("e", 10.0)]), "uée");
        assert_eq!(read(&[("`", 0.0), ("a", 0.0)]), "à");
        assert_eq!(read(&[("ˆ", 0.0), ("ı", 0.5)]), "î");
        assert_eq!(read(&[("c", 0.0), ("¸", 0.2)]), "ç");
        // An estimate in statistics: no such letter, so the sign is kept over it.
        assert_eq!(read(&[("ˆ", 0.0), ("θ", 0.0)]), "θ\u{302}");
    }

    #[test]
    fn a_sign_that_stands_alone_is_kept() {
        assert_eq!(read(&[("2", 0.0), ("^", 5.0), ("x", 10.0)]), "2^x");
        assert_eq!(read(&[("`", 0.0), ("a", 6.0)]), "`a");
    }
}
