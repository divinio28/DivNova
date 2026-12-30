//! Timing on a long course. Run with `cargo test --release -- --ignored --nocapture`.

use divcore::Engine;
use std::time::Instant;

#[test]
#[ignore = "timing, meaningful in release mode only"]
fn long_course() {
    let nouns = [
        "cellule",
        "membrane",
        "protéine",
        "réaction",
        "molécule",
        "énergie",
        "plante",
        "tissu",
        "organe",
        "noyau",
    ];
    let verbs = [
        "contient",
        "produit",
        "utilise",
        "nécessite",
        "transporte",
        "protège",
        "transforme",
    ];
    let mut text = String::new();
    for page in 0..300 {
        text.push_str(&format!("Chapitre {} : partie\n\n", page + 1));
        for i in 0..20 {
            let k = page * 31 + i * 7;
            let (a, v, b) = (nouns[k % 10], verbs[(k / 3) % 7], nouns[(k / 7 + 3) % 10]);
            text.push_str(&format!("La {a} numéro {k} {v} la {b} dans le milieu {}. ", k % 97));
        }
        text.push('\u{c}');
    }
    let start = Instant::now();
    let document = document_parser::parse_bytes(text.as_bytes()).unwrap();
    let parsed = start.elapsed();
    let kb = Engine::default().analyze(&document, None).unwrap();
    println!(
        "300 pages, {} sentences: read {parsed:?}, analysis {:?}",
        kb.sentences().len(),
        start.elapsed() - parsed
    );
    assert!(start.elapsed().as_secs() < 20);

    let pdf = include_bytes!("fixtures/cours_latex.pdf");
    let start = Instant::now();
    for _ in 0..20 {
        document_parser::parse_bytes(pdf).unwrap();
    }
    println!("PDF reading: {:?} per page", start.elapsed() / 40);
}
