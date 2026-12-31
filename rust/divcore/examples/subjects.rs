//! Measures subject recognition on a folder of texts: `FOLDER/{fr,en}/SUBJECT/*.txt`.
//!
//! ```text
//! cargo run --release -p divcore --example subjects -- FOLDER [--errors] [--titles]
//! ```

use std::collections::BTreeMap;
use std::path::Path;

use divcore::subject::recognize;
use divcore::Language;

fn sorted(folder: &Path) -> Vec<std::path::PathBuf> {
    let mut paths: Vec<_> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .collect();
    paths.sort();
    paths
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(folder) = args.first() else {
        eprintln!("usage: subjects FOLDER [--errors] [--titles]");
        std::process::exit(2);
    };
    // The file name stands for the title a learner would see.
    let titles = args.iter().any(|a| a == "--titles");
    let errors = args.iter().any(|a| a == "--errors");
    for (code, language) in [("fr", Language::French), ("en", Language::English)] {
        let mut rows: BTreeMap<String, [usize; 4]> = BTreeMap::new();
        for subject in sorted(&Path::new(folder).join(code)) {
            let expected = subject.file_name().unwrap_or_default().to_string_lossy().to_string();
            for path in sorted(&subject) {
                let Ok(text) = std::fs::read_to_string(&path) else {
                    continue;
                };
                let result = {
                    let name = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
                    recognize(if titles { &name } else { "" }, &text, language)
                };
                let found = result.subject.map(|(s, _)| s.id());
                let row = rows.entry(expected.clone()).or_default();
                row[0] += 1;
                row[if found.unwrap_or("none") == expected {
                    1
                } else if found.is_none() {
                    2
                } else {
                    3
                }] += 1;
                if errors && found.unwrap_or("none") != expected {
                    println!(
                        "  {expected} -> {} | {}",
                        found.unwrap_or("?"),
                        path.file_name().unwrap_or_default().to_string_lossy()
                    );
                    for c in result.candidates.iter().take(3) {
                        println!(
                            "      {:.2} {} {:?}",
                            c.share,
                            c.subject.id(),
                            &c.words[..c.words.len().min(12)]
                        );
                    }
                }
            }
        }
        println!("{code}: subject, texts, right, not identified, wrong");
        let mut total = [0; 4];
        for (name, row) in &rows {
            println!("  {name:18} {:4} {:4} {:4} {:4}", row[0], row[1], row[2], row[3]);
            total.iter_mut().zip(row).for_each(|(t, r)| *t += r);
        }
        println!(
            "  {:18} {:4} {:4} {:4} {:4}",
            "total", total[0], total[1], total[2], total[3]
        );
    }
}
