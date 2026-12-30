//! Prints the plan found in a file: `cargo run --example outline -- course.pdf`.

use divcore::Engine;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("usage: outline <file>")?;
    let document = document_parser::parse_file(path.as_ref())?;
    let kb = Engine::default().analyze(&document, None)?;
    for (i, s) in kb.sections().iter().enumerate() {
        let title = s.title.as_ref().map_or("(untitled)", |t| t.0.as_str());
        let count = kb.sentences().iter().filter(|x| x.section == i).count();
        let missing = if s.missing_before.is_empty() {
            String::new()
        } else {
            format!("  MISSING {:?}", s.missing_before)
        };
        println!(
            "{}{title}  [p.{}, {count}]{missing}",
            "  ".repeat(usize::from(s.level.max(1)) - 1),
            s.page
        );
    }
    Ok(())
}
