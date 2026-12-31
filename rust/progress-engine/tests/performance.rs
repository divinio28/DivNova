//! Timing on a long course. Run with `cargo test --release -- --ignored --nocapture`.

use divcore::Engine;
use progress_engine::*;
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
    let state = progress(&document, &kb, &[]);
    println!("progress over {} notions: {:?}", state.notions.len(), start.elapsed());
    let learner = Learner { attempts: &[], now: 0 };
    let request = Request {
        mode: Mode::Adaptive,
        section: None,
        answered: 0,
        seed: 1,
    };
    let start = Instant::now();
    assert!(next_step(&document, &kb, learner, &request).is_some());
    println!("next step: {:?}", start.elapsed());
}
