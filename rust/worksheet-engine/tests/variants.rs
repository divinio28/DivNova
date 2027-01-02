//! Variants: same exercise, other numbers, right solutions, or nothing.

use std::collections::HashSet;
use worksheet_engine::{audit, find, variant, Found};

fn read(text: &str) -> Vec<Found> {
    find(&document_parser::parse_bytes(text.as_bytes()).unwrap())
}

const PAPER: &str =
    "Problème : Un marchand achète 12 sacs à 45 000 ariary le sac. Il paie 30 000 ariary de transport.\n\n\
    Question 1 : Calcule le prix des 12 sacs.\n\nQuestion 2 : Pourquoi ce prix est-il élevé ?\n\n\
    Exercice 3 : Un coureur parcourt 400 m en 50 s. Calculer sa vitesse moyenne en m/s.\n\n\
    Exercice 4 : Lina mange 2/6 d'un gâteau et Paul en mange 3/6. Quelle part ont-ils mangée ?\n\n\
    Corrigé\n\nRéponse 1 : 12 × 45 000 = 540 000 ariary.\n\nRéponse 2 : Le riz est rare.\n\n\
    Corrigé 3 : v = d / t = 400 / 50 = 8 m/s.\n\nCorrigé 4 : 2/6 + 3/6 = 5/6. Ils ont mangé 5/6 du gâteau.\n";

#[test]
fn numbers_change_and_the_calculation_is_done_again() {
    for (i, e) in read(PAPER).iter().enumerate().filter(|(i, _)| *i != 1) {
        let mut seen = HashSet::new();
        for seed in 0..60 {
            let v = variant(e, seed).unwrap_or_else(|| panic!("{} {seed}", e.label));
            assert_eq!(audit(&v), Ok(()), "{v:?}");
            assert_ne!(
                v.statement.clone() + &v.context,
                e.statement.text.clone() + &e.context.text
            );
            assert_eq!(v.original, e.id);
            // Only figures changed.
            let words = |t: &str| t.chars().filter(|c| c.is_alphabetic()).collect::<String>();
            assert_eq!(words(&v.statement), words(&e.statement.text));
            assert_eq!(words(&v.solution), words(&e.solution.as_ref().unwrap().text));
            seen.insert(v.solution);
        }
        assert!(seen.len() >= if i == 3 { 2 } else { 15 }, "{}: {}", e.label, seen.len());
    }
}

#[test]
fn what_cannot_be_checked_has_no_variant() {
    for (statement, solution) in [
        ("Pourquoi le ciel est-il bleu ?", "La lumière est diffusée."),
        ("Calcule 12 × 4.", "12 × 4 = 50"), // wrong in the document
        ("Un sac coûte 12 euros. Combien coûtent les sacs ?", "12 × 4 = 48 euros"), // 4 comes from nowhere
        (
            "Une salle a 5 rangs de 5 places. Combien de places ?",
            "5 × 5 = 25 places",
        ), // which 5?
        (
            "Un cercle a un rayon de 3 cm. Quel est son périmètre ?",
            "2 × π × 3 ≈ 18,8 cm",
        ),
        (
            "En quelle année a-t-il 20 ans, s'il est né en 1950 ?",
            "1950 + 20 = 1970",
        ), // a year is a fact
        (
            "It weighs 1,200 grams and 300 grams more. Total?",
            "1,200 + 300 = 1,500",
        ), // 1.2 or 1200?
    ] {
        let paper = format!("Exercice 1 : {statement}\n\nCorrigé 1 : {solution}\n");
        let found = read(&paper);
        assert!(found[0].solution.is_some(), "{statement}");
        assert!((0..20).all(|s| variant(&found[0], s).is_none()), "{statement}");
    }
}

#[test]
fn relations_between_numbers_are_kept() {
    let paper = "Exercice 1 : Un vélo coûte 200 euros. La remise est de 50 euros. Quel est le nouveau prix ?\n\n\
                 Corrigé 1 : 200 − 50 = 150 euros\n";
    let e = &read(paper)[0];
    for seed in 0..100 {
        let v = variant(e, seed).unwrap();
        let n: Vec<i64> = v
            .solution
            .split(|c: char| !c.is_ascii_digit())
            .filter_map(|n| n.parse().ok())
            .collect();
        assert!(
            n[0] > n[1] && n[2] > 0 && n[0] - n[1] == n[2] && n[2] > n[1],
            "{}",
            v.solution
        );
    }
}

#[test]
fn a_falsified_variant_is_caught() {
    let v = variant(&read(PAPER)[0], 3).unwrap();
    for (from, to) in [("sacs", "9 sacs"), ("ariary", "1 ariary"), ("=", "+ 1 ="), ("×", "+")] {
        let mut wrong = v.clone();
        wrong.solution = wrong.solution.replacen(from, to, 1);
        assert!(wrong == v || audit(&wrong).is_err(), "{}", wrong.solution);
    }
    let answer = "1".to_owned();
    assert!(audit(&worksheet_engine::Variant { answer, ..v.clone() }).is_err());
}

const CONTROL: &str = "Exercice 1 : Calculs\n\nEffectue les calculs suivants en détaillant les étapes :\n\n\
    a) A = 7 + 3 × 5 1 pts\n\nb) B = 24 ÷ 4 − 2 × 3 = .......... 1 pts   c) 5 × (9 − 6) + (12 ÷ 3)\n\n\
    d) (−8) + (+5)\n\ne) 3/4 + 1/4\n\nf) 2,5 × 4\n";

#[test]
fn a_calculation_has_variants_without_any_solution_in_the_document() {
    let e = &read(CONTROL)[0];
    assert!(e.solution.is_none() && !e.doubtful);
    let mut shapes = HashSet::new();
    for seed in 0..400 {
        let v = variant(e, seed).unwrap_or_else(|| panic!("{seed}"));
        assert_eq!(audit(&v), Ok(()), "{v:?}");
        let line = v.statement.lines().last().unwrap();
        // The same signs and brackets, and a whole result as in the document.
        shapes.insert(
            line.chars()
                .filter(|c| !c.is_ascii_digit() && *c != ' ')
                .collect::<String>(),
        );
        assert!(
            v.answer.chars().all(|c| c.is_ascii_digit() || "−,-/".contains(c)),
            "{v:?}"
        );
        assert!(
            v.statement.starts_with("Calculs\nEffectue") || v.statement.contains("Effectue"),
            "{}",
            v.statement
        );
    }
    assert_eq!(shapes.len(), 6, "{shapes:?}");
}

#[test]
fn another_question_about_a_calculation_has_no_variant() {
    for statement in [
        "Sans faire le calcul, déterminer le signe des produits suivants :\n\na) (−2) × (+3) × (−4)",
        "Complète les égalités suivantes :\n\na) 6 + ... × 4 = 22",
        "Développer et réduire :\n\na) 3(x + 2) + 4",
        "Calculer la valeur en base 10 :\n\na) 101 + 11",
        "Calculer l'aire du carré :\n\na) côté 5 + 3 cm de marge",
        "Calculer ce qui suit :\n\n0 −2 −9",
        "On pose A = 3. Calculer :\n\na) 2 + 5 × 4",
        "Écris en toutes lettres :\n\na) 12 + 5",
    ] {
        let found = read(&format!("Exercice 1 : {statement}\n"));
        assert_eq!(found.len(), 1, "{statement}");
        assert_eq!(variant(&found[0], 1), None, "{statement}");
    }
}

#[test]
fn what_was_not_read_stays_out_of_the_instruction() {
    let e = &read("Exercice 1 : Calculer :\n\na) 2³ × 2⁴\n\nb) 7 − 3 × 2\n")[0];
    let v = variant(e, 1).unwrap();
    assert_eq!(v.statement.lines().count(), 2, "{}", v.statement);
    assert!(!v.statement.contains('⁴'), "{}", v.statement);
}
