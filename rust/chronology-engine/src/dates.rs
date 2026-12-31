//! Finds the dates written in a sentence, and only those.
//!
//! A date is kept with everything the text leaves open: a year covers 365 days, a
//! century a hundred years. What the text does not settle becomes a [`Doubt`]; it is
//! shown to the learner and never completed.

use std::ops::Range;
use text_engine::{fold, Language};

/// Two moments, in days, that surround the date. Day 0 is 1 January of year 0, which
/// is how the year 1 before our era is counted here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Interval {
    /// First possible day.
    pub first: i64,
    /// Last possible day.
    pub last: i64,
}

impl Interval {
    /// Whether every day of this one comes before every day of the other one.
    pub fn is_before(self, other: Self) -> bool {
        self.last < other.first
    }

    fn join(self, other: Self) -> Self {
        Self {
            first: self.first.min(other.first),
            last: self.last.max(other.last),
        }
    }

    fn widened(self, days: i64) -> Self {
        Self {
            first: self.first - days,
            last: self.last + days,
        }
    }
}

/// How precise the text is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Precision {
    /// A day.
    Day,
    /// A month.
    Month,
    /// A year.
    Year,
    /// Ten years.
    Decade,
    /// A century.
    Century,
    /// A number of years before the present, as in geology.
    Age,
}

/// Why a date cannot be placed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Doubt {
    /// "14 July", without a year.
    NoYear,
    /// "03/04/1789" can be read in two ways.
    DayOrMonth,
    /// "before 1789" gives a limit, not a date.
    Limit,
    /// "two years later" depends on another date.
    Relative,
}

/// When something happened.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum When {
    /// At one moment, known within an interval.
    Moment(Interval),
    /// For a while: its beginning and its end, each within an interval.
    Period(Interval, Interval),
    /// Not settled by the text.
    Open(Doubt),
}

/// A date as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mention {
    /// Place in the sentence, with the words that belong to the date ("in", "on the").
    pub span: Range<usize>,
    /// What it means.
    pub when: When,
    /// Least precise part.
    pub precision: Precision,
    /// Between brackets, as in "Victor Hugo (1802-1885)".
    pub aside: bool,
    /// Used as an adjective, as in "this 1776 engraving": it dates a thing, and the
    /// sentence may tell something else.
    pub adjective: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Era {
    Before,
    After,
}

/// Days from civil date, proleptic Gregorian calendar.
fn day_number(year: i64, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let of_era = y - era * 400;
    let shifted = i64::from((month + 9) % 12);
    let of_year = (153 * shifted + 2) / 5 + i64::from(day) - 1;
    era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year + 60
}

fn month_length(year: i64, month: u32) -> u32 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Year of a day number, used to give gaps between events.
pub(crate) fn year_of(day: i64) -> i64 {
    let mut year = day.div_euclid(146_097) * 400 + day.rem_euclid(146_097) * 400 / 146_097;
    while day_number(year + 1, 1, 1) <= day {
        year += 1;
    }
    while day_number(year, 1, 1) > day {
        year -= 1;
    }
    year
}

fn years(first: i64, last: i64) -> Interval {
    Interval {
        first: day_number(first, 1, 1),
        last: day_number(last, 12, 31),
    }
}

/// The year `n` of an era, as counted by [`day_number`].
fn in_era(n: i64, era: Option<Era>) -> i64 {
    if era == Some(Era::Before) {
        1 - n
    } else {
        n
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Kind {
    Word,
    Number(i64, usize),
    Mark(char),
}

#[derive(Debug, Clone)]
struct Token {
    kind: Kind,
    /// Lower case without accents.
    folded: String,
    span: Range<usize>,
    /// First letter in upper case.
    capital: bool,
}

impl Token {
    /// Whether a number before this word would count it: "1500 hommes", "2000 Hz".
    fn is_counted(&self) -> bool {
        let word = self.folded.as_str();
        !SMALL_WORDS.contains(&word)
            && !VERBS.contains(&word)
            && (UNITS.contains(&word) || (!self.capital && word.ends_with(['s', 'x'])))
    }
}

fn tokens(text: &str) -> Vec<Token> {
    let mut out: Vec<Token> = Vec::new();
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut i = 0;
    while i < chars.len() {
        let (start, c) = chars[i];
        let mut j = i + 1;
        let kind = if c.is_ascii_digit() {
            while j < chars.len() && chars[j].1.is_ascii_digit() {
                j += 1;
            }
            let digits: String = chars[i..j].iter().map(|c| c.1).collect();
            Kind::Number(digits.parse().unwrap_or(i64::MAX), digits.len())
        } else if c.is_alphabetic() {
            while j < chars.len() && chars[j].1.is_alphabetic() {
                j += 1;
            }
            // `d'`, `l'` stay with their apostrophe.
            if j < chars.len() && matches!(chars[j].1, '\'' | '’') && j - i <= 2 {
                j += 1;
            }
            Kind::Word
        } else if c.is_whitespace() {
            i += 1;
            continue;
        } else {
            Kind::Mark(c)
        };
        let end = chars.get(j).map_or(text.len(), |c| c.0);
        out.push(Token {
            kind,
            folded: fold(&text[start..end]),
            span: start..end,
            capital: c.is_uppercase(),
        });
        i = j;
    }
    out
}

fn month(word: &str, language: Language) -> Option<u32> {
    let names: [&[&str]; 12] = match language {
        Language::French => [
            &["janvier", "janv"],
            &["fevrier", "fevr"],
            &["mars"],
            &["avril"],
            &["mai"],
            &["juin"],
            &["juillet", "juil"],
            &["aout"],
            &["septembre", "sept"],
            &["octobre", "oct"],
            &["novembre", "nov"],
            &["decembre", "dec"],
        ],
        Language::English => [
            &["january", "jan"],
            &["february", "feb"],
            &["march"],
            &["april", "apr"],
            &["may"],
            &["june"],
            &["july"],
            &["august", "aug"],
            &["september", "sept", "sep"],
            &["october", "oct"],
            &["november", "nov"],
            &["december", "dec"],
        ],
    };
    names.iter().position(|n| n.contains(&word)).map(|i| i as u32 + 1)
}

/// Roman numeral up to 39, in capitals.
fn roman(token: &Token, text: &str) -> Option<i64> {
    let word = &text[token.span.clone()];
    // "XIXe" is one word.
    let letters: String = word.chars().take_while(|c| matches!(c, 'I' | 'V' | 'X')).collect();
    let rest = &word[letters.len()..];
    if letters.is_empty() || !matches!(rest, "" | "e" | "er" | "ème" | "eme" | "ᵉ" | "ᵉʳ") {
        return None;
    }
    let value = |c| match c {
        'I' => 1,
        'V' => 5,
        _ => 10,
    };
    let digits: Vec<i64> = letters.chars().map(value).collect();
    let total = (0..digits.len())
        .map(|i| {
            if digits.get(i + 1).is_some_and(|n| *n > digits[i]) {
                -digits[i]
            } else {
                digits[i]
            }
        })
        .sum();
    (1..=39).contains(&total).then_some(total)
}

const ORDINALS: [&str; 21] = [
    "first",
    "second",
    "third",
    "fourth",
    "fifth",
    "sixth",
    "seventh",
    "eighth",
    "ninth",
    "tenth",
    "eleventh",
    "twelfth",
    "thirteenth",
    "fourteenth",
    "fifteenth",
    "sixteenth",
    "seventeenth",
    "eighteenth",
    "nineteenth",
    "twentieth",
    "twenty",
];

/// A date read at some place, before the words around it are looked at.
struct Found {
    interval: Interval,
    precision: Precision,
    end: usize,
    /// A year standing alone, which may be any number.
    bare: bool,
    doubt: Option<Doubt>,
}

struct Reader<'a> {
    text: &'a str,
    tokens: Vec<Token>,
    language: Language,
}

impl Reader<'_> {
    fn word(&self, i: usize) -> &str {
        match self.tokens.get(i) {
            Some(t) if t.kind == Kind::Word => &t.folded,
            _ => "",
        }
    }

    fn mark(&self, i: usize) -> Option<char> {
        match self.tokens.get(i)?.kind {
            Kind::Mark(c) => Some(c),
            _ => None,
        }
    }

    fn number(&self, i: usize) -> Option<(i64, usize)> {
        match self.tokens.get(i)?.kind {
            Kind::Number(n, digits) => Some((n, digits)),
            _ => None,
        }
    }

    /// Whether two tokens touch each other.
    fn touches(&self, i: usize) -> bool {
        self.tokens
            .get(i + 1)
            .is_some_and(|next| self.tokens[i].span.end == next.span.start)
    }

    /// "av. J.-C.", "avant notre ère", "BCE", "AD", and where they end.
    fn era(&self, i: usize) -> Option<(Era, usize)> {
        // Letters and dots written after a word: `J.-C.`, `B.C.E.`
        let letters = |mut i: usize, wanted: &[&str]| -> Option<usize> {
            for w in wanted {
                if self.word(i) != *w {
                    return None;
                }
                i += 1;
                // The dots of an abbreviation, not the one that ends the sentence.
                let abbreviated = w.len() == 1 || matches!(*w, "av" | "ap" | "apr");
                while abbreviated && matches!(self.mark(i), Some('.' | '-' | '‑')) && self.touches(i - 1) {
                    i += 1;
                }
            }
            Some(i)
        };
        // Outside brackets a final dot may also end the sentence: it stays in the date.
        for (before, forms) in [
            (
                Era::Before,
                &[
                    &["av", "j", "c"][..],
                    &["avant", "j", "c"],
                    &["avant", "jesus", "christ"],
                    &["avant", "notre", "ere"],
                    &["avant", "l'", "ere", "chretienne"],
                    &["before", "christ"],
                    &["b", "c", "e"],
                    &["b", "c"],
                    &["bce"],
                    &["bc"],
                ][..],
            ),
            (
                Era::After,
                &[
                    &["ap", "j", "c"][..],
                    &["apr", "j", "c"],
                    &["apres", "j", "c"],
                    &["apres", "jesus", "christ"],
                    &["de", "notre", "ere"],
                    &["a", "d"],
                    &["ad"],
                    &["c", "e"],
                    &["ce"],
                ][..],
            ),
        ] {
            for form in forms {
                if let Some(end) = letters(i, form) {
                    // English letters must be capitals: "ad" and "ce" are ordinary words.
                    let short = form.iter().all(|w| w.len() <= 3) && self.language == Language::English;
                    let french_short = form.len() == 1 || form[0].len() == 1;
                    if (short || french_short) && !self.tokens[i].capital {
                        continue;
                    }
                    if self.language == Language::French
                        && matches!(form[..], ["ce"] | ["ad"] | ["a", "d"] | ["c", "e"])
                    {
                        continue;
                    }
                    return Some((before, end));
                }
            }
        }
        None
    }

    fn year(&self, i: usize) -> Option<(i64, usize)> {
        let (n, digits) = self.number(i)?;
        // Not a decimal number, a thousand separator, or a part of a code.
        let glued = |m: Option<char>, side: bool| {
            matches!(m, Some('.' | ','))
                && if side {
                    self.touches(i) && self.number(i + 2).is_some() && self.touches(i + 1)
                } else {
                    false
                }
        };
        ((3..=4).contains(&digits) && n >= 100 && !glued(self.mark(i + 1), true)).then_some((n, i + 1))
    }

    fn date(&self, i: usize) -> Option<Found> {
        self.numeric(i)
            .or_else(|| self.day_month(i))
            .or_else(|| self.month_year(i))
            .or_else(|| self.century(i))
            .or_else(|| self.decade(i))
            .or_else(|| self.ago(i))
            .or_else(|| self.lone_year(i))
    }

    fn civil(&self, year: i64, month: u32, day: Option<u32>, end: usize) -> Option<Found> {
        let (first, last) = match day {
            Some(d) if (1..=month_length(year, month)).contains(&d) => (d, d),
            Some(_) => return None,
            None => (1, month_length(year, month)),
        };
        Some(Found {
            interval: Interval {
                first: day_number(year, month, first),
                last: day_number(year, month, last),
            },
            precision: if day.is_some() {
                Precision::Day
            } else {
                Precision::Month
            },
            end,
            bare: false,
            doubt: None,
        })
    }

    /// `14/07/1789`, `1789-07-14`.
    fn numeric(&self, i: usize) -> Option<Found> {
        let (a, da) = self.number(i)?;
        let sign = self.mark(i + 1).filter(|c| matches!(c, '/' | '-' | '.'))?;
        let ((b, db), (c, dc)) = (self.number(i + 2)?, self.number(i + 4)?);
        if self.mark(i + 3) != Some(sign) || !(i..i + 4).all(|k| self.touches(k)) || db > 2 {
            return None;
        }
        let small = |n: i64| u32::try_from(n).ok();
        if da == 4 && dc == 2 {
            return self.civil(a, small(b).filter(|m| (1..=12).contains(m))?, small(c), i + 5);
        }
        if da > 2 || dc != 4 {
            return None;
        }
        let (a, b) = (small(a)?, small(b)?);
        let french = self.language == Language::French;
        match (a <= 12, b <= 12) {
            // Day first in French; in English both orders are used.
            (true, true) if !french && a != b => Some(Found {
                interval: years(c, c),
                precision: Precision::Day,
                end: i + 5,
                bare: false,
                doubt: Some(Doubt::DayOrMonth),
            }),
            (_, true) if b > 0 => self.civil(c, b, Some(a), i + 5),
            (true, false) if !french && a > 0 => self.civil(c, a, Some(b), i + 5),
            _ => None,
        }
    }

    fn day(&self, i: usize) -> Option<(u32, usize)> {
        let (n, digits) = self.number(i)?;
        let end = if self.touches(i) && matches!(self.word(i + 1), "er" | "st" | "nd" | "rd" | "th") {
            i + 2
        } else {
            i + 1
        };
        (digits <= 2 && (1..=31).contains(&n)).then_some((n as u32, end))
    }

    /// `14 juillet 1789`, `July 14, 1789`, `14 July`.
    fn day_month(&self, i: usize) -> Option<Found> {
        let (day, month, mut end) = if let Some((day, next)) = self.day(i) {
            let next = if self.word(next) == "of" { next + 1 } else { next };
            (day, month(self.word(next), self.language)?, next + 1)
        } else if self.language == Language::English {
            let m = month(self.word(i), self.language)?;
            let (day, next) = self.day(i + 1)?;
            // "May 10 people" is not a date, "May" being also a verb.
            if !self.tokens[i].capital {
                return None;
            }
            (day, m, next)
        } else {
            return None;
        };
        if self.mark(end) == Some('.') && self.touches(end - 1) && self.year(end + 1).is_some() {
            end += 1;
        }
        let comma = usize::from(self.mark(end) == Some(','));
        let year = self
            .year(end + comma)
            .filter(|(n, _)| comma == 0 || (1000..=2100).contains(n));
        match year {
            Some((year, next)) => {
                let (era, next) = self.era(next).map_or((None, next), |(e, n)| (Some(e), n));
                self.civil(in_era(year, era), month, Some(day), next)
            }
            None => Some(Found {
                interval: years(0, 0),
                precision: Precision::Day,
                end,
                bare: false,
                doubt: Some(Doubt::NoYear),
            }),
        }
    }

    /// `juillet 1789`, `July 1789`, `July of 1789`.
    fn month_year(&self, i: usize) -> Option<Found> {
        let m = month(self.word(i), self.language)?;
        let mut next = i + 1;
        if self.word(next) == "of" || self.mark(next) == Some(',') {
            next += 1;
        }
        let (year, end) = self.year(next)?;
        let (era, end) = self.era(end).map_or((None, end), |(e, n)| (Some(e), n));
        self.civil(in_era(year, era), m, None, end)
    }

    fn century_number(&self, i: usize) -> Option<(i64, usize)> {
        let token = self.tokens.get(i)?;
        if let Kind::Number(n, digits) = token.kind {
            let mark = matches!(self.word(i + 1), "e" | "er" | "eme" | "st" | "nd" | "rd" | "th") && self.touches(i);
            return (digits <= 2 && (1..=39).contains(&n) && mark).then_some((n, i + 2));
        }
        if self.language == Language::French {
            let n = roman(token, self.text)?;
            // The mark may be a separate word after a change of font: "XIX e siècle".
            let apart = matches!(self.word(i + 1), "e" | "er" | "eme");
            return Some((n, i + 1 + usize::from(apart)));
        }
        let place = ORDINALS.iter().position(|o| *o == self.word(i))?;
        if place == 20 {
            // "twenty-first"
            let dash = matches!(self.mark(i + 1), Some('-' | '‑'));
            return (dash && self.word(i + 2) == "first").then_some((21, i + 3));
        }
        Some((place as i64 + 1, i + 1))
    }

    /// `XVIIIe siècle`, `18th century`, `XVIe et XVIIe siècles`, `third century BC`.
    fn century(&self, i: usize) -> Option<Found> {
        let (first, mut end) = self.century_number(i)?;
        let mut last = first;
        let link = matches!(self.word(end), "et" | "and" | "au" | "to" | "ou" | "or")
            || matches!(self.mark(end), Some('-' | '–' | '‑'));
        if link {
            // "the late nineteenth and early twentieth centuries", "au XVIe et au XVIIe siècle"
            let mut at = end + 1;
            while matches!(
                self.word(at),
                "the" | "early" | "late" | "mid" | "au" | "le" | "du" | "debut" | "fin"
            ) {
                at += 1;
            }
            if let Some((n, next)) = self.century_number(at).filter(|(n, _)| *n >= first) {
                (last, end) = (n, next);
            }
        }
        if matches!(self.mark(end), Some('-' | '‑')) {
            end += 1;
        }
        if !matches!(self.word(end), "siecle" | "siecles" | "century" | "centuries") {
            return None;
        }
        let (era, end) = self.era(end + 1).map_or((None, end + 1), |(e, n)| (Some(e), n));
        let span = |c: i64| match era {
            Some(Era::Before) => years(1 - c * 100, -(c - 1) * 100),
            _ => years((c - 1) * 100 + 1, c * 100),
        };
        Some(Found {
            interval: span(first).join(span(last)),
            precision: Precision::Century,
            end,
            bare: false,
            doubt: None,
        })
    }

    /// `années 1960`, `1960s`.
    fn decade(&self, i: usize) -> Option<Found> {
        let (at, end) = if matches!(self.word(i), "annees") {
            (i + 1, i + 2)
        } else if self.number(i).is_some() && self.touches(i) && self.word(i + 1) == "s" {
            (i, i + 2)
        } else {
            return None;
        };
        let (n, digits) = self.number(at)?;
        if digits != 4 || n % 10 != 0 || !(1000..=2100).contains(&n) {
            return None;
        }
        Some(Found {
            interval: years(n, n + 9),
            precision: Precision::Decade,
            end,
            bare: false,
            doubt: None,
        })
    }

    /// `il y a 66 millions d'années`, `66 million years ago`.
    fn ago(&self, i: usize) -> Option<Found> {
        let french = self.language == Language::French;
        let mut at = i;
        if french {
            if !(self.word(i) == "il" && self.word(i + 1) == "y" && self.word(i + 2) == "a") {
                return None;
            }
            at += 3;
            if matches!(self.word(at), "environ" | "pres" | "plus") {
                at += 1 + usize::from(matches!(self.word(at + 1), "de" | "d'"));
            }
        }
        // Whole and decimal part, then thousands written apart.
        let (mut n, _) = self.number(at)?;
        let mut tenths = 0;
        let mut next = at + 1;
        if matches!(self.mark(next), Some(',' | '.')) && self.touches(at) {
            let (d, digits) = self.number(next + 1)?;
            match digits {
                1 => tenths = d,
                3 => n = n.checked_mul(1000)?.checked_add(d)?,
                _ => return None,
            }
            next += 2;
        }
        while let Some((d, 3)) = self.number(next) {
            n = n.checked_mul(1000)?.checked_add(d)?;
            next += 1;
        }
        let scale = match self.word(next) {
            "mille" | "thousand" => 1_000,
            "million" | "millions" => 1_000_000,
            "milliard" | "milliards" | "billion" | "billions" => 1_000_000_000,
            _ => 1,
        };
        next += usize::from(scale > 1);
        next += usize::from(matches!(self.word(next), "d'" | "de"));
        if !matches!(self.word(next), "ans" | "annees" | "years") {
            return None;
        }
        next += 1;
        if !french {
            if self.word(next) != "ago" {
                return None;
            }
            next += 1;
        }
        // Counted in thousands at least: the year of the course itself does not matter.
        let total = n.checked_mul(scale)?.checked_add(tenths * scale / 10)?;
        if !(5_000..=20_000_000_000).contains(&total) {
            return None;
        }
        // Rounded numbers: half a unit of the last digit written.
        let mut unit = if tenths > 0 { scale / 10 } else { scale };
        while unit < total && total % (unit * 10) == 0 && scale == 1 {
            unit *= 10;
        }
        let middle = 2000 - total;
        Some(Found {
            interval: years(middle - unit / 2, middle + unit / 2),
            precision: Precision::Age,
            end: next,
            bare: false,
            doubt: None,
        })
    }

    fn lone_year(&self, i: usize) -> Option<Found> {
        // `an 800`, `AD 476`.
        let (named, at) = match self.word(i) {
            "an" if self.language == Language::French => (true, i + 1),
            "ad" if self.tokens[i].capital => (true, i + 1),
            _ => (false, i),
        };
        let (n, digits) = self.number(at)?;
        let era = self.era(at + 1);
        if era.is_none() && !named {
            let (year, end) = self.year(at)?;
            return (digits == 4 && (1000..=2100).contains(&year) || digits == 3).then(|| Found {
                interval: years(year, year),
                precision: Precision::Year,
                end,
                bare: true,
                doubt: None,
            });
        }
        if digits > 5 || n == 0 || (named && era.is_none() && n > 2100) {
            return None;
        }
        let end = era.map_or(at + 1, |(_, e)| e);
        let year = in_era(n, era.map(|e| e.0));
        Some(Found {
            interval: years(year, year),
            precision: Precision::Year,
            end,
            bare: false,
            doubt: None,
        })
    }

    /// Whether a number standing alone is a year here, and not a quantity.
    fn is_year(&self, start: usize, end: usize) -> bool {
        let before = if start == 0 { "" } else { self.word(start - 1) };
        let previous = start.checked_sub(1).and_then(|i| self.mark(i));
        let next = self.tokens.get(end);
        // What follows a quantity is counted: "1500 hommes", "in 1500 cities", "1500 m".
        let counted = next.is_some_and(|t| match t.kind {
            Kind::Word => t.is_counted(),
            Kind::Mark(c) => matches!(c, '%' | '°' | '€' | '$' | '£' | '×' | '+' | '=' | '/'),
            Kind::Number(..) => true,
        });
        if counted || matches!(previous, Some('$' | '€' | '£' | '#' | '=' | '+' | '×' | '/')) {
            return false;
        }
        let (n, digits) = self.number(start).unwrap_or((0, 0));
        let ends = next.is_none_or(|t| matches!(t.kind, Kind::Mark(_)) || SMALL_WORDS.contains(&t.folded.as_str()));
        if digits == 3 {
            // "en 800, Charlemagne": nothing else than "in" is trusted for such a number.
            return matches!(before, "en" | "in")
                && next.is_none_or(|t| matches!(t.kind, Kind::Mark(',' | '.' | ';' | ')')));
        }
        if self.names_something(start, end) {
            return true;
        }
        // "the Compromise of 1850 brought…", "la crise de 1929 éclate"
        if matches!(before, "of" | "de") && digits == 4 && (1400..=2100).contains(&n) && start > 1 {
            return true;
        }
        match before {
            "en" | "in" | "annee" | "year" | "since" | "depuis" | "des" | "during" => true,
            _ if n > 2100 => false,
            "de" | "from" | "to" | "a" | "au" | "vers" | "environ" | "autour" | "around" | "about" | "circa" | "ca"
            | "by" | "of" | "avant" | "apres" | "before" | "after" | "until" | "till" | "entre" | "between" | "et"
            | "and" | "as" | "jusqu'en" | "early" | "late" | "mid" | "debut" | "fin" | "printemps" | "ete"
            | "automne" | "hiver" | "spring" | "summer" | "autumn" | "fall" | "winter" | "dated" | "date" | "circ" => {
                ends
            }
            "" => match previous {
                // "(1789)", but not "(Dupont, 1789)", which cites a book.
                Some('(' | '[') => matches!(self.mark(end), Some(')' | ']' | ',' | ';' | '-' | '–' | '—' | ':')),
                Some('-' | '–' | '—') => ends,
                Some('.') => start >= 2 && self.word(start - 2) == "c",
                // At the start of a line: "1789 : prise de la Bastille".
                _ if self.leads(start) => {
                    let marked = matches!(self.mark(end), Some(':' | '–' | '—' | '-' | ','));
                    marked || next.is_some_and(|t| t.kind == Kind::Word)
                }
                _ => false,
            },
            _ => false,
        }
    }

    /// "the 1916 Easter Rising", "this 1776 engraving": a year used as an adjective.
    fn names_something(&self, start: usize, end: usize) -> bool {
        const BEFORE: &[&str] = &["the", "this", "a", "an", "his", "her", "its", "their", "s", "that"];
        let year = matches!(self.number(start), Some((n, 4)) if (1400..=2100).contains(&n));
        let noun = self
            .tokens
            .get(end)
            .is_some_and(|t| t.kind == Kind::Word && !SMALL_WORDS.contains(&t.folded.as_str()));
        self.language == Language::English && year && noun && start > 0 && BEFORE.contains(&self.word(start - 1))
    }

    /// Whether nothing but list marks comes before.
    fn leads(&self, i: usize) -> bool {
        self.tokens[..i].iter().all(|t| {
            matches!(
                t.kind,
                Kind::Mark('•' | '-' | '–' | '—' | '*' | '▪' | '●' | '◦' | '‣' | '·' | '→')
            )
        })
    }
}

/// Words that never name what a number counts.
const SMALL_WORDS: &[&str] = &[
    "le",
    "la",
    "les",
    "l'",
    "un",
    "une",
    "des",
    "du",
    "de",
    "d'",
    "qui",
    "que",
    "qu'",
    "ou",
    "et",
    "a",
    "au",
    "aux",
    "par",
    "pour",
    "dans",
    "sur",
    "sous",
    "avec",
    "sans",
    "est",
    "sont",
    "fut",
    "etait",
    "s'",
    "se",
    "n'",
    "ne",
    "il",
    "ils",
    "elle",
    "elles",
    "on",
    "mais",
    "car",
    "puis",
    "quand",
    "lorsque",
    "lorsqu'",
    "alors",
    "apres",
    "avant",
    "jusqu'a",
    "jusqu'en",
    "ce",
    "c'",
    "cette",
    "ces",
    "son",
    "sa",
    "ses",
    "leur",
    "leurs",
    "nous",
    "vous",
    "je",
    "y",
    "en",
    "comme",
    "contre",
    "entre",
    "chez",
    "dont",
    "deux",
    "trois",
    "the",
    "an",
    "and",
    "or",
    "to",
    "by",
    "when",
    "while",
    "was",
    "is",
    "were",
    "with",
    "on",
    "at",
    "he",
    "she",
    "it",
    "they",
    "his",
    "her",
    "its",
    "their",
    "this",
    "these",
    "but",
    "for",
    "from",
    "of",
    "in",
    "as",
    "that",
    "which",
    "who",
    "through",
    "until",
    "after",
    "before",
    "there",
    "then",
    "had",
    "has",
    "we",
    "several",
    "some",
    "tous",
    "toutes",
    "plusieurs",
    "dits",
    "us",
    "across",
    "les",
    "vers",
    "is",
    "against",
    "both",
    "two",
    "three",
    "because",
    "under",
    "over",
    "into",
];

/// Verbs that end like a plural: "This map of the city in 1860 shows…".
const VERBS: &[&str] = &[
    "shows",
    "marks",
    "gives",
    "does",
    "goes",
    "comes",
    "makes",
    "takes",
    "sees",
    "leads",
    "begins",
    "ends",
    "becomes",
    "remains",
    "reveals",
    "depicts",
    "illustrates",
    "includes",
    "sets",
    "brings",
    "states",
    "says",
    "tells",
    "opens",
    "meets",
    "wins",
    "loses",
    "falls",
    "rises",
];

/// Units and other words counted by a number, without a plural ending.
const UNITS: &[&str] = &[
    "m",
    "km",
    "cm",
    "mm",
    "kg",
    "g",
    "mg",
    "t",
    "l",
    "ml",
    "cl",
    "h",
    "min",
    "ha",
    "w",
    "kw",
    "mw",
    "v",
    "a",
    "hz",
    "khz",
    "mhz",
    "k",
    "euros",
    "euro",
    "franc",
    "dollar",
    "ariary",
    "mots",
    "dollars",
    "francs",
    "livres",
    "fr",
    "calories",
    "kcal",
    "cal",
    "watts",
    "volts",
    "personnes",
    "people",
    "habitants",
    "hommes",
    "men",
    "women",
    "children",
    "pages",
    "feet",
    "ft",
    "miles",
    "pounds",
    "percent",
    "million",
    "millions",
    "milliards",
    "billion",
    "fois",
    "times",
    "bits",
    "octets",
    "bytes",
    "tonnes",
    "tons",
    "metre",
    "meter",
    "metres",
    "meters",
    "acres",
    "km²",
    "m²",
];

/// Dates of a sentence, in the order of the text.
pub fn dates(text: &str, language: Language) -> Vec<Mention> {
    let r = Reader {
        text,
        tokens: tokens(text),
        language,
    };
    let mut out = Vec::new();
    let mut i = 0;
    while i < r.tokens.len() {
        match r.mention(i) {
            Some((mention, end)) => {
                out.push(mention);
                i = end;
            }
            None => i += 1,
        }
    }
    out
}

impl Reader<'_> {
    /// A date starting exactly at `i`, with the end of a period and the words around.
    fn mention(&self, i: usize) -> Option<(Mention, usize)> {
        if let Some(found) = self.relative(i) {
            return Some(found);
        }
        // "du 5 au 9 juillet 1789", "5-9 July 1789"
        if let Some(found) = self.days_of_a_month(i) {
            return Some(self.finish(i, found.0, None, found.1, Precision::Day, None));
        }
        if let Some((interval, end)) = self.months_of_a_year(i) {
            return Some(self.finish(i, interval, None, end, Precision::Month, None));
        }
        if let Some((from, to, end)) = self.shared_era(i) {
            return Some(self.finish(i, from, Some(to), end, Precision::Year, None));
        }
        let first = self.date(i)?;
        let word = |back: usize| i.checked_sub(back).map_or("", |k| self.word(k));
        let mark = |back: usize| i.checked_sub(back).and_then(|k| self.mark(k));
        let next = first.end;
        let dash = matches!(self.mark(next), Some('-' | '–' | '—' | '‑'));
        let between = matches!(word(1), "entre" | "between") && matches!(self.word(next), "et" | "and");
        let link = dash
            || between
            || matches!(self.word(next), "a" | "au" | "to" | "until" | "till")
            || (self.word(next) == "jusqu'" || self.word(next) == "jusqu");
        // The second end of a period.
        let mut second = None;
        if link && first.doubt.is_none() {
            let mut at = next + 1;
            while matches!(self.word(at), "au" | "en" | "a" | "le" | "la" | "l'" | "the" | "'")
                || self.mark(at) == Some('\'')
            {
                at += 1;
            }
            if let Some(s) = self.date(at).filter(|s| s.doubt.is_none()) {
                let named_before = matches!(word(1), "de" | "du" | "des" | "from" | "between" | "entre")
                    || mark(1) == Some('(')
                    || !first.bare;
                if (dash || named_before) && first.interval.is_before(s.interval) {
                    second = Some(s);
                }
            }
            // "1914-18"
            if let (None, true, true, Some((n, 2)), Some((y, 4))) =
                (&second, dash, first.bare, self.number(at), self.number(i))
            {
                let year = y / 100 * 100 + n;
                if self.touches(next - 1) && self.touches(next) && year > y {
                    second = Some(Found {
                        interval: years(year, year),
                        precision: Precision::Year,
                        end: at + 1,
                        bare: true,
                        doubt: None,
                    });
                }
            }
        }
        let known = first.doubt.is_some() || !first.bare;
        if !known && !self.is_year(i, first.end) {
            let period = second.as_ref().is_some_and(|s| {
                let long = matches!(self.number(i), Some((n, 4)) if (1000..=2100).contains(&n));
                let named = matches!(
                    word(1),
                    "de" | "du" | "des" | "from" | "between" | "entre" | "en" | "in"
                ) || mark(1) == Some('(')
                    || self.leads(i);
                long && (named || !self.is_quantity(s.end))
            });
            if !period {
                return None;
            }
        }
        if let Some(s) = &second {
            if s.bare && self.is_quantity(s.end) {
                return None;
            }
        }
        let end = second.as_ref().map_or(first.end, |s| s.end);
        let precision = second
            .as_ref()
            .map_or(first.precision, |s| s.precision.max(first.precision));
        let limits = second.map(|s| s.interval);
        // "between 2000 and 2200" where the second number is no year: neither is the first.
        if between && limits.is_none() {
            return None;
        }
        if between {
            // Somewhere between the two: a moment known within them.
            if let Some(last) = limits {
                return Some(self.finish(i, first.interval.join(last), None, end, precision, None));
            }
        }
        Some(self.finish(i, first.interval, limits, end, precision, first.doubt))
    }

    fn is_quantity(&self, end: usize) -> bool {
        self.tokens.get(end).is_some_and(|t| match t.kind {
            Kind::Word => t.is_counted(),
            Kind::Mark(c) => matches!(c, '%' | '°' | '€' | '$' | '£'),
            Kind::Number(..) => false,
        })
    }

    fn days_of_a_month(&self, i: usize) -> Option<(Interval, usize)> {
        if let (Language::English, Some(m)) = (self.language, month(self.word(i), self.language)) {
            // "February 21 to 28, 1972"
            let (from, next) = self.day(i + 1).filter(|_| self.tokens[i].capital)?;
            let link = self.word(next) == "to" || matches!(self.mark(next), Some('-' | '–'));
            let (to, next) = self.day(next + 1).filter(|(to, _)| link && *to > from)?;
            let (year, end) = self.year(next + usize::from(self.mark(next) == Some(',')))?;
            let (first, last) = (
                self.civil(year, m, Some(from), end)?,
                self.civil(year, m, Some(to), end)?,
            );
            return Some((first.interval.join(last.interval), end));
        }
        let (from, next) = self.day(i)?;
        let link = matches!(self.word(next), "au" | "to") || matches!(self.mark(next), Some('-' | '–'));
        let (to, _) = self.day(next + 1).filter(|_| link)?;
        let last = self.day_month(next + 1).filter(|f| f.doubt.is_none())?;
        let length = i64::from(to) - i64::from(from);
        (length > 0).then_some((
            Interval {
                first: last.interval.first - length,
                last: last.interval.last,
            },
            last.end,
        ))
    }

    /// "25–220 CE", "de 264 à 146 av. J.-C.": the era is written once for both years.
    fn shared_era(&self, i: usize) -> Option<(Interval, Interval, usize)> {
        let (a, _) = self.number(i)?;
        let link = matches!(self.word(i + 1), "a" | "to") || matches!(self.mark(i + 1), Some('-' | '–' | '—'));
        let (b, _) = self.number(i + 2).filter(|_| link)?;
        let (era, end) = self.era(i + 3)?;
        let (from, to) = (in_era(a, Some(era)), in_era(b, Some(era)));
        (a > 0 && b > 0 && from < to).then(|| (years(from, from), years(to, to), end))
    }

    /// "en septembre et octobre 1774", "May to July 1940".
    fn months_of_a_year(&self, i: usize) -> Option<(Interval, usize)> {
        let from = month(self.word(i), self.language)?;
        let link = matches!(self.word(i + 1), "et" | "a" | "and" | "to") || matches!(self.mark(i + 1), Some('-' | '–'));
        let to = month(self.word(i + 2), self.language).filter(|_| link)?;
        let last = self.month_year(i + 2)?;
        let year = year_of(last.interval.first);
        (from < to).then(|| {
            let first = day_number(year, from, 1);
            (Interval { first, ..last.interval }, last.end)
        })
    }

    /// "deux ans plus tard", "the following year".
    fn relative(&self, i: usize) -> Option<(Mention, usize)> {
        const COUNTS: &[&str] = &[
            "un",
            "une",
            "deux",
            "trois",
            "quatre",
            "cinq",
            "six",
            "sept",
            "huit",
            "neuf",
            "dix",
            "quelques",
            "plusieurs",
            "one",
            "two",
            "a",
            "three",
            "four",
            "five",
            "seven",
            "eight",
            "nine",
            "ten",
            "few",
            "several",
        ];
        const UNITS_OF_TIME: &[&str] = &[
            "an",
            "ans",
            "annee",
            "annees",
            "mois",
            "jour",
            "jours",
            "semaine",
            "semaines",
            "siecle",
            "siecles",
            "year",
            "years",
            "month",
            "months",
            "day",
            "days",
            "week",
            "weeks",
            "century",
            "centuries",
            "decade",
            "decades",
        ];
        let count = self.number(i).is_some() || COUNTS.contains(&self.word(i));
        let end = if count && UNITS_OF_TIME.contains(&self.word(i + 1)) {
            match (self.word(i + 2), self.word(i + 3)) {
                ("plus", "tard" | "tot") => i + 4,
                ("later" | "earlier", _) => i + 3,
                _ => return None,
            }
        } else {
            match (self.word(i), self.word(i + 1), self.word(i + 2)) {
                ("l'", "annee", "suivante")
                | ("le", "lendemain", _)
                | ("the", "following" | "next", "year" | "month" | "day") => {
                    i + if self.word(i + 1) == "lendemain" { 2 } else { 3 }
                }
                ("la", "meme", "annee") | ("the", "same", "year") => i + 3,
                _ => return None,
            }
        };
        let nowhere = Interval { first: 0, last: 0 };
        Some(self.finish(i, nowhere, None, end, Precision::Year, Some(Doubt::Relative)))
    }

    /// Adds the words that belong to the date and what they change.
    fn finish(
        &self,
        start: usize,
        first: Interval,
        last: Option<Interval>,
        end: usize,
        precision: Precision,
        doubt: Option<Doubt>,
    ) -> (Mention, usize) {
        const YEAR: i64 = 365;
        let mut begin = start;
        let mut circa = false;
        let mut limit = false;
        // The words before "1916" in "the 1916 Easter Rising" belong to the event.
        let adjective = precision == Precision::Year && last.is_none() && self.names_something(start, end);
        while begin > 0 && !adjective {
            let w = self.word(begin - 1);
            // "elle entre dès 1940": only next to the date is it a preposition.
            if matches!(w, "entre" | "between") && begin != start {
                break;
            }
            match w {
                "vers" | "environ" | "circa" | "ca" | "around" | "about" | "autour" => circa = true,
                "avant" | "before" | "apres" | "after" | "until" | "till" | "jusqu" | "jusqu'" => limit = true,
                // "commander since 1775, he used the cannons" does not date the event.
                "depuis" | "since" => limit |= begin > 1,
                "en" | "le" | "la" | "l'" | "les" | "au" | "aux" | "du" | "des" | "de" | "d'" | "in" | "on" | "the"
                | "from" | "entre" | "between" | "by" | "during" | "annee" | "annees" | "year" | "years" | "siecle"
                | "debut" | "fin" | "milieu" | "early" | "late" | "mid" | "end" | "beginning" | "middle"
                | "printemps" | "ete" | "automne" | "hiver" | "spring" | "summer" | "autumn" | "winter" | "courant"
                | "cours" | "partir" | "a" | "of" | "at" | "lundi" | "mardi" | "mercredi" | "jeudi" | "vendredi"
                | "samedi" | "dimanche" | "monday" | "tuesday" | "wednesday" | "thursday" | "friday" | "saturday"
                | "sunday" => {}
                "" => {
                    // "c. 1450", "mid-1960s", "jusqu'en", and "Monday, 14 July"
                    let m = self.mark(begin - 1);
                    if m == Some('.') && begin >= 2 && matches!(self.word(begin - 2), "c" | "ca" | "env") {
                        circa = true;
                        begin -= 2;
                        continue;
                    }
                    if m == Some('-') && begin >= 2 && self.word(begin - 2) == "mid" {
                        begin -= 1;
                        continue;
                    }
                    break;
                }
                _ => break,
            }
            begin -= 1;
        }
        // "de", "à", "of" alone belong to the sentence: "la crise de 1929" stays readable
        // with the date only, "la crise".
        let mut close = end;
        let aside =
            begin > 0 && matches!(self.mark(begin - 1), Some('(' | '[')) && matches!(self.mark(end), Some(')' | ']'));
        if aside {
            begin -= 1;
            close += 1;
        }
        let when = match (doubt, limit, last) {
            (Some(d), ..) => When::Open(d),
            (None, true, _) => When::Open(Doubt::Limit),
            (None, false, Some(l)) => When::Period(first, l),
            (None, false, None) => {
                // "around 1450" leaves a margin: ten years, or ten percent of an age.
                let margin = match precision {
                    _ if !circa => 0,
                    Precision::Age => (first.last - first.first).max(YEAR),
                    Precision::Century => 50 * YEAR,
                    _ => 10 * YEAR,
                };
                When::Moment(first.widened(margin))
            }
        };
        let span = self.tokens[begin].span.start..self.tokens[close - 1].span.end;
        (
            Mention {
                span,
                when,
                precision,
                aside,
                adjective,
            },
            close.max(end),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str, language: Language) -> Vec<(String, String)> {
        dates(text, language)
            .into_iter()
            .map(|m| {
                let y = |i: Interval| {
                    let (a, b) = (year_of(i.first), year_of(i.last));
                    if a == b {
                        a.to_string()
                    } else {
                        format!("{a}..{b}")
                    }
                };
                let when = match m.when {
                    When::Moment(i) => y(i),
                    When::Period(a, b) => format!("{} → {}", y(a), y(b)),
                    When::Open(d) => format!("{d:?}"),
                };
                (text[m.span].to_string(), when)
            })
            .collect()
    }

    fn check(language: Language, cases: &[(&str, &[(&str, &str)])]) {
        let wrong: Vec<String> = cases
            .iter()
            .filter_map(|(text, wanted)| {
                let found = read(text, language);
                let same = found
                    .iter()
                    .map(|(a, b)| (a.as_str(), b.as_str()))
                    .eq(wanted.iter().copied());
                (!same).then(|| format!("{text}\n   found {found:?}\n  wanted {wanted:?}"))
            })
            .collect();
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }

    #[test]
    fn days_are_numbered_like_a_calendar() {
        assert_eq!(day_number(0, 1, 1), 0);
        assert_eq!(day_number(1, 1, 1), 366);
        // 14 July 1789 was a Tuesday, 1 January 2000 a Saturday: 76 871 days apart.
        assert_eq!(day_number(2000, 1, 1) - day_number(1789, 7, 14), 76_871);
        for year in [-66_000_000, -753, -1, 0, 1, 4, 100, 400, 1582, 1789, 2000, 2100] {
            let (first, last) = (day_number(year, 1, 1), day_number(year, 12, 31));
            assert_eq!((year_of(first), year_of(last)), (year, year));
            assert_eq!(last + 1, day_number(year + 1, 1, 1));
            let sum: u32 = (1..=12).map(|m| month_length(year, m)).sum();
            assert_eq!(last - first + 1, i64::from(sum));
        }
    }

    #[test]
    fn french_dates() {
        check(
            Language::French,
            &[
                ("La crise de 1929 éclate à New York.", &[("de 1929", "1929")]),
                ("1961 construction du mur de Berlin", &[("1961", "1961")]),
                (
                    "La Bastille est prise le 14 juillet 1789.",
                    &[("le 14 juillet 1789", "1789")],
                ),
                (
                    "Le 1er janvier 1804, Haïti est indépendant.",
                    &[("Le 1er janvier 1804", "1804")],
                ),
                ("En juillet 1789, la crise éclate.", &[("En juillet 1789", "1789")]),
                ("En 1789, la monarchie est contestée.", &[("En 1789", "1789")]),
                ("La guerre dure de 1914 à 1918.", &[("de 1914 à 1918", "1914 → 1918")]),
                (
                    "La Première Guerre mondiale (1914-1918) ravage l'Europe.",
                    &[("(1914-1918)", "1914 → 1918")],
                ),
                ("La guerre de 1914-18 fut longue.", &[("de 1914-18", "1914 → 1918")]),
                (
                    "Le traité est signé entre 1648 et 1650.",
                    &[("entre 1648 et 1650", "1648..1650")],
                ),
                (
                    "Alésia tombe en 52 av. J.-C. après un siège.",
                    &[("en 52 av. J.-C.", "-51")],
                ),
                (
                    "Rome est fondée en 753 avant notre ère.",
                    &[("en 753 avant notre ère", "-752")],
                ),
                (
                    "Au XVIIIe siècle, les Lumières se diffusent.",
                    &[("Au XVIIIe siècle", "1701..1800")],
                ),
                (
                    "Aux XVIe et XVIIe siècles, le commerce croît.",
                    &[("Aux XVIe et XVIIe siècles", "1501..1700")],
                ),
                (
                    "Au Ve siècle av. J.-C., Athènes domine.",
                    &[("Au Ve siècle av. J.-C.", "-499..-400")],
                ),
                (
                    "Dans les années 1960, la natalité baisse.",
                    &[("les années 1960", "1960..1969")],
                ),
                (
                    "Gutenberg met au point l'imprimerie vers 1450.",
                    &[("vers 1450", "1440..1460")],
                ),
                (
                    "Il y a 66 millions d'années, les dinosaures disparaissent.",
                    &[("Il y a 66 millions d'années", "-66498000..-65498000")],
                ),
                (
                    "Le siège dure du 5 au 9 juillet 1789.",
                    &[("du 5 au 9 juillet 1789", "1789")],
                ),
                (
                    "Au XVIe et au XVIIe siècle, les rois règnent.",
                    &[("Au XVIe et au XVIIe siècle", "1501..1700")],
                ),
                (
                    "Les guerres puniques durent de 264 à 146 av. J.-C.",
                    &[("de 264 à 146 av. J.-C.", "-263 → -145")],
                ),
                (
                    "Ethnologue, elle entre dès 1940 dans le réseau.",
                    &[("dès 1940", "1940")],
                ),
                ("1789 : prise de la Bastille", &[("1789", "1789")]),
                ("Le contrat est signé le 14/07/1789.", &[("le 14/07/1789", "1789")]),
                ("En 800, Charlemagne est couronné empereur.", &[("En 800", "800")]),
                (
                    "Depuis 1958, la France vit sous la Ve République.",
                    &[("Depuis 1958", "1958")],
                ),
            ],
        );
    }

    #[test]
    fn english_dates() {
        check(
            Language::English,
            &[
                ("The Compromise of 1850 brought relief.", &[("of 1850", "1850")]),
                ("The 1916 Easter Rising was crushed.", &[("1916", "1916")]),
                ("This map of the city in 1860 shows its plan.", &[("in 1860", "1860")]),
                (
                    "From February 21 to 28, 1972, Nixon visited China.",
                    &[("From February 21 to 28, 1972", "1972")],
                ),
                (
                    "In September and October 1774, the Congress met.",
                    &[("In September and October 1774", "1774")],
                ),
                (
                    "The general, commander since June 1775, used the cannons.",
                    &[("since June 1775", "Limit")],
                ),
                (
                    "The Eastern Han dynasty (25–220 CE) followed.",
                    &[("(25–220 CE)", "25 → 220")],
                ),
                (
                    "In the late nineteenth and early twentieth centuries, cities grew.",
                    &[("In the late nineteenth and early twentieth centuries", "1801..2000")],
                ),
                ("Find the customers with numbers between 2000 and 2200.", &[]),
                (
                    "On 14 July 1789, Parisians stormed the Bastille.",
                    &[("On 14 July 1789", "1789")],
                ),
                (
                    "On July 4, 1776, Congress adopted the Declaration.",
                    &[("On July 4, 1776", "1776")],
                ),
                ("In August 1789, the Assembly met.", &[("In August 1789", "1789")]),
                ("In 1492 Columbus reached the Americas.", &[("In 1492", "1492")]),
                (
                    "The war lasted from 1914 to 1918.",
                    &[("from 1914 to 1918", "1914 → 1918")],
                ),
                (
                    "It was built between 1889 and 1892.",
                    &[("between 1889 and 1892", "1889..1892")],
                ),
                ("Caesar was killed in 44 BCE in Rome.", &[("in 44 BCE", "-43")]),
                ("The empire fell in AD 476.", &[("in AD 476", "476")]),
                (
                    "In the eighteenth century, trade grew.",
                    &[("In the eighteenth century", "1701..1800")],
                ),
                (
                    "By the late 19th century, factories were common.",
                    &[("By the late 19th century", "1801..1900")],
                ),
                ("In the 1960s, protests spread.", &[("In the 1960s", "1960..1969")]),
                (
                    "Dinosaurs died out 66 million years ago.",
                    &[("66 million years ago", "-66498000..-65498000")],
                ),
                (
                    "Writing appeared around 3200 BC.",
                    &[("around 3200 BC", "-3209..-3189")],
                ),
                (
                    "The treaty was signed on 03/04/1789.",
                    &[("on 03/04/1789", "DayOrMonth")],
                ),
                ("The treaty was signed on 03/24/1789.", &[("on 03/24/1789", "1789")]),
            ],
        );
    }

    #[test]
    fn what_the_text_leaves_open_stays_open() {
        check(
            Language::French,
            &[
                ("Le 14 juillet, la foule se rassemble.", &[("Le 14 juillet", "NoYear")]),
                (
                    "Avant 1789, la société est divisée en ordres.",
                    &[("Avant 1789", "Limit")],
                ),
                (
                    "Deux ans plus tard, la République est proclamée.",
                    &[("Deux ans plus tard", "Relative")],
                ),
                (
                    "L'année suivante, le roi s'enfuit.",
                    &[("L'année suivante", "Relative")],
                ),
            ],
        );
        check(
            Language::English,
            &[
                ("On July 14, the crowd gathered.", &[("On July 14", "NoYear")]),
                ("After 1945, Europe was divided.", &[("After 1945", "Limit")]),
                ("Two years later, the king fled.", &[("Two years later", "Relative")]),
            ],
        );
    }

    #[test]
    fn numbers_that_are_not_dates() {
        for text in [
            "L'armée compte 1500 hommes.",
            "Une ville de 1800 habitants.",
            "La route mesure 1200 m.",
            "Le résultat est 1789.",
            "On ajoute 1500 g de farine en 2000 tours.",
            "Le produit coûte 1999 €.",
            "Voir page 1450 du manuel.",
            "Ce modèle (Dupont, 2004) est discuté.",
            "La fréquence passe de 1000 à 2000 Hz.",
            "Le nombre 3,1415 est approché.",
            "Il peut mai 5 fois.",
            "La norme ISO 9001 est appliquée.",
            "En 1500 mots, résumez le texte.",
            "Le port 8080 est ouvert.",
            "Un loyer de 1500 ariary suffit.",
        ] {
            assert_eq!(read(text, Language::French), [], "{text}");
        }
        for text in [
            "The army had 1500 men.",
            "In 1500 cities, schools opened.",
            "It costs $1999 today.",
            "You may 5 times try.",
            "The value rose from 1000 to 2000 volts.",
            "See figure 1200 for details.",
            "He walked 1800 miles.",
            "He won the 1500 metre race.",
            "The 1500 men left.",
            "The model (Smith, 2004) is discussed.",
        ] {
            assert_eq!(read(text, Language::English), [], "{text}");
        }
    }
}
