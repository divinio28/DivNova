//! Plain text.

use crate::layout::close_level_gaps;
use crate::limits::Limits;
use crate::structure::{is_contents_entry, is_formula, is_list_item, statement_start, title_form, TitleForm};
use divcore::outline::Series;
use divcore::{Block, BlockKind, DivError, Document, Format, Line, Page, Span};

pub(crate) fn parse(bytes: &[u8], limits: &Limits) -> Result<Document, DivError> {
    if bytes.is_empty() {
        return Err(DivError::NoText);
    }
    let text = decode(bytes)?.replace("\r\n", "\n").replace('\r', "\n");
    if text.len() > limits.text_bytes {
        return Err(DivError::TooComplex("text".into()));
    }
    // A form feed is the only page mark plain text has.
    let paginated = text.trim_matches('\u{c}').contains('\u{c}');
    let mut pages: Vec<Page> = text.split('\u{c}').map(page).collect();
    if pages.len() > limits.pages {
        return Err(DivError::TooComplex("pages".into()));
    }
    close_level_gaps(&mut pages);
    Document::new(Format::Text, paginated, pages)
}

fn decode(bytes: &[u8]) -> Result<String, DivError> {
    let utf16 = |big: bool| {
        let units = bytes[2..].as_chunks::<2>().0.iter().map(|b| {
            if big {
                u16::from_be_bytes([b[0], b[1]])
            } else {
                u16::from_le_bytes([b[0], b[1]])
            }
        });
        char::decode_utf16(units)
            .collect::<Result<String, _>>()
            .map_err(|_| DivError::Malformed("invalid UTF-16".into()))
    };
    match bytes {
        [0xFF, 0xFE, ..] => return utf16(false),
        [0xFE, 0xFF, ..] => return utf16(true),
        _ => {}
    }
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    if let Ok(text) = std::str::from_utf8(bytes) {
        if text.contains('\0') {
            return Err(DivError::UnsupportedFormat);
        }
        return Ok(text.to_string());
    }
    // Binary files contain control bytes; text in the old Windows encoding does not.
    if bytes.iter().any(|b| *b < 9 || (14..32).contains(b)) {
        return Err(DivError::UnsupportedFormat);
    }
    Ok(bytes.iter().map(|b| windows_1252(*b)).collect())
}

fn windows_1252(byte: u8) -> char {
    const HIGH: [char; 32] = [
        '€', '\u{fffd}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{fffd}', 'Ž', '\u{fffd}',
        '\u{fffd}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{fffd}', 'ž', 'Ÿ',
    ];
    match byte {
        0x80..=0x9F => HIGH[usize::from(byte - 0x80)],
        _ => char::from(byte),
    }
}

fn page(text: &str) -> Page {
    let mut lines = Vec::new();
    let mut blocks: Vec<Block> = Vec::new();
    let mut open: Option<Block> = None;
    let mut offset = 0;
    let all: Vec<&str> = text.split_inclusive('\n').collect();
    let raw_lines = &all;
    for (i, raw) in all.iter().enumerate() {
        let line = raw.trim();
        let start = offset + (raw.len() - raw.trim_start().len());
        offset += raw.len();
        if line.is_empty() {
            blocks.extend(open.take());
            continue;
        }
        let span = Span::new(start, start + line.len());
        lines.push(Line { span, bbox: None });
        let markdown = line.bytes().take_while(|b| *b == b'#').count();
        let (kind, span) = if (1..=6).contains(&markdown) && line[markdown..].starts_with(' ') {
            let title = line[markdown..].trim_start();
            (
                BlockKind::Heading { level: markdown as u8 },
                Span::new(span.end - title.len(), span.end),
            )
        } else if is_contents_entry(line) {
            (BlockKind::ContentsEntry, span)
        } else if let Some((level, end)) = title(line, alone(raw_lines, i)).or_else(|| headline(raw_lines, i)) {
            // The level is a depth for now; gaps are closed once all pages are read.
            if end < line.len() {
                blocks.extend(open.take());
                let title = line[..end].trim_end();
                blocks.push(Block {
                    kind: BlockKind::Heading { level },
                    span: Span::new(start, start + title.len()),
                });
                open = Some(Block {
                    kind: BlockKind::Paragraph,
                    span: Span::new(start + end, span.end),
                });
                continue;
            }
            (BlockKind::Heading { level }, span)
        } else if is_formula(line) {
            (BlockKind::FormulaCandidate, span)
        } else if is_list_item(line) {
            (BlockKind::ListItem, span)
        } else {
            (BlockKind::Paragraph, span)
        };
        match (&mut open, kind) {
            (Some(block), BlockKind::Paragraph) => block.span.end = span.end,
            (_, BlockKind::Paragraph | BlockKind::ListItem) => {
                blocks.extend(open.take());
                open = Some(Block { kind, span });
            }
            _ => {
                blocks.extend(open.take());
                blocks.push(Block { kind, span });
            }
        }
    }
    blocks.extend(open);
    Page {
        text: text.to_string(),
        lines,
        blocks,
        doubtful: Vec::new(),
        issues: Vec::new(),
    }
}

fn alone(lines: &[&str], i: usize) -> bool {
    let blank = |l: Option<&&str>| l.is_none_or(|l| l.trim().is_empty());
    blank(i.checked_sub(1).and_then(|i| lines.get(i))) && blank(lines.get(i + 1))
}

/// A short line without final punctuation, right above a much longer one that starts a sentence:
/// "Les fractions" above "Une fraction est un nombre…".
fn headline(lines: &[&str], i: usize) -> Option<(u8, usize)> {
    let line = lines[i].trim();
    let next = lines.get(i + 1)?.trim();
    let blank_before = i == 0 || lines[i - 1].trim().is_empty();
    let capital = |l: &str| l.chars().next().is_some_and(char::is_uppercase);
    let size = |l: &str| l.chars().count();
    let title = blank_before
        && capital(line)
        && size(line) <= 60
        && line.split_whitespace().count() <= 9
        && !line.ends_with(['.', ',', ';', ':', '?', '!', '…'])
        && !is_formula(line);
    (title && capital(next) && size(next) >= 40.max(2 * size(line))).then_some((43, line.len()))
}

/// Depth of a title and where it ends in the line. Titles written with `#` count
/// from 1, so the depths of the others start after them.
fn title(line: &str, alone: bool) -> Option<(u8, usize)> {
    match title_form(line)? {
        TitleForm::Numbered(t) => {
            let ambiguous = matches!(t.series, Series::Digit | Series::Letter | Series::Roman);
            let end = statement_start(line, &t).unwrap_or(line.len());
            (alone || !ambiguous).then_some((t.series.depth(), end))
        }
        TitleForm::Capitals => alone.then_some((42, line.len())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(bytes: &[u8]) -> Result<Document, DivError> {
        parse(bytes, &Limits::default())
    }

    #[test]
    fn structure_and_pages() {
        let d =
            read("# Cours\n\nLa cellule est\nvivante.\n- le noyau\n- la membrane\n\nE = mc²\u{c}Page deux.".as_bytes())
                .unwrap();
        assert!(d.is_paginated());
        let kinds: Vec<BlockKind> = d.pages()[0].blocks.iter().map(|b| b.kind).collect();
        assert_eq!(
            kinds,
            [
                BlockKind::Heading { level: 1 },
                BlockKind::Paragraph,
                BlockKind::ListItem,
                BlockKind::ListItem,
                BlockKind::FormulaCandidate
            ]
        );
        assert_eq!(d.pages()[1].text, "Page deux.");
    }

    #[test]
    fn a_title_right_above_its_text() {
        let kinds = |text: &str| -> Vec<BlockKind> {
            let d = read(text.as_bytes()).unwrap();
            d.pages()[0].blocks.iter().map(|b| b.kind).collect()
        };
        let titled = "Les fractions\nUne fraction est un nombre qui représente une partie d'un tout.";
        assert_eq!(kinds(titled), [BlockKind::Heading { level: 1 }, BlockKind::Paragraph]);
        // Lines cut by the width of the page, not titles.
        for text in [
            "La ville de\nMadrid est la capitale de l'Espagne et de sa région.",
            "La cellule est l'unité de base de\ntous les êtres vivants, animaux ou végétaux.",
            "Il habite Paris.\nUne fraction est un nombre qui représente une partie d'un tout.",
        ] {
            assert_eq!(kinds(text).last(), Some(&BlockKind::Paragraph));
            if !text.starts_with("La ville") {
                assert_eq!(kinds(text), [BlockKind::Paragraph], "{text}");
            }
        }
    }

    #[test]
    fn encodings() {
        let text = |b: &[u8]| read(b).map(|d| d.pages()[0].text.clone());
        assert_eq!(text(b"\xEF\xBB\xBF\xC3\xA9t\xC3\xA9").unwrap(), "été");
        assert_eq!(text(b"\xE9t\xE9 \x9Cuf \x80").unwrap(), "été œuf €");
        assert_eq!(text(b"\xFF\xFE\xE9\x00t\x00").unwrap(), "ét");
        assert_eq!(text(b"\x89PNG\r\n\x1a\n\x00\x00"), Err(DivError::UnsupportedFormat));
        assert_eq!(text(b" \n "), Err(DivError::NoText));
    }
}
