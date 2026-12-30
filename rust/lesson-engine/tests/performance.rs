//! Timing on a long course. Run with `cargo test --release -- --ignored --nocapture`.

use divcore::Engine;
use std::time::Instant;

#[test]
#[ignore = "timing, meaningful in release mode only"]
fn long_course() {
    let kinds = ["organe", "appareil", "minéral", "métier", "outil", "instrument"];
    let acts = [
        "mesure",
        "protège",
        "transporte",
        "chauffe",
        "refroidit",
        "éclaire",
        "nettoie",
        "colore",
    ];
    let objects = [
        "bateaux", "maisons", "champs", "routes", "animaux", "machines", "tissus", "aliments", "métaux",
    ];
    let mut text = String::new();
    for i in 0..600usize {
        if i % 10 == 0 {
            text.push_str(&format!("\n\nChapitre {}\n\n", i / 10 + 1));
        }
        let name: String = (0..3)
            .map(|k| ["ba", "ro", "mi", "tu", "lé", "gan", "sor", "vi"][(i >> (3 * k)) % 8])
            .collect();
        text.push_str(&format!(
            "Le {name}x est un {} qui {} les {}. ",
            kinds[i % 6],
            acts[(i / 6) % 8],
            objects[(i / 48) % 9]
        ));
        text.push_str(&format!(
            "Le {name}x produit la matière numéro {i} dans les {}. ",
            objects[i % 9]
        ));
    }
    let document = document_parser::parse_bytes(text.as_bytes()).unwrap();
    let kb = Engine::default().analyze(&document, None).unwrap();
    let start = Instant::now();
    let (exercises, refused) = exercise_engine::pool(&document, &kb, 1);
    println!(
        "{} definitions: {} exercises, {refused} refused, {:?}",
        kb.definitions().len(),
        exercises.len(),
        start.elapsed()
    );
    let start = Instant::now();
    let steps = lesson_engine::lesson(&document, &kb, 0, 1);
    println!("lesson of {} steps: {:?}", steps.len(), start.elapsed());
    assert!(start.elapsed().as_secs() < 5);
}
