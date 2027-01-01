//! Second opinion on every exercise.
//!
//! Written without the functions of the generator, so that one mistake does not
//! hide in both. It starts from what the learner will see and from the document.

use crate::{Body, Exercise, Masked, Term};
use divcore::{Document, KnowledgeBase};
use std::collections::HashSet;
use text_engine::{content_stems, fold};

/// Checks one exercise. To check many of them, see [`Auditor`].
pub fn audit(exercise: &Exercise, kb: &KnowledgeBase, document: &Document) -> Result<(), String> {
    Auditor::new(kb, document).check(exercise)
}

/// Checks exercises against one document.
pub struct Auditor<'a> {
    kb: &'a KnowledgeBase,
    document: &'a Document,
    /// Every sentence, reduced to its letters and digits.
    written: HashSet<String>,
}

impl<'a> Auditor<'a> {
    /// Reads the sentences of the document once.
    pub fn new(kb: &'a KnowledgeBase, document: &'a Document) -> Self {
        Self {
            kb,
            document,
            written: kb.sentences().iter().map(|s| squeeze(&s.text)).collect(),
        }
    }

    /// The error says what is wrong.
    pub fn check(&self, exercise: &Exercise) -> Result<(), String> {
        check(self, exercise)
    }
}

fn check(auditor: &Auditor, exercise: &Exercise) -> Result<(), String> {
    let (kb, document) = (auditor.kb, auditor.document);
    let ensure = |ok: bool, why: &str| if ok { Ok(()) } else { Err(why.to_string()) };
    let sentence = |clue: &Masked| -> Result<String, String> {
        let known = kb.sentences().get(clue.sentence).ok_or("unknown sentence")?;
        ensure(
            !document.is_doubtful(known.source),
            "the question holds a formula that may be misread",
        )?;
        let quoted = document.quote(known.source).ok_or("sentence outside the document")?;
        let rebuilt = format!("{}{}{}", clue.before, clue.hidden, clue.after);
        ensure(rebuilt == quoted, "the question is not a sentence of the document")?;
        let visible = stems(kb, &format!("{} {}", clue.before, clue.after));
        ensure(
            !stems(kb, &clue.hidden).iter().any(|w| visible.contains(w)),
            "the answer can be read in the question",
        )?;
        ensure(visible.len() >= 3, "the question says too little")?;
        Ok(quoted)
    };
    // A wrong answer that makes another sentence of the document is not wrong.
    let written = |clue: &Masked, label: &str| {
        let candidate = squeeze(&format!("{} {} {}", clue.before, label, clue.after));
        auditor.written.contains(&candidate)
    };
    let real = |term: &Term| -> Result<(), String> {
        let concept = kb.concepts().get(term.concept).ok_or("unknown notion")?;
        ensure(
            stems(kb, &term.label) == concept.key,
            "a proposed answer is not a notion of the document",
        )
    };
    let wrong = |clue: &Masked, term: &Term| -> Result<(), String> {
        real(term)?;
        ensure(
            !written(clue, &term.label),
            "a wrong answer is right elsewhere in the document",
        )?;
        let shown = stems(kb, &format!("{} {}", clue.before, clue.after));
        for d in kb.concepts()[term.concept]
            .definitions
            .iter()
            .map(|d| kb.definitions()[*d].sentence)
        {
            let own: Vec<String> = kb
                .stems(d)
                .iter()
                .filter(|w| !kb.concepts()[term.concept].key.contains(w))
                .cloned()
                .collect();
            ensure(
                overlap(&shown, &own) <= 0.6,
                "a wrong answer has almost the same definition",
            )?;
        }
        Ok(())
    };

    match &exercise.body {
        Body::Choice { clue, options, correct } => {
            sentence(clue)?;
            let answer = options.get(*correct).ok_or("no right answer")?;
            real(answer)?;
            ensure(
                names(&clue.hidden, &answer.label),
                "the right answer is not the hidden term",
            )?;
            ensure(
                options.len() >= 3 && all_different(options.iter().map(|o| o.label.as_str())),
                "answers repeat",
            )?;
            for (i, option) in options.iter().enumerate() {
                if i != *correct {
                    wrong(clue, option)?;
                }
            }
        }
        Body::Recall { clue, answer } => {
            sentence(clue)?;
            real(answer)?;
            ensure(names(&clue.hidden, &answer.label), "the answer is not the hidden term")?;
            ensure(
                crate::recall::check(&answer.label, &answer.label) == crate::recall::Match::Exact,
                "the term cannot be typed",
            )?;
        }
        Body::TrueFalse { clue, proposed, answer } => {
            sentence(clue)?;
            real(answer)?;
            ensure(names(&clue.hidden, &answer.label), "the answer is not the defined term")?;
            if proposed.concept != answer.concept {
                wrong(clue, proposed)?;
            } else {
                ensure(proposed == answer, "same notion, two names")?;
            }
        }
        Body::FillBlanks { clues, bank, answers } => {
            ensure(
                clues.len() >= 2 && answers.len() == clues.len(),
                "gaps and answers differ",
            )?;
            ensure(all_different(bank.iter().map(String::as_str)), "words repeat")?;
            ensure(
                answers.iter().collect::<HashSet<_>>().len() == answers.len(),
                "one word fills two gaps",
            )?;
            for (clue, answer) in clues.iter().zip(answers) {
                sentence(clue)?;
                ensure(
                    bank.get(*answer).is_some_and(|w| names(&clue.hidden, w)),
                    "a gap has the wrong word",
                )?;
                for (i, word) in bank.iter().enumerate() {
                    ensure(i == *answer || !written(clue, word), "another word also fits")?;
                }
            }
        }
        Body::Matching { terms, clues, answers } => {
            ensure(
                terms.len() >= 3 && terms.len() == clues.len() && answers.len() == terms.len(),
                "sides differ",
            )?;
            ensure(
                answers.iter().collect::<HashSet<_>>().len() == answers.len(),
                "two terms share a definition",
            )?;
            for (t, term) in terms.iter().enumerate() {
                real(term)?;
                for (c, clue) in clues.iter().enumerate() {
                    if answers[t] == c {
                        sentence(clue)?;
                        ensure(names(&clue.hidden, &term.label), "a term has the wrong definition")?;
                    } else {
                        wrong(clue, term)?;
                    }
                }
            }
        }
    }
    ensure(
        !exercise.concepts.is_empty() && !exercise.evidence().is_empty(),
        "no evidence",
    )
}

fn stems(kb: &KnowledgeBase, text: &str) -> Vec<String> {
    content_stems(text, kb.language())
        .into_iter()
        .filter(|w| w.chars().count() > 1)
        .collect()
}

/// Whether the hidden text is the term, with at most an article in front.
fn names(hidden: &str, label: &str) -> bool {
    let (hidden, label) = (fold(hidden), fold(label));
    let article = hidden.strip_suffix(label.as_str()).map(|a| a.trim().to_string());
    const ARTICLES: &[&str] = &["", "le", "la", "les", "l'", "un", "une", "des", "du", "the", "a", "an"];
    article.is_some_and(|a| ARTICLES.contains(&a.as_str()))
}

fn squeeze(text: &str) -> String {
    fold(text).chars().filter(|c| c.is_alphanumeric()).collect()
}

fn all_different<'a>(labels: impl Iterator<Item = &'a str>) -> bool {
    let mut seen = HashSet::new();
    labels.map(squeeze).all(|l| !l.is_empty() && seen.insert(l))
}

/// Shared words over the shorter of the two lists.
fn overlap(a: &[String], b: &[String]) -> f64 {
    let (a, b): (HashSet<_>, HashSet<_>) = (a.iter().collect(), b.iter().collect());
    let smaller = a.len().min(b.len());
    if smaller == 0 {
        0.0
    } else {
        a.intersection(&b).count() as f64 / smaller as f64
    }
}
