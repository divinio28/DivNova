//! Simulated learners on real course files, in French and in English.

use divcore::{Document, Engine, KnowledgeBase};
use exercise_engine::Kind;
use progress_engine::*;
use std::collections::HashSet;

const DAY: i64 = 86_400_000;
const FRENCH: &[u8] = include_bytes!("../../document-parser/tests/fixtures/digestion_fr.txt");
const ENGLISH: &[u8] = include_bytes!("../../document-parser/tests/fixtures/markets_en.txt");
const PAGES: &[u8] = include_bytes!("../../document-parser/tests/fixtures/cours_histoire.pdf");

fn read(bytes: &[u8]) -> (Document, KnowledgeBase) {
    let document = document_parser::parse_bytes(bytes).unwrap();
    let kb = Engine::default().analyze(&document, None).unwrap();
    (document, kb)
}

struct Pupil<'a> {
    document: &'a Document,
    kb: &'a KnowledgeBase,
    attempts: Vec<Attempt>,
    now: i64,
}

impl<'a> Pupil<'a> {
    fn new(course: &'a (Document, KnowledgeBase)) -> Self {
        Self {
            document: &course.0,
            kb: &course.1,
            attempts: Vec::new(),
            now: 20_000 * DAY,
        }
    }

    /// Plays one session; `knows` says whether the learner is right about a notion.
    fn session(&mut self, mode: Mode, section: Option<usize>, knows: impl Fn(&Step, usize) -> bool) -> Vec<Step> {
        let mut steps = Vec::new();
        loop {
            let request = Request {
                mode,
                section,
                answered: steps.len(),
                seed: 7,
            };
            let learner = Learner {
                attempts: &self.attempts,
                now: self.now,
            };
            let Some(step) = next_step(self.document, self.kb, learner, &request) else {
                return steps;
            };
            let label = |c: &usize| self.kb.concepts()[*c].label.clone();
            let concepts = &step.exercise.concepts;
            let notions: Vec<String> = concepts.iter().map(label).collect();
            let missed = concepts.iter().filter(|c| !knows(&step, **c)).map(label).collect();
            self.attempts.push(Attempt {
                exercise: step.exercise.id.clone(),
                notions,
                missed,
                kind: Some(step.exercise.kind()),
                difficulty: step.exercise.difficulty,
                diagnostic: mode == Mode::Diagnostic,
                at: self.now,
            });
            self.now += 60_000;
            steps.push(step);
            assert!(steps.len() < 50, "a session must end");
        }
    }

    fn progress(&self) -> Progress {
        progress(self.document, self.kb, &self.attempts)
    }
}

#[test]
fn a_diagnostic_covers_the_chapters_without_teaching() {
    for bytes in [FRENCH, ENGLISH, PAGES] {
        let course = read(bytes);
        let mut pupil = Pupil::new(&course);
        let steps = pupil.session(Mode::Diagnostic, None, |_, _| true);
        assert!((5..=12).contains(&steps.len()), "{}", steps.len());
        let notions: HashSet<usize> = steps.iter().map(|s| s.concept).collect();
        assert_eq!(notions.len(), steps.len(), "each question asks about another notion");
        let sections = |found: &mut dyn Iterator<Item = usize>| found.collect::<HashSet<usize>>().len();
        let all = pupil.progress();
        let covered = sections(
            &mut all
                .notions
                .iter()
                .filter(|n| notions.contains(&n.concept))
                .map(|n| n.section),
        );
        let total = sections(&mut all.notions.iter().map(|n| n.section));
        assert_eq!(covered, total.min(steps.len()), "chapters take turns");
        for step in &steps {
            assert_eq!(step.reason, Reason::Diagnostic);
            assert_eq!(
                step.support,
                Support::default(),
                "a diagnostic does not give the answer first"
            );
        }
    }
}

#[test]
fn a_diagnostic_gets_harder_or_easier_with_the_answers() {
    for bytes in [FRENCH, ENGLISH] {
        let course = read(bytes);
        let strong = Pupil::new(&course).session(Mode::Diagnostic, None, |_, _| true);
        let lost = Pupil::new(&course).session(Mode::Diagnostic, None, |_, _| false);
        let mean = |s: &[Step]| s.iter().map(|s| f64::from(s.exercise.difficulty)).sum::<f64>() / s.len() as f64;
        assert!(mean(&strong) > mean(&lost) + 1.0, "{} / {}", mean(&strong), mean(&lost));
        assert!(strong.last().unwrap().exercise.difficulty >= 3);
        assert_eq!(lost.last().unwrap().exercise.difficulty, 1);
    }
}

#[test]
fn a_new_notion_is_explained_before_it_is_asked() {
    for bytes in [FRENCH, ENGLISH] {
        let course = read(bytes);
        let steps = Pupil::new(&course).session(Mode::Adaptive, None, |_, _| true);
        assert!((8..=10).contains(&steps.len()), "{}", steps.len());
        let new: Vec<&Step> = steps.iter().filter(|s| s.reason == Reason::New).collect();
        assert!((2..=4).contains(&new.len()), "{}", new.len());
        for step in new {
            let before = step.support.before.as_ref().unwrap();
            assert!(before.definition.is_some());
            assert_eq!(step.exercise.difficulty, 1);
        }
        let deeper: Vec<&Step> = steps.iter().filter(|s| s.reason == Reason::Deepen).collect();
        assert!(!deeper.is_empty());
        for step in deeper {
            assert!(step.support.before.is_none(), "the definition would give the answer");
        }
        // Several kinds of exercises, never the same twice.
        let kinds: HashSet<Kind> = steps.iter().map(|s| s.exercise.kind()).collect();
        let ids: HashSet<&str> = steps.iter().map(|s| s.exercise.id.as_str()).collect();
        assert!(kinds.len() >= 2, "{kinds:?}");
        assert_eq!(ids.len(), steps.len());
    }
}

#[test]
fn a_missed_notion_comes_back_easier_and_better_explained() {
    let course = read(FRENCH);
    let mut pupil = Pupil::new(&course);
    let first = pupil.session(Mode::Adaptive, None, |s, _| s.position != 3);
    let missed = &first[2];
    let again = first[3..].iter().find(|s| s.concept == missed.concept).unwrap();
    assert_eq!(again.reason, Reason::Mistake);
    assert!(again.position >= missed.position + 3, "not at once");
    assert!(again.exercise.difficulty <= missed.exercise.difficulty.max(2));
    assert_ne!(
        again.exercise.id, missed.exercise.id,
        "another question, not the answer just read"
    );
    assert!(again.support.after.as_ref().unwrap().definition.is_some());
}

#[test]
fn what_a_diagnostic_shows_as_unknown_is_explained_first() {
    for bytes in [FRENCH, ENGLISH] {
        let course = read(bytes);
        let mut pupil = Pupil::new(&course);
        pupil.session(Mode::Diagnostic, None, |_, _| false);
        let steps = pupil.session(Mode::Adaptive, None, |_, _| true);
        assert_eq!(steps[0].reason, Reason::Mistake);
        for step in steps.iter().filter(|s| s.reason == Reason::Mistake) {
            assert!(step.support.before.as_ref().unwrap().definition.is_some());
            assert_eq!(step.exercise.difficulty, 1);
        }
    }
}

#[test]
fn reviews_come_on_time_and_the_most_forgotten_first() {
    let course = read(ENGLISH);
    let mut pupil = Pupil::new(&course);
    pupil.session(Mode::Adaptive, None, |_, _| true);
    let met = pupil.progress().notions.iter().filter(|n| n.skill.right > 0).count();
    pupil.now += 30 * DAY;
    let steps = pupil.session(Mode::Adaptive, None, |_, _| true);
    let reviews = steps.iter().take_while(|s| s.reason == Reason::Review).count();
    assert_eq!(reviews, met, "everything met a month ago is due, and comes first");
}

#[test]
fn levels_follow_what_is_known_and_stay_separate() {
    let course = read(FRENCH);
    let mut pupil = Pupil::new(&course);
    let half = {
        let all = pupil.progress().notions;
        all[..all.len() / 2]
            .iter()
            .map(|n| n.concept)
            .collect::<HashSet<usize>>()
    };
    for _ in 0..12 {
        pupil.session(Mode::Adaptive, None, |_, c| half.contains(&c));
        pupil.now += 4 * DAY;
    }
    let progress = pupil.progress();
    let level = |known: bool| -> f64 {
        let found: Vec<f64> = progress
            .notions
            .iter()
            .filter(|n| half.contains(&n.concept) == known && n.skill.right + n.skill.wrong > 0)
            .map(|n| n.skill.level() as usize as f64)
            .collect();
        found.iter().sum::<f64>() / found.len().max(1) as f64
    };
    assert!(
        level(true) >= 2.5 && level(false) <= 1.0,
        "{} / {}",
        level(true),
        level(false)
    );
}

#[test]
fn exercises_vary_over_the_days() {
    for bytes in [FRENCH, ENGLISH] {
        let course = read(bytes);
        let mut pupil = Pupil::new(&course);
        let mut kinds = HashSet::new();
        for _ in 0..8 {
            let steps = pupil.session(Mode::Adaptive, None, |_, _| true);
            kinds.extend(steps.iter().map(|s| s.exercise.kind()));
            pupil.now += 3 * DAY;
        }
        assert_eq!(kinds.len(), 5, "{kinds:?}");
    }
}

#[test]
fn a_chapter_can_be_worked_on_alone() {
    let course = read(PAGES);
    let mut pupil = Pupil::new(&course);
    let section = pupil.progress().notions[0].section;
    let range = course.1.section_range(section);
    let steps = pupil.session(Mode::Adaptive, Some(section), |_, _| true);
    assert!(!steps.is_empty());
    let progress = pupil.progress();
    for step in &steps {
        let place = progress.notions.iter().find(|n| n.concept == step.concept).unwrap();
        assert!(range.contains(&place.section));
        // Faithful to the page it comes from.
        for s in step.exercise.evidence() {
            let source = course.1.sentences()[s].source;
            assert!(course.0.quote(source).is_some() && source.page >= 1);
        }
    }
    assert!(progress.level(Some(range)) >= progress.level(None));
}

#[test]
fn the_same_answers_always_give_the_same_next_step() {
    let course = read(ENGLISH);
    let run = || Pupil::new(&course).session(Mode::Adaptive, None, |s, _| s.position % 3 != 0);
    let ids = |s: Vec<Step>| s.into_iter().map(|s| s.exercise.id).collect::<Vec<_>>();
    assert_eq!(ids(run()), ids(run()));
}

#[test]
fn a_course_that_cannot_be_checked_has_no_session() {
    let course = read("Il pleut. Elle dort. Nous partons demain matin avec toute la famille.".as_bytes());
    let mut pupil = Pupil::new(&course);
    assert!(pupil.session(Mode::Diagnostic, None, |_, _| true).is_empty());
    assert!(pupil.session(Mode::Adaptive, None, |_, _| true).is_empty());
    assert_eq!(pupil.progress().level(None), Level::NotStarted);
}
