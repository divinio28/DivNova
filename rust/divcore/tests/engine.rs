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
fn word_order_settles_close_passages() {
    let text = "Quand deux fractions ont le même numérateur, la plus grande a le plus petit dénominateur. \
                Quand deux fractions ont le même dénominateur, la plus grande a le plus grand numérateur.";
    let doc = document(&[&[(BlockKind::Paragraph, text)]]);
    let kb = Engine::default().analyze(&doc, None).unwrap();
    for (question, start) in [
        (
            "Comment comparer deux fractions de même dénominateur ?",
            "Quand deux fractions ont le même dénominateur",
        ),
        (
            "Comment comparer deux fractions de même numérateur ?",
            "Quand deux fractions ont le même numérateur",
        ),
    ] {
        let hits = kb.search(question, 2).hits;
        assert!(kb.sentences()[hits[0].sentence].text.starts_with(start), "{question}");
    }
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

/// What a learner did stays attached to a notion whose label changes.
#[test]
fn notions_are_recognised_from_one_analysis_to_the_next() {
    for (language, before, after) in [
        (
            Language::French,
            "Les cellules sont petites. Les cellules se divisent. La cellule est l'unité de base du vivant. \
             Le noyau est la partie qui contient l'ADN. Le noyau règle la cellule.",
            "La cellule est petite. La cellule est l'unité de base du vivant. Le tissu est un ensemble de \
             cellules. Le noyau est la partie qui contient l'ADN. Le noyau règle le tissu.",
        ),
        (
            Language::English,
            "The markets are open. The markets grow. A market is a place where goods are sold. A price is the \
             amount paid for a good. The price changes.",
            "The market is open. A market is a place where goods are sold. A tax is an amount paid to the \
             state. The tax rises. A price is the amount paid for a good. The price changes.",
        ),
    ] {
        let analyse = |text: &str| {
            Engine::default()
                .analyze(&document(&[&[(P, text)]]), Some(language))
                .unwrap()
        };
        let (old, new) = (analyse(before), analyse(after));
        let traces: Vec<NotionTrace> = (0..old.concepts().len()).filter_map(|c| old.trace(c)).collect();
        // The same analysis finds every notion again.
        let same: Vec<Option<usize>> = (0..traces.len()).map(Some).collect();
        assert_eq!(old.recognise(&traces), same);
        // The next one too, under another label, and takes new notions for new ones.
        let found = new.recognise(&traces);
        let mut used: Vec<usize> = found.iter().copied().flatten().collect();
        used.sort_unstable();
        let count = used.len();
        used.dedup();
        assert_eq!(used.len(), count);
        for (c, k) in found.iter().enumerate() {
            let label = &new.concepts()[c].label;
            if ["tissu", "tax"].contains(&label.as_str()) {
                assert_eq!(*k, None, "{label}");
            }
        }
        // Renamed entirely: the sentence that defines it is enough, if it leaves no choice.
        let renamed: Vec<NotionTrace> = traces
            .iter()
            .map(|t| NotionTrace {
                label: format!("x{}", t.label),
                stems: format!("x{}", t.stems),
                definitions: t.definitions.clone(),
            })
            .collect();
        for (c, k) in old.recognise(&renamed).iter().enumerate() {
            let alone = traces.iter().filter(|t| t.definitions == traces[c].definitions).count() == 1;
            let defined = !traces[c].definitions.is_empty();
            assert_eq!(*k, (defined && alone).then_some(c), "{}", traces[c].label);
        }
        let plural = if language == Language::French {
            "cellules"
        } else {
            "markets"
        };
        assert!(new.concept_named(plural).is_some());
        assert_eq!(new.concept_named("licorne"), None);
    }
}
