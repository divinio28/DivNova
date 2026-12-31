//! Marks a term written by the learner.
//!
//! Capitals, accents, an article in front and a plural do not matter: the question
//! is whether the learner knows the notion. One wrong letter in a long word is
//! accepted too, and said. Anything else is wrong: a synonym the document does not
//! give cannot be checked, so the correction shows the sentence to compare with.

use text_engine::fold;

/// How a written answer compares with the term.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Match {
    /// The term.
    Exact,
    /// The term, with one letter wrong.
    Misspelt,
    /// Something else, or nothing.
    Different,
}

const ARTICLES: &[&str] = &["le", "la", "les", "l", "un", "une", "des", "du", "d", "the", "a", "an"];
/// Shorter words are too close to each other to forgive a letter.
const FORGIVING: usize = 6;

/// Compares what was written with the expected term.
pub fn check(expected: &str, written: &str) -> Match {
    let (expected, written) = (words(expected), words(written));
    if expected.is_empty() || written.is_empty() {
        return Match::Different;
    }
    let (expected, written) = (expected.join(" "), written.join(" "));
    if expected == written {
        Match::Exact
    } else if expected.chars().count() >= FORGIVING && one_apart(&expected, &written) {
        Match::Misspelt
    } else {
        Match::Different
    }
}

fn words(text: &str) -> Vec<String> {
    let folded = fold(text);
    let mut words: Vec<&str> = folded
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    if words.len() > 1 && ARTICLES.contains(&words[0]) {
        words.remove(0);
    }
    let singular = |w: &str| match w.strip_suffix(['s', 'x']) {
        Some(stem) if stem.chars().count() >= 3 => stem.to_string(),
        _ => w.to_string(),
    };
    words.into_iter().map(singular).collect()
}

/// Whether one letter added, removed, changed or swapped with the next is enough.
fn one_apart(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let start = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let (ra, rb) = (&a[start..], &b[start..]);
    let same = |x: &[char], y: &[char]| x == y;
    match (ra.len(), rb.len()) {
        (x, y) if x == y => {
            same(&ra[1..], &rb[1..]) || (x >= 2 && ra[0] == rb[1] && ra[1] == rb[0] && same(&ra[2..], &rb[2..]))
        }
        (x, y) if x == y + 1 => same(&ra[1..], rb),
        (x, y) if y == x + 1 => same(ra, &rb[1..]),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn form_does_not_matter_in_either_language() {
        for (expected, written) in [
            ("mitochondrie", "La Mitochondrie"),
            ("énergie cinétique", "energie cinetique"),
            ("cellules", "cellule"),
            ("affluent", " un affluent. "),
            ("cell membrane", "the cell membranes"),
            ("l'adresse IP", "adresse ip"),
            ("gas", "gas"),
        ] {
            assert_eq!(check(expected, written), Match::Exact, "{expected} / {written}");
        }
    }

    #[test]
    fn one_letter_is_forgiven_in_long_words_only() {
        assert_eq!(check("mitochondrie", "mitocondrie"), Match::Misspelt);
        assert_eq!(check("photosynthesis", "photosynhtesis"), Match::Misspelt);
        assert_eq!(check("mitose", "méiose"), Match::Different);
        assert_eq!(check("delta", "delto"), Match::Different);
        assert_eq!(check("photosynthèse", "respiration"), Match::Different);
        assert_eq!(check("photosynthèse", ""), Match::Different);
        assert_eq!(check("photosynthèse", "la"), Match::Different);
    }
}
