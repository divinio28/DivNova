//! Lessons must teach in a sensible order, with the words of the document only.

use divcore::{Document, Engine, KnowledgeBase, SentenceKind};
use lesson_engine::{lesson, Notion, Step};

const COURSES: &[&[u8]] = &[
    include_bytes!("../../document-parser/tests/fixtures/cours_histoire.pdf"),
    include_bytes!("../../document-parser/tests/fixtures/cours_latex.pdf"),
    include_bytes!("../../document-parser/tests/fixtures/two_columns_en.pdf"),
    include_bytes!("../../document-parser/tests/fixtures/cours_bureautique.pdf"),
    include_bytes!("../../document-parser/tests/fixtures/sujets_examen.pdf"),
];

fn read(bytes: &[u8]) -> (Document, KnowledgeBase) {
    let document = document_parser::parse_bytes(bytes).unwrap();
    let kb = Engine::default().analyze(&document, None).unwrap();
    (document, kb)
}

fn notions(steps: &[Step]) -> Vec<&Notion> {
    steps
        .iter()
        .filter_map(|s| {
            if let Step::Notion(n) = s {
                Some(n.as_ref())
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn the_whole_chapter_is_there_and_nothing_else() {
    for bytes in COURSES {
        let (document, kb) = read(bytes);
        for section in 0..kb.sections().len() {
            let range = kb.section_range(section);
            let expected: Vec<usize> = (0..kb.sentences().len())
                .filter(|s| range.contains(&kb.sentences()[*s].section))
                .collect();
            let steps = lesson(&document, &kb, section, 1);
            let read: Vec<usize> = steps
                .iter()
                .flat_map(|s| {
                    if let Step::Reading { sentences, .. } = s {
                        sentences.clone()
                    } else {
                        Vec::new()
                    }
                })
                .collect();
            assert_eq!(read, expected);
            for n in notions(&steps) {
                for s in n.facts.iter().chain(&n.definition) {
                    assert!(expected.contains(s), "a fact comes from another chapter");
                }
                if let (Some(p), Some(d)) = (&n.parts, n.definition) {
                    assert!(kb.sentences()[d].text.contains(&format!("{} {}", p.category, p.detail)));
                }
            }
        }
    }
}

#[test]
fn a_notion_comes_after_those_it_relies_on() {
    for bytes in COURSES {
        let (document, kb) = read(bytes);
        for section in 0..kb.sections().len() {
            let steps = lesson(&document, &kb, section, 1);
            let order: Vec<usize> = notions(&steps).iter().map(|n| n.concept).collect();
            for (i, n) in notions(&steps).iter().enumerate() {
                for (needed, _) in &n.needs {
                    let later = order[i + 1..].contains(needed);
                    assert!(
                        !later,
                        "{} needs {}",
                        kb.concepts()[n.concept].label,
                        kb.concepts()[*needed].label
                    );
                }
            }
        }
    }
}

#[test]
fn a_notion_is_explained_from_every_side() {
    let (document, kb) = read(COURSES[0]);
    let steps = lesson(&document, &kb, 1, 1);
    let label = |c: usize| kb.concepts()[c].label.as_str();
    let all = notions(&steps);
    let erosion = all.iter().find(|n| label(n.concept) == "érosion").unwrap();
    let text = |s: usize| kb.sentences()[s].text.as_str();
    assert_eq!(
        text(erosion.definition.unwrap()),
        "L’érosion est l’usure du relief par l’eau, le vent et la glace."
    );
    assert_eq!(erosion.needs.iter().map(|n| label(n.0)).collect::<Vec<_>>(), ["relief"]);
    assert_eq!(
        erosion.facts.iter().map(|s| text(*s)).collect::<Vec<_>>(),
        ["L’érosion produit des sédiments."]
    );
    assert_eq!(kb.sentences()[erosion.examples[0]].kind, SentenceKind::Example);
    let check = erosion.check.as_ref().expect("a question");
    assert_eq!(check.concepts, [erosion.concept]);
    let mountain = all.iter().find(|n| label(n.concept) == "montagne").unwrap();
    assert_eq!(mountain.parts.as_ref().unwrap().detail, "aux pentes fortes");
}

#[test]
fn questions_are_not_repeated_in_a_lesson() {
    for bytes in COURSES {
        let (document, kb) = read(bytes);
        for section in 0..kb.sections().len() {
            let mut ids: Vec<String> = Vec::new();
            for step in lesson(&document, &kb, section, 1) {
                match step {
                    Step::Notion(n) => ids.extend(n.check.map(|e| e.id)),
                    Step::Recap { questions, .. } => ids.extend(questions.into_iter().map(|e| e.id)),
                    _ => {}
                }
            }
            let total = ids.len();
            ids.sort();
            ids.dedup();
            assert_eq!(ids.len(), total);
        }
    }
}

#[test]
fn unknown_sections_give_nothing() {
    let (document, kb) = read(COURSES[0]);
    assert!(lesson(&document, &kb, 999, 1).is_empty());
}
