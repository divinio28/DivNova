//! What must be true of every exercise, whatever the seed.

use math_engine::{audit, check, from_id, generate, show, similar, Answer, Exercise, Ratio, Skill, Verdict};
use std::collections::HashSet;
use text_engine::Language;

const LANGUAGES: [Language; 2] = [Language::French, Language::English];

/// Every skill, difficulty and language, with several seeds.
fn every(seeds: std::ops::Range<u64>) -> impl Iterator<Item = Exercise> {
    seeds.flat_map(|seed| {
        Skill::ALL.iter().flat_map(move |skill| {
            (1..=4).flat_map(move |d| LANGUAGES.map(|l| generate(*skill, d, seed, l).expect("an exercise")))
        })
    })
}

#[test]
fn the_first_try_always_passes_the_second_calculation() {
    for e in every(0..120) {
        // `generate` tries other seeds after a failure; none should be needed.
        audit(&e).unwrap_or_else(|line| panic!("{}: {line}", e.id));
        let again = from_id(&e.id).unwrap();
        assert_eq!(again, e, "an identifier gives back its exercise");
    }
}

#[test]
fn the_right_answer_is_accepted_and_every_known_mistake_is_explained() {
    for e in every(200..240) {
        for (i, part) in e.parts.iter().enumerate() {
            let solution = part.solution(e.language);
            assert_eq!(check(&e, i, &solution), Verdict::Right, "{} {solution}", e.id);
            if let Some(unit) = &part.unit {
                assert_eq!(check(&e, i, &format!("{solution} {unit}")), Verdict::Right, "{}", e.id);
            }
            assert!(!part.hint.is_empty() && !part.steps.is_empty(), "{}", e.id);
            if part.answer.number().is_none() {
                continue;
            }
            for m in &part.mistakes {
                match check(&e, i, &show(m.value, e.language)) {
                    Verdict::Wrong(why) => assert_eq!(why, m.why, "{}", e.id),
                    // More digits than a learner is allowed to type.
                    Verdict::Unreadable(_) => assert!(show(m.value, e.language).len() > 9, "{}", e.id),
                    other => panic!("{} {:?} {other:?}", e.id, m),
                }
            }
        }
    }
}

#[test]
fn both_languages_ask_the_same_thing() {
    for skill in Skill::ALL {
        for d in 1..=4 {
            for seed in 0..30 {
                let [fr, en] = LANGUAGES.map(|l| generate(*skill, d, seed, l).unwrap());
                let answers = |e: &Exercise| e.parts.iter().map(|p| p.answer).collect::<Vec<_>>();
                assert_eq!(answers(&fr), answers(&en));
                for (a, b) in fr.parts.iter().zip(&en.parts) {
                    assert_eq!(a.steps.len(), b.steps.len());
                    assert_eq!(a.mistakes.len(), b.mistakes.len());
                    assert_ne!(a.question, b.question);
                }
            }
        }
    }
}

#[test]
fn a_similar_exercise_keeps_the_skill_and_changes_the_numbers() {
    for e in every(300..310) {
        let other = similar(&e).unwrap();
        assert_eq!(
            (other.skill, other.difficulty, other.language),
            (e.skill, e.difficulty, e.language)
        );
        let text = |e: &Exercise| {
            format!(
                "{:?} {:?}",
                e.context,
                e.parts.iter().map(|p| (&p.question, &p.formula)).collect::<Vec<_>>()
            )
        };
        assert_ne!(text(&other), text(&e));
    }
}

#[test]
fn exercises_are_varied() {
    for skill in Skill::ALL {
        for d in 1..=4 {
            let texts: HashSet<String> = (0..60)
                .filter_map(|seed| generate(*skill, d, seed, Language::French))
                .map(|e| format!("{:?}{:?}{:?}", e.context, e.parts[0].question, e.parts[0].formula))
                .collect();
            assert!(
                texts.len() >= 20,
                "{} {d}: only {} different out of 60",
                skill.id(),
                texts.len()
            );
        }
    }
}

#[test]
fn numbers_stay_within_reach_of_a_learner() {
    for e in every(400..440) {
        for p in &e.parts {
            if let Some(v) = p.answer.number() {
                assert!(
                    v.abs() < Ratio::from(1_000_000_000) && v.denominator() < 20_000,
                    "{} {v:?}",
                    e.id
                );
                assert!(
                    p.solution(e.language).chars().filter(char::is_ascii_digit).count() <= 9,
                    "{}",
                    e.id
                );
            }
            // The two first levels never ask for a negative result, except where it is the point.
            let signed = ["order.signed", "equation"].iter().any(|s| e.skill.id().starts_with(s));
            if e.difficulty <= 2 && !signed {
                assert!(p.answer.number().is_none_or(|v| v >= Ratio::ZERO), "{}", e.id);
            }
        }
    }
}

#[test]
fn special_equations_are_met_and_corrected() {
    let (mut none, mut all) = (0, 0);
    for seed in 0..200 {
        let e = generate(Skill::BothSides, 4, seed, Language::French).unwrap();
        match e.parts[0].answer {
            Answer::NoSolution => {
                none += 1;
                assert_eq!(check(&e, 0, "aucune solution"), Verdict::Right);
                assert!(matches!(check(&e, 0, "3"), Verdict::Wrong(w) if w.contains("aucun nombre")));
                assert!(matches!(check(&e, 0, "tous les nombres"), Verdict::Wrong(_)));
            }
            Answer::EveryNumber => {
                all += 1;
                assert_eq!(check(&e, 0, "tous les nombres"), Verdict::Right);
                assert!(matches!(check(&e, 0, "3"), Verdict::Wrong(w) if w.contains("pas le seul")));
            }
            _ => assert!(matches!(check(&e, 0, "aucune solution"), Verdict::Wrong(w) if w.contains("une solution"))),
        }
    }
    assert!(none > 20 && all > 20, "{none} {all}");
}

#[test]
fn a_correction_tells_apart_form_unit_and_value() {
    let find = |skill, wanted: &dyn Fn(&Exercise) -> bool| {
        (0..500)
            .filter_map(|s| generate(skill, 2, s, Language::French))
            .find(|e| wanted(e))
            .unwrap()
    };
    // Right value, not simplified.
    let e = find(Skill::Simplify, &|e| {
        e.parts[0].formula.as_deref() == Some("6/8") || e.parts[0].formula.as_deref() == Some("4/6")
    });
    let formula = e.parts[0].formula.clone().unwrap();
    assert!(matches!(check(&e, 0, &formula), Verdict::Almost(_)));
    // Another writing of the same value is right.
    let v = e.parts[0].answer.number().unwrap();
    assert_eq!(
        check(&e, 0, &format!("{} / {}", v.numerator(), v.denominator())),
        Verdict::Right
    );
    // Wrong unit, with the right number.
    let e = find(Skill::Convert, &|e| e.parts[0].unit.as_deref() == Some("mL"));
    let right = e.parts[0].solution(Language::French);
    assert!(matches!(check(&e, 0, &format!("{right} L")), Verdict::Wrong(w) if w.contains("mL")));
    // Not a number: nothing is counted.
    for typed in ["", "?", "x", "1/0", "douze", "x = ", "y = 3", "99999999999999999999"] {
        assert!(matches!(check(&e, 0, typed), Verdict::Unreadable(_)), "{typed}");
    }
    // A question that does not exist.
    assert!(matches!(check(&e, 9, "3"), Verdict::Unreadable(_)));
    // A result nobody expects is still explained, from the equation itself.
    let e = generate(Skill::TwoSteps, 2, 5, Language::French).unwrap();
    assert!(matches!(check(&e, 0, "977"), Verdict::Wrong(w) if w.contains("gauche vaut")));
}

#[test]
fn unknown_identifiers_are_refused() {
    for id in [
        "",
        "x",
        "order.operations",
        "order.operations:5:1:fr",
        "order.operations:0:1:fr",
        "order.operations:1:-1:fr",
        "order.operations:1:1:de",
        "order.operations:1:1:fr:x",
        "nothing:1:1:fr",
    ] {
        assert!(from_id(id).is_none(), "{id}");
    }
    assert!(from_id("order.operations:1:18446744073709551615:en").is_some());
}

#[test]
fn a_hint_never_holds_the_answer() {
    for e in every(600..660) {
        for p in &e.parts {
            let given = format!("{:?} {} {:?}", e.context, p.question, p.formula);
            let solution = p.solution(e.language);
            let words = |t: &str| {
                t.split(|c: char| !c.is_alphanumeric() && !",./−".contains(c))
                    .map(|w| w.trim_matches([',', '.']).to_string())
                    .collect::<HashSet<_>>()
            };
            assert!(
                // Numbers that belong to the rule itself, such as 60 minutes in an hour.
                ["1", "2", "10", "60", "100", "1000", "3600"].contains(&solution.as_str())
                    || !words(&p.hint).contains(&solution)
                    || words(&given).contains(&solution),
                "{}: {} / {solution}",
                e.id,
                p.hint
            );
        }
    }
}

#[test]
fn an_altered_exercise_never_passes() {
    for e in every(500..512) {
        for i in 0..e.parts.len() {
            let mut wrong = e.clone();
            let answer = &mut wrong.parts[i].answer;
            *answer = match *answer {
                Answer::Number(v) => Answer::Number(v + Ratio::ONE),
                Answer::Reduced(v) => Answer::Reduced(v + Ratio::ONE),
                Answer::NoSolution => Answer::EveryNumber,
                Answer::EveryNumber => Answer::NoSolution,
            };
            assert!(audit(&wrong).is_err(), "{} question {i}", e.id);
        }
    }
}

#[test]
fn skills_can_be_learned_in_order() {
    let mut known = HashSet::new();
    for s in Skill::ALL {
        assert!(s.needs().iter().all(|n| known.contains(n)), "{}", s.id());
        known.insert(*s);
        assert_eq!(Skill::from_id(s.id()), Some(*s));
        assert_ne!(s.name(Language::French), "");
    }
}

#[test]
fn every_exercise_keeps_the_common_contract() {
    for e in every(0..12) {
        assert_eq!(activity::defects(&e), [""; 0], "{}", e.id);
    }
}
