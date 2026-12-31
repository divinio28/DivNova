//! Writes exercises, one JSON object on each line, for `scripts/math/verify.py`.
//!
//! ```text
//! cargo run --release -p math-engine --example exercises -- [count] [first seed]
//! ```

use math_engine::{generate, show, Answer, Skill};
use text_engine::Language;

fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn main() {
    let mut args = std::env::args().skip(1);
    let count: usize = args.next().and_then(|a| a.parse().ok()).unwrap_or(10_000);
    let first: u64 = args.next().and_then(|a| a.parse().ok()).unwrap_or(1);
    let cases = Skill::ALL.len() * 4 * 2;
    for i in 0..count {
        // Every skill, difficulty and language in turn, each time with a new seed.
        let (case, round) = (i % cases, (i / cases) as u64);
        let skill = Skill::ALL[case / 8];
        let difficulty = (case / 2 % 4) as u8 + 1;
        let language = if case % 2 == 0 {
            Language::French
        } else {
            Language::English
        };
        // The two languages get different seeds, to have more different numbers.
        let seed = first + round * 2 + (case % 2) as u64;
        let Some(e) = generate(skill, difficulty, seed, language) else {
            eprintln!("no exercise for {} {difficulty} {seed}", skill.id());
            std::process::exit(1);
        };
        let parts: Vec<String> = e
            .parts
            .iter()
            .map(|p| {
                let answer = match p.answer {
                    Answer::NoSolution => "none".to_string(),
                    Answer::EveryNumber => "every".to_string(),
                    Answer::Number(v) | Answer::Reduced(v) => format!("{}/{}", v.numerator(), v.denominator()),
                };
                let steps: Vec<String> = p.steps.iter().map(|s| quoted(&s.work)).collect();
                let mistakes: Vec<String> = p.mistakes.iter().map(|m| quoted(&show(m.value, language))).collect();
                format!(
                    "{{\"question\":{},\"formula\":{},\"unit\":{},\"answer\":{},\"steps\":[{}],\"mistakes\":[{}]}}",
                    quoted(&p.question),
                    p.formula.as_deref().map_or("null".into(), quoted),
                    p.unit.as_deref().map_or("null".into(), quoted),
                    quoted(&answer),
                    steps.join(","),
                    mistakes.join(",")
                )
            })
            .collect();
        println!(
            "{{\"id\":{},\"context\":{},\"parts\":[{}]}}",
            quoted(&e.id),
            e.context.as_deref().map_or("null".into(), quoted),
            parts.join(",")
        );
    }
}
