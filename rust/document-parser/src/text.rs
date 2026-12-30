//! Plain text.

use crate::structure::{heading_level, is_formula, is_list_item};
use divcore::{Block, BlockKind, DivError, Document, Format, Line, Page, Span};

pub(crate) fn parse(bytes: &[u8]) -> Result<Document, DivError> {
    if bytes.is_empty() {
        return Err(DivError::NoText);
    }
    let text = decode(bytes)?.replace("\r\n", "\n").replace('\r', "\n");
    // A form feed is the only page mark plain text has.
    let paginated = text.trim_matches('\u{c}').contains('\u{c}');
    let pages: Vec<Page> = text.split('\u{c}').map(page).collect();
    if pages.len() > crate::MAX_PAGES {
        return Err(DivError::Malformed("too many pages".into()));
    }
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
    for raw in text.split_inclusive('\n') {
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
        } else if let Some(level) = heading_level(line) {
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
        issues: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn structure_and_pages() {
        let d = parse(
            "# Cours\n\nLa cellule est\nvivante.\n- le noyau\n- la membrane\n\nE = mc²\u{c}Page deux.".as_bytes(),
        )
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
    fn encodings() {
        let text = |b: &[u8]| parse(b).map(|d| d.pages()[0].text.clone());
        assert_eq!(text(b"\xEF\xBB\xBF\xC3\xA9t\xC3\xA9").unwrap(), "été");
        assert_eq!(text(b"\xE9t\xE9 \x9Cuf \x80").unwrap(), "été œuf €");
        assert_eq!(text(b"\xFF\xFE\xE9\x00t\x00").unwrap(), "ét");
        assert_eq!(text(b"\x89PNG\r\n\x1a\n\x00\x00"), Err(DivError::UnsupportedFormat));
        assert_eq!(text(b" \n "), Err(DivError::NoText));
    }
}
