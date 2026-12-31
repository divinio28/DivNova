//! Shows the timeline of a course.
//!
//! ```text
//! cargo run --release -p chronology-engine --example timeline -- course.pdf [--all | --quotes]
//! ```
//!
//! `--all` prints every date with its sentence, one per line, to check them by hand.
//! `--quotes` prints the page and the text of each one, for `scripts/progress/verify_pages.py`.

use chronology_engine::{dates::dates, timeline, When};
use divcore::Engine;

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(path) = args.next() else {
        eprintln!("usage: timeline <course> [--all]");
        std::process::exit(2);
    };
    let option = args.next().unwrap_or_default();
    let all = option == "--all";
    let document = document_parser::parse_file(path.as_ref()).expect("a readable course");
    let kb = Engine::default().analyze(&document, None).expect("an analysis");
    let t = timeline(&document, &kb);
    if option == "--quotes" {
        println!(
            "COURSE\t{path}\tfollowed\tevents={} open={}",
            t.events.len(),
            t.unplaced.len()
        );
        for (source, text) in t
            .events
            .iter()
            .map(|e| (e.source, &e.text))
            .chain(t.unplaced.iter().map(|u| (u.source, &u.text)))
        {
            println!("QUOTE\t{}\t{text}", source.page);
        }
        return;
    }
    if all {
        // Sentences with a number that looks like a year and no date found.
        for s in kb.sentences() {
            let year = s
                .text
                .split(|c: char| !c.is_ascii_digit())
                .any(|n| n.len() == 4 && matches!(n.parse(), Ok(1000..=2030)));
            if year && dates(&s.text, kb.language()).is_empty() {
                println!("M\t\t\t\t{}", s.text);
            }
        }
        for e in &t.events {
            println!("E\t{}\t{:?}\t{}\t{}", e.date, e.precision, e.label, e.text);
        }
        for u in &t.unplaced {
            println!("U\t{}\t{:?}\t\t{}", u.dates.join(" | "), u.why, u.text);
        }
        for s in &t.sequences {
            for (i, step) in s.steps.iter().enumerate() {
                println!(
                    "S\t{}\t{}\t{}\t{}",
                    i + 1,
                    s.title.as_deref().unwrap_or(""),
                    step.label,
                    step.text
                );
            }
        }
        return;
    }
    for (i, e) in t.events.iter().enumerate() {
        let (start, end) = t.position(i);
        let kind = if matches!(e.when, When::Period(..)) { "=" } else { "·" };
        println!(
            "{start:.3}{kind}{end:.3}  {:<28} p. {:<4} {}",
            e.date, e.source.page, e.label
        );
        for l in t.links.iter().filter(|l| l.from == i) {
            println!("             {:?} → {}", l.kind, t.events[l.to].label);
        }
    }
    println!(
        "\n{} events, {} to read in the text, {} sequences",
        t.events.len(),
        t.unplaced.len(),
        t.sequences.len()
    );
}
