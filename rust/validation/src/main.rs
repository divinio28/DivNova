//! Writes what DivNova understands and does, as JSON. It never judges: the expected
//! answers stay out of the program, in `validation/`, so it cannot be tuned to them.
//!
//! ```text
//! validation understand <file> [question]…
//! validation learn <course|calculation|diagrams> <file or language> <profile.json>
//! ```

mod learner;

use divcore_bridge as app;
use serde_json::{json, Value};
use std::time::Instant;

/// Highest memory used so far, in megabytes. Zero where the system does not tell.
fn peak_mb() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            let line = s.lines().find(|l| l.starts_with("VmHWM"))?;
            line.split_whitespace().nth(1)?.parse::<u64>().ok()
        })
        .map_or(0, |kb| kb / 1024)
}

pub(crate) fn exercise(e: &app::ExerciseItem) -> Value {
    use app::ExerciseContent::{Choice, FillBlanks, Matching, Recall, TrueFalse};
    let gap = |c: &app::Clue| format!("{}____{}", c.before, c.after);
    let (kind, question, options, answer, proof) = match &e.content {
        Choice { clue, options, correct } => {
            let labels: Vec<&String> = options.iter().map(|o| &o.label).collect();
            let right = labels[*correct as usize].clone();
            ("choice", gap(clue), json!(labels), right, vec![&clue.full.text])
        }
        TrueFalse {
            clue, proposed, truth, ..
        } => (
            "true_false",
            format!("{} / {}", proposed.label, gap(clue)),
            json!([true, false]),
            truth.to_string(),
            vec![&clue.full.text],
        ),
        FillBlanks { clues, bank, answers } => (
            "fill",
            clues.iter().map(gap).collect::<Vec<_>>().join(" | "),
            json!(bank),
            answers
                .iter()
                .map(|a| bank[*a as usize].as_str())
                .collect::<Vec<_>>()
                .join(" | "),
            clues.iter().map(|c| &c.full.text).collect(),
        ),
        Matching { terms, clues, answers } => (
            "matching",
            clues.iter().map(gap).collect::<Vec<_>>().join(" | "),
            json!(terms.iter().map(|t| &t.label).collect::<Vec<_>>()),
            format!("{answers:?}"),
            clues.iter().map(|c| &c.full.text).collect(),
        ),
        Recall { clue, answer, .. } => (
            "recall",
            gap(clue),
            json!([]),
            answer.label.clone(),
            vec![&clue.full.text],
        ),
    };
    json!({
        "id": e.id, "kind": kind, "skills": e.notions, "difficulty": e.difficulty,
        "question": question, "options": options, "answer": answer, "proof": proof,
    })
}

fn understand(path: &str, questions: &[String]) -> Value {
    let start = Instant::now();
    let course = match app::open_course(path.to_owned(), None) {
        Ok(c) => c,
        Err(e) => {
            return json!({ "file": path, "refused": format!("{e:?}"), "ms": start.elapsed().as_millis() as u64, "peak_mb": peak_mb() })
        }
    };
    let ms = start.elapsed().as_millis() as u64;
    let peak = peak_mb();
    let info = course.info();
    let title = std::path::Path::new(path)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let subject = course.subject(title);
    let pages: Vec<Value> = (1..=info.page_count)
        .filter_map(|n| course.page(n))
        .map(|p| {
            let count = |wanted: fn(&app::BlockType) -> bool| p.blocks.iter().filter(|b| wanted(&b.kind)).count();
            json!({
                "text": course.page_text(p.number).unwrap_or_default(),
                "issues": p.issues.iter().map(|i| format!("{i:?}")).collect::<Vec<_>>(),
                "tables": count(|k| matches!(k, app::BlockType::TableCandidate)),
                "formulas": count(|k| matches!(k, app::BlockType::FormulaCandidate)),
            })
        })
        .collect();
    let all = app::PracticeRequest {
        chapter: None,
        concept: None,
        kinds: vec![],
        count: 200,
        weak_notions: vec![],
        seen: vec![],
        seed: 1,
    };
    let practice = course.practice(all);
    let timeline = course.timeline();
    json!({
        "file": path,
        "ms": ms,
        "peak_mb": peak,
        "language": format!("{:?}", info.language),
        "subject": subject.subject,
        "pages": if pages.len() <= 40 { json!(pages) } else { json!([]) },
        "page_count": info.page_count,
        "chapters": course.chapters().iter().map(|c| &c.title).collect::<Vec<_>>(),
        "definitions": course.definitions().iter().map(|d| &d.term).collect::<Vec<_>>(),
        "concepts": course.concepts(60).iter().map(|c| &c.label).collect::<Vec<_>>(),
        "events": timeline.events.iter().map(|e| json!({"date": e.date, "text": e.label})).collect::<Vec<_>>(),
        "document_exercises": course.worksheet().iter().enumerate().map(|(i, e)| json!({
            "label": e.label, "section": e.section, "page": e.statement.sources.first().map(|s| s.page),
            "context": e.context.as_ref().map(|c| &c.text), "statement": e.statement.text,
            "solution": e.solution.as_ref().map(|s| &s.text), "check": format!("{:?}", e.check), "doubtful": e.doubtful,
            "variants": (0..3).filter_map(|seed| course.sheet_variant(i as u32, seed)).map(|v| json!({"context": v.context, "statement": v.statement, "solution": v.solution, "answer": v.answer})).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "exercises": practice.exercises.iter().map(exercise).collect::<Vec<_>>(),
        "answers": questions.iter().map(|q| {
            let a = course.ask(q.clone(), 3);
            json!({
                "question": q,
                "coverage": format!("{:?}", a.coverage),
                "unknown": a.unknown_words,
                "passages": a.passages.iter().map(|p| json!({"page": p.source.page, "text": p.text})).collect::<Vec<_>>(),
            })
        }).collect::<Vec<_>>(),
    })
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let output = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["understand", path, ..] => understand(path, &args[2..]),
        ["learn", area, source, profile] => learner::play(area, source, profile),
        _ => {
            eprintln!("usage: validation understand <file> [question]… | learn <area> <source> <profile.json>");
            std::process::exit(2);
        }
    };
    println!("{output}");
}
