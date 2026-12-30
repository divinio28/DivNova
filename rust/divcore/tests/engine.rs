//! End-to-end behaviour of the engine on documents built by hand.

use divcore::model::{Classification, ModelInfo, SentenceClassifier};
use divcore::*;
use std::sync::Arc;

fn document(pages: &[&[(BlockKind, &str)]]) -> Document {
    let pages = pages
        .iter()
        .map(|blocks| {
            let mut page = Page::default();
            for (kind, text) in *blocks {
                let start = page.text.len();
                page.text.push_str(text);
                page.blocks.push(Block {
                    kind: *kind,
                    span: Span::new(start, page.text.len()),
                });
                page.text.push_str("\n\n");
            }
            page
        })
        .collect();
    Document::new(Format::Pdf, true, pages).unwrap()
}

const H: BlockKind = BlockKind::Heading { level: 1 };
const P: BlockKind = BlockKind::Paragraph;

fn course() -> Document {
    document(&[
        &[
            (H, "La cellule"),
            (P, "La cellule est l'unité de base du vivant. Le noyau contient l'ADN. Par exemple, une cellule de peau a un noyau."),
            (BlockKind::FormulaCandidate, "x = 2"),
        ],
        &[(H, "L'énergie"), (P, "La photosyn-\nthèse est le processus qui produit le glucose. La photosynthèse nécessite la lumière. La lumière vient du Soleil. Le glucose nourrit la cellule.")],
    ])
}

#[test]
fn every_result_points_to_the_right_page() {
    let doc = course();
    let kb = Engine::default().analyze(&doc, None).unwrap();
    assert_eq!(kb.language(), Language::French);
    let photo = kb
        .definitions()
        .iter()
        .find(|d| d.term == "photosynthèse")
        .expect("definition");
    assert_eq!(photo.term_source.page, 2);
    assert_eq!(doc.raw(photo.term_source), Some("photosyn-\nthèse"));
    assert_eq!(kb.sentences()[photo.sentence].section, 1);
    kb.verify(&doc).unwrap();
    // Formulas are not prose.
    assert!(kb.sentences().iter().all(|s| !s.text.contains("x = 2")));
}

#[test]
fn relations_carry_their_evidence() {
    let doc = course();
    let kb = Engine::default().analyze(&doc, None).unwrap();
    let label = |i: usize| kb.concepts()[i].label.as_str();
    let r = kb
        .relations()
        .iter()
        .find(|r| r.kind == RelationKind::Requires)
        .expect("relation");
    assert_eq!((label(r.from), label(r.to)), ("photosynthèse", "lumière"));
    assert!(matches!(r.provenance, Provenance::Inferred { .. }));
    assert_eq!(
        doc.quote(r.provenance.sources()[0]).unwrap(),
        "La photosynthèse nécessite la lumière."
    );
}

#[test]
fn concept_sheet_gathers_what_the_course_says() {
    let kb = Engine::default().analyze(&course(), None).unwrap();
    let i = kb.concepts().iter().position(|c| c.label == "cellule").unwrap();
    let sheet = kb.concept_sheet(i).unwrap();
    assert_eq!(
        kb.sentences()[sheet.definitions[0]].text,
        "La cellule est l'unité de base du vivant."
    );
    assert_eq!(kb.sentences()[sheet.examples[0]].kind, SentenceKind::Example);
    assert!(sheet
        .key_sentences
        .iter()
        .any(|s| kb.sentences()[*s].text.contains("glucose")));
    assert!(kb.concept_sheet(9999).is_none());
}

#[test]
fn search_admits_what_it_does_not_find() {
    let kb = Engine::default().analyze(&course(), None).unwrap();
    let full = kb.search("Qu'est-ce que la photosynthèse ?", 3);
    assert_eq!(full.coverage, Coverage::Full);
    assert!(kb.sentences()[full.hits[0].sentence]
        .text
        .starts_with("La photosynthèse est"));
    let partial = kb.search("noyau du réacteur nucléaire", 3);
    assert_eq!(partial.coverage, Coverage::Partial);
    assert_eq!(partial.unknown_words, ["reacteur", "nucleaire"]);
    let none = kb.search("révolution française", 3);
    assert_eq!((none.coverage, none.hits.len()), (Coverage::None, 0));
    assert_eq!(kb.search("???", 3).coverage, Coverage::None);
}

#[test]
fn summary_is_extractive_ordered_and_bounded() {
    let kb = Engine::default().analyze(&course(), None).unwrap();
    let all = kb.summary(None, 3);
    assert_eq!(all.len(), 3);
    assert!(all.windows(2).all(|w| w[0] < w[1]));
    assert!(kb.summary(Some(1), 10).iter().all(|i| kb.sentences()[*i].section == 1));
    assert!(kb.summary(Some(42), 3).is_empty());
}

#[test]
fn analysis_is_deterministic() {
    let run = || {
        let kb = Engine::default().analyze(&course(), None).unwrap();
        format!("{:?}{:?}{:?}", kb.concepts(), kb.relations(), kb.summary(None, 3))
    };
    assert_eq!(run(), run());
}

struct Stub(usize, f32);

impl SentenceClassifier for Stub {
    fn info(&self) -> ModelInfo {
        ModelInfo {
            id: "stub".into(),
            version: "0".into(),
        }
    }
    fn classify(&self, sentences: &[&str], _: Language) -> Result<Vec<Classification>, DivError> {
        let label = Classification {
            kind: SentenceKind::Rule,
            confidence: Some(self.1),
        };
        Ok(vec![label; sentences.len() + self.0])
    }
}

#[test]
fn another_classifier_can_be_plugged_in_but_not_trusted_blindly() {
    let doc = course();
    let kb = Engine::with_classifier(Arc::new(Stub(0, 0.9)))
        .analyze(&doc, None)
        .unwrap();
    assert_eq!(kb.classifier(), "stub/0");
    assert!(kb
        .sentences()
        .iter()
        .all(|s| s.kind == SentenceKind::Rule && s.confidence == Some(0.9)));
    for broken in [Stub(1, 0.9), Stub(0, 1.5), Stub(0, f32::NAN)] {
        assert!(matches!(
            Engine::with_classifier(Arc::new(broken)).analyze(&doc, None),
            Err(DivError::Integrity(_))
        ));
    }
}

#[test]
fn invalid_documents_are_refused() {
    let page = |start, end| Page {
        text: "été".into(),
        blocks: vec![Block {
            kind: P,
            span: Span { start, end },
        }],
        ..Page::default()
    };
    assert!(matches!(
        Document::new(Format::Text, false, vec![page(0, 1)]),
        Err(DivError::Integrity(_))
    ));
    assert!(matches!(
        Document::new(Format::Text, false, vec![page(0, 99)]),
        Err(DivError::Integrity(_))
    ));
    assert_eq!(
        Document::new(Format::Text, false, vec![Page::default()]),
        Err(DivError::NoText)
    );
    assert!(Evidence::new(vec![]).is_none());
}
