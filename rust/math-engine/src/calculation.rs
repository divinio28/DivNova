//! Calculations written in a document: read, worked out step by step, and checked.

use crate::exercise::{Mistake, Step};
use crate::expr::{bin, pow, Expr, Op};
use crate::number::Ratio;
use text_engine::Language;

/// A calculation read in a text.
#[derive(Debug, Clone, PartialEq)]
pub struct Calculation(Expr);

struct Reader<'a> {
    text: &'a str,
    at: usize,
}

fn is_gap(c: char) -> bool {
    matches!(c, ' ' | '\u{a0}' | '\u{202f}')
}

impl Reader<'_> {
    fn rest(&self) -> &str {
        &self.text[self.at..]
    }

    /// Next character that is not a space, without going past it.
    fn peek(&self) -> Option<char> {
        self.rest().trim_start_matches(is_gap).chars().next()
    }

    fn take(&mut self) {
        let skipped = self.rest().len() - self.rest().trim_start_matches(is_gap).len();
        self.at += skipped;
        self.at += self.rest().chars().next().map_or(0, char::len_utf8);
    }

    fn number(&mut self) -> Option<Expr> {
        let skipped = self.rest().len() - self.rest().trim_start_matches(is_gap).len();
        let start = self.at + skipped;
        let chars: Vec<(usize, char)> = self.text[start..].char_indices().collect();
        let digit = |i: usize| chars.get(i).is_some_and(|c| c.1.is_ascii_digit());
        let mut i = 0;
        while digit(i) {
            i += 1;
        }
        while (1..=3).contains(&(i % 4))
            && chars.get(i).is_some_and(|c| is_gap(c.1))
            && (1..=3).all(|k| digit(i + k))
            && !digit(i + 4)
        {
            i += 4;
        }
        if chars.get(i).is_some_and(|c| ",.".contains(c.1)) && digit(i + 1) {
            i += 1;
            while digit(i) {
                i += 1;
            }
        }
        let end = start + chars.get(i).map_or(self.text.len() - start, |c| c.0);
        let figures: String = self.text[start..end].chars().filter(|c| !is_gap(*c)).collect();
        let value = Ratio::read(&figures)?;
        self.at = end;
        // "3/4" without spaces is a fraction, "36 / 4" a division.
        let below: String = self
            .rest()
            .strip_prefix('/')
            .unwrap_or("")
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        if let (true, Ok(d)) = (value.is_whole() && !below.is_empty(), below.parse::<i128>()) {
            self.at += 1 + below.len();
            return (d != 0).then(|| Expr::Frac(value.numerator(), d));
        }
        Some(Expr::Num(value))
    }

    fn factor(&mut self) -> Option<Expr> {
        let mut e = match self.peek()? {
            c @ ('(' | '[') => {
                self.take();
                let inside = self.sum(true)?;
                if self.peek()? != if c == '(' { ')' } else { ']' } {
                    return None;
                }
                self.take();
                inside
            }
            '0'..='9' => self.number()?,
            _ => return None,
        };
        // A power holds on to what it follows.
        while let Some(c @ ('²' | '³')) = self.rest().chars().next() {
            self.at += c.len_utf8();
            e = pow(e, if c == '²' { 2 } else { 3 });
        }
        // "3(2 + 1)", "2x", "5²⁰": a writing this does not read.
        let glued = |c: char| c.is_alphabetic() || "([√^⁰¹⁴⁵⁶⁷⁸⁹⁻₀₁₂%°π".contains(c);
        (!self.rest().chars().next().is_some_and(glued)).then_some(e)
    }

    fn product(&mut self) -> Option<Expr> {
        let mut left = self.factor()?;
        loop {
            let op = match self.peek() {
                Some('×' | '*' | '·') => Op::Mul,
                Some('÷') => Op::Div,
                // "18 : 3", but "Calculer : 18".
                Some(':' | '/') => Op::Div,
                _ => return Some(left),
            };
            self.take();
            left = bin(op, left, self.factor()?);
        }
    }

    /// `inside`: brackets may start with a sign.
    fn sum(&mut self, inside: bool) -> Option<Expr> {
        let mut left = match self.peek()? {
            '+' if inside => {
                self.take();
                self.product()?
            }
            '−' | '-' | '–' => {
                self.take();
                match self.factor()? {
                    Expr::Num(v) => {
                        // −3 × 4: the sign holds the first number only.
                        let first = Expr::Num(Ratio::ZERO - v);
                        self.continue_product(first)?
                    }
                    _ => return None,
                }
            }
            _ => self.product()?,
        };
        loop {
            let op = match self.peek() {
                Some('+') => Op::Add,
                Some('−' | '-' | '–') => Op::Sub,
                _ => return Some(left),
            };
            self.take();
            left = bin(op, left, self.product()?);
        }
    }

    fn continue_product(&mut self, mut left: Expr) -> Option<Expr> {
        while let Some(c @ ('×' | '*' | '·' | '÷' | ':' | '/')) = self.peek() {
            self.take();
            let op = if "×*·".contains(c) { Op::Mul } else { Op::Div };
            left = bin(op, left, self.factor()?);
        }
        Some(left)
    }
}

impl Calculation {
    /// Reads the calculation a text starts with, and says where it ends. Letters, roots
    /// and products without a sign are not read.
    pub fn read(text: &str) -> Option<(Self, usize)> {
        let mut reader = Reader { text, at: 0 };
        let e = reader.sum(false)?;
        let done = &text[..reader.at];
        // "24 ÷ (4 + 2)/3": a long bar holds tighter than a division sign, and the text
        // no longer says how far it went.
        if done.contains(['÷', ':']) && (done.contains(")/") || done.contains("/(")) {
            return None;
        }
        matches!(e, Expr::Bin(..)).then_some((Self(e), reader.at))
    }

    /// Exact result, or `None` when it divides by zero.
    pub fn value(&self) -> Option<Ratio> {
        self.0.value()
    }

    /// Result of every operation, or `None` when one divides by zero.
    pub fn results(&self) -> Option<Vec<Ratio>> {
        fn walk(e: &Expr, out: &mut Vec<Ratio>) -> Option<()> {
            match e {
                Expr::Bin(_, a, b) => {
                    walk(a, out)?;
                    walk(b, out)?;
                    out.push(e.value()?);
                }
                Expr::Pow(a, _) => {
                    walk(a, out)?;
                    out.push(e.value()?);
                }
                _ => {}
            }
            Some(())
        }
        let mut out = Vec::new();
        walk(&self.0, &mut out)?;
        Some(out)
    }

    /// Detailed solution, one rule at a time.
    pub fn steps(&self, language: Language) -> Vec<Step> {
        self.0.steps(language)
    }

    /// Results of the usual mistakes, none of them being the right one.
    pub fn mistakes(&self, language: Language) -> Vec<Mistake> {
        let right = self.value();
        let mut kept: Vec<Mistake> = Vec::new();
        for m in self.0.mistakes(language) {
            if Some(m.value) != right && kept.iter().all(|k| k.value != m.value) {
                kept.push(m);
            }
        }
        kept
    }
}

/// Works a written calculation out without the expressions above: the text is read
/// character by character with two stacks. Used to check them.
pub fn second_reading(text: &str) -> Option<Ratio> {
    let chars: Vec<char> = text
        .chars()
        .map(|c| match c {
            '[' => '(',
            ']' => ')',
            '-' | '–' => '−',
            '*' | '·' => '×',
            ':' => '÷',
            '\u{202f}' | '\u{a0}' => ' ',
            c => c,
        })
        .collect();
    let mut plain = String::new();
    for (i, c) in chars.iter().enumerate() {
        let before = plain.trim_end().chars().last();
        let beside = |k: usize| chars.get(k).is_some_and(char::is_ascii_digit);
        match c {
            // The sign of "(+4)" changes nothing.
            '+' if before.is_none_or(|b| b == '(') => {}
            ' ' if i > 0 && beside(i - 1) && beside(i + 1) => {}
            '/' if !(i > 0 && beside(i - 1) && beside(i + 1)) => plain.push('÷'),
            c => plain.push(*c),
        }
    }
    crate::audit::exact(&plain)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Language::French;

    #[test]
    fn school_calculations_are_read_as_they_are_written() {
        for (text, expected) in [
            ("7 + 3 × 5", "22"),
            ("24 ÷ 4 − 2 × 3", "0"),
            ("5 × (9 − 6) + (12 ÷ 3)", "19"),
            ("(−8) + (+5)", "-3"),
            ("(−3) − (−7)", "4"),
            ("(−36) ÷ (+9)", "-4"),
            ("−4 + 6 × (−3)", "-22"),
            ("18 − 2 × (5 − 9)", "26"),
            ("[(−5) + (+3)] × (−4)", "8"),
            ("3/4 + 1/8", "7/8"),
            ("1 250 + 36 : 4", "1259"),
            ("0,5 × 4²", "8"),
            ("−120 + 45", "-75"),
            ("-3 × 4 - 2", "-14"),
            ("(−15 + 3)/(−4) − 7", "-4"),
            ("2 × 30/(6 − 1)", "12"),
        ] {
            let (c, end) = Calculation::read(text).unwrap_or_else(|| panic!("{text}"));
            assert_eq!(end, text.len(), "{text}");
            assert_eq!(c.value(), Ratio::read(expected), "{text}");
            assert_eq!(second_reading(text), Ratio::read(expected), "{text}");
            for s in c.steps(French) {
                let (a, b) = s.work.split_once(" = ").unwrap();
                assert_eq!(second_reading(a), second_reading(b), "{}", s.work);
            }
        }
    }

    #[test]
    fn what_it_does_not_read_is_refused() {
        for text in [
            "3x + 2",
            "2(3 + 1)",
            "√2 + 1",
            "5",
            "6 + ... × 4",
            "2 × 5⁴",
            "(3 + 4",
            "",
            "10 % + 2",
            "24 ÷ (4 + 2)/3",
        ] {
            assert!(Calculation::read(text).is_none(), "{text}");
        }
        // It stops where the calculation does.
        assert_eq!(Calculation::read("7 + 3 × 5 1 pts").unwrap().1, "7 + 3 × 5".len());
    }
}
