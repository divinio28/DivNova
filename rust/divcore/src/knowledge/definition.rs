//! Recognition of sentences that define a term (cue patterns).

use crate::{Language, Span};
use text_engine::{is_stopword, tokenize, Token, TokenKind};

const MAX_TERM: usize = 6;

const FR_DET: &[&str] = &["le", "la", "les", "l'", "un", "une", "des", "du"];
const EN_DET: &[&str] = &["the", "a", "an"];
// Nouns that announce something other than a definition: "Le but est de…".
const GENERIC: &[&str] = &[
    "but",
    "objectif",
    "probleme",
    "exemple",
    "resultat",
    "question",
    "raison",
    "consequence",
    "cause",
    "solution",
    "remarque",
    "attention",
    "note",
    "conclusion",
    "exercice",
    "reponse",
    "introduction",
    "avantage",
    "inconvenient",
    "goal",
    "aim",
    "problem",
    "example",
    "result",
    "reason",
    "remark",
    "warning",
    "answer",
    "exercise",
    "objective",
    "advantage",
    "rappel",
    "chapitre",
    "chapter",
    "figure",
    "tableau",
    "table",
    "important",
    "idee",
    "idea",
    "beaucoup",
    "plusieurs",
    "quelques",
    "certains",
    "certaines",
    "chaque",
    "many",
    "several",
    "some",
    "each",
];
// "La formule est la suivante", "is the most…" announce or compare, they do not define.
const SUPERLATIVES: &[&str] = &[
    "peu",
    "little",
    "premiers",
    "premieres",
    "suivant",
    "suivante",
    "suivants",
    "suivantes",
    "following",
    "plus",
    "moins",
    "seul",
    "seule",
    "premier",
    "premiere",
    "meme",
    "most",
    "least",
    "only",
    "first",
    "same",
];

/// Finds the term defined by `sentence` and returns its range. Deliberately
/// strict: an unrecognised definition is only missed, a wrong one misleads.
pub fn find(sentence: &str, language: Language) -> Option<Span> {
    let tokens = tokenize(sentence);
    let from = skip_prefix(&tokens, language);
    let t = &tokens[from..];
    let term = match language {
        Language::French => french(t, sentence),
        Language::English => english(t, sentence),
    }?;
    valid(term, language).then(|| Span::new(term[0].span.start, term[term.len() - 1].span.end))
}

fn is(token: Option<&Token>, any: &[&str]) -> bool {
    token.is_some_and(|t| any.contains(&t.folded.as_str()))
}

fn seq(tokens: &[Token], at: usize, pattern: &[&[&str]]) -> bool {
    pattern.iter().enumerate().all(|(k, any)| is(tokens.get(at + k), any))
}

/// Skips "Définition :" and openings such as "En biologie,".
fn skip_prefix(t: &[Token], language: Language) -> usize {
    if is(t.first(), &["definition"]) && is(t.get(1), &[":"]) {
        return 2;
    }
    let openers: &[&str] = match language {
        Language::French => &["en", "dans", "chez", "pour"],
        Language::English => &["in", "for", "within"],
    };
    if is(t.first(), openers) {
        if let Some(comma) = t.iter().take(8).position(|x| x.folded == ",") {
            return comma + 1;
        }
    }
    0
}

fn strip_det<'a>(t: &'a [Token], det: &[&str]) -> &'a [Token] {
    if is(t.first(), det) {
        &t[1..]
    } else {
        t
    }
}

fn french<'a>(t: &'a [Token], text: &str) -> Option<&'a [Token]> {
    // "On appelle X le/la…"
    if seq(t, 0, &[&["on"], &["appelle", "nomme"]]) {
        let rest = strip_det(&t[2..], FR_DET);
        let end = rest.iter().position(|x| {
            x.kind == TokenKind::Symbol
                || FR_DET.contains(&x.folded.as_str())
                || ["tout", "toute", "ce"].contains(&x.folded.as_str())
        })?;
        // "On appelle noyau de la cellule la partie…": a determiner after "de" belongs to the term.
        let end = if end > 0 && rest[end - 1].folded == "de" {
            end + 1
                + rest[end + 1..]
                    .iter()
                    .position(|x| FR_DET.contains(&x.folded.as_str()) || x.kind == TokenKind::Symbol)?
        } else {
            end
        };
        return Some(&rest[..end]);
    }
    for i in 1..t.len().min(MAX_TERM + 3) {
        let cue = seq(
            t,
            i,
            &[&["est", "sont"], &["un", "une", "le", "la", "l'", "les", "des"]],
        ) && !is(t.get(i + 2), SUPERLATIVES)
            && !(is(t.get(i + 2), &["un", "une"]) && is(t.get(i + 3), &["des"]));
        let cue = cue
            || is(t.get(i), &["designe", "designent"])
            || seq(t, i, &[&["se"], &["definit", "definissent"], &["comme", "par"]])
            || seq(
                t,
                i,
                &[
                    &["est", "sont"],
                    &["defini", "definie", "definis", "definies"],
                    &["comme", "par"],
                ],
            );
        if cue {
            return Some(strip_det(&t[..i], FR_DET));
        }
    }
    named_at_end(
        t,
        &["est", "sont"],
        &[
            "appele", "appelee", "appeles", "appelees", "nomme", "nommee", "nommes", "nommees",
        ],
        FR_DET,
    )
    .or_else(|| colon(t, text, FR_DET))
}

fn english<'a>(t: &'a [Token], text: &str) -> Option<&'a [Token]> {
    for i in 1..t.len().min(MAX_TERM + 3) {
        let cue = (seq(t, i, &[&["is", "are"], EN_DET]) && !is(t.get(i + 2), SUPERLATIVES))
            || seq(t, i, &[&["refers", "refer"], &["to"]])
            || is(t.get(i), &["means", "denotes"])
            || seq(t, i, &[&["is", "are"], &["defined"], &["as", "by"]]);
        if cue {
            return Some(strip_det(&t[..i], EN_DET));
        }
    }
    named_at_end(t, &["is", "are"], &["called", "termed"], EN_DET).or_else(|| colon(t, text, EN_DET))
}

/// "Ce processus est appelé X."
fn named_at_end<'a>(t: &'a [Token], be: &[&str], verbs: &[&str], det: &[&str]) -> Option<&'a [Token]> {
    let i = (3..t.len()).find(|i| is(t.get(*i), verbs) && is(t.get(i - 1), be))?;
    let rest = strip_det(&t[i + 1..], det);
    let end = rest
        .iter()
        .position(|x| x.kind == TokenKind::Symbol)
        .unwrap_or(rest.len());
    Some(&rest[..end])
}

/// Words that announce a part of a document before a colon, not a notion ("Texte : …").
const LABELS: &[&str] = &[
    "texte",
    "titre",
    "auteur",
    "source",
    "sujet",
    "question",
    "reponse",
    "exercice",
    "probleme",
    "consigne",
    "correction",
    "corrige",
    "remarque",
    "attention",
    "note",
    "nb",
    "important",
    "exemple",
    "exemples",
    "document",
    "figure",
    "tableau",
    "lecture",
    "dictee",
    "dialogue",
    "duree",
    "coefficient",
    "bareme",
    "conclusion",
    "text",
    "title",
    "author",
    "exercise",
    "problem",
    "answer",
    "warning",
    "example",
    "examples",
    "table",
    "reading",
    "duration",
];

/// Words that open a reply or an instruction, never the noun group of a definition.
const NOT_A_GLOSS_START: &[&str] = &[
    "pour", "afin", "si", "quand", "lorsque", "comme", "en", "dans", "a", "au", "aux", "chez", "avec", "sans", "oui",
    "non", "voici", "voila", "il", "ils", "elles", "for", "if", "when", "in", "with", "yes", "no", "here",
];

/// Someone speaking, or a full clause, on the right of the colon.
const SPEECH: &[&str] = &[
    "je", "j'", "tu", "nous", "vous", "il", "elle", "ils", "elles", "on", "c'", "ca", "mon", "ma", "mes", "ton", "ta",
    "tes", "notre", "nos", "votre", "vos", "i", "you", "we", "he", "she", "they", "my", "your", "our",
];

/// A definition after a colon is a noun group. "Marthe : Samedi, ce sera la fête chez nos
/// voisins" is a reply. What follows a relative pronoun is not looked at.
fn is_gloss(body: &[Token]) -> bool {
    let relatives = [
        "qui", "que", "qu'", "dont", "ou", "lequel", "laquelle", "which", "that", "who", "where",
    ];
    let head = body
        .iter()
        .take_while(|x| !relatives.contains(&x.folded.as_str()))
        .collect::<Vec<_>>();
    let speech = |k: usize| {
        SPEECH.contains(&head[k].folded.as_str())
            || (head[k].folded == "ce"
                && is(
                    head.get(k + 1).copied(),
                    &["sera", "serait", "sont", "soir", "matin", "n'"],
                ))
    };
    !is(body.first(), NOT_A_GLOSS_START) && !(0..head.len()).any(speech)
}

/// "Osmose : passage de l'eau à travers…"
fn colon<'a>(t: &'a [Token], text: &str, det: &[&str]) -> Option<&'a [Token]> {
    let i = t.iter().take(MAX_TERM + 2).position(|x| x.folded == ":")?;
    // Only a noun group may stand before the colon, not a clause ("They have one effect: they…").
    let links = ["de", "d'", "du", "des", "la", "l'", "le", "les", "of", "the", "a"];
    let noun_group = strip_det(&t[..i], det).iter().all(|x| {
        links.contains(&x.folded.as_str())
            || !(is_stopword(&x.folded, Language::French) || is_stopword(&x.folded, Language::English))
    });
    if !noun_group {
        return None;
    }
    let body = &t[i + 1..];
    if is(strip_det(&t[..i], det).first(), LABELS) || !is_gloss(body) {
        return None;
    }
    let words = body.iter().filter(|x| x.kind == TokenKind::Word).count();
    let sentence_like = body.first().is_some_and(|x| x.kind == TokenKind::Word) && !text.trim_end().ends_with('?');
    (words >= 4 && sentence_like).then(|| strip_det(&t[..i], det))
}

const INNER_DETERMINERS: &[&str] = &["un", "une", "le", "la", "l'", "les", "a", "an", "the"];
const PREPOSITIONS: &[&str] = &[
    "de", "a", "en", "sur", "dans", "par", "pour", "sous", "entre", "avec", "sans", "vers", "chez", "contre", "of",
    "in", "on", "to", "by", "for", "with", "from", "at", "into", "between", "against",
];

fn valid(term: &[Token], language: Language) -> bool {
    if term.is_empty() || term.len() > MAX_TERM || term.iter().any(|t| t.kind == TokenKind::Symbol) {
        return false;
    }
    let (first, last) = (&term[0], &term[term.len() - 1]);
    let clause = [
        "qui", "que", "qu'", "dont", "et", "ou", "which", "that", "who", "and", "or", "n'", "ne", "not",
    ];
    // "Fractions une fraction": a determiner inside a term follows a preposition, or two phrases were joined.
    let joined = term
        .windows(2)
        .any(|w| INNER_DETERMINERS.contains(&w[1].folded.as_str()) && !PREPOSITIONS.contains(&w[0].folded.as_str()));
    !joined
        && first.kind == TokenKind::Word
        && !is_stopword(&first.folded, language)
        && !is_stopword(&last.folded, language)
        && !term.iter().any(|t| GENERIC.contains(&t.folded.as_str()))
        && !term.iter().any(|t| clause.contains(&t.folded.as_str()))
        && last.folded.chars().count() > 1
}

/// A definition cut in two: what kind of thing the term is, and what sets it apart.
/// "le processus" + "par lequel les plantes…". Both are exact ranges of the sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decomposition {
    /// Kind of thing, with its determiner.
    pub category: Span,
    /// What distinguishes it.
    pub detail: Span,
}

/// Decomposes the definition of `term` (range given by [`find`]). `None` when the
/// sentence is not built as "X est un … qui …": nothing is guessed.
pub fn decompose(sentence: &str, term: Span) -> Option<Decomposition> {
    const OPENERS: &[&str] = &[
        "qui",
        "que",
        "qu'",
        "dont",
        "ou",
        "par",
        "pendant",
        "situe",
        "situee",
        "situes",
        "situees",
        "forme",
        "formee",
        "divise",
        "divisee",
        "entaille",
        "entaillee",
        "aux",
        "en",
        "where",
        "that",
        "which",
        "who",
        "made",
        "with",
        "by",
        "caused",
        "located",
    ];
    let tokens = tokenize(sentence);
    let cue = tokens.iter().position(|t| t.span.start >= term.end)?;
    let determiners = [FR_DET, EN_DET].concat();
    if !is(tokens.get(cue), &["est", "sont", "is", "are"]) || !is(tokens.get(cue + 1), &determiners) {
        return None;
    }
    let opener = (cue + 3..tokens.len()).find(|i| is(tokens.get(*i), OPENERS))?;
    let last = tokens.iter().rposition(|t| t.kind != TokenKind::Symbol)?;
    if opener > cue + 6 || last < opener + 2 || tokens[cue + 1..opener].iter().any(|t| t.kind == TokenKind::Symbol) {
        return None;
    }
    Some(Decomposition {
        category: Span::new(tokens[cue + 1].span.start, tokens[opener - 1].span.end),
        detail: Span::new(tokens[opener].span.start, tokens[last].span.end),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn term(sentence: &str, language: Language) -> Option<&str> {
        find(sentence, language).map(|s| s.slice(sentence).unwrap())
    }

    #[test]
    fn each_french_pattern() {
        let fr = |s: &'static str| term(s, Language::French);
        assert_eq!(
            fr("La photosynthèse est le processus par lequel les plantes produisent."),
            Some("photosynthèse")
        );
        assert_eq!(
            fr("On appelle noyau de la cellule la partie qui contient l'ADN."),
            Some("noyau de la cellule")
        );
        assert_eq!(
            fr("En chimie, un acide est une espèce qui cède un proton."),
            Some("acide")
        );
        assert_eq!(fr("Ce phénomène est appelé la mitose."), Some("mitose"));
        assert_eq!(fr("Osmose : passage de l'eau à travers une membrane."), Some("Osmose"));
        assert_eq!(fr("L'ADN désigne l'acide désoxyribonucléique."), Some("ADN"));
    }

    #[test]
    fn decomposition_quotes_the_sentence() {
        let cut = |s: &'static str, l| {
            let d = decompose(s, find(s, l).unwrap())?;
            Some((d.category.slice(s).unwrap(), d.detail.slice(s).unwrap()))
        };
        assert_eq!(
            cut(
                "Un fleuve est un cours d'eau qui se jette dans la mer.",
                Language::French
            ),
            Some(("un cours d'eau", "qui se jette dans la mer"))
        );
        assert_eq!(cut("L'érosion est l'usure du relief.", Language::French), None);
        assert_eq!(
            cut("Friction is a force that opposes motion.", Language::English),
            Some(("a force", "that opposes motion"))
        );
    }

    #[test]
    fn rejects_lookalikes() {
        // Lines of reading texts, seen in a real exam booklet.
        for reply in [
            "Texte Marthe : Samedi prochain, ce sera la fête chez nos voisins.",
            "Marthe : Samedi prochain, ce sera la fête chez nos voisins.",
            "Infirmier : Pour lutter contre le paludisme, il faut dormir sous une moustiquaire.",
            "Remarque : la réponse exacte demande deux opérations.",
            "Beaucoup de changements : la ville devient plus grande.",
        ] {
            assert_eq!(term(reply, Language::French), None, "{reply}");
        }
        let gloss = "Moustiquaire : rideau très fin qui nous protège des moustiques.";
        assert_eq!(term(gloss, Language::French), Some("Moustiquaire"));
        let fr = |s: &'static str| term(s, Language::French);
        assert_eq!(fr("C'est une cellule."), None);
        assert_eq!(fr("Elle est une partie du corps."), None);
        assert_eq!(fr("Le but est la compréhension."), None);
        assert_eq!(fr("Le Nil est le plus long fleuve."), None);
        assert_eq!(fr("La cellule n'est pas un organe."), None);
        assert_eq!(term("It is a cell.", Language::English), None);
        assert_eq!(
            term(
                "Snowshoes have the opposite effect: they spread the weight.",
                Language::English
            ),
            None
        );
    }

    #[test]
    fn each_english_pattern() {
        let en = |s: &'static str| term(s, Language::English);
        assert_eq!(en("A cell is the basic unit of life."), Some("cell"));
        assert_eq!(en("Osmosis refers to the movement of water."), Some("Osmosis"));
        assert_eq!(
            en("Velocity is defined as the rate of change of position."),
            Some("Velocity")
        );
        assert_eq!(en("This process is called mitosis."), Some("mitosis"));
    }
}
