//! Prints every exercise found in a file: `cargo run --example exercises -- course.pdf`.

use divcore::Engine;
use exercise_engine::{pool, Body};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("usage: exercises <file>")?;
    let document = document_parser::parse_file(path.as_ref())?;
    let kb = Engine::default().analyze(&document, None)?;
    let (exercises, refused) = pool(&document, &kb, 1);
    println!(
        "{} definitions, {} exercises, {refused} refused",
        kb.definitions().len(),
        exercises.len()
    );
    for e in exercises {
        println!("\n[{:?} {}]", e.kind(), e.difficulty);
        match e.body {
            Body::Recall { clue, answer } => {
                println!("{}____{}\n   = {}", clue.before, clue.after, answer.label);
            }
            Body::Choice { clue, options, correct } => {
                println!("  {}____{}", clue.before, clue.after);
                options
                    .iter()
                    .enumerate()
                    .for_each(|(i, o)| println!("   {} {}", if i == correct { "*" } else { "-" }, o.label));
            }
            Body::TrueFalse { clue, proposed, answer } => {
                println!(
                    "  {} ? {}____{} -> {}",
                    proposed.label,
                    clue.before,
                    clue.after,
                    proposed == answer
                );
            }
            Body::FillBlanks { clues, bank, answers } => {
                println!("  {bank:?}");
                clues
                    .iter()
                    .zip(answers)
                    .for_each(|(c, a)| println!("  {}[{}]{}", c.before, bank[a], c.after));
            }
            Body::Matching { terms, clues, answers } => {
                terms
                    .iter()
                    .zip(answers)
                    .for_each(|(t, a)| println!("  {} = {}____{}", t.label, clues[a].before, clues[a].after));
            }
        }
    }
    Ok(())
}
