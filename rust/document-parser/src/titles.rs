//! Finds the titles of a PDF and their levels, looking at the whole document.
//!
//! Evidence, strongest first: the bookmarks of the file, a numbered series
//! ("PROBLEME 1", "PROBLEME 2"…), a larger print, a lone line in capitals. A
//! series gives the same level to all its members, even when one of them was
//! typed in another size.

use crate::layout::Row;
use crate::structure::{is_contents_entry, title_form, TitleForm, MAX_TITLE};
use divcore::outline::Series;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use text_engine::fold;

/// Entry of the bookmarks stored in the file.
#[derive(Debug, Clone, PartialEq)]
pub struct Bookmark {
    /// Depth from 1.
    pub level: u8,
    /// Title.
    pub title: String,
    /// Page index from 0.
    pub page: usize,
}

/// Look shared by the titles of one level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Style {
    /// Depth given by the bookmarks; 0 without them.
    bookmark: u8,
    /// Minus the print size, so that larger comes first.
    size: i64,
    /// Depth of the series.
    depth: u8,
}

const PLAIN: u8 = 32;
const CAPITALS: u8 = 42;

/// Level of each row that is a title, for each page. `prose[p][r]` is false for
/// rows that cannot be titles (tables, running headers).
pub(crate) fn find(pages: &[Vec<Row>], prose: &[Vec<bool>], body: f64, bookmarks: &[Bookmark]) -> Vec<Vec<Option<u8>>> {
    let mut styles: Vec<Vec<Option<Style>>> = pages.iter().map(|p| vec![None; p.len()]).collect();
    let mut series: HashMap<Series, Vec<(usize, usize, u32)>> = HashMap::new();
    for (p, rows) in pages.iter().enumerate() {
        for (r, row) in rows.iter().enumerate() {
            if !prose[p][r] || is_contents_entry(&row.text) {
                continue;
            }
            let form = title_form(&row.text);
            let large = is_large(rows, r, body);
            let size = -(row.size.round() as i64);
            if let Some(TitleForm::Numbered(title)) = &form {
                series
                    .entry(title.series.clone())
                    .or_default()
                    .push((p, r, title.number));
            }
            let alone = stands_alone(rows, r);
            styles[p][r] = match form {
                Some(TitleForm::Numbered(t)) => match t.series {
                    // "1." and "A)" also open list items: larger print or a checked series is needed.
                    Series::Digit | Series::Letter | Series::Roman if !large => None,
                    _ => Some(Style {
                        bookmark: 0,
                        size,
                        depth: t.series.depth(),
                    }),
                },
                Some(TitleForm::Capitals) if alone => Some(Style {
                    bookmark: 0,
                    size,
                    depth: CAPITALS,
                }),
                _ if large => Some(Style {
                    bookmark: 0,
                    size,
                    depth: PLAIN,
                }),
                _ => None,
            };
        }
    }

    for (family, members) in &series {
        let ambiguous = matches!(family, Series::Digit | Series::Letter | Series::Roman);
        if ambiguous {
            // Lone lines that count 1, 2… through the document are titles; neighbours are a list.
            let lone: Vec<_> = members
                .iter()
                .filter(|(p, r, _)| stands_alone(&pages[*p], *r))
                .collect();
            let counted = [1, 2].iter().all(|n| lone.iter().any(|m| m.2 == *n));
            if counted {
                for (p, r, _) in lone {
                    let size = -(pages[*p][*r].size.round() as i64);
                    styles[*p][*r].get_or_insert(Style {
                        bookmark: 0,
                        size,
                        depth: family.depth(),
                    });
                }
            }
        }
        let mut sizes: Vec<i64> = members
            .iter()
            .filter_map(|(p, r, _)| styles[*p][*r].map(|s| s.size))
            .collect();
        sizes.sort_unstable();
        let Some(common) = sizes.get(sizes.len() / 2).copied() else {
            continue;
        };
        for (p, r, _) in members {
            if let Some(style) = &mut styles[*p][*r] {
                style.size = common;
            }
        }
    }

    // In a set of exercises, "FACTURE" or "CORRECTION" stands beside the problems.
    let tasks = series
        .iter()
        .filter(|(s, _)| s.is_task())
        .map(|(_, m)| m.len())
        .max()
        .unwrap_or(0);
    if tasks >= 3 {
        let task_size = series
            .iter()
            .filter(|(s, _)| s.is_task())
            .max_by_key(|(_, m)| m.len())
            .and_then(|(_, m)| m.iter().find_map(|(p, r, _)| styles[*p][*r].map(|s| s.size)));
        for style in styles.iter_mut().flatten().flatten() {
            if style.depth == CAPITALS && task_size.is_some_and(|t| style.size >= t) {
                *style = Style {
                    depth: 60,
                    size: task_size.unwrap_or(style.size),
                    ..*style
                };
            }
        }
    }

    apply_bookmarks(pages, &mut styles, bookmarks);

    // "Chapitre 1" printed above "Les paysages" is one title on two lines.
    for (rows, styles) in pages.iter().zip(&mut styles) {
        for r in 1..rows.len() {
            if let (Some(a), Some(b)) = (styles[r - 1], styles[r]) {
                let plain = !matches!(title_form(&rows[r].text), Some(TitleForm::Numbered(_)));
                if announces(&rows[r - 1].text) && plain && rows[r - 1].column == rows[r].column {
                    let best = a.min(b);
                    (styles[r - 1], styles[r]) = (Some(best), Some(best));
                }
            }
        }
    }

    let ranks: BTreeMap<Style, u8> = styles
        .iter()
        .flatten()
        .flatten()
        .copied()
        .collect::<BTreeSet<Style>>()
        .into_iter()
        .enumerate()
        .map(|(i, s)| (s, (i + 1).min(6) as u8))
        .collect();
    styles
        .into_iter()
        .map(|p| p.into_iter().map(|s| s.map(|s| ranks[&s])).collect())
        .collect()
}

/// "Chapitre 1" alone on its line: its real title comes next.
pub(crate) fn announces(line: &str) -> bool {
    matches!(title_form(line), Some(TitleForm::Numbered(t))
        if matches!(t.series, Series::Word(_)) && !t.series.is_task() && t.rest >= line.trim_end().len())
}

/// Title of a printed table of contents, which is not a part of the course.
pub(crate) fn is_contents_title(line: &str) -> bool {
    ["table des matieres", "sommaire", "table of contents", "contents"].contains(&fold(line.trim()).as_str())
}

/// Printed clearly larger than the text, and not itself a passage in large print.
fn is_large(rows: &[Row], r: usize, body: f64) -> bool {
    let row = &rows[r];
    let words = row.text.split_whitespace().count();
    let sentence = row.text.trim_end().ends_with(['.', ';', ',']) && words > 6;
    let title = row.size > body * 1.12
        && row.starts.len() == 1
        && row.text.chars().count() <= MAX_TITLE + 30
        && row.text.chars().any(char::is_alphabetic)
        && !sentence;
    let same = |i: usize| {
        rows.get(i)
            .is_some_and(|o| o.column == row.column && (o.size - row.size).abs() < 0.5)
    };
    let before = (0..r).rev().take_while(|i| same(*i)).count();
    let after = (r + 1..rows.len()).take_while(|i| same(*i)).count();
    title && before + after < 3
}

/// Separated from the line above and below, or next to a line of another look.
fn stands_alone(rows: &[Row], r: usize) -> bool {
    let row = &rows[r];
    if row.starts.len() > 1 {
        return false;
    }
    let usual = usual_gap(rows, row.column);
    let apart = |other: Option<&Row>, gap: f64| {
        other.is_none_or(|o| {
            o.column != row.column
                || gap.abs() > 1.2 * usual
                || (o.size - row.size).abs() > 0.08 * row.size
                || (title_form(&o.text) == Some(TitleForm::Capitals))
                    != (title_form(&row.text) == Some(TitleForm::Capitals))
        })
    };
    let above = r.checked_sub(1).map(|i| &rows[i]);
    let below = rows.get(r + 1);
    let numbered = |o: Option<&Row>| o.is_some_and(|o| matches!(title_form(&o.text), Some(TitleForm::Numbered(_))));
    // Items 1, 2, 3 that follow each other are a list, whatever the space between them.
    let listed = numbered(Some(row)) && numbered(below);
    // The text under a title may touch it, so only the space above is required for numbers.
    let below_ok = numbered(Some(row)) || apart(below, below.map_or(0.0, |o| o.y - row.y));
    !listed && apart(above, above.map_or(0.0, |o| row.y - o.y)) && below_ok
}

fn usual_gap(rows: &[Row], column: usize) -> f64 {
    let mut gaps: Vec<f64> = rows
        .windows(2)
        .filter(|w| w[0].column == column && w[1].column == column && w[1].y > w[0].y)
        .map(|w| w[1].y - w[0].y)
        .collect();
    gaps.sort_by(f64::total_cmp);
    gaps.get(gaps.len() / 3).copied().unwrap_or(0.0)
}

/// Uses the bookmarks when most of them are found on their page: they then give
/// the upper levels, and what was found by look comes below.
fn apply_bookmarks(pages: &[Vec<Row>], styles: &mut [Vec<Option<Style>>], bookmarks: &[Bookmark]) {
    let key = |s: &str| fold(s).chars().filter(|c| c.is_alphanumeric()).collect::<String>();
    let mut found: Vec<(usize, usize, u8)> = Vec::new();
    for mark in bookmarks {
        let wanted = key(&mark.title);
        let Some(rows) = pages.get(mark.page).filter(|_| wanted.len() >= 3) else {
            continue;
        };
        let position = rows.iter().position(|row| {
            let printed = key(&row.text);
            // The number may be missing from the bookmark, and a long title is printed on two lines.
            printed == wanted
                || (printed.ends_with(&wanted) && printed.len() <= wanted.len() + 14)
                || (wanted.ends_with(&printed) && wanted.len() <= printed.len() + 14)
                || (printed.len() >= 15 && wanted.starts_with(&printed))
        });
        found.extend(position.map(|r| (mark.page, r, mark.level)));
    }
    if found.len() < 2 || found.len() * 10 < bookmarks.len() * 6 {
        return;
    }
    let largest = found
        .iter()
        .map(|(p, r, _)| -(pages[*p][*r].size.round() as i64))
        .min()
        .unwrap_or(0);
    let deepest = found.iter().map(|f| f.2).max().unwrap_or(0);
    for style in styles.iter_mut().flatten().flatten() {
        // A title printed larger than every bookmarked one contains them.
        style.bookmark = if style.size < largest {
            0
        } else {
            deepest.saturating_add(1)
        };
    }
    for (p, r, level) in found {
        styles[p][r] = Some(Style {
            bookmark: level,
            size: 0,
            depth: 0,
        });
    }
}
