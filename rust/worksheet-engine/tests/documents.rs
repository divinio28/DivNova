//! Exercises found in whole documents, paired with the right solutions or with none.

use activity::{defects, Activity};
use worksheet_engine::{find, Check, Found};

fn read(text: &str) -> Vec<Found> {
    find(&document_parser::parse_bytes(text.as_bytes()).unwrap())
}

fn pairs(found: &[Found]) -> Vec<(&str, Option<&str>)> {
    found
        .iter()
        .map(|f| (f.statement.text.as_str(), f.solution.as_ref().map(|s| s.text.as_str())))
        .collect()
}

#[test]
fn an_exam_and_its_answers_are_put_together() {
    let found = read(
        "Épreuve de calcul\n\nProblème : Un marchand achète 12 sacs à 45 000 ariary le sac.\n\n\
         Question 1 : Calcule le prix des 12 sacs.\n\nQuestion 2 : Que devient ce prix si un sac est offert ?\n\n\
         Corrigé\n\nRéponse 2 : Il baisse de 45 000 ariary.\n\nRéponse 1 : 12 × 45 000 = 540 000 ariary.\n",
    );
    assert_eq!(
        pairs(&found),
        [
            ("Calcule le prix des 12 sacs.", Some("12 × 45 000 = 540 000 ariary.")),
            (
                "Que devient ce prix si un sac est offert ?",
                Some("Il baisse de 45 000 ariary.")
            ),
        ]
    );
    assert!(
        found.iter().all(|f| f.context.text.contains("Un marchand")),
        "the situation is shown with each question"
    );
    let expected = "540 000".to_owned();
    assert_eq!(found[0].check, Check::Number { expected });
    assert!(found.iter().all(|f| defects(f).is_empty() && f.skills() == [f.id()]));
}

#[test]
fn a_solution_can_be_titled_like_its_exercise() {
    let found = read("Exercice 4 : Calcule 2 + 2.\n\nExercice 4 : Correction\n\nOn trouve quatre.\n");
    assert_eq!(
        pairs(&found),
        [("Calcule 2 + 2.", Some("Correction\nOn trouve quatre."))]
    );
}

#[test]
fn numbers_that_start_again_are_not_mixed() {
    let found = read(
        "Chapitre 1\n\nExercice 1 : Calcule 2 + 2.\n\nSolution 1 : 2 + 2 = 4\n\n\
         Chapitre 2\n\nExercice 1 : Calcule 3 + 3.\n\nSolution 1 : 3 + 3 = 6\n",
    );
    assert_eq!(
        pairs(&found),
        [
            ("Calcule 2 + 2.", Some("2 + 2 = 4")),
            ("Calcule 3 + 3.", Some("3 + 3 = 6"))
        ]
    );
}

#[test]
fn a_doubt_leaves_the_exercise_without_solution() {
    // Two exercises 1 and one solution 1, in a part of its own: nothing says whose it is.
    let found = read(
        "PARTIE A\n\nExercice 1 : Calcule 2 + 2.\n\nPARTIE B\n\nExercice 1 : Calcule 3 + 3.\n\n\
         Corrigés\n\nCorrigé 1 : On obtient le résultat attendu.\n",
    );
    assert_eq!(pairs(&found), [("Calcule 2 + 2.", None), ("Calcule 3 + 3.", None)]);
    assert!(
        defects(&found[0]).contains(&"no proof of the answer"),
        "it cannot be followed without a proof"
    );
}

#[test]
fn a_lesson_around_an_exercise_is_left_out() {
    let found = read(
        "Les angles\n\nUn angle droit mesure 90 degrés.\n\nEXERCICE : Combien mesure un angle plat ?\n\n\
         Un angle plat est formé de deux angles droits.\n\nEXERCICE : Réponds.\n\na) Combien mesure un angle nul ?\n",
    );
    assert_eq!(found[0].statement.text, "Combien mesure un angle plat ?");
    assert_eq!(found[1].statement.text, "Réponds.\na) Combien mesure un angle nul ?");
}

#[test]
fn a_course_without_exercises_gives_none() {
    for text in [
        "La cellule est l'unité de base du vivant. Les exercices sont dans le manuel.",
        "Activité 1 : Les groupes sanguins\n\nLe sang transporte l'oxygène.",
        "Énoncé : Dans un triangle rectangle, le carré de l'hypoténuse est la somme des carrés des côtés.",
    ] {
        assert_eq!(pairs(&read(text)), [], "{text}");
    }
}

#[test]
fn every_word_shown_is_in_the_document() {
    let file = include_bytes!("../../document-parser/tests/fixtures/sujets_examen.pdf");
    let document = document_parser::parse_bytes(file).unwrap();
    let found = find(&document);
    assert!(!found.is_empty());
    for f in &found {
        for p in [&f.context, &f.statement].into_iter().chain(&f.solution) {
            let quoted: Vec<String> = p
                .places
                .iter()
                .map(|s| document.quote(*s).unwrap().trim().to_owned())
                .collect();
            assert_eq!(quoted.join("\n"), p.text);
        }
    }
    // The name depends on the text alone.
    let ids = |found: &[Found]| found.iter().map(|f| f.id.clone()).collect::<Vec<_>>();
    assert_eq!(ids(&found), ids(&find(&document)));
}
