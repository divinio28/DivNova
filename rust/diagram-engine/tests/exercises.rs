//! Acceptance tests of the built-in exercises, in both languages.

use diagram_engine::{
    compare, layout, topics, validate, Exercise, Multiplicity, Place, Relation, RelationKind, Target, Task, NUMBERS,
};
use std::collections::HashSet;
use text_engine::Language;

const LANGUAGES: [Language; 2] = [Language::French, Language::English];
const SEEDS: u64 = 120;

fn exercises(task: Task) -> impl Iterator<Item = (Language, u64, Exercise)> {
    LANGUAGES.into_iter().flat_map(move |l| {
        (0..SEEDS).map(move |s| (l, s, Exercise::new(task, l, s).expect("every seed gives an exercise")))
    })
}

#[test]
fn every_subject_is_valid_and_drawable_in_both_languages() {
    let [french, english] = LANGUAGES.map(|l| topics(l).expect("topics.txt is readable"));
    assert_eq!((french.len(), english.len()), (12, 12));
    for (f, e) in french.iter().zip(&english) {
        assert_eq!(validate(&f.diagram), [], "{}", f.name);
        assert_eq!(validate(&e.diagram), [], "{}", e.name);
        assert!(
            layout(&f.diagram).is_ok() && layout(&e.diagram).is_ok(),
            "{} cannot be drawn",
            f.name
        );
        // Same diagram, other words.
        let shape = |d: &diagram_engine::ClassDiagram| {
            let links: Vec<_> = d
                .relations
                .iter()
                .map(|r| {
                    (
                        r.kind,
                        d.index(&r.from),
                        d.index(&r.to),
                        r.from_multiplicity,
                        r.to_multiplicity,
                    )
                })
                .collect();
            let classes: Vec<_> = d
                .classes
                .iter()
                .map(|c| (c.kind, c.attributes.len(), c.operations.len()))
                .collect();
            (links, classes)
        };
        assert_eq!(shape(&f.diagram), shape(&e.diagram));
        assert_ne!(f.name, e.name);
        for r in &f.diagram.relations {
            for m in [r.from_multiplicity, r.to_multiplicity].into_iter().flatten() {
                assert!(
                    NUMBERS.contains(&m.to_string().as_str()),
                    "{m} is not among the choices"
                );
            }
        }
    }
}

#[test]
fn successive_exercises_change_subject() {
    for task in [Task::FindMistake, Task::Complete, Task::Build] {
        let names: HashSet<String> = (0..12)
            .map(|s| Exercise::new(task, Language::French, s).unwrap().topic)
            .collect();
        assert_eq!(names.len(), 12);
    }
}

#[test]
fn one_place_only_is_the_mistake_and_it_is_explained() {
    for (language, seed, e) in exercises(Task::FindMistake) {
        let classes = (0..e.class_names().len()).map(Target::Class);
        let relations = (0..e.relation_ends().len()).map(Target::Relation);
        let mut right = 0;
        for target in classes.chain(relations) {
            let verdict = e.check_target(target).unwrap();
            right += usize::from(verdict.correct);
            assert_eq!(verdict.explanations.len(), 1);
            assert!(
                verdict.explanations[0].len() > 20,
                "{language:?} {seed}: {:?}",
                verdict.explanations
            );
            assert_eq!(verdict.highlights.classes.len() + verdict.highlights.relations.len(), 1);
        }
        assert_eq!(right, 1, "{language:?} {seed}");
        assert!(!e.statement.is_empty());
        assert_ne!(e.scene().unwrap(), e.solution_scene().unwrap());
    }
}

#[test]
fn holes_hide_the_answer_and_have_one_right_choice() {
    let mut parts = HashSet::new();
    for (language, seed, e) in exercises(Task::Complete) {
        assert_eq!(e.holes.len(), 3, "{language:?} {seed}");
        let scene = e.scene().unwrap();
        for k in 1..=e.holes.len() {
            let mark = format!("?{k}");
            let found: Vec<_> = scene.labels.iter().filter(|l| l.text == mark).collect();
            assert_eq!(found.len(), 1, "{mark} is shown once");
            parts.insert(found[0].place as u8);
        }
        // Try every combination: exactly one is accepted, and each wrong choice is explained.
        let sizes: Vec<usize> = e.holes.iter().map(|h| h.options.len()).collect();
        assert!(sizes.iter().all(|&s| s == 4));
        let mut accepted = 0;
        for n in 0..64usize {
            let choices = [Some(n % 4), Some(n / 4 % 4), Some(n / 16)];
            let verdict = e.check_choices(&choices).unwrap();
            accepted += usize::from(verdict.correct);
            assert_eq!(verdict.correct, verdict.explanations.is_empty());
            assert_eq!(verdict.highlights.relations.len(), verdict.explanations.len());
        }
        assert_eq!(accepted, 1, "{language:?} {seed}");
        let nothing = e.check_choices(&[]).unwrap();
        assert!(
            !nothing.correct && nothing.explanations.len() == 3,
            "{:?}",
            nothing.explanations
        );
    }
    assert_eq!(
        parts,
        HashSet::from([Place::Name as u8, Place::From as u8, Place::To as u8])
    );
}

#[test]
fn the_right_links_are_accepted_whatever_their_order() {
    for language in LANGUAGES {
        for (seed, topic) in topics(language).unwrap().into_iter().enumerate() {
            let e = Exercise::new(Task::Build, language, seed as u64).unwrap();
            assert!(e.relation_ends().is_empty() && e.scene().unwrap().wires.is_empty());
            let mut links = topic.diagram.relations.clone();
            // The learner does not write the names of the associations.
            links.iter_mut().for_each(|r| r.label.clear());
            links.reverse();
            let verdict = e.check_links(&links).unwrap();
            assert!(verdict.correct, "{:?}", verdict.explanations);
            // Each forgotten link is reported alone.
            for i in 0..links.len() {
                let mut fewer = links.clone();
                fewer.remove(i);
                let verdict = e.check_links(&fewer).unwrap();
                assert!(!verdict.correct && verdict.explanations.len() == 1);
            }
            assert_eq!(compare(&topic.diagram, &topic.diagram), []);
        }
    }
}

#[test]
fn impossible_links_are_refused_with_a_reason() {
    let link = |kind, from: &str, to: &str| Relation {
        kind,
        from: from.into(),
        to: to.into(),
        from_multiplicity: None,
        to_multiplicity: None,
        label: String::new(),
    };
    let e = Exercise::new(Task::Build, Language::French, 0).unwrap();
    let (book, document) = ("Livre", "Document");
    let loop_ = [
        link(RelationKind::Inheritance, book, document),
        link(RelationKind::Inheritance, document, book),
    ];
    assert_eq!(
        e.preview(&loop_).unwrap_err(),
        "Une classe hériterait d'elle-même : Document → Livre → Document."
    );
    let e = Exercise::new(Task::Build, Language::English, 0).unwrap();
    let wrong = [link(RelationKind::Realization, "Book", "Document")];
    assert!(e
        .preview(&wrong)
        .unwrap_err()
        .contains("so Document must be an interface"));
    let mut shared = link(RelationKind::Composition, "Book", "Loan");
    shared.from_multiplicity = Some(Multiplicity { min: 0, max: None });
    assert!(e.preview(&[shared]).unwrap_err().contains("belongs to a single whole"));
    assert!(e.preview(&[link(RelationKind::Association, "Book", "Loan")]).is_ok());
}

#[test]
fn texts_stay_in_their_language() {
    // Words that exist in one language only.
    let foreign = [
        (Language::French, [" the ", " of ", " is ", "linked", " between "]),
        (Language::English, [" est ", " une ", " de ", "liée", " entre "]),
    ];
    for (language, words) in foreign {
        for seed in 0..SEEDS {
            let mut texts = Vec::new();
            for task in [Task::FindMistake, Task::Complete, Task::Build] {
                let e = Exercise::new(task, language, seed).unwrap();
                texts.extend(e.statement.clone());
                texts.extend(e.holes.iter().map(|h| h.question.clone()));
                texts.extend(match task {
                    Task::FindMistake => e.check_target(Target::Class(0)).unwrap().explanations,
                    Task::Complete => e.check_choices(&[]).unwrap().explanations,
                    Task::Build => e.check_links(&[]).unwrap().explanations,
                });
            }
            for text in texts {
                let padded = format!(" {text} ");
                assert!(!words.iter().any(|w| padded.contains(w)), "{language:?}: {text}");
                assert!(
                    ![" de A", " de E", " de É", " de H"].iter().any(|w| padded.contains(w)),
                    "elision: {text}"
                );
                assert!(text.ends_with(['.', '?']), "{text}");
            }
        }
    }
}
