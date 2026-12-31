//! What DivCore gets out of a short course, subject by subject and language by language.
//! Courses and expected terms were written for the project before the first measurement.
//! They are short and well written: real courses will do worse.

use divcore::{Engine, Language};
use exercise_engine::{pool, Kind};
use std::path::Path;

/// Below this share of the expected definitions, a language has got worse.
const RECALL: f64 = 0.85;

#[test]
fn every_subject_in_both_languages() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/subjects");
    let expected = std::fs::read_to_string(folder.join("expected.tsv")).unwrap();
    println!(
        "subject | language | definitions | others | choice | true-false | blanks | matching | withheld by the audit"
    );
    let mut totals = [[0usize; 2]; 2];
    for line in expected.lines().filter(|l| !l.starts_with('#')) {
        let [subject, code, terms] = line.split('\t').collect::<Vec<_>>()[..] else {
            panic!("bad line: {line}")
        };
        let bytes = std::fs::read(folder.join(format!("{subject}_{code}.txt"))).unwrap();
        let document = document_parser::parse_bytes(&bytes).unwrap();
        let kb = Engine::default().analyze(&document, None).unwrap();
        let language = if code == "fr" {
            Language::French
        } else {
            Language::English
        };
        assert_eq!(kb.language(), language, "{subject}: wrong language");
        let found: Vec<String> = kb.definitions().iter().map(|d| d.term.to_lowercase()).collect();
        let terms: Vec<String> = terms.split(';').map(str::to_lowercase).collect();
        let right = terms.iter().filter(|t| found.contains(t)).count();
        let others: Vec<&String> = found.iter().filter(|f| !terms.contains(f)).collect();
        let (exercises, refused) = pool(&document, &kb, 1);
        let count = |kind| exercises.iter().filter(|e| e.kind() == kind).count();
        println!(
            "{subject} | {code} | {right}/{} | {others:?} | {} | {} | {} | {} | {refused}",
            terms.len(),
            count(Kind::Choice),
            count(Kind::TrueFalse),
            count(Kind::FillBlanks),
            count(Kind::Matching)
        );
        let total = &mut totals[usize::from(code == "en")];
        total[0] += right;
        total[1] += terms.len();
    }
    for (code, [right, all]) in ["fr", "en"].iter().zip(totals) {
        println!("{code}: {right}/{all} expected definitions");
        assert!(right as f64 >= RECALL * all as f64, "{code}: {right}/{all}");
    }
}
