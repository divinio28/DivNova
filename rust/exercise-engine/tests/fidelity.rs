//! Are the questions faithful to the document, and is their answer certain?

use divcore::{Document, Engine, KnowledgeBase, SentenceKind};
use exercise_engine::*;
use std::collections::HashSet;

const COURSES: &[(&str, &[u8], usize)] = &[
    (
        "geography",
        include_bytes!("../../document-parser/tests/fixtures/cours_histoire.pdf"),
        40,
    ),
    (
        "biology",
        include_bytes!("../../document-parser/tests/fixtures/cours_latex.pdf"),
        20,
    ),
    (
        "physics",
        include_bytes!("../../document-parser/tests/fixtures/two_columns_en.pdf"),
        15,
    ),
    (
        "water",
        include_bytes!("../../document-parser/tests/fixtures/cours_bureautique.pdf"),
        3,
    ),
    (
        "digestion",
        include_bytes!("../../document-parser/tests/fixtures/digestion_fr.txt"),
        20,
    ),
    (
        "markets",
        include_bytes!("../../document-parser/tests/fixtures/markets_en.txt"),
        20,
    ),
];

fn read(bytes: &[u8]) -> (Document, KnowledgeBase) {
    let document = document_parser::parse_bytes(bytes).unwrap();
    let kb = Engine::default().analyze(&document, None).unwrap();
    (document, kb)
}

fn clues(e: &Exercise) -> Vec<&Masked> {
    match &e.body {
        Body::Choice { clue, .. } | Body::TrueFalse { clue, .. } | Body::Recall { clue, .. } => vec![clue],
        Body::FillBlanks { clues, .. } | Body::Matching { clues, .. } => clues.iter().collect(),
    }
}

/// Every question, for many seeds: exact words, a page, one certain answer.
#[test]
fn every_question_comes_from_the_document() {
    for (name, bytes, at_least) in COURSES {
        let (document, kb) = read(bytes);
        for seed in 0..25 {
            let (exercises, refused) = pool(&document, &kb, seed);
            assert_eq!(refused, 0, "{name}: the generator proposed something the audit refuses");
            assert!(exercises.len() >= *at_least, "{name}: only {}", exercises.len());
            let ids: HashSet<&str> = exercises.iter().map(|e| e.id.as_str()).collect();
            assert_eq!(ids.len(), exercises.len(), "{name}: repeated question");
            for e in &exercises {
                for clue in clues(e) {
                    let sentence = &kb.sentences()[clue.sentence];
                    assert_eq!(format!("{}{}{}", clue.before, clue.hidden, clue.after), sentence.text);
                    assert_eq!(document.quote(sentence.source).as_deref(), Some(sentence.text.as_str()));
                    assert!(document.page(sentence.source.page).is_some());
                    assert_ne!(sentence.kind, SentenceKind::Question);
                }
            }
        }
    }
}

/// Questions a teacher would refuse, found while reading what the first version produced.
#[test]
fn questions_with_several_possible_answers_are_not_asked() {
    let (document, kb) = read(COURSES[2].1);
    let (exercises, _) = pool(&document, &kb, 1);
    let asked: Vec<String> = exercises
        .iter()
        .flat_map(clues)
        .map(|c| format!("{}____{}", c.before, c.after))
        .collect();
    for refused in [
        "The ____ of an object has a size and a direction.",
        "An ____ changes the momentum of an object.",
        "When the ____ of an object changes, the object accelerates.",
    ] {
        assert!(!asked.contains(&refused.to_string()), "{refused}");
    }
    assert!(asked.contains(&"____ is a force that opposes motion.".to_string()));
}

/// The answers of a labelled list, checked by hand.
#[test]
fn known_definitions_get_the_right_answer() {
    let (document, kb) = read(COURSES[0].1);
    let (exercises, _) = pool(&document, &kb, 3);
    let answer = |after: &str| {
        exercises.iter().find_map(|e| match &e.body {
            Body::Choice { clue, options, correct } if clue.after == after => Some(options[*correct].label.clone()),
            _ => None,
        })
    };
    for (after, expected) in [
        (
            " est un cours d’eau qui se jette dans un autre cours d’eau.",
            "affluent",
        ),
        (" est une surface plane entaillée par des vallées profondes.", "plateau"),
        (" est la submersion d’un terrain habituellement sec.", "inondation"),
        (" est un ouvrage qui retient l’eau d’une rivière.", "barrage"),
    ] {
        assert_eq!(answer(after).as_deref(), Some(expected));
    }
}

fn pool_of(text: &str) -> Vec<Exercise> {
    let document = document_parser::parse_bytes(text.as_bytes()).unwrap();
    let kb = Engine::default().analyze(&document, None).unwrap();
    pool(&document, &kb, 1).0
}

#[test]
fn a_document_that_does_not_support_questions_gets_none() {
    let (document, kb) = read(include_bytes!("../../document-parser/tests/fixtures/sujets_examen.pdf"));
    assert!(
        pool(&document, &kb, 1).0.is_empty(),
        "problems to solve are not knowledge to recall"
    );
    assert!(pool_of("Il pleut. Elle dort. Nous partons demain matin avec toute la famille.").is_empty());
}

#[test]
fn close_definitions_are_never_opposed() {
    let exercises = pool_of(
        "L'évaporation est le passage de l'eau de l'état liquide à l'état gazeux. \
         La vaporisation est le passage de l'eau de l'état liquide à l'état gazeux. \
         Un barrage est un ouvrage construit en travers d'une rivière. \
         Un volcan est une ouverture par laquelle sort la lave. \
         Un séisme est une secousse brutale du sol.",
    );
    assert!(!exercises.is_empty());
    for e in &exercises {
        if let Body::Choice { options, .. } = &e.body {
            let labels: Vec<&str> = options.iter().map(|o| o.label.as_str()).collect();
            assert!(
                !(labels.contains(&"évaporation") && labels.contains(&"vaporisation")),
                "{labels:?}"
            );
        }
    }
}

#[test]
fn sentences_that_lean_on_others_or_state_errors_are_refused() {
    for text in [
        "Cette partie est la plus importante de la cellule.",
        "Il est donc nécessaire de protéger les forêts humides.",
        "Le schéma ci-dessous montre les parties de la fleur.",
        "Il est faux de dire que le Soleil tourne autour de la Terre.",
        "En effet, la racine puise l'eau dans le sol.",
        "Le noyau est (voir page suivante une partie de la cellule.",
        "Pourquoi les feuilles sont-elles vertes au printemps ?",
        "le noyau contient l'information de la cellule vivante.",
    ] {
        assert!(!is_self_contained(text), "{text}");
    }
    assert!(is_self_contained(
        "Le noyau contient l'information de la cellule vivante."
    ));
}

/// The audit must catch what a faulty generator, or a future model, could produce.
#[test]
fn tampered_exercises_are_caught() {
    let (document, kb) = read(COURSES[0].1);
    let (exercises, _) = pool(&document, &kb, 1);
    let mut caught = 0;
    for e in &exercises {
        assert_eq!(audit(e, &kb, &document), Ok(()));
        let mut bad: Vec<Exercise> = Vec::new();
        let mut change = |f: &dyn Fn(&mut Body)| {
            let mut copy = e.clone();
            f(&mut copy.body);
            bad.push(copy);
        };
        match &e.body {
            Body::Choice { .. } => {
                change(&|b| {
                    if let Body::Choice { options, correct, .. } = b {
                        *correct = (*correct + 1) % options.len()
                    }
                });
                change(&|b| {
                    if let Body::Choice { clue, .. } = b {
                        clue.after.push_str(" Toujours.")
                    }
                });
                change(&|b| {
                    if let Body::Choice { options, correct, .. } = b {
                        let o = options[*correct].clone();
                        options.push(o)
                    }
                });
                change(&|b| {
                    if let Body::Choice { options, correct, .. } = b {
                        let other = (*correct + 1) % options.len();
                        options[other].label = "licorne".into();
                    }
                });
            }
            Body::TrueFalse { .. } => change(&|b| {
                if let Body::TrueFalse { clue, .. } = b {
                    clue.sentence += 1
                }
            }),
            Body::Recall { .. } => change(&|b| {
                if let Body::Recall { answer, .. } = b {
                    answer.label = "licorne".into()
                }
            }),
            Body::FillBlanks { .. } => change(&|b| {
                if let Body::FillBlanks { answers, .. } = b {
                    answers.swap(0, 1)
                }
            }),
            Body::Matching { .. } => change(&|b| {
                if let Body::Matching { answers, .. } = b {
                    answers.swap(0, 1)
                }
            }),
        }
        for b in bad {
            assert!(audit(&b, &kb, &document).is_err(), "not caught: {b:?}");
            caught += 1;
        }
    }
    assert!(caught > 60);
}

#[test]
fn selection_follows_the_learner() {
    let (document, kb) = read(COURSES[0].1);
    let ask = |r: Request| select(&document, &kb, &r);
    let base = Request {
        count: 10,
        seed: 5,
        ..Request::default()
    };

    let set = ask(base.clone());
    assert_eq!(set.exercises.len(), 10);
    assert!(set.available >= 40);
    assert!(set.exercises.windows(2).all(|w| w[0].difficulty <= w[1].difficulty));
    assert_eq!(set, ask(base.clone()), "same request, same set");
    assert_ne!(
        set,
        ask(Request {
            seed: 6,
            ..base.clone()
        })
    );

    // One chapter: every proof lies under it.
    let chapter = kb
        .sections()
        .iter()
        .position(|s| s.title.as_ref().is_some_and(|t| t.0.starts_with("Chapitre 2")))
        .unwrap();
    let only = ask(Request {
        section: Some(chapter),
        count: 50,
        ..base.clone()
    });
    assert!(!only.exercises.is_empty());
    for s in only.exercises.iter().flat_map(Exercise::evidence) {
        assert!(kb.section_range(chapter).contains(&kb.sentences()[s].section));
    }

    // One kind.
    let kinds = ask(Request {
        kinds: vec![Kind::Matching],
        count: 50,
        ..base.clone()
    });
    assert!(!kinds.exercises.is_empty() && kinds.exercises.iter().all(|e| e.kind() == Kind::Matching));

    // Mistakes come back first.
    let weak = ask(Request {
        weak: vec!["barrage".into()],
        count: 1,
        ..base.clone()
    });
    assert!(weak.exercises[0]
        .concepts
        .iter()
        .any(|c| kb.concepts()[*c].label == "barrage"));

    // What was already seen is kept for last.
    let seen: Vec<String> = set.exercises.iter().map(|e| e.id.clone()).collect();
    let next = ask(Request {
        seen: seen.clone(),
        ..base
    });
    assert!(next.exercises.iter().all(|e| !seen.contains(&e.id)));
}

/// A formula read at nine chances out of ten is no ground for a question.
#[test]
fn no_question_rests_on_a_formula_that_may_be_misread() {
    for (bytes, plain, risky) in [
        (
            &include_bytes!("../../document-parser/tests/fixtures/formules_fr.pdf")[..],
            ["trajectoire", "turbine"],
            ["vitesse moyenne", "puissance", "atténuation"],
        ),
        (
            &include_bytes!("../../document-parser/tests/fixtures/formulas_en.pdf")[..],
            ["sample", "dividend"],
            ["arithmetic mean", "interest", "discount factor"],
        ),
    ] {
        let asked = |document: &Document| {
            let kb = Engine::default().analyze(document, None).unwrap();
            let auditor = Auditor::new(&kb, document);
            let mut sentences = HashSet::new();
            for seed in 0..25 {
                let (exercises, refused) = pool(document, &kb, seed);
                assert_eq!(refused, 0);
                for e in &exercises {
                    assert!(auditor.check(e).is_ok());
                    sentences.extend(e.evidence().iter().map(|s| kb.sentences()[*s].text.to_lowercase()));
                }
            }
            sentences
        };
        let (document, _) = read(bytes);
        let said = asked(&document);
        let has = |said: &HashSet<String>, word: &str| said.iter().any(|s| s.contains(word));
        for word in plain {
            assert!(has(&said, word), "nothing on {word}: {said:?}");
        }
        for word in risky {
            assert!(!has(&said, word), "a question on {word}: {said:?}");
        }
        // Without the marks the same sentences would be asked about: the guard does the work.
        let mut pages = document.pages().to_vec();
        pages.iter_mut().for_each(|p| p.doubtful.clear());
        let unguarded = Document::new(document.format(), true, pages).unwrap();
        let said = asked(&unguarded);
        assert!(risky.iter().any(|w| has(&said, w)), "{said:?}");
        // The second check refuses them too, whoever wrote them.
        let kb = Engine::default().analyze(&unguarded, None).unwrap();
        let strict = Auditor::new(&kb, &document);
        let (exercises, _) = pool(&unguarded, &kb, 1);
        assert!(exercises.iter().any(|e| strict.check(e).is_err()));
    }
}

#[test]
fn every_exercise_keeps_the_common_contract() {
    for (name, bytes, _) in COURSES {
        let (document, kb) = read(bytes);
        let (exercises, _) = pool(&document, &kb, 1);
        assert!(!exercises.is_empty());
        for e in &exercises {
            let activity = CourseActivity {
                exercise: e,
                document: &document,
                knowledge: &kb,
            };
            assert_eq!(activity::defects(&activity), [""; 0], "{name} {}", e.id);
        }
    }
}
