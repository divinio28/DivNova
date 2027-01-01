//! Follows a simulated learner through a real document and checks each stage.
//!
//! ```text
//! cargo run --release -p progress-engine --example journey -- course.pdf…
//! ```
//!
//! For each file, one `COURSE` line with what happened, then one `QUOTE` line for each
//! sentence shown to the learner: page, then text. `scripts/progress/verify_pages.py`
//! looks for them in the same PDF with another program.

use divcore::{Document, Engine, KnowledgeBase};
use exercise_engine::Body;
use progress_engine::{next_step, progress, study, Attempt, Learner, Mode, Reason, Request, Step};
use std::collections::BTreeSet;

const DAY: i64 = 86_400_000;

struct Pupil<'a> {
    document: &'a Document,
    kb: &'a KnowledgeBase,
    past: Vec<Attempt>,
    now: i64,
    shown: BTreeSet<usize>,
    kinds: BTreeSet<String>,
    faults: Vec<String>,
}

impl Pupil<'_> {
    fn session(&mut self, mode: Mode, seed: u64, right: impl Fn(&Step) -> bool) -> Vec<Step> {
        let mut steps: Vec<Step> = Vec::new();
        loop {
            let learner = Learner {
                attempts: &self.past,
                now: self.now,
            };
            let request = Request {
                mode,
                section: None,
                answered: steps.len(),
                seed,
            };
            let Some(step) = next_step(self.document, self.kb, learner, &request) else {
                break;
            };
            self.read(&step);
            let ok = right(&step);
            let notions: Vec<String> = step
                .exercise
                .concepts
                .iter()
                .map(|c| self.kb.concepts()[*c].label.clone())
                .collect();
            self.past.push(Attempt {
                exercise: step.exercise.id.clone(),
                missed: if ok { vec![] } else { notions.clone() },
                notions,
                kind: Some(step.exercise.kind()),
                difficulty: step.exercise.difficulty,
                diagnostic: mode == Mode::Diagnostic,
                at: self.now,
            });
            self.now += 40_000;
            steps.push(step);
        }
        steps
    }

    /// Everything the learner reads must be a sentence of the document.
    fn read(&mut self, step: &Step) {
        self.kinds.insert(format!("{:?}", step.exercise.kind()));
        let mut quoted = Vec::new();
        let mut clue = |m: &exercise_engine::Masked, answer: Option<&str>| {
            let full = &self.kb.sentences()[m.sentence].text;
            if !full.starts_with(&m.before) || !full.ends_with(&m.after) {
                self.faults.push(format!("clue not in its sentence: {full}"));
            }
            let hidden = &full[m.before.len()..full.len() - m.after.len()];
            if answer.is_some_and(|a| !text_engine::fold(hidden).contains(&text_engine::fold(a))) {
                self.faults.push(format!("the answer is not the hidden word: {full}"));
            }
            quoted.push(m.sentence);
        };
        match &step.exercise.body {
            Body::Choice {
                clue: c,
                options,
                correct,
            } => clue(c, Some(&options[*correct].label)),
            Body::TrueFalse { clue: c, answer, .. } | Body::Recall { clue: c, answer } => clue(c, Some(&answer.label)),
            Body::FillBlanks { clues, bank, answers } => {
                clues.iter().zip(answers).for_each(|(c, a)| clue(c, Some(&bank[*a])));
            }
            Body::Matching { terms, clues, answers } => {
                terms
                    .iter()
                    .zip(answers)
                    .for_each(|(t, a)| clue(&clues[*a], Some(&t.label)));
            }
        }
        for n in [&step.support.before, &step.support.after].into_iter().flatten() {
            quoted.extend(n.definition);
            quoted.extend(&n.facts);
            quoted.extend(&n.examples);
        }
        for s in quoted {
            let sentence = &self.kb.sentences()[s];
            if self.document.quote(sentence.source).as_deref() != Some(&sentence.text) {
                self.faults.push(format!("not a quotation: {}", sentence.text));
            }
            self.shown.insert(s);
        }
    }
}

fn follow(path: &str) {
    let start = std::time::Instant::now();
    let document = match document_parser::parse_file(path.as_ref()) {
        Ok(d) => d,
        Err(e) => return println!("COURSE\t{path}\trefused\t{e:?}"),
    };
    let Ok(kb) = Engine::default().analyze(&document, None) else {
        return println!("COURSE\t{path}\trefused\tanalysis");
    };
    let read = start.elapsed().as_millis();
    let mut pupil = Pupil {
        document: &document,
        kb: &kb,
        past: Vec::new(),
        now: 20_000 * DAY,
        shown: BTreeSet::new(),
        kinds: BTreeSet::new(),
        faults: Vec::new(),
    };
    let notions = progress(&document, &kb, &[]).notions.len();
    if notions == 0 {
        return println!(
            "COURSE\t{path}\tno notion\tpages={} sentences={}",
            document.pages().len(),
            kb.sentences().len()
        );
    }
    // One right, one wrong: the next question must follow the last answer.
    let diagnostic = pupil.session(Mode::Diagnostic, 1, |s| s.position % 2 == 1);
    if diagnostic.len() != notions.min(12) {
        pupil
            .faults
            .push(format!("{} questions for {notions} notions", diagnostic.len()));
    }
    let asked: BTreeSet<usize> = diagnostic.iter().map(|s| s.concept).collect();
    if asked.len() != diagnostic.len() {
        pupil.faults.push("a notion asked twice in the diagnostic".into());
    }
    // A new session starts with what was missed, explained first. In a very short course,
    // a later answer about several notions may already have made up for it.
    let known: Vec<Attempt> = pupil.past.clone();
    let weak = progress(&document, &kb, &known)
        .notions
        .iter()
        .any(|n| n.skill.is_weak());
    let first = pupil.session(Mode::Adaptive, 2, |_| true);
    if weak
        && first
            .first()
            .is_none_or(|s| s.reason != Reason::Mistake || s.support.before.is_none())
    {
        pupil
            .faults
            .push("the session does not start with a missed notion".into());
    }
    // Weeks of right answers, each session on the day of a review.
    let (mut reviews, mut late, mut hardest) = (0, 0, 0);
    for i in 0..6 {
        let next = study(&pupil.past)
            .values()
            .map(progress_engine::Skill::next_review)
            .min();
        pupil.now = pupil.now.max(next.unwrap_or(0)) + 60_000;
        let due: BTreeSet<String> = study(&pupil.past)
            .into_iter()
            .filter(|(_, s)| s.is_due(pupil.now))
            .map(|s| s.0)
            .collect();
        let steps = pupil.session(Mode::Adaptive, 3 + i, |_| true);
        let reviewed = steps.iter().filter(|s| s.reason == Reason::Review).count();
        reviews += reviewed;
        if !due.is_empty() && reviewed == 0 {
            late += 1;
        }
        hardest = steps
            .iter()
            .map(|s| s.exercise.difficulty)
            .max()
            .unwrap_or(0)
            .max(hardest);
    }
    if late > 0 {
        pupil
            .faults
            .push(format!("{late} sessions without the review that was due"));
    }
    // The state depends on the answers alone, so what is stored is enough.
    if progress(&document, &kb, &pupil.past) != progress(&document, &kb, &pupil.past.clone()) {
        pupil.faults.push("not repeatable".into());
    }
    let kinds: Vec<&str> = pupil.kinds.iter().map(String::as_str).collect();
    println!(
        "COURSE\t{path}\tfollowed\tpages={} notions={notions} exercises={} kinds={} hardest={hardest} reviews={reviews} faults={} ms={read}",
        document.pages().len(),
        pupil.past.len(),
        kinds.join(","),
        pupil.faults.len()
    );
    pupil.faults.iter().for_each(|f| println!("FAULT\t{f}"));
    for s in &pupil.shown {
        let sentence = &kb.sentences()[*s];
        println!("QUOTE\t{}\t{}", sentence.source.page, sentence.text);
    }
}

fn main() {
    std::env::args().skip(1).for_each(|path| follow(&path));
}
