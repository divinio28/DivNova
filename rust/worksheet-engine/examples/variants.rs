//! Writes the variants of the exercises of some documents, one JSON-like block each, to
//! be read by a person: `cargo run --example variants -- file.pdf …`

fn main() {
    for path in std::env::args().skip(1) {
        let Some(document) = std::fs::read(&path)
            .ok()
            .and_then(|b| document_parser::parse_bytes(&b).ok())
        else {
            continue;
        };
        for e in worksheet_engine::find(&document) {
            let calculations = worksheet_engine::calculations(&e);
            let variants: Vec<_> = (0..3).filter_map(|seed| worksheet_engine::variant(&e, seed)).collect();
            if calculations.is_empty() && variants.is_empty() {
                continue;
            }
            println!(
                "## {path}\n{} doubtful={}\nQ {}",
                e.label,
                e.doubtful,
                e.statement.text.replace('\n', " | ")
            );
            if let Some(s) = &e.solution {
                println!("S {}", s.text.replace('\n', " | "));
            }
            for (text, value) in calculations {
                println!("C {text} => {value}");
            }
            for v in variants {
                println!("V {}", v.statement.replace('\n', " | "));
                println!("  {} => {}", v.solution.replace('\n', " | "), v.answer);
            }
        }
    }
}
