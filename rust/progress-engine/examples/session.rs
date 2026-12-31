//! Follows a simulated learner for several days.
//!
//! ```text
//! cargo run --example session -p progress-engine -- COURSE.pdf [sessions] [one mistake every n answers]
//! ```

use divcore::Engine;
use progress_engine::*;

const DAY: i64 = 86_400_000;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let path = args
        .first()
        .ok_or("usage: session COURSE [sessions] [mistake every n]")?;
    let number = |i: usize, default: usize| args.get(i).and_then(|a| a.parse().ok()).unwrap_or(default);
    let document = document_parser::parse_file(path.as_ref())?;
    let kb = Engine::default().analyze(&document, None)?;
    let (mut attempts, mut now, mut answers) = (Vec::new(), 20_000 * DAY, 0);
    for session in 0..number(1, 4) {
        let mode = if session == 0 { Mode::Diagnostic } else { Mode::Adaptive };
        println!("\n== day {} {mode:?}", now / DAY - 20_000);
        for answered in 0.. {
            let request = Request {
                mode,
                section: None,
                answered,
                seed: session as u64,
            };
            let learner = Learner {
                attempts: &attempts,
                now,
            };
            let Some(step) = next_step(&document, &kb, learner, &request) else {
                break;
            };
            answers += 1;
            let right = answers % number(2, 4) != 0;
            let label = |c: &usize| kb.concepts()[*c].label.clone();
            println!(
                "{:2} {:?} {} {:?} -> {:?} difficulty {} {}",
                step.position,
                step.reason,
                label(&step.concept),
                step.level,
                step.exercise.kind(),
                step.exercise.difficulty,
                if right { "right" } else { "WRONG" }
            );
            let notions: Vec<String> = step.exercise.concepts.iter().map(label).collect();
            attempts.push(Attempt {
                exercise: step.exercise.id.clone(),
                missed: if right { Vec::new() } else { notions.clone() },
                notions,
                kind: Some(step.exercise.kind()),
                difficulty: step.exercise.difficulty,
                diagnostic: mode == Mode::Diagnostic,
                at: now,
            });
            now += 30_000;
        }
        let state = progress(&document, &kb, &attempts);
        println!(
            "course: {:?}, notions by level {:?}",
            state.level(None),
            state.counts(None)
        );
        now += 2 * DAY;
    }
    Ok(())
}
