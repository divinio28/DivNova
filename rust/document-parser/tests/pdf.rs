//! Real PDF files, produced by LaTeX and LibreOffice (sources in `fixtures/src`).

use divcore::*;
use document_parser::parse_bytes;

const LATEX: &[u8] = include_bytes!("fixtures/cours_latex.pdf");
const COLUMNS: &[u8] = include_bytes!("fixtures/two_columns_en.pdf");
const OFFICE: &[u8] = include_bytes!("fixtures/cours_bureautique.pdf");

fn kinds(page: &Page, wanted: BlockKind) -> Vec<&str> {
    page.blocks
        .iter()
        .filter(|b| b.kind == wanted)
        .map(|b| b.span.slice(&page.text).unwrap())
        .collect()
}

#[test]
fn latex_course() {
    let doc = parse_bytes(LATEX).unwrap();
    assert_eq!(doc.pages().len(), 2);
    let (one, two) = (&doc.pages()[0], &doc.pages()[1]);
    assert_eq!(
        kinds(one, BlockKind::Heading { level: 1 }),
        ["1 La cellule", "2 La photosynthèse"]
    );
    assert_eq!(kinds(one, BlockKind::FormulaCandidate), ["6CO₂ + 6H₂O → C₆H₁₂O₆ + 6O₂"]);
    assert_eq!(kinds(two, BlockKind::TableCandidate).len(), 1);
    assert_eq!(kinds(two, BlockKind::Furniture), ["2"]);

    let kb = Engine::default().analyze(&doc, None).unwrap();
    let respiration = kb
        .definitions()
        .iter()
        .find(|d| d.term == "respiration cellulaire")
        .unwrap();
    assert_eq!(respiration.term_source.page, 2);
    let relations: Vec<String> = kb
        .relations()
        .iter()
        .map(|r| {
            format!(
                "{} {:?} {}",
                kb.concepts()[r.from].label,
                r.kind,
                kb.concepts()[r.to].label
            )
        })
        .collect();
    assert_eq!(
        relations,
        [
            "noyau Contains ADN",
            "plantes vertes Uses énergie",
            "photosynthèse Requires chlorophylle",
            "photosynthèse Produces dioxygène",
            "respiration cellulaire Uses dioxygène",
        ]
    );
}

#[test]
fn two_column_article_is_read_column_by_column() {
    let doc = parse_bytes(COLUMNS).unwrap();
    let page = &doc.pages()[0];
    assert!(page.issues.contains(&PageIssue::MultiColumn));
    let titles: Vec<usize> = ["1 Velocity", "2 Force", "3 Energy", "4 Momentum", "5 Pressure"]
        .iter()
        .map(|t| page.text.find(t).expect(t))
        .collect();
    assert!(titles.windows(2).all(|w| w[0] < w[1]));
    // Lines of the two columns are never glued together.
    let kb = Engine::default().analyze(&doc, None).unwrap();
    assert_eq!(kb.language(), Language::English);
    let hit = kb.search("What is pressure?", 1);
    assert_eq!(
        kb.sentences()[hit.hits[0].sentence].text,
        "Pressure is the force applied on each unit of area."
    );
}

#[test]
fn office_export_with_justified_text_and_bullets() {
    let doc = parse_bytes(OFFICE).unwrap();
    let page = &doc.pages()[0];
    assert_eq!(kinds(page, BlockKind::ListItem).len(), 3);
    assert_eq!(
        kinds(page, BlockKind::Heading { level: 2 }),
        ["Le cycle de l'eau", "Les réservoirs"]
    );
}

#[test]
fn highlighted_regions_stay_on_the_page() {
    let doc = parse_bytes(LATEX).unwrap();
    let kb = Engine::default().analyze(&doc, None).unwrap();
    for s in kb.sentences() {
        let regions = doc.regions(s.source);
        assert!(!regions.is_empty());
        for r in regions {
            assert!(
                r.x0 >= 0.0 && r.x0 < r.x1 && r.x1 <= 1.0 && r.y0 >= 0.0 && r.y0 < r.y1 && r.y1 <= 1.0,
                "{r:?}"
            );
        }
    }
}

/// Damaged files must give a result or an error, never bring the process down.
#[test]
fn damaged_files_never_crash() {
    let quiet = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut state = 0x2545_F491_4F6C_DD1Du64;
    let mut random = |n: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % n as u64) as usize
    };
    let (mut read, mut refused) = (0, 0);
    for source in [LATEX, OFFICE] {
        for i in 0..150 {
            let mut bytes = source.to_vec();
            if i % 3 == 0 {
                bytes.truncate(random(source.len()));
            } else {
                for _ in 0..1 + i / 4 {
                    let at = random(bytes.len());
                    bytes[at] = random(256) as u8;
                }
            }
            match parse_bytes(&bytes).and_then(|d| Engine::default().analyze(&d, None)) {
                Ok(_) => read += 1,
                Err(DivError::Integrity(why)) => panic!("unverified result: {why}"),
                Err(_) => refused += 1,
            }
        }
    }
    std::panic::set_hook(quiet);
    println!("{read} read, {refused} refused");
    assert_eq!(read + refused, 300);
}

#[test]
fn unusable_input_is_named() {
    assert_eq!(parse_bytes(b""), Err(DivError::NoText));
    assert!(matches!(parse_bytes(b"%PDF-1.7 garbage"), Err(DivError::Malformed(_))));
    assert_eq!(parse_bytes(b"PK\x03\x04\x00\x00"), Err(DivError::UnsupportedFormat));
    assert!(matches!(
        document_parser::parse_file("/nowhere".as_ref()),
        Err(DivError::Io(_))
    ));
}

/// `locked.pdf` needs a password to open; `owner_locked.pdf` opens freely.
#[test]
fn passwords() {
    assert_eq!(
        parse_bytes(include_bytes!("fixtures/locked.pdf")),
        Err(DivError::PasswordProtected)
    );
    let open = parse_bytes(include_bytes!("fixtures/owner_locked.pdf")).unwrap();
    assert_eq!(open.pages()[0].text, parse_bytes(LATEX).unwrap().pages()[0].text);
}

fn plan(bytes: &[u8]) -> Vec<String> {
    let kb = Engine::default().analyze(&parse_bytes(bytes).unwrap(), None).unwrap();
    assert!(kb.sections().iter().all(|s| s.missing_before.is_empty()));
    kb.sections()
        .iter()
        .map(|s| {
            format!(
                "{} {} p{}",
                s.level,
                s.title.as_ref().map_or("-", |t| t.0.as_str()),
                s.page
            )
        })
        .collect()
}

/// Titles typed in three different ways, some of them at the top of a page.
#[test]
fn plan_of_an_exam_booklet() {
    let expected: Vec<String> = (1..=3)
        .flat_map(|s| {
            let mut part = vec![format!("1 SUJET {s} p{s}")];
            part.extend((1..=5).map(|n| format!("2 PROBLEME {n} p{s}")));
            part.push(format!("2 FACTURE p{s}"));
            part
        })
        .collect();
    assert_eq!(plan(include_bytes!("fixtures/sujets_examen.pdf")), expected);
}

/// Chapter titles on two lines, bookmarks, and a printed table of contents to ignore.
#[test]
fn plan_of_a_book() {
    assert_eq!(
        plan(include_bytes!("fixtures/cours_histoire.pdf")),
        [
            "1 Chapitre 1 Les paysages p2",
            "2 1.1 Le relief p2",
            "2 1.2 Le climat p2",
            "1 Chapitre 2 Les cours d’eau p3",
            "2 2.1 Vocabulaire p3",
            "2 2.2 Les crues p3",
        ]
    );
}

/// The statement written on the same line as its title is kept as text.
#[test]
fn statements_next_to_a_title_are_not_lost() {
    let kb = Engine::default()
        .analyze(
            &parse_bytes(include_bytes!("fixtures/sujets_examen.pdf")).unwrap(),
            None,
        )
        .unwrap();
    let section = kb
        .sections()
        .iter()
        .position(|s| s.title.as_ref().is_some_and(|t| t.0 == "PROBLEME 4"))
        .unwrap();
    let first = kb.sentences().iter().find(|s| s.section == section).unwrap();
    assert_eq!(first.text, "Une école compte 420 élèves.");
}

/// Every expected formula, sign for sign, and no slash where nothing was divided. Spaces
/// are left aside: inside a formula they depend on how tightly the line was set.
fn reads(bytes: &[u8], expected: &[&str], untouched: &str) {
    let course = parse_bytes(bytes).unwrap();
    let text = &course.pages()[0].text;
    let flat = text.split_whitespace().collect::<String>();
    let tight = |s: &str| s.split_whitespace().collect::<String>();
    for wanted in expected {
        assert!(flat.contains(&tight(wanted)), "{wanted} is missing from:\n{text}");
    }
    assert!(flat.contains(&tight(untouched)), "{untouched} is missing from:\n{text}");
    let slashes = expected.iter().map(|e| e.matches('/').count()).sum::<usize>();
    assert_eq!(flat.matches('/').count(), slashes, "{text}");
}

#[test]
fn fractions_and_decimals_of_a_french_course() {
    reads(
        include_bytes!("fixtures/calculs_fr.pdf"),
        &[
            "Une baguette coûte 0,75 € et un cahier coûte 2,40 €. Léa paie 3,15 € en tout.",
            "Elle mange 3/4 de la tarte, puis 1/8 de la tarte. Il en reste 1 − 7/8 = 1/8.",
            "f(x) = (2x + 1)/(x − 3) pour tout réel",
            "x = (−b + √∆)/(2a) lorsque",
            "v = d/t et l’énergie cinétique vaut E = 1/2 mv²",
            "(prix de vente − coût)/coût et se donne en pourcentage",
        ],
        "Cette phrase soulignée ne contient aucune fraction",
    );
}

#[test]
fn fractions_and_decimals_of_an_english_course() {
    reads(
        include_bytes!("fixtures/calculations_en.pdf"),
        &[
            "A notebook costs $2.40 and a pencil costs $0.75, so both cost $3.15 together.",
            "She eats 3/4 of the pie, then 1/8 of the pie. What is left is 1 − 7/8 = 1/8.",
            "m = (a + b + c)/3 and the standard error is e = s/(√n) for",
            "c = n/V and the dilution factor is 1/100 here",
            "(∆Q/Q)/(∆P/P) and the average cost is C(q)/q for each unit",
        ],
        "This underlined sentence holds no fraction",
    );
}

/// Lines marked as holding a formula that may be misread.
fn doubtful(bytes: &[u8]) -> Vec<String> {
    let course = parse_bytes(bytes).unwrap();
    let page = &course.pages()[0];
    page.doubtful
        .iter()
        .map(|s| s.slice(&page.text).unwrap().to_string())
        .collect()
}

#[test]
fn formulas_that_may_be_misread_are_marked_and_plain_text_is_not() {
    for (bytes, marks) in [
        (&include_bytes!("fixtures/formules_fr.pdf")[..], ["d/t", "E/t", "e−kx"]),
        (&include_bytes!("fixtures/formulas_en.pdf")[..], ["S/n", "r/n", "e−rt"]),
    ] {
        let lines = doubtful(bytes);
        for mark in marks {
            assert!(
                lines.iter().any(|l| l.contains(mark)),
                "{mark} is not marked: {lines:?}"
            );
        }
        // The power of the large brackets comes off: it must be marked too.
        assert!(lines.len() <= 5, "too much is marked: {lines:?}");
    }
    assert!(doubtful(OFFICE).is_empty() && doubtful(COLUMNS).is_empty());
}

#[test]
fn word_formulas() {
    let bytes = include_bytes!("fixtures/like_word.pdf");
    let course = parse_bytes(bytes).unwrap();
    let text = &course.pages()[0].text;
    assert!(text.contains("d/t dans ce cours."), "{text}");
    // Signs the file passes off as spaces are shown as unread, not forgotten.
    assert!(text.contains("par la relation \u{fffd}"), "{text}");
    assert_eq!(doubtful(bytes).len(), 2);
    // The reader gets the part of the page to look at, fraction included.
    let place = SourceRef {
        page: 1,
        span: course.pages()[0].doubtful[0],
    };
    let [picture] = course.originals(place)[..] else {
        panic!()
    };
    assert!(picture.y0 * 842.0 < 842.0 - 714.0 && picture.y1 * 842.0 > 842.0 - 692.0);
    let plain = SourceRef {
        page: 1,
        span: course.pages()[0].lines.last().unwrap().span,
    };
    assert!(course.originals(plain).is_empty());
}
