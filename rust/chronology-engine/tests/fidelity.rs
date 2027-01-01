//! A timeline says nothing that the course does not say.

use chronology_engine::{check, next_step, timeline, Doubt, Exercise, LinkKind, Task, Timeline, When, Why};
use divcore::{Document, Engine};
use progress_engine::Attempt;
use std::collections::HashSet;

const COURSES: [&str; 3] = [
    include_str!("courses/revolution_fr.txt"),
    include_str!("courses/earth_en.txt"),
    include_str!("courses/projet_fr.txt"),
];

fn read(text: &str) -> (Document, Timeline) {
    let document = document_parser::parse_bytes(text.as_bytes()).unwrap();
    let kb = Engine::default().analyze(&document, None).unwrap();
    let t = timeline(&document, &kb);
    (document, t)
}

fn labels(t: &Timeline) -> Vec<&str> {
    t.events.iter().map(|e| e.label.as_str()).collect()
}

#[test]
fn every_event_is_an_exact_part_of_the_course() {
    for course in COURSES {
        let (document, t) = read(course);
        assert!(t.events.len() >= 4);
        let steps = t.sequences.iter().flat_map(|s| &s.steps);
        for e in t.events.iter().chain(steps) {
            let quote = document.quote(e.source).unwrap();
            assert!(
                quote.contains(&e.text) || e.text.contains(&quote),
                "{} / {quote}",
                e.text
            );
            assert!(e.text.contains(&e.date), "{}", e.date);
            // The label is cut from the text, never rewritten.
            let mut rest = e.text.as_str();
            for part in e.label.split(" … ") {
                let words: Vec<&str> = part.split_whitespace().collect();
                for w in words {
                    let at = rest.find(w).unwrap_or_else(|| panic!("{w:?} not in {:?}", e.text));
                    rest = &rest[at + w.len()..];
                }
            }
            // The date must not be readable in the label.
            assert!(e.date.is_empty() || !e.label.contains(&e.date), "{}", e.label);
        }
    }
}

#[test]
fn events_are_in_the_order_of_time() {
    let (_, t) = read(COURSES[0]);
    assert_eq!(
        labels(&t),
        [
            "Louis XVI devient roi",
            "La fin de l'Ancien Régime",
            "Les états généraux s'ouvrent … à Versailles",
            "les Parisiens prennent la Bastille",
            "Dans la nuit … l'Assemblée abolit les privilèges",
            "La République est proclamée",
            "En conséquence, le roi est jugé",
            "Napoléon Bonaparte prend le pouvoir",
            "L'Empire dure",
            "Le Code civil est promulgué",
            "Il est renversé",
        ]
    );
    let (_, t) = read(COURSES[1]);
    assert_eq!(
        t.events.iter().map(|e| e.date.as_str()).collect::<Vec<_>>(),
        [
            "4.5 billion years ago",
            "about 3.5 billion years ago",
            "470 million years ago",
            "66 million years ago",
            "2.8 million years ago",
            "In 1669",
            "in 1785",
            "in 1896",
        ]
    );
}

#[test]
fn nothing_is_invented_for_a_date_that_is_missing_or_unclear() {
    let (_, t) = read(COURSES[0]);
    let open: Vec<(&str, Why)> = t.unplaced.iter().map(|u| (u.dates[0].as_str(), u.why)).collect();
    assert_eq!(
        open,
        [
            ("Avant 1789", Why::Date(Doubt::Limit)),
            ("Deux ans plus tard", Why::Date(Doubt::Relative)),
            ("en 1802", Why::Several),
            ("Le 14 juillet", Why::Date(Doubt::NoYear)),
        ]
    );
    // It refers to the event told just before, but no year is worked out.
    let later = &t.unplaced[1];
    assert_eq!(t.events[later.after.unwrap()].label, "En conséquence, le roi est jugé");
    assert!(t.events.iter().all(|e| !e.text.contains("Robespierre")));
    let (_, t) = read(COURSES[1]);
    assert!(t.unplaced.iter().any(
        |u| u.why == Why::Date(Doubt::DayOrMonth) && u.dates == ["dated 03/04/1911"] || u.dates == ["03/04/1911"]
    ));
    assert!(t.unplaced.iter().any(|u| u.why == Why::Date(Doubt::Limit)));
    // Quantities are nowhere.
    let (_, t0) = read(COURSES[0]);
    assert!(!format!("{t0:?}").contains("1500 canons\"") || t0.events.iter().all(|e| !e.text.contains("canons")));
}

#[test]
fn links_come_from_dates_or_from_a_sentence() {
    let (document, t) = read(COURSES[0]);
    let find = |label: &str| t.events.iter().position(|e| e.label == label).unwrap();
    let has = |from: &str, kind, to: &str| {
        t.links
            .iter()
            .find(|l| l.from == find(from) && l.kind == kind && l.to == find(to))
    };
    let judged = has(
        "La République est proclamée",
        LinkKind::LedTo,
        "En conséquence, le roi est jugé",
    )
    .unwrap();
    assert!(document
        .quote(judged.evidence.unwrap())
        .unwrap()
        .starts_with("En conséquence"));
    // The dates are enough here: 21 March 1804 may be before or after the start of
    // "1804", so it is not said to be within the Empire.
    assert!(has("Le Code civil est promulgué", LinkKind::During, "L'Empire dure").is_none());
    for l in t.links.iter().filter(|l| l.kind == LinkKind::During) {
        assert!(matches!(t.events[l.to].when, When::Period(..)));
        assert!(t.events[l.from].is_during(&t.events[l.to]));
    }
}

#[test]
fn steps_without_dates_keep_the_order_of_the_course() {
    let (_, t) = read(COURSES[1]);
    let steps: Vec<&str> = t.sequences[0].steps.iter().map(|s| s.label.as_str()).collect();
    assert_eq!(
        steps,
        [
            "the animal is buried by mud",
            "minerals replace the bones slowly",
            "the layers of rock rise",
            "erosion uncovers the fossil"
        ]
    );
    let (_, t) = read(COURSES[2]);
    assert_eq!(t.sequences.len(), 1, "{:?}", t.sequences);
    assert_eq!(t.sequences[0].steps.len(), 4);
    assert_eq!(t.sequences[0].steps[1].label, "Rédiger le cahier des charges");
}

#[test]
fn distances_on_the_line_are_true() {
    let (_, t) = read(COURSES[1]);
    let at: Vec<f64> = (0..t.events.len()).map(|i| t.position(i).0).collect();
    assert!(at.windows(2).all(|w| w[0] <= w[1]), "{at:?}");
    assert_eq!(at[0], 0.0);
    assert!((t.position(t.events.len() - 1).1 - 1.0).abs() < 1e-9);
    // 66 million years before the end of a line of 4.5 billion.
    assert!((at[3] - (1.0 - 66.0 / 4550.0)).abs() < 0.002, "{}", at[3]);
    let (_, t) = read(COURSES[0]);
    let republic = labels(&t).iter().position(|l| l.contains("proclamée")).unwrap();
    assert_eq!(t.years_between(0, republic), 18);
    assert_eq!(t.years_between(republic, 0), 0);
}

/// Plays exercises; `solve` gives an answer from the right one.
fn play(t: &Timeline, past: &mut Vec<Attempt>, seed: u64, solve: impl Fn(&Exercise) -> Vec<usize>) -> Vec<Exercise> {
    let mut out: Vec<Exercise> = Vec::new();
    while let Some(e) = next_step(t, past, out.len(), 0, seed) {
        let verdict = check(&e, &solve(&e)).unwrap();
        past.push(Attempt {
            exercise: e.id.clone(),
            notions: e.items.iter().map(|i| i.key.clone()).collect(),
            missed: verdict.missed.iter().map(|m| e.items[*m].key.clone()).collect(),
            kind: Some(e.task.kind()),
            difficulty: e.difficulty,
            diagnostic: false,
            at: out.len() as i64 * 60_000,
        });
        out.push(e);
        assert!(out.len() <= 8);
    }
    out
}

fn right(e: &Exercise) -> Vec<usize> {
    if e.task == Task::First {
        vec![e.answer[0]]
    } else {
        e.answer.clone()
    }
}

#[test]
fn only_a_certain_order_is_asked() {
    for course in COURSES {
        let (_, t) = read(course);
        for seed in 0..40 {
            let mut past = Vec::new();
            let steps = play(&t, &mut past, seed, right);
            assert!(!steps.is_empty());
            let ids: HashSet<&str> = steps.iter().map(|e| e.id.as_str()).collect();
            assert_eq!(ids.len(), steps.len(), "the same exercise twice in a session");
            for e in &steps {
                assert!(past.iter().all(|a| a.missed.is_empty()));
                if e.task == Task::Dates {
                    for (item, date) in e.items.iter().zip(&e.answer) {
                        assert_eq!(item.date, e.dates[*date]);
                    }
                    continue;
                }
                for w in e.answer.windows(2) {
                    let (a, b) = (&e.items[w[0]], &e.items[w[1]]);
                    assert!(e.undated || a.is_before(b), "{} / {}", a.text, b.text);
                }
                // "Il est renversé" cannot be understood without the sentence before.
                assert!(e.items.iter().all(|i| i.clear));
            }
            // Right answers make it harder.
            assert!(steps.iter().any(|e| e.difficulty > steps[0].difficulty));
        }
    }
}

#[test]
fn a_wrong_order_is_explained_by_pairs_that_are_really_reversed() {
    let (_, t) = read(COURSES[0]);
    let mut past = Vec::new();
    let steps = play(&t, &mut past, 3, right);
    let e = steps
        .iter()
        .find(|e| e.task == Task::Order && e.items.len() >= 4)
        .unwrap();
    // One item moved to the end: only that one is misplaced.
    let mut moved = e.answer.clone();
    let first = moved.remove(0);
    moved.push(first);
    let v = check(e, &moved).unwrap();
    assert!(!v.right);
    assert_eq!(v.missed, [first]);
    assert_eq!(v.gaps.len(), 1);
    assert!(e.items[v.gaps[0].earlier].is_before(&e.items[v.gaps[0].later]));
    // Everything backwards: every neighbour is explained.
    let backwards: Vec<usize> = e.answer.iter().rev().copied().collect();
    let v = check(e, &backwards).unwrap();
    assert_eq!(v.gaps.len(), e.items.len() - 1);
    assert_eq!(v.missed.len(), e.items.len() - 1);
    // An incomplete or impossible answer is not corrected.
    for wrong in [vec![], vec![0], vec![0; e.items.len()], (1..=e.items.len()).collect()] {
        assert!(check(e, &wrong).is_none());
    }
    let two = steps.iter().find(|e| e.task == Task::First).unwrap();
    let v = check(two, &[two.answer[1]]).unwrap();
    assert!(!v.right && v.missed.len() == 2 && v.gaps[0].earlier == two.answer[0]);
}

#[test]
fn mistakes_come_back_and_make_it_easier() {
    let (_, t) = read(COURSES[0]);
    let mut past = Vec::new();
    let steps = play(&t, &mut past, 5, |e| {
        let mut wrong = right(e);
        if e.task == Task::First {
            wrong[0] = 1 - wrong[0];
        } else {
            wrong.reverse();
        }
        wrong
    });
    assert!(steps.iter().all(|e| e.difficulty <= 2), "never harder after a mistake");
    let missed = &past[0].missed;
    assert!(past[1..].iter().any(|a| a.notions.iter().any(|n| missed.contains(n))));
}

#[test]
fn a_course_without_dates_has_no_timeline() {
    let (_, t) = read(
        "La cellule\n\nLa cellule est l'unité du vivant. Le noyau contient l'ADN. La membrane entoure la cellule.\n",
    );
    assert!(t.is_empty());
    assert!(next_step(&t, &[], 0, 0, 1).is_none());
    assert_eq!(t.position(3), (0.0, 0.0));
}

#[test]
fn every_exercise_keeps_the_common_contract() {
    for course in COURSES {
        let (_, t) = read(course);
        let mut past: Vec<Attempt> = Vec::new();
        while let Some(e) = next_step(&t, &past, past.len(), 0, 3) {
            assert_eq!(activity::defects(&e), [""; 0], "{}", e.id);
            past.push(activity::Activity::attempt(&e, true, &[], false, past.len() as i64));
        }
        assert!(past.iter().any(|a| a.difficulty >= 2));
    }
}
