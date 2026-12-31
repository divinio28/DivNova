//! Prints one exercise of each kind as the learner sees it.
//!
//! ```text
//! cargo run -p math-engine --example show -- [seed] [fr|en]
//! ```

use math_engine::{generate, show, Skill};
use text_engine::Language;

fn main() {
    let mut args = std::env::args().skip(1);
    let seed: u64 = args.next().and_then(|a| a.parse().ok()).unwrap_or(1);
    let language = if args.next().as_deref() == Some("en") {
        Language::English
    } else {
        Language::French
    };
    for skill in Skill::ALL {
        for difficulty in 1..=4 {
            let Some(e) = generate(*skill, difficulty, seed, language) else {
                continue;
            };
            println!("\n## {} — {difficulty}", skill.name(language));
            if let Some(c) = &e.context {
                println!("{c}");
            }
            for p in &e.parts {
                println!("? {} {}", p.question, p.formula.as_deref().unwrap_or(""));
                println!("  ({})", p.hint);
                for s in &p.steps {
                    println!("  - {}\n      {}", s.rule, s.work);
                }
                println!("  = {} {}", p.solution(language), p.unit.as_deref().unwrap_or(""));
                for m in &p.mistakes {
                    println!("  ! {} : {}", show(m.value, language), m.why);
                }
            }
        }
    }
}
