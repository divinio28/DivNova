//! Exercises of a real course, corrected by the engine.
//!
//! The course is "Cours de 6e complet" by M. Lenzen (2022-2023, CC BY-NC-ND), supplied for
//! this purpose. Its text is not copied: each line gives the page, the numbers and our own
//! words. The engine must find what the teacher found, and refuse what is wrong.

use math_engine::{audit, check, Answer, Exercise, Part, Ratio, Skill, Step, Verdict};
use text_engine::Language;

/// Page, question, calculation, answer as the course writes it, unit.
const SOLVED: [(u32, &str, &str, &str, Option<&str>); 20] = [
    (
        16,
        "Durée de 8 h 32 à 16 h 07, en minutes",
        "16 × 60 + 7 − (8 × 60 + 32) = 455",
        "455",
        Some("min"),
    ),
    (43, "98 765 cg en grammes", "98765 ÷ 100 = 987,65", "987,65", Some("g")),
    (
        43,
        "98 765 cg en kilogrammes",
        "987,65 ÷ 1000 = 0,98765",
        "0,987 65",
        Some("kg"),
    ),
    (43, "98,765 dam en mètres", "98,765 × 10 = 987,65", "987,65", Some("m")),
    (
        43,
        "9 876,5 dm en kilomètres",
        "9876,5 ÷ 10000 = 0,98765",
        "0,987 65",
        Some("km"),
    ),
    (47, "Prix de 4 baguettes à 1,20 €", "4 × 1,2 = 4,8", "4,80", Some("€")),
    (47, "Prix de 5 baguettes à 1,20 €", "5 × 1,2 = 6", "6", Some("€")),
    (
        48,
        "7 paquets coûtent 13,44 €, prix de 3 paquets",
        "13,44 × 3 ÷ 7 = 5,76",
        "5,76",
        Some("€"),
    ),
    (
        48,
        "399 km sur une carte où 1 cm vaut 10 km",
        "399 ÷ 10 = 39,9",
        "39,9",
        Some("cm"),
    ),
    (49, "83,8 cm sur la même carte", "83,8 × 10 = 838", "838", Some("km")),
    (50, "70 % de 125 g", "70/100 × 125 = 87,5", "87,5", Some("g")),
    (
        50,
        "199 € moins 30 %",
        "199 − 30/100 × 199 = 139,3",
        "139,30",
        Some("€"),
    ),
    (
        62,
        "Périmètre d'un rectangle de 180 cm sur 90 cm",
        "2 × (180 + 90) = 540",
        "540",
        Some("cm"),
    ),
    (
        62,
        "Aire du même rectangle, en mètres carrés",
        "1,8 × 0,9 = 1,62",
        "1,62",
        Some("m²"),
    ),
    (63, "Total de 51, 21 et 28 médailles", "51 + 21 + 28 = 100", "100", None),
    (
        65,
        "Élèves interrogés d'après un diagramme",
        "5 + 8 + 2 + 6 + 4 = 25",
        "25",
        None,
    ),
    (
        66,
        "Angle pour 35 adhérents sur 90",
        "35 × 360 ÷ 90 = 140",
        "140",
        Some("°"),
    ),
    (
        78,
        "Volume d'une boîte de 17, 11 et 5,5 cm",
        "17 × 11 × 5,5 = 1028,5",
        "1 028,5",
        Some("cm³"),
    ),
    (
        79,
        "Côté intérieur d'un vase de 9 cm, parois de 0,2 cm",
        "9 − 2 × 0,2 = 8,6",
        "8,6",
        Some("cm"),
    ),
    (
        79,
        "Eau dans ce vase sur 20 cm, en litres",
        "8,6 × 8,6 × 20 ÷ 1000 = 1,4792",
        "1,479 2",
        Some("L"),
    ),
];

fn exercise(question: &str, work: &str, answer: Ratio, unit: Option<&str>) -> Exercise {
    Exercise {
        id: String::new(),
        skill: Skill::ALL[0],
        difficulty: 1,
        language: Language::French,
        context: None,
        parts: vec![Part {
            question: question.into(),
            formula: None,
            unit: unit.map(Into::into),
            hint: String::new(),
            answer: Answer::Number(answer),
            steps: vec![Step {
                rule: String::new(),
                work: work.into(),
            }],
            mistakes: Vec::new(),
        }],
    }
}

#[test]
fn the_engine_finds_what_the_teacher_found() {
    for (page, question, work, typed, unit) in SOLVED {
        let value = Ratio::read(typed).unwrap_or_else(|| panic!("p. {page}: {typed} is not read"));
        let e = exercise(question, work, value, unit);
        audit(&e).unwrap_or_else(|line| panic!("p. {page}: {line}"));
        assert_eq!(check(&e, 0, typed), Verdict::Right, "p. {page}");
        // Another number is refused.
        assert_ne!(check(&e, 0, &format!("{typed}1")), Verdict::Right, "p. {page}");
    }
}

/// Three digits asked for on page 46, far after the comma.
#[test]
fn a_digit_far_after_the_comma() {
    let digit = |n: u64, d: u64, rank: u32| (0..rank).fold((n % d, 0), |(r, _), _| (r * 10 % d, r * 10 / d)).1;
    assert_eq!(digit(302, 3, 7), 6);
    assert_eq!(digit(12, 13, 10), 0);
    assert_eq!(digit(2022, 7, 2022), 2);
}

/// A course can be wrong. Two of its equalities are: what DivNova shows must always be
/// worked out again, never copied.
#[test]
fn mistakes_of_the_course_are_noticed() {
    for (page, work, typed) in [(20, "38 ÷ 100 = 3,8", "3,8"), (43, "98765 ÷ 1000 = 9,8765", "9,8765")] {
        let e = exercise("", work, Ratio::read(typed).unwrap(), None);
        assert!(audit(&e).is_err(), "p. {page}");
    }
}
