//! Tokeniser aware of French elision and of words cut at line ends.

use crate::{clean, fold, is_stopword, normalize::line_break_hyphen, stem, Language, Span};

/// Nature of a token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    /// Starts with a letter (`cellule`, `CO2`, `l'`).
    Word,
    /// Starts with a digit (`3,14`, `25`).
    Number,
    /// Any other visible character.
    Symbol,
}

/// One token and where it stands in the source text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    /// Position in the source text.
    pub span: Span,
    /// Comparison key, see [`crate::fold`].
    pub folded: String,
    /// Nature of the token.
    pub kind: TokenKind,
}

const ELISIONS: &[&str] = &[
    "l", "d", "j", "m", "t", "s", "n", "c", "qu", "lorsqu", "puisqu", "jusqu",
];

fn is_apostrophe(c: char) -> bool {
    matches!(c, '\'' | '’' | 'ʼ')
}

/// Splits a text into tokens. `l'énergie` gives `l'` + `énergie`, `cell's`
/// gives `cell`, `eux-mêmes` stays whole.
pub fn tokenize(text: &str) -> Vec<Token> {
    let (offsets, chars): (Vec<usize>, Vec<char>) = text.char_indices().unzip();
    let at = |i: usize| offsets.get(i).copied().unwrap_or(text.len());
    let mut tokens = Vec::new();
    let mut push = |start: usize, end: usize, kind: TokenKind| {
        let span = Span::new(at(start), at(end));
        let folded = fold(&clean(&text[span.start..span.end]));
        tokens.push(Token { span, folded, kind });
    };
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() || c == '\u{ad}' {
            i += 1;
        } else if c.is_alphabetic() {
            let start = i;
            let mut end = i + 1;
            // `end` closes the token, `i` is where reading resumes ("cell's" gives "cell").
            i = loop {
                match chars.get(end) {
                    Some(c) if c.is_alphanumeric() || *c == '\u{ad}' || is_mark(*c) => end += 1,
                    Some(c) if is_apostrophe(*c) && letter(&chars, end + 1) => {
                        let left: String = chars[start..end].iter().collect();
                        if ELISIONS.contains(&fold(&left).as_str()) {
                            end += 1;
                            break end;
                        }
                        let possessive = matches!(chars[end + 1], 's' | 'S') && !letter(&chars, end + 2);
                        if possessive {
                            break end + 2;
                        }
                        end += 1;
                    }
                    Some('-' | '\u{2010}') if letter(&chars, end + 1) => end += 1,
                    Some(_) => match line_break_hyphen(&chars, end) {
                        Some(next) => end = next,
                        None => break end,
                    },
                    None => break end,
                }
            };
            push(start, end, TokenKind::Word);
        } else if c.is_numeric() {
            let start = i;
            i += 1;
            while i < chars.len()
                && (chars[i].is_alphanumeric()
                    || (matches!(chars[i], '.' | ',') && chars.get(i + 1).is_some_and(|c| c.is_ascii_digit())))
            {
                i += 1;
            }
            push(start, i, TokenKind::Number);
        } else {
            push(i, i + 1, TokenKind::Symbol);
            i += 1;
        }
    }
    tokens
}

fn letter(chars: &[char], i: usize) -> bool {
    chars.get(i).is_some_and(|c| c.is_alphabetic())
}

fn is_mark(c: char) -> bool {
    unicode_normalization::char::is_combining_mark(c)
}

/// Stems of the words that carry meaning, in text order.
pub fn content_stems(text: &str, language: Language) -> Vec<String> {
    tokenize(text)
        .into_iter()
        .filter(|t| t.kind == TokenKind::Word && !is_stopword(&t.folded, language))
        .map(|t| stem(&t.folded, language))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<String> {
        tokenize(text).into_iter().map(|t| t.folded).collect()
    }

    #[test]
    fn splits_french_elisions() {
        assert_eq!(words("L’énergie qu'elle a"), ["l'", "energie", "qu'", "elle", "a"]);
        assert_eq!(words("aujourd'hui, eux-mêmes"), ["aujourd'hui", ",", "eux-memes"]);
    }

    #[test]
    fn handles_english_possessive_and_numbers() {
        assert_eq!(
            words("The cell's CO2 is 3.14%."),
            ["the", "cell", "co2", "is", "3.14", "%", "."]
        );
    }

    #[test]
    fn joins_words_cut_by_a_line_end_and_keeps_the_raw_span() {
        let text = "la photo-\nsynthèse agit";
        let token = &tokenize(text)[1];
        assert_eq!(token.folded, "photosynthese");
        assert_eq!(token.span.slice(text), Some("photo-\nsynthèse"));
    }

    #[test]
    fn spans_always_match_the_source() {
        let text = "𝑥 = 2, « l'œuf » … naïve\u{301}\n";
        for t in tokenize(text) {
            assert_eq!(fold(&clean(t.span.slice(text).unwrap())), t.folded);
        }
    }
}
