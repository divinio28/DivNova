//! Numbered titles: "Chapitre 2 : …", "PROBLEME N° 3", "II. …", "2.1 …".
//!
//! Shared by the readers, which look for titles, and by the engine, which checks
//! that a series of titles has no hole.

use text_engine::fold;

/// Family of a numbered title.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Series {
    /// A word and a number; holds the folded word.
    Word(String),
    /// `2.1`, with its number of parts.
    Decimal(u8),
    /// `II.`
    Roman,
    /// `2.`
    Digit,
    /// `B.`
    Letter,
}

/// Title split into its number and the rest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberedTitle {
    /// Family.
    pub series: Series,
    /// Number inside the family (the last part of `2.1`).
    pub number: u32,
    /// Byte where the text after the number starts; the length of the line if there is none.
    pub rest: usize,
}

// Word, depth. A smaller depth contains the larger ones: a subject holds problems.
const WORDS: &[(&str, u8)] = &[
    ("partie", 10),
    ("part", 10),
    ("tome", 10),
    ("chapitre", 20),
    ("chapter", 20),
    ("module", 20),
    ("unite", 20),
    ("unit", 20),
    ("sujet", 20),
    ("epreuve", 20),
    ("theme", 20),
    ("annexe", 20),
    ("appendix", 20),
    ("sequence", 20),
    ("lecon", 30),
    ("lesson", 30),
    ("section", 30),
    ("seance", 30),
    ("probleme", 60),
    ("problem", 60),
    ("exercice", 60),
    ("exercise", 60),
    ("activite", 60),
    ("activity", 60),
    ("application", 60),
    ("devoir", 60),
    ("situation", 60),
    ("question", 70),
];

impl Series {
    /// Depth used to rank titles printed in the same size, smallest first.
    pub fn depth(&self) -> u8 {
        match self {
            Self::Word(word) => WORDS.iter().find(|(w, _)| w == word).map_or(60, |(_, d)| *d),
            Self::Roman => 40,
            Self::Letter => 44,
            Self::Digit => 46,
            Self::Decimal(parts) => 45 + parts.min(&9),
        }
    }

    /// Whether the text after the number is usually the statement of a task and
    /// not a title.
    pub fn is_task(&self) -> bool {
        self.depth() >= 60
    }
}

fn roman(text: &str) -> Option<u32> {
    let value = |c| match c {
        'I' => Some(1),
        'V' => Some(5),
        'X' => Some(10),
        'L' => Some(50),
        _ => None,
    };
    let digits: Vec<u32> = text.chars().map(value).collect::<Option<_>>()?;
    if digits.is_empty() || digits.len() > 6 {
        return None;
    }
    let total = digits.iter().enumerate().fold(0i64, |sum, (i, d)| {
        let subtract = digits.get(i + 1).is_some_and(|n| n > d);
        sum + if subtract { -i64::from(*d) } else { i64::from(*d) }
    });
    u32::try_from(total).ok().filter(|n| *n > 0)
}

/// Reads the number of a title. `None` when the line is not built like one,
/// which includes sentences such as "Le problème 3 est difficile".
pub fn numbered_title(line: &str) -> Option<NumberedTitle> {
    let trimmed = line.trim_start();
    let offset = line.len() - trimmed.len();
    let end_of = |s: &str| s.find(char::is_whitespace).unwrap_or(s.len());
    let first_end = end_of(trimmed);
    let first = &trimmed[..first_end];

    // The rest must look like a title: nothing, punctuation, or a capital.
    let finish = |series: Series, number: u32, at: usize, needs_mark: bool| {
        let after = &trimmed[at..];
        let body = after.trim_start_matches(|c: char| c.is_whitespace() || ":.)-–—°/".contains(c));
        let marked = after.trim_start().starts_with([':', '.', ')', '-', '–', '—', '/']);
        let titled = body
            .chars()
            .next()
            .is_none_or(|c| c.is_uppercase() || c.is_numeric() || "«\"“(".contains(c));
        let accepted = if needs_mark {
            marked && titled && !body.is_empty()
        } else {
            marked || titled
        };
        accepted.then(|| NumberedTitle {
            series,
            number,
            rest: offset + trimmed.len() - body.len(),
        })
    };

    let word = fold(first.trim_end_matches([':', '.']));
    if WORDS.iter().any(|(w, _)| *w == word) {
        let mut at = first_end + trimmed[first_end..].len() - trimmed[first_end..].trim_start().len();
        // "N° 3", "n°3", "no 3"
        for mark in ["n°", "N°", "nº", "Nº", "no ", "No ", "n° ", "N° "] {
            if let Some(tail) = trimmed[at..].strip_prefix(mark) {
                at = trimmed.len() - tail.trim_start().len();
                break;
            }
        }
        let token_len = trimmed[at..]
            .find(|c: char| !c.is_alphanumeric())
            .unwrap_or(trimmed.len() - at);
        let token = &trimmed[at..at + token_len];
        let number = token
            .parse::<u32>()
            .ok()
            .filter(|n| *n < 1000)
            .or_else(|| roman(token))?;
        return finish(Series::Word(word), number, at + token_len, false);
    }

    let bare = first.trim_end_matches(['.', ')', '-', '–', ':', '/']);
    let mark = first.len() > bare.len() || trimmed[first_end..].trim_start().starts_with(['-', '–', ')', '.', ':']);
    let parts: Vec<&str> = bare.split('.').collect();
    if parts.len() >= 2 {
        let numbers: Option<Vec<u32>> = parts
            .iter()
            .map(|p| p.parse::<u32>().ok().filter(|n| *n < 100))
            .collect();
        let body = trimmed[first_end..].trim_start();
        let titled = body.chars().next().is_some_and(char::is_uppercase);
        return numbers.filter(|_| titled).map(|n| NumberedTitle {
            series: Series::Decimal(n.len().min(9) as u8),
            number: n[n.len() - 1],
            rest: offset + trimmed.len() - body.len(),
        });
    }
    if !mark {
        return None;
    }
    if let Some(number) = roman(bare) {
        return finish(Series::Roman, number, bare.len(), true);
    }
    if let Some(number) = bare.parse::<u32>().ok().filter(|n| *n < 100) {
        return finish(Series::Digit, number, bare.len(), true);
    }
    let letter = bare
        .chars()
        .next()
        .filter(|c| c.is_ascii_uppercase() && bare.len() == 1)?;
    finish(Series::Letter, letter as u32 - 'A' as u32 + 1, 1, true)
}

/// Numbers missing just before each title of a plan, given as (level, title).
///
/// Only holes inside a running series count: 1, 2, 4 misses 3. A series that
/// starts again at 1, as in a book of exam subjects, is a new one.
pub fn missing_numbers(plan: &[(u8, Option<&str>)]) -> Vec<Vec<u32>> {
    let mut running: Vec<(u8, Series, u32)> = Vec::new();
    plan.iter()
        .map(|(level, title)| {
            running.retain(|(l, ..)| l <= level);
            let Some(found) = title.and_then(numbered_title) else {
                return Vec::new();
            };
            let missing = match running.iter_mut().find(|(l, s, _)| l == level && *s == found.series) {
                Some((_, _, last)) => {
                    let hole = *last + 1..found.number;
                    *last = found.number;
                    if hole.len() <= 10 {
                        hole.collect()
                    } else {
                        Vec::new()
                    }
                }
                None => {
                    running.push((*level, found.series, found.number));
                    Vec::new()
                }
            };
            missing
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(line: &str) -> Option<(Series, u32, &str)> {
        numbered_title(line).map(|t| (t.series, t.number, &line[t.rest..]))
    }
    fn word(w: &str) -> Series {
        Series::Word(w.into())
    }

    #[test]
    fn titles() {
        assert_eq!(read("PROBLEME 1"), Some((word("probleme"), 1, "")));
        assert_eq!(
            read("Problème n°12 : Un marchand"),
            Some((word("probleme"), 12, "Un marchand"))
        );
        assert_eq!(read("PROBLEME N° III"), Some((word("probleme"), 3, "")));
        assert_eq!(read("Chapitre 2 - L'eau"), Some((word("chapitre"), 2, "L'eau")));
        assert_eq!(read("IV. Les plantes"), Some((Series::Roman, 4, "Les plantes")));
        assert_eq!(read("B) La racine"), Some((Series::Letter, 2, "La racine")));
        assert_eq!(read("2.3 La feuille"), Some((Series::Decimal(2), 3, "La feuille")));
        assert_eq!(read("3. La tige"), Some((Series::Digit, 3, "La tige")));
    }

    #[test]
    fn sentences_are_not_titles() {
        for line in [
            "Problème 3 est difficile",
            "Partie du corps",
            "2.5 m de long",
            "I am here",
            "A cell is small",
            "12 élèves",
        ] {
            assert_eq!(read(line), None, "{line}");
        }
    }

    #[test]
    fn holes_are_found_but_restarts_are_not_holes() {
        let plan = [
            (1, Some("SUJET 1")),
            (2, Some("PROBLEME 1")),
            (2, Some("PROBLEME 2")),
            (2, Some("PROBLEME 4")),
            (1, Some("SUJET 2")),
            (2, Some("PROBLEME 1")),
            (2, Some("FACTURE")),
            (2, Some("PROBLEME 2")),
        ];
        let missing = missing_numbers(&plan);
        assert_eq!(missing[3], [3]);
        assert_eq!(missing.iter().flatten().count(), 1);
    }
}
