//! Measures definition recognition on a small hand-labelled corpus.
//!
//! The corpus is small and written by the project itself: the figures protect
//! against regressions, they do not predict quality on real courses.

use divcore::knowledge::definition::find;
use divcore::Language;

fn measure(corpus: &str, language: Language) -> (f64, f64) {
    let (mut correct, mut found, mut expected) = (0, 0, 0);
    for line in corpus.lines().filter(|l| !l.starts_with('#') && !l.is_empty()) {
        let (sentence, gold) = line.split_once('\t').expect("two columns");
        let term = find(sentence, language).and_then(|s| s.slice(sentence));
        let ok = term == Some(gold);
        expected += usize::from(gold != "-");
        found += usize::from(term.is_some());
        correct += usize::from(ok);
        if !ok && (term.is_some() || gold != "-") {
            println!("{language:?} expected {gold:?}, got {term:?}: {sentence}");
        }
    }
    let scores = (correct as f64 / found as f64, correct as f64 / expected as f64);
    println!(
        "{language:?}: precision {:.2}, recall {:.2} ({expected} definitions)",
        scores.0, scores.1
    );
    scores
}

#[test]
fn precision_first() {
    let fr = measure(include_str!("data/definitions_fr.tsv"), Language::French);
    let en = measure(include_str!("data/definitions_en.tsv"), Language::English);
    for (precision, recall) in [fr, en] {
        assert!(precision >= 0.80, "precision {precision}");
        assert!(recall >= 0.70, "recall {recall}");
    }
}
