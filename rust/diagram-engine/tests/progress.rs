//! Diagram exercises as the progress sees them: skills, difficulties, mistakes and names.

use activity::{defects, Activity, Kind};
use diagram_engine::{topics, Exercise, Skill, Target, Task};
use std::collections::HashSet;
use text_engine::Language;

const LANGUAGES: [Language; 2] = [Language::French, Language::English];

#[test]
fn every_skill_has_exercises_at_each_difficulty() {
    for language in LANGUAGES {
        for skill in Skill::ALL {
            for difficulty in 1..=4 {
                let mut seen: Vec<String> = Vec::new();
                for seed in 0..10 {
                    let past: Vec<&str> = seen.iter().map(String::as_str).collect();
                    let e = Exercise::about(skill, difficulty, language, seed, &past).expect("an exercise");
                    assert_eq!(defects(&e), [""; 0], "{skill:?} {difficulty}");
                    assert!(e.practised().contains(&skill), "{skill:?} {difficulty}");
                    assert_eq!(e.difficulty(), difficulty.min(skill.hardest()), "{skill:?}");
                    assert!(
                        !seen.contains(&e.id()),
                        "{skill:?} {difficulty}: nothing twice in a session"
                    );
                    assert_eq!(Exercise::from_id(&e.id()).as_ref(), Some(&e), "the name gives it back");
                    seen.push(e.id());
                }
            }
        }
    }
}

#[test]
fn both_languages_give_the_same_exercise() {
    for skill in Skill::ALL {
        for difficulty in 1..=4 {
            let [f, e] = LANGUAGES.map(|l| Exercise::about(skill, difficulty, l, 7, &[]).unwrap());
            assert_eq!(f.id().replace(":fr:", ":en:"), e.id());
            assert_eq!(f.practised(), e.practised());
        }
    }
}

#[test]
fn a_mistake_names_the_point_to_work_on() {
    let hole = Exercise::about(Skill::Composition, 1, Language::French, 3, &[]).unwrap();
    assert_eq!((hole.holes.len(), hole.kind()), (1, Kind::Choice));
    let verdicts: Vec<_> = (0..4).map(|c| hole.check_choices(&[Some(c)]).unwrap()).collect();
    assert_eq!(verdicts.iter().filter(|v| v.correct && v.missed.is_empty()).count(), 1);
    assert!(verdicts.iter().all(|v| v.correct || v.missed == [Skill::Composition]));

    let find = Exercise::about(Skill::Inheritance, 3, Language::English, 3, &[]).unwrap();
    let verdicts: Vec<_> = (0..find.relation_ends().len())
        .map(|i| find.check_target(Target::Relation(i)).unwrap())
        .collect();
    assert_eq!(verdicts.iter().filter(|v| v.missed.is_empty()).count(), 1);
    assert!(verdicts.iter().all(|v| v.correct || v.missed == [Skill::Inheritance]));

    for (seed, topic) in topics(Language::French).unwrap().into_iter().enumerate() {
        let build = Exercise::new(Task::Build, Language::French, seed as u64).unwrap();
        for (i, forgotten) in topic.diagram.relations.iter().enumerate() {
            let mut links = topic.diagram.relations.clone();
            links.remove(i);
            let verdict = build.check_links(&links).unwrap();
            assert_eq!(verdict.missed, [Skill::from(forgotten.kind)], "{}", topic.name);
        }
    }
}

#[test]
fn a_wrong_name_gives_nothing() {
    for id in [
        "",
        "uml",
        "uml:find:fr",
        "uml:find:fr:x",
        "uml:draw:fr:1",
        "uml:find:de:1",
        "uml:find:fr:1:2",
    ] {
        assert_eq!(Exercise::from_id(id), None, "{id}");
    }
}

#[test]
fn lessons_explain_every_skill_in_both_languages() {
    let mut names = HashSet::new();
    for skill in Skill::ALL {
        assert_eq!(Skill::from_id(skill.id()), Some(skill));
        assert!(skill.needs().iter().all(|n| n < &skill), "bases come first");
        let [french, english] = LANGUAGES.map(|l| skill.lesson(l));
        for (f, e) in french.iter().zip(english) {
            assert!(f.len() > 40 && e.len() > 40 && *f != e, "{skill:?}");
        }
        names.insert(skill.name(Language::French));
    }
    assert_eq!(names.len(), Skill::ALL.len());
}
