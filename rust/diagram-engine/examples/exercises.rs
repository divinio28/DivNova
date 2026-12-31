//! `cargo run -p diagram-engine --example exercises -- directory`: one exercise of each kind for every subject.

use diagram_engine::{Exercise, Highlights, Target, Task};
use std::path::PathBuf;
use text_engine::Language;

fn main() -> std::io::Result<()> {
    let folder = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    for (language, code) in [(Language::French, "fr"), (Language::English, "en")] {
        for seed in 0..6 {
            for task in [Task::FindMistake, Task::Complete, Task::Build] {
                let e = Exercise::new(task, language, seed).expect("a built-in subject");
                println!("\n## {code} {seed} {task:?}: {}\n{}", e.topic, e.statement.join("\n"));
                e.holes
                    .iter()
                    .for_each(|h| println!("? {} {:?}", h.question, h.options));
                let verdict = match task {
                    Task::FindMistake => e.check_target(Target::Class(0)),
                    Task::Complete => e.check_choices(&[]),
                    Task::Build => e.check_links(&[]),
                }
                .expect("drawable");
                println!("-> {}", verdict.explanations.join("\n-> "));
                let name = format!("{code}-{seed}-{task:?}");
                let shown = e.scene().expect("drawable").to_svg(&Highlights::default());
                std::fs::write(folder.join(format!("{name}.svg")), shown)?;
                let corrected = verdict.scene.to_svg(&verdict.highlights);
                std::fs::write(folder.join(format!("{name}-corrected.svg")), corrected)?;
            }
        }
    }
    Ok(())
}
