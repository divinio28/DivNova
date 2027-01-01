//! Concepts: candidate noun groups, ranking and location of their mentions.

use super::{Concept, Definition, Section, Sentence};
use crate::{DivError, SourceRef, Watch};
use std::collections::{HashMap, HashSet};
use text_engine::{is_stopword, stem, tokenize, Language, Token, TokenKind};

const MAX_CONCEPTS: usize = 150;
const MAX_WORDS: usize = 3;
/// How often the work is asked whether it must stop, in sentences or notions.
const CHECK_EVERY: usize = 512;

const FR_DET: &[&str] = &[
    "le", "la", "les", "l'", "un", "une", "des", "du", "au", "aux", "ce", "cet", "cette", "ces", "son", "sa", "ses",
    "leur", "leurs", "chaque",
];
const EN_DET: &[&str] = &["the", "a", "an", "this", "these", "its", "their", "each", "every"];
const FR_LINK: &[&str] = &["de", "d'", "du", "des"];
const EN_LINK: &[&str] = &["of"];
const ARTICLES: &[&str] = &["la", "l'", "les", "le", "the"];

/// Tokens of a sentence with the stems needed for matching.
pub(crate) struct Analyzed {
    pub tokens: Vec<Token>,
    /// Stem of content words, `None` for everything else.
    pub stems: Vec<Option<String>>,
}

pub(crate) fn analyze(text: &str, language: Language) -> Analyzed {
    let tokens = tokenize(text);
    let stems = tokens
        .iter()
        .map(|t| {
            let content =
                t.kind == TokenKind::Word && t.folded.chars().count() > 1 && !is_stopword(&t.folded, language);
            content.then(|| stem(&t.folded, language))
        })
        .collect();
    Analyzed { tokens, stems }
}

/// Identity of a term: the stems of its content words.
pub fn key_of(text: &str, language: Language) -> Vec<String> {
    analyze(text, language).stems.into_iter().flatten().collect()
}

/// Index of the content word that continues a group after token `i`:
/// "énergie lumineuse", "membrane de la cellule".
fn next_in_group(a: &Analyzed, i: usize, language: Language) -> Option<usize> {
    let link = if language == Language::French { FR_LINK } else { EN_LINK };
    let mut j = i + 1;
    if a.tokens.get(j).is_some_and(|t| link.contains(&t.folded.as_str())) {
        j += 1;
        if a.tokens.get(j).is_some_and(|t| ARTICLES.contains(&t.folded.as_str())) {
            j += 1;
        }
    }
    a.stems.get(j)?.as_ref().map(|_| j)
}

/// All groups starting at token `i`, from one word to [`MAX_WORDS`], as
/// (key, last token).
fn groups(a: &Analyzed, i: usize, max: usize, language: Language) -> Vec<(Vec<String>, usize)> {
    let Some(first) = &a.stems[i] else { return Vec::new() };
    let mut out = vec![(vec![first.clone()], i)];
    let mut last = i;
    while out.len() < max {
        let Some(next) = next_in_group(a, last, language) else {
            break;
        };
        let mut key = out[out.len() - 1].0.clone();
        key.extend(a.stems[next].clone());
        out.push((key, next));
        last = next;
    }
    out
}

/// "les cellules l'utilisent": here `l'` is a pronoun and the word is a verb.
fn is_verb_after_pronoun(tokens: &[Token], i: usize) -> bool {
    const NOUNS: &[&str] = &[
        "argent",
        "agent",
        "accent",
        "orient",
        "occident",
        "adolescent",
        "accident",
        "incident",
        "antecedent",
        "affluent",
    ];
    let word = tokens[i].folded.as_str();
    tokens[i - 1].folded == "l'" && word.ends_with("ent") && !word.ends_with("ment") && !NOUNS.contains(&word)
}

// Words that hold no notion of their own, and adjectives placed before the noun.
const HOLLOW: &[&str] = &[
    "ensemble",
    "endroit",
    "niveau",
    "type",
    "sorte",
    "cas",
    "fait",
    "nombre",
    "partie",
    "forme",
    "facon",
    "maniere",
    "fois",
    "chose",
    "exemple",
    "moyen",
    "moment",
    "debut",
    "fin",
    "suite",
    "reste",
    "plupart",
    "meme",
    "autre",
    "autres",
    "forte",
    "fort",
    "fortes",
    "forts",
    "grand",
    "grande",
    "grands",
    "grandes",
    "petit",
    "petite",
    "petits",
    "petites",
    "nouveau",
    "nouvelle",
    "nouveaux",
    "nouvelles",
    "bon",
    "bonne",
    "premier",
    "premiere",
    "dernier",
    "derniere",
    "principal",
    "principale",
    "principaux",
    "principales",
    "certain",
    "certaine",
    "certains",
    "certaines",
    "different",
    "differents",
    "differentes",
    "kind",
    "way",
    "number",
    "part",
    "set",
    "place",
    "thing",
    "example",
    "end",
    "rest",
    "same",
    "first",
    "last",
    "new",
    "large",
    "small",
    "great",
    "main",
    "certain",
    "different",
    "opposite",
    "total",
];

#[derive(Default)]
struct Count {
    total: usize,
    after_determiner: usize,
}

/// `raws` are the exact passages behind `sentences`.
pub(crate) fn extract(
    sentences: &[Sentence],
    raws: &[&str],
    analyzed: &[Analyzed],
    sections: &[Section],
    definitions: &[Definition],
    language: Language,
    watch: &Watch,
) -> Result<Vec<Concept>, DivError> {
    let det = if language == Language::French { FR_DET } else { EN_DET };
    let mut counts: HashMap<Vec<String>, Count> = HashMap::new();
    for (s, a) in analyzed.iter().enumerate() {
        if s.is_multiple_of(CHECK_EVERY) {
            watch.check()?;
        }
        for i in 0..a.tokens.len() {
            if HOLLOW.contains(&a.tokens[i].folded.as_str()) {
                continue;
            }
            let determined =
                i > 0 && det.contains(&a.tokens[i - 1].folded.as_str()) && !is_verb_after_pronoun(&a.tokens, i);
            for (key, _) in groups(a, i, MAX_WORDS, language) {
                let c = counts.entry(key).or_default();
                c.total += 1;
                c.after_determiner += usize::from(determined);
            }
        }
    }
    let defined: HashSet<Vec<String>> = definitions.iter().map(|d| key_of(&d.term, language)).collect();
    let titles: HashSet<String> = sections
        .iter()
        .filter_map(|s| s.title.as_ref())
        .flat_map(|(t, _)| key_of(t, language))
        .collect();

    // Without a part-of-speech tagger, "often follows a determiner" is what
    // separates nouns from verbs. English also uses bare plurals.
    let noun_like = |c: &Count| {
        let share = c.after_determiner as f64 / c.total as f64;
        c.total >= 2 && (share >= 0.3 || (language == Language::English && c.total >= 3 && share > 0.0))
    };
    let mut keys: Vec<(Vec<String>, f64)> = counts
        .iter()
        .filter(|(key, c)| defined.contains(*key) || (noun_like(c) && key.iter().all(|s| s.chars().count() > 2)))
        .map(|(key, c)| {
            let in_title = key.iter().all(|s| titles.contains(s));
            let score = (1.0 + c.total as f64).ln() * (1.0 + 0.4 * (key.len() - 1) as f64)
                + if defined.contains(key) { 1.5 } else { 0.0 }
                + if in_title { 1.0 } else { 0.0 };
            (key.clone(), score)
        })
        .collect();
    // Defined terms longer than MAX_WORDS are not in `counts`.
    for key in &defined {
        if !key.is_empty() && !counts.contains_key(key) {
            keys.push((key.clone(), 2.2));
        }
    }
    // "énergie lumineuse" makes "énergie" redundant when it nearly always appears inside it.
    let longer: Vec<(Vec<String>, usize)> = keys
        .iter()
        .filter(|(k, _)| k.len() > 1)
        .map(|(k, _)| (k.clone(), counts.get(k).map_or(1, |c| c.total)))
        .collect();
    let (mut seen, mut stopped) = (0usize, Ok(()));
    keys.retain(|(key, _)| {
        seen += 1;
        if seen.is_multiple_of(CHECK_EVERY) && stopped.is_ok() {
            stopped = watch.check();
        }
        if stopped.is_err() {
            return false;
        }
        let total = counts.get(key).map_or(1, |c| c.total);
        defined.contains(key)
            || !longer
                .iter()
                .any(|(l, n)| l.len() > key.len() && l.windows(key.len()).any(|w| w == key) && n * 10 >= total * 8)
    });
    stopped?;
    keys.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    keys.truncate(MAX_CONCEPTS);

    let position: HashMap<&Vec<String>, usize> = keys.iter().enumerate().map(|(i, (k, _))| (k, i)).collect();
    let longest = keys.iter().map(|(k, _)| k.len()).max().unwrap_or(1);
    let mut mentions: Vec<Vec<(usize, SourceRef)>> = vec![Vec::new(); keys.len()];
    let mut forms: Vec<HashMap<String, usize>> = vec![HashMap::new(); keys.len()];
    for (s, a) in analyzed.iter().enumerate() {
        if s.is_multiple_of(CHECK_EVERY) {
            watch.check()?;
        }
        for i in 0..a.tokens.len() {
            for (key, last) in groups(a, i, longest, language) {
                if let Some(c) = position.get(&key) {
                    let span = text_engine::Span::new(a.tokens[i].span.start, a.tokens[last].span.end);
                    let source = sentences[s].source;
                    mentions[*c].push((
                        s,
                        SourceRef {
                            page: source.page,
                            span: span.shift(source.span.start),
                        },
                    ));
                    let form = text_engine::clean(&raws[s][span.start..span.end]);
                    *forms[*c].entry(form).or_default() += 1;
                }
            }
        }
    }
    Ok(keys
        .into_iter()
        .zip(mentions)
        .zip(forms)
        .filter(|((_, m), _)| !m.is_empty())
        .map(|(((key, score), mentions), forms)| {
            // A lower-case form shows that a capital only came from the start of a sentence.
            let lower = forms.keys().any(|f| f.starts_with(char::is_lowercase));
            // Most frequent form; ties go to the shortest, then alphabetical, to stay deterministic.
            let label = forms
                .into_iter()
                .filter(|(f, _)| !lower || f.starts_with(char::is_lowercase))
                .min_by(|a, b| b.1.cmp(&a.1).then(a.0.len().cmp(&b.0.len())).then(a.0.cmp(&b.0)))
                .map(|f| f.0)
                .unwrap_or_default();
            let definitions = (0..definitions.len())
                .filter(|d| key_of(&definitions[*d].term, language) == key)
                .collect();
            Concept {
                label,
                key,
                score,
                mentions,
                definitions,
            }
        })
        .collect())
}
