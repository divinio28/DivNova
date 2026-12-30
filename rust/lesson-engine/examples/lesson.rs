//! Prints the lessons of a file: `cargo run --example lesson -- course.pdf`.

use divcore::Engine;
use lesson_engine::{lesson, Step};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("usage: lesson <file>")?;
    let document = document_parser::parse_file(path.as_ref())?;
    let kb = Engine::default().analyze(&document, None)?;
    let say = |s: &usize| format!("p.{} {}", kb.sentences()[*s].source.page, kb.sentences()[*s].text);
    let name = |c: &usize| kb.concepts()[*c].label.clone();
    for (i, section) in kb.sections().iter().enumerate() {
        println!(
            "\n######## {}",
            section.title.as_ref().map_or("(untitled)", |t| t.0.as_str())
        );
        for step in lesson(&document, &kb, i, 1) {
            match step {
                Step::Overview(c) => println!("OVERVIEW {:?}", c.iter().map(name).collect::<Vec<_>>()),
                Step::Notion(n) => {
                    println!("NOTION {}", name(&n.concept));
                    n.needs
                        .iter()
                        .for_each(|(c, s)| println!("   first: {} = {}", name(c), say(s)));
                    n.definition.iter().for_each(|s| println!("   definition: {}", say(s)));
                    n.parts
                        .iter()
                        .for_each(|p| println!("   = [{}] + [{}]", p.category, p.detail));
                    n.facts.iter().for_each(|s| println!("   fact: {}", say(s)));
                    n.examples.iter().for_each(|s| println!("   example: {}", say(s)));
                    for r in n.links.iter().map(|r| &kb.relations()[*r]) {
                        println!("   link: {} {:?} {}", name(&r.from), r.kind, name(&r.to));
                    }
                    println!("   check: {:?}", n.check.map(|e| e.kind()));
                }
                Step::Reading { part, parts, sentences } => println!("READING {part}/{parts}: {}", sentences.len()),
                Step::Recap { sentences, questions } => {
                    println!("RECAP");
                    sentences.iter().for_each(|s| println!("   {}", say(s)));
                    println!(
                        "   questions: {:?}",
                        questions.iter().map(|q| q.kind()).collect::<Vec<_>>()
                    );
                }
            }
        }
    }
    Ok(())
}
