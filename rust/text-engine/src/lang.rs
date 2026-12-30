//! Supported languages, stop words and language detection.

use crate::token::{tokenize, TokenKind};

/// Languages DivCore can analyse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    /// French.
    French,
    /// English.
    English,
}

// Sorted, accent-free lists: looked up with a binary search (checked by a test).
const FRENCH: &[&str] = &[
    "a",
    "afin",
    "ai",
    "ainsi",
    "alors",
    "apres",
    "au",
    "aucun",
    "aucune",
    "aussi",
    "autre",
    "autres",
    "aux",
    "avait",
    "avant",
    "avec",
    "avoir",
    "c'",
    "car",
    "ce",
    "ceci",
    "cela",
    "celle",
    "celles",
    "celui",
    "cependant",
    "ces",
    "cet",
    "cette",
    "ceux",
    "chaque",
    "chez",
    "comme",
    "comment",
    "contre",
    "d'",
    "dans",
    "de",
    "depuis",
    "des",
    "deux",
    "doit",
    "doivent",
    "donc",
    "dont",
    "du",
    "elle",
    "elles",
    "en",
    "encore",
    "entre",
    "es",
    "est",
    "et",
    "etaient",
    "etait",
    "ete",
    "etre",
    "eux",
    "fait",
    "font",
    "hors",
    "ici",
    "il",
    "ils",
    "j'",
    "je",
    "jusqu'",
    "l'",
    "la",
    "laquelle",
    "le",
    "lequel",
    "les",
    "lesquelles",
    "lesquels",
    "leur",
    "leurs",
    "lors",
    "lorsqu'",
    "lorsque",
    "lui",
    "m'",
    "ma",
    "mais",
    "me",
    "meme",
    "memes",
    "mes",
    "moi",
    "moins",
    "mon",
    "n'",
    "ne",
    "ni",
    "nos",
    "notre",
    "nous",
    "on",
    "ont",
    "or",
    "ou",
    "par",
    "parce",
    "pas",
    "pendant",
    "peu",
    "peut",
    "peuvent",
    "plus",
    "plusieurs",
    "pour",
    "pourquoi",
    "puis",
    "puisqu'",
    "puisque",
    "qu'",
    "quand",
    "que",
    "quel",
    "quelle",
    "quelles",
    "quels",
    "qui",
    "quoi",
    "s'",
    "sa",
    "sans",
    "se",
    "selon",
    "sera",
    "ses",
    "si",
    "soit",
    "son",
    "sont",
    "sous",
    "souvent",
    "sur",
    "t'",
    "ta",
    "tandis",
    "te",
    "tel",
    "telle",
    "telles",
    "tels",
    "tes",
    "toi",
    "ton",
    "tous",
    "tout",
    "toute",
    "toutes",
    "tres",
    "tu",
    "un",
    "une",
    "vers",
    "vos",
    "votre",
    "vous",
    "y",
];

const ENGLISH: &[&str] = &[
    "a", "about", "after", "all", "also", "am", "an", "and", "any", "are", "as", "at", "be", "because", "been",
    "before", "being", "between", "both", "but", "by", "can", "cannot", "could", "did", "do", "does", "during", "each",
    "for", "from", "had", "has", "have", "he", "her", "here", "him", "his", "how", "however", "i", "if", "in", "into",
    "is", "it", "its", "may", "me", "might", "more", "most", "must", "my", "no", "nor", "not", "of", "on", "only",
    "or", "other", "our", "over", "she", "should", "so", "some", "such", "than", "that", "the", "their", "them",
    "then", "there", "these", "they", "this", "those", "through", "to", "too", "under", "until", "very", "was", "we",
    "were", "what", "when", "where", "whether", "which", "while", "who", "whose", "why", "will", "with", "would",
    "you", "your",
];

/// Whether a folded word (see [`crate::fold`]) carries no topic of its own.
pub fn is_stopword(folded: &str, language: Language) -> bool {
    let list = match language {
        Language::French => FRENCH,
        Language::English => ENGLISH,
    };
    list.binary_search(&folded).is_ok()
}

/// Guesses the language from the share of stop words. Returns `None` when the
/// text gives too little evidence rather than guessing.
pub fn detect_language(text: &str) -> Option<Language> {
    let (mut words, mut fr, mut en) = (0usize, 0usize, 0usize);
    for token in tokenize(text).iter().filter(|t| t.kind == TokenKind::Word).take(5000) {
        words += 1;
        fr += usize::from(is_stopword(&token.folded, Language::French));
        en += usize::from(is_stopword(&token.folded, Language::English));
    }
    let best = fr.max(en);
    if words < 4 || best * 10 < words || fr == en {
        return None;
    }
    Some(if fr > en { Language::French } else { Language::English })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stopword_lists_are_sorted() {
        assert!(FRENCH.windows(2).all(|w| w[0] < w[1]));
        assert!(ENGLISH.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn detects_supported_languages_and_admits_ignorance() {
        assert_eq!(
            detect_language("La cellule est l'unité de base du vivant."),
            Some(Language::French)
        );
        assert_eq!(
            detect_language("The cell is the basic unit of all living things."),
            Some(Language::English)
        );
        assert_eq!(detect_language("x = 3"), None);
        assert_eq!(detect_language("Der Hund schläft heute Nacht draußen"), None);
    }
}
