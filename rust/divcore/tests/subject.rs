//! Subject recognition on short texts written before the vocabulary. The
//! measurement on real courses is described in docs/TESTING.md.

use divcore::subject::{recognize, Confidence, Subject};
use divcore::Language;

fn samples(folder: &str) -> Vec<(String, Language, String)> {
    let folder = format!("{}/{folder}", env!("CARGO_MANIFEST_DIR"));
    let mut found: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .filter_map(|e| {
            let path = e.unwrap().path();
            let name = path.file_stem()?.to_str()?.to_string();
            let mut parts = name.split('_');
            let (subject, language) = (parts.next()?.to_string(), parts.next()?);
            let language = if language == "fr" {
                Language::French
            } else {
                Language::English
            };
            (path.extension()? == "txt").then(|| (subject, language, std::fs::read_to_string(&path).unwrap()))
        })
        .collect();
    found.sort_by(|a, b| a.2.cmp(&b.2));
    assert!(!found.is_empty());
    found
}

#[test]
fn short_texts_find_their_subject_in_both_languages() {
    for (expected, language, text) in samples("tests/subjects") {
        let found = recognize("", &text, language).subject.map_or("none", |(s, _)| s.id());
        assert_eq!(
            found,
            expected,
            "{language:?}: {}",
            text.lines().next().unwrap_or_default()
        );
    }
}

#[test]
fn everyday_texts_and_empty_texts_are_not_identified() {
    for language in [Language::French, Language::English] {
        assert_eq!(recognize("", "", language).subject, None);
        assert_eq!(recognize("Maths", "", language).subject, None);
    }
    let shopping = "Penser à acheter du pain, trois citrons et une ampoule pour la cuisine. Appeler Marc ce soir.";
    assert_eq!(recognize("Courses", shopping, Language::French).subject, None);
}

#[test]
fn the_title_settles_a_doubt_but_never_replaces_the_text() {
    let text = "Le tableau donne la distance et la durée. Calculer la vitesse, puis tracer la droite. \
                Quelle est la valeur de la masse ? Comparer les fractions et donner l'unité.";
    let alone = recognize("", text, Language::French).subject;
    assert_ne!(alone, Some((Subject::Mathematics, Confidence::Sure)));
    let named = recognize("cours_maths-3e", text, Language::French).subject;
    assert_eq!(named.map(|s| s.0), Some(Subject::Mathematics));
    // A title that names two subjects, or one the text does not support, decides nothing.
    assert_eq!(
        recognize("Histoire de la physique", text, Language::French).subject,
        alone
    );
    assert_eq!(recognize("Droit", text, Language::French).subject, alone);
}

#[test]
fn the_words_shown_are_words_of_the_text() {
    for (_, language, text) in samples("tests/subjects") {
        for candidate in recognize("", &text, language).candidates {
            for word in candidate.words {
                assert!(text.contains(&word), "{word}");
            }
        }
    }
}

#[test]
fn every_subject_has_a_vocabulary_in_both_languages() {
    for subject in Subject::ALL {
        assert_eq!(Subject::from_id(subject.id()), Some(subject));
    }
    for (language, source) in [
        ("fr", include_str!("../src/subject_fr.txt")),
        ("en", include_str!("../src/subject_en.txt")),
    ] {
        let sections: Vec<_> = source
            .lines()
            .filter_map(|l| l.strip_prefix('[')?.strip_suffix(']'))
            .collect();
        assert_eq!(sections, Subject::ALL.map(Subject::id), "{language}");
        for line in source.lines().filter(|l| !l.starts_with('#')) {
            for term in line.split_whitespace() {
                assert!(term.split('_').count() <= 5, "too long to be found: {term}");
            }
        }
    }
}
