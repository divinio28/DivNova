//! Subject of a course, recognised from the vocabulary it uses.
//!
//! Each subject has a list of characteristic words in each language. A text is
//! given a subject only when enough different words point to it and no other
//! subject comes close. Otherwise the answer is "not identified": the learner is
//! asked, never told something the text does not support.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::OnceLock;

use text_engine::{clean, fold, is_stopword, stem, tokenize, Language, Token, TokenKind};

/// Subjects DivNova can recognise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Subject {
    /// Mathematics and statistics.
    Mathematics,
    /// Physics and chemistry.
    PhysicsChemistry,
    /// Life and Earth sciences.
    Biology,
    /// Programming, databases, networks and security.
    Computing,
    /// Electronics, mechanics and engineering.
    Technology,
    /// Farming, soils and livestock.
    Agriculture,
    /// History.
    History,
    /// Geography.
    Geography,
    /// Grammar, vocabulary and writing.
    Language,
    /// Novels, poetry and theatre.
    Literature,
    /// Philosophy.
    Philosophy,
    /// Economics and management.
    Economics,
    /// Accounting.
    Accounting,
    /// Law.
    Law,
    /// Sociology, psychology and anthropology.
    SocialSciences,
}

impl Subject {
    /// Every subject, in the order shown to the learner.
    pub const ALL: [Self; 15] = [
        Self::Mathematics,
        Self::PhysicsChemistry,
        Self::Biology,
        Self::Computing,
        Self::Technology,
        Self::Agriculture,
        Self::History,
        Self::Geography,
        Self::Language,
        Self::Literature,
        Self::Philosophy,
        Self::Economics,
        Self::Accounting,
        Self::Law,
        Self::SocialSciences,
    ];

    /// Stable name, stored with the course.
    pub fn id(self) -> &'static str {
        match self {
            Self::Mathematics => "mathematics",
            Self::PhysicsChemistry => "physics-chemistry",
            Self::Biology => "biology",
            Self::Computing => "computing",
            Self::Technology => "technology",
            Self::Agriculture => "agriculture",
            Self::History => "history",
            Self::Geography => "geography",
            Self::Language => "language",
            Self::Literature => "literature",
            Self::Philosophy => "philosophy",
            Self::Economics => "economics",
            Self::Accounting => "accounting",
            Self::Law => "law",
            Self::SocialSciences => "social-sciences",
        }
    }

    /// Subject with this stable name.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.id() == id)
    }
}

/// How sure the recognition is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Confidence {
    /// The words point to it, but another subject is not far.
    Likely,
    /// Many words point to it and no other subject is close.
    Sure,
}

/// One subject and what speaks for it.
#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    /// Subject.
    pub subject: Subject,
    /// Part of the evidence that points to it, between 0 and 1.
    pub share: f64,
    /// Words that point to it, as the text writes them, strongest first.
    pub words: Vec<String>,
}

/// What the vocabulary of a text says about its subject.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Recognition {
    /// Subject, or `None` when the text does not say enough.
    pub subject: Option<(Subject, Confidence)>,
    /// Subjects with some evidence, best first.
    pub candidates: Vec<Candidate>,
}

/// Different words a subject needs before it is considered.
const MIN_WORDS: usize = 4;
/// Evidence needed per root of the length: the longer the text, the more words it
/// meets by chance.
const MIN_STRENGTH: f64 = 0.2;
/// How far the best subject must be above the second one.
const MIN_LEAD: f64 = 1.6;
/// The same between two subjects known to be mistaken for each other. Below it
/// the learner is asked, with both names suggested.
const NEIGHBOUR_LEAD: f64 = 2.2;
const SURE_LEAD: f64 = 2.5;
const SURE_WORDS: usize = 8;

/// Value of an everyday word next to a characteristic one.
const EVERYDAY: f64 = 0.3;
/// Value of the name of a subject. A physics course is full of equations and
/// angles, but only it keeps saying "physics".
const NAME: f64 = 4.0;
/// Value of each different past year for history, and how many are counted.
const YEAR: f64 = 0.6;
const MAX_YEARS: usize = 12;

/// Subjects that share a large part of their vocabulary, seen in the errors of
/// docs/benchmarks/SUBJECT_RECOGNITION.md. Mathematics is there often because
/// many subjects calculate.
const NEIGHBOURS: [(Subject, &[Subject]); 8] = {
    use Subject::*;
    [
        (
            Mathematics,
            &[PhysicsChemistry, Economics, SocialSciences, Computing, Technology],
        ),
        (Biology, &[SocialSciences, PhysicsChemistry, Agriculture, Geography]),
        (Technology, &[PhysicsChemistry, Computing]),
        (Economics, &[Accounting, SocialSciences, Law, Computing]),
        (SocialSciences, &[Philosophy, History, Law]),
        (History, &[Geography, Law]),
        (Language, &[Literature]),
        (Literature, &[Philosophy]),
    ]
};

fn neighbours(a: Subject, b: Subject) -> bool {
    NEIGHBOURS
        .iter()
        .any(|(s, others)| (*s == a && others.contains(&b)) || (*s == b && others.contains(&a)))
}

struct Lexicon {
    /// Expression (stems joined by a space) to the subjects it points to, and
    /// its value for each.
    terms: HashMap<String, Vec<(Subject, f64)>>,
}

impl Lexicon {
    fn parse(source: &str, language: Language) -> Self {
        let mut terms: HashMap<String, Vec<(Subject, f64)>> = HashMap::new();
        let mut subject = None;
        for line in source
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
        {
            if let Some(id) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                subject = Subject::from_id(id);
                continue;
            }
            let Some(subject) = subject else { continue };
            for term in line.split_whitespace() {
                let (value, term) = match term.strip_prefix('~') {
                    Some(word) => (EVERYDAY, word),
                    None => term.strip_prefix('!').map_or((1.0, term), |word| (NAME, word)),
                };
                let key = stems(&term.replace('_', " "), language).join(" ");
                let subjects = terms.entry(key).or_default();
                if subjects.iter().all(|(s, _)| *s != subject) {
                    subjects.push((subject, value));
                }
            }
        }
        Self { terms }
    }

    fn of(language: Language) -> &'static Self {
        static FRENCH: OnceLock<Lexicon> = OnceLock::new();
        static ENGLISH: OnceLock<Lexicon> = OnceLock::new();
        match language {
            Language::French => FRENCH.get_or_init(|| Self::parse(include_str!("subject_fr.txt"), language)),
            Language::English => ENGLISH.get_or_init(|| Self::parse(include_str!("subject_en.txt"), language)),
        }
    }
}

/// Stems of all the words, small ones included: expressions need them.
fn stems(text: &str, language: Language) -> Vec<String> {
    tokenize(text)
        .iter()
        .filter(|t| t.kind != TokenKind::Symbol)
        .map(|t| stem(&fold(&t.folded), language))
        .collect()
}

/// Longest expression of the lexicon, in words.
const LONGEST: usize = 5;
/// Past this many words a text is read in parts of about `PART` words.
const LONG: usize = 3000;
const PART: usize = 1500;
/// Part of the evidence a subject named by the title must have in the text.
const TITLE_SHARE: f64 = 0.15;

/// Words that name a subject in the title of a course or of its file.
const TITLES: [(Subject, &[&str]); 13] = [
    (
        Subject::Mathematics,
        &[
            "maths",
            "math",
            "mathematiques",
            "mathematics",
            "algebre",
            "algebra",
            "geometrie",
            "geometry",
        ],
    ),
    (
        Subject::PhysicsChemistry,
        &["physique", "chimie", "physique-chimie", "physics", "chemistry"],
    ),
    (Subject::Biology, &["svt", "biologie", "biology", "geologie", "geology"]),
    (
        Subject::Computing,
        &["informatique", "programmation", "computing", "programming", "nsi"],
    ),
    (
        Subject::Technology,
        &[
            "electronique",
            "electrotechnique",
            "electronics",
            "technologie",
            "technology",
        ],
    ),
    (Subject::Agriculture, &["agriculture", "agronomie", "agronomy"]),
    (Subject::History, &["histoire", "history"]),
    (Subject::Geography, &["geographie", "geography", "geo"]),
    (Subject::Philosophy, &["philosophie", "philosophy", "philo"]),
    (
        Subject::Economics,
        &["economie", "economics", "macroeconomie", "microeconomie"],
    ),
    (Subject::Accounting, &["comptabilite", "compta", "accounting"]),
    (Subject::Law, &["droit", "law"]),
    (
        Subject::SocialSciences,
        &["sociologie", "sociology", "psychologie", "psychology"],
    ),
];

fn past_year(word: &str) -> bool {
    word.len() == 4 && word.parse::<u32>().is_ok_and(|y| (1000..1980).contains(&y))
}

/// Subject named by a title, when it names exactly one.
fn named_by(title: &str) -> Option<Subject> {
    // File names join words with `_` and `-`: "cours_maths-3e".
    let words: Vec<String> = fold(title)
        .split(|c: char| !c.is_alphabetic())
        .map(str::to_string)
        .collect();
    let mut named = TITLES
        .iter()
        .filter(|(_, names)| words.iter().any(|w| names.contains(&w.as_str())))
        .map(|(s, _)| *s);
    let first = named.next()?;
    named.next().is_none().then_some(first)
}

/// Recognises the subject of a text written in `language`. The title, which may
/// be empty, settles a doubt but never replaces the text.
pub fn recognize(title: &str, text: &str, language: Language) -> Recognition {
    let tokens: Vec<Token> = tokenize(text)
        .into_iter()
        .filter(|t| t.kind != TokenKind::Symbol)
        .collect();
    let words: Vec<String> = tokens.iter().map(|t| stem(&t.folded, language)).collect();
    if words.len() <= LONG {
        let (mut candidates, total) = weigh(text, &tokens, &words, language);
        let strength = total / (words.len().max(1) as f64).sqrt();
        let subject = settle(title, &mut candidates, strength, MIN_LEAD, NEIGHBOUR_LEAD);
        return Recognition { subject, candidates };
    }
    // A long course meets the words of every subject. It is read part by part,
    // and each part speaks mostly for the subject it supports best.
    let parts = words.len() / PART;
    let size = words.len().div_ceil(parts);
    let mut merged: BTreeMap<Subject, (f64, BTreeMap<String, usize>)> = BTreeMap::new();
    let mut strength = 0.0;
    for (tokens, words) in tokens.chunks(size).zip(words.chunks(size)) {
        let (candidates, total) = weigh(text, tokens, words, language);
        strength += total / (words.len() as f64).sqrt() / parts as f64;
        let squares: f64 = candidates.iter().map(|c| c.share * c.share).sum();
        for candidate in candidates {
            let (share, found) = merged.entry(candidate.subject).or_default();
            *share += candidate.share * candidate.share / squares / parts as f64;
            for word in candidate.words.into_iter().take(SURE_WORDS) {
                *found.entry(word).or_default() += 1;
            }
        }
    }
    let mut candidates: Vec<Candidate> = merged
        .into_iter()
        .map(|(subject, (share, found))| {
            let mut found: Vec<_> = found.into_iter().collect();
            found.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            Candidate {
                subject,
                share,
                words: found.into_iter().map(|(w, _)| w).collect(),
            }
        })
        .collect();
    candidates.sort_by(|a, b| b.share.total_cmp(&a.share).then(a.subject.cmp(&b.subject)));
    let subject = settle(title, &mut candidates, strength, MIN_LEAD, MIN_LEAD);
    Recognition { subject, candidates }
}

/// Evidence for each subject in a run of words, best first, and its total.
fn weigh(text: &str, tokens: &[Token], words: &[String], language: Language) -> (Vec<Candidate>, f64) {
    let lexicon = Lexicon::of(language);
    // Expression, how many times it occurs, and how it is first written.
    let mut counts: HashMap<&str, (usize, &str)> = HashMap::new();
    let mut i = 0;
    while i < words.len() {
        // The longest expression wins: "champ lexical" says nothing about a field.
        let found = (1..=LONGEST.min(words.len() - i)).rev().find_map(|n| {
            let (key, _) = lexicon.terms.get_key_value(&words[i..i + n].join(" "))?;
            Some((key.as_str(), n))
        });
        match found {
            // Without accents some words meet a small word: "maïs" and "mais".
            Some((key, 1)) if is_stopword(key, language) => i += 1,
            Some((key, n)) => {
                let written = &text[tokens[i].span.start..tokens[i + n - 1].span.end];
                counts.entry(key).or_insert((0, written)).0 += 1;
                i += n;
            }
            None => i += 1,
        }
    }

    let mut evidence: HashMap<Subject, Vec<(f64, &str)>> = HashMap::new();
    for (key, (count, written)) in counts {
        let subjects = &lexicon.terms[key];
        // Repeating a word adds less and less; sharing it divides its value;
        // an expression says more than a single word.
        let expression = if key.contains(' ') { 1.5 } else { 1.0 };
        let value = (count as f64).sqrt().min(4.0) * expression / subjects.len() as f64;
        for (subject, weight) in subjects {
            evidence.entry(*subject).or_default().push((value * weight, written));
        }
    }
    let years: BTreeSet<&str> = words.iter().map(String::as_str).filter(|w| past_year(w)).collect();
    if let Some(found) = evidence.get_mut(&Subject::History) {
        // Dates support a history vocabulary; alone they prove nothing.
        found.extend(years.into_iter().take(MAX_YEARS).map(|y| (YEAR, y)));
    }
    let total: f64 = evidence.values().flatten().map(|(v, _)| v).sum();
    let mut candidates: Vec<Candidate> = evidence
        .into_iter()
        .map(|(subject, mut found)| {
            found.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(b.1)));
            Candidate {
                subject,
                share: found.iter().map(|(v, _)| v).sum::<f64>() / total,
                words: found.iter().map(|(_, w)| clean(w)).collect(),
            }
        })
        .collect();
    candidates.sort_by(|a, b| b.share.total_cmp(&a.share).then(a.subject.cmp(&b.subject)));

    (candidates, total)
}

fn settle(
    title: &str,
    candidates: &mut [Candidate],
    strength: f64,
    lead: f64,
    neighbour_lead: f64,
) -> Option<(Subject, Confidence)> {
    let named = named_by(title);
    if let Some(i) = candidates
        .iter()
        .position(|c| Some(c.subject) == named && c.share >= TITLE_SHARE)
    {
        candidates[..=i].rotate_right(1);
        let sure = i == 0 && candidates[0].words.len() >= SURE_WORDS;
        return Some((
            candidates[0].subject,
            if sure { Confidence::Sure } else { Confidence::Likely },
        ));
    }
    let best = candidates.first()?;
    let second = candidates.get(1).map_or(0.0, |c| c.share);
    let close = candidates.get(1).is_some_and(|c| neighbours(best.subject, c.subject));
    let lead = if close { neighbour_lead } else { lead };
    let strength = best.share * strength;
    if best.words.len() < MIN_WORDS || strength < MIN_STRENGTH || best.share < second * lead {
        return None;
    }
    let sure = best.share >= second * SURE_LEAD && best.words.len() >= SURE_WORDS;
    Some((best.subject, if sure { Confidence::Sure } else { Confidence::Likely }))
}
