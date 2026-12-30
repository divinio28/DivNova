//! Prints what DivCore understands of a file: `cargo run --example inspect -- course.pdf ["question"]`.

use divcore::Engine;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let path = args.next().ok_or("usage: inspect <file> [question]")?;
    let document = document_parser::parse_file(path.as_ref())?;
    for (i, page) in document.pages().iter().enumerate() {
        println!("=== page {} {:?}", i + 1, page.issues);
        for block in &page.blocks {
            println!("[{:?}] {}", block.kind, &page.text[block.span.start..block.span.end]);
        }
    }
    let kb = Engine::default().analyze(&document, None)?;
    println!(
        "\n=== {:?}, {} sections, {} sentences",
        kb.language(),
        kb.sections().len(),
        kb.sentences().len()
    );
    for d in kb.definitions() {
        println!(
            "definition p.{} «{}»: {}",
            d.term_source.page,
            d.term,
            kb.sentences()[d.sentence].text
        );
    }
    for c in kb.concepts().iter().take(25) {
        println!("concept {:.2} {} ({} mentions)", c.score, c.label, c.mentions.len());
    }
    for r in kb.relations() {
        println!(
            "relation {} -{:?}-> {}",
            kb.concepts()[r.from].label,
            r.kind,
            kb.concepts()[r.to].label
        );
    }
    for i in kb.summary(None, 4) {
        println!(
            "summary p.{}: {}",
            kb.sentences()[i].source.page,
            kb.sentences()[i].text
        );
    }
    if let Some(question) = args.next() {
        let result = kb.search(&question, 3);
        println!("search {:?} unknown={:?}", result.coverage, result.unknown_words);
        for h in result.hits {
            println!("  {:.2} {}", h.score, kb.sentences()[h.sentence].text);
        }
    }
    Ok(())
}
