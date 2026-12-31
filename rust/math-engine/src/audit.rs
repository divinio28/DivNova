//! Second calculation, made from what the learner reads.
//!
//! Nothing here uses the expressions that built the exercise. The text of each line is
//! read again, character by character, and worked out with remainders by two large
//! prime numbers instead of fractions. A wrong line would have to be wrong by a
//! multiple of both to go unnoticed.

use crate::exercise::{Answer, Exercise};
use crate::number::Ratio;

const PRIMES: [i128; 2] = [2_305_843_009_213_693_951, 1_000_000_007];

/// How to calculate: with remainders, or exactly.
trait Field: Copy {
    type N: Copy + PartialEq;
    fn number(self, digits: i128, scale: i128) -> Option<Self::N>;
    fn apply(self, op: char, a: Self::N, b: Self::N) -> Option<Self::N>;
}

#[derive(Clone, Copy)]
struct Remainders(i128);

impl Remainders {
    fn inverse(self, a: i128) -> Option<i128> {
        // Fermat: a^(p−2) is the inverse of a.
        (a != 0).then(|| {
            let (mut base, mut e, mut out) = (a, self.0 - 2, 1);
            while e > 0 {
                if e & 1 == 1 {
                    out = out * base % self.0;
                }
                base = base * base % self.0;
                e >>= 1;
            }
            out
        })
    }
}

impl Field for Remainders {
    type N = i128;

    fn number(self, digits: i128, scale: i128) -> Option<i128> {
        Some(digits.rem_euclid(self.0) * self.inverse(scale % self.0)? % self.0)
    }

    fn apply(self, op: char, a: i128, b: i128) -> Option<i128> {
        Some(
            match op {
                '+' => a + b,
                '−' => a - b,
                '×' | '·' => a * b,
                _ => a * self.inverse(b)?,
            }
            .rem_euclid(self.0),
        )
    }
}

#[derive(Clone, Copy)]
struct Exact;

impl Field for Exact {
    type N = Ratio;

    fn number(self, digits: i128, scale: i128) -> Option<Ratio> {
        Ratio::new(digits, scale)
    }

    fn apply(self, op: char, a: Ratio, b: Ratio) -> Option<Ratio> {
        match op {
            '+' => Some(a + b),
            '−' => Some(a - b),
            '×' | '·' => Some(a * b),
            _ => a.over(b),
        }
    }
}

/// Strength of a sign. `/` is a fraction bar and `·` a product without a sign, as in
/// `3x`: both hold tighter than `×` and `÷`. `n` is the sign of a negative number.
fn strength(op: char) -> u8 {
    match op {
        '+' | '−' => 1,
        'n' => 2,
        '×' | '÷' => 3,
        '·' => 4,
        '/' => 5,
        _ => 0,
    }
}

/// Reads and works out a text with two stacks, `x` having a given value.
fn work_out<F: Field>(field: F, text: &str, x: Option<F::N>) -> Option<F::N> {
    let mut numbers: Vec<F::N> = Vec::new();
    let mut signs: Vec<char> = Vec::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    // Whether a number has just been read, so that a sign must follow.
    let mut after_number = false;

    fn close<F: Field>(field: F, numbers: &mut Vec<F::N>, signs: &mut Vec<char>) -> Option<()> {
        let op = signs.pop()?;
        let b = numbers.pop()?;
        let value = if op == 'n' {
            field.apply('−', field.number(0, 1)?, b)?
        } else {
            let a = numbers.pop()?;
            field.apply(op, a, b)?
        };
        numbers.push(value);
        Some(())
    }
    macro_rules! push_sign {
        ($op:expr) => {{
            let op: char = $op;
            while signs.last().is_some_and(|s| *s != '(' && strength(*s) >= strength(op)) {
                close(field, &mut numbers, &mut signs)?;
            }
            signs.push(op);
        }};
    }

    while i < chars.len() {
        let c = chars[i];
        match c {
            ' ' => i += 1,
            '0'..='9' => {
                if after_number {
                    return None;
                }
                let (mut digits, mut scale, mut decimals) = (0i128, 1i128, false);
                while i < chars.len() {
                    match chars[i] {
                        d @ '0'..='9' => {
                            digits = digits.checked_mul(10)? + i128::from(d.to_digit(10)?);
                            if decimals {
                                scale = scale.checked_mul(10)?;
                            }
                        }
                        ',' | '.' if !decimals && chars.get(i + 1).is_some_and(char::is_ascii_digit) => decimals = true,
                        '\u{a0}' => {}
                        _ => break,
                    }
                    i += 1;
                }
                numbers.push(field.number(digits, scale)?);
                after_number = true;
            }
            'x' => {
                if after_number {
                    push_sign!('·');
                }
                numbers.push(x?);
                after_number = true;
                i += 1;
            }
            '(' => {
                if after_number {
                    push_sign!('·');
                }
                signs.push('(');
                after_number = false;
                i += 1;
            }
            ')' => {
                while *signs.last()? != '(' {
                    close(field, &mut numbers, &mut signs)?;
                }
                signs.pop();
                after_number = true;
                i += 1;
            }
            '²' | '³' => {
                // A power holds tighter than anything already waiting.
                let a = numbers.pop()?;
                let square = field.apply('×', a, a)?;
                numbers.push(if c == '²' {
                    square
                } else {
                    field.apply('×', square, a)?
                });
                i += 1;
            }
            '−' if !after_number => {
                signs.push('n');
                i += 1;
            }
            '+' | '−' | '×' | '÷' | '/' if after_number => {
                push_sign!(c);
                after_number = false;
                i += 1;
            }
            _ => return None,
        }
    }
    while let Some(s) = signs.last() {
        if *s == '(' {
            return None;
        }
        close(field, &mut numbers, &mut signs)?;
    }
    (numbers.len() == 1).then(|| numbers[0])
}

/// Exact value of a text without unknown.
pub(crate) fn exact(text: &str) -> Option<Ratio> {
    work_out(Exact, text, None)
}

/// Both sides of an equation for a value of x, or nothing when it is not an equation.
pub(crate) fn sides(formula: &str, x: Ratio) -> Option<(Ratio, Ratio)> {
    let (left, right) = formula.split_once(" = ")?;
    Some((work_out(Exact, left, Some(x))?, work_out(Exact, right, Some(x))?))
}

/// An equation reduced to `a x = b`, from its values for x = 0 and x = 1.
fn slope(p: Remainders, equation: &str) -> Option<(i128, i128)> {
    let (left, right) = equation.split_once(" = ")?;
    let gap = |x| p.apply('−', work_out(p, left, Some(x))?, work_out(p, right, Some(x))?);
    let (at0, at1) = (gap(0)?, gap(1)?);
    Some((p.apply('−', at1, at0)?, p.apply('−', 0, at0)?))
}

fn check_equation(p: Remainders, equation: &str, answer: Answer) -> bool {
    let Some((a, b)) = slope(p, equation) else { return false };
    match answer {
        Answer::NoSolution => a == 0 && b != 0,
        Answer::EveryNumber => a == 0 && b == 0,
        Answer::Number(x) | Answer::Reduced(x) => {
            a != 0
                && p.number(x.numerator(), x.denominator())
                    .is_some_and(|x| a * x % p.0 == b)
        }
    }
}

/// Checks every line of an exercise, and that the last one gives the answer.
///
/// The error names the first line that fails.
pub fn audit(exercise: &Exercise) -> Result<(), String> {
    if exercise.parts.is_empty() {
        return Err("no question".into());
    }
    for part in &exercise.parts {
        let equation = part.formula.as_deref().filter(|f| f.contains('x'));
        if part.steps.is_empty() {
            return Err(format!("no working for {}", part.question));
        }
        for p in PRIMES.map(Remainders) {
            let wanted = part
                .answer
                .number()
                .and_then(|a| p.number(a.numerator(), a.denominator()));
            if let Some(formula) = equation {
                if !check_equation(p, formula, part.answer) {
                    return Err(formula.to_string());
                }
            }
            let mut last = None;
            for work in part.steps.iter().map(|s| s.work.as_str()).filter(|w| !w.is_empty()) {
                // Lines that keep the unknown are equations, the others equalities.
                let whole_equation = equation.is_some() && exercise.skill.domain() == crate::Domain::Equations;
                if whole_equation {
                    if !check_equation(p, work, part.answer) {
                        return Err(work.to_string());
                    }
                    continue;
                }
                let sides: Option<Vec<i128>> = work.split(" = ").map(|s| work_out(p, s, None)).collect();
                match sides.as_deref() {
                    Some([first, rest @ ..]) if !rest.is_empty() && rest.iter().all(|s| s == first) => {
                        last = rest.last().copied();
                    }
                    _ => return Err(work.to_string()),
                }
            }
            if let Some(last) = last {
                if Some(last) != wanted {
                    return Err(format!("last line of {}", part.question));
                }
            }
            if equation.is_none() && part.unit.is_none() {
                if let Some(formula) = &part.formula {
                    if work_out(p, formula, None) != wanted {
                        return Err(formula.clone());
                    }
                }
            }
        }
        if part
            .answer
            .number()
            .is_some_and(|a| part.mistakes.iter().any(|m| m.value == a))
        {
            return Err("a mistake gives the answer".into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_are_worked_out_as_written() {
        for (text, n, d) in [
            ("2 + 3 × 4", 14, 1),
            ("(2 + 3) × 4", 20, 1),
            ("9 − 5 − 1", 3, 1),
            ("−3²", -9, 1),
            ("(−3)²", 9, 1),
            ("3/4 ÷ 2/5", 15, 8),
            ("12 ÷ 3 × 2", 8, 1),
            ("0,5 × 0.5", 1, 4),
            ("12\u{a0}500 ÷ 100", 125, 1),
            ("−2 × (−3)", 6, 1),
            ("5 − (−3)", 8, 1),
            ("2 × 3³", 54, 1),
        ] {
            assert_eq!(exact(text), Ratio::new(n, d), "{text}");
            for p in PRIMES.map(Remainders) {
                assert_eq!(work_out(p, text, None), p.number(n, d), "{text}");
            }
        }
        for text in ["", "2 +", "2 3", "(2", "2)", "1 ÷ 0", "2 + y", "× 2"] {
            assert_eq!(exact(text), None, "{text}");
        }
    }

    #[test]
    fn equations_are_read_with_their_unknown() {
        let at = |t: &str, x| sides(t, Ratio::from(x)).unwrap();
        assert_eq!(at("3x + 5 = 2(x − 1)", 2), (Ratio::from(11), Ratio::from(2)));
        assert_eq!(at("x/4 + 1 = 2/3 x", 12), (Ratio::from(4), Ratio::from(8)));
        assert_eq!(at("−x = −3x", 2), (Ratio::from(-2), Ratio::from(-6)));
        let five = Answer::Number(Ratio::from(5));
        let p = Remainders(PRIMES[0]);
        assert!(check_equation(p, "3x − 5 = 10", five));
        assert!(!check_equation(p, "3x − 5 = 11", five));
        assert!(check_equation(p, "2x + 1 = 2x + 3", Answer::NoSolution));
        assert!(check_equation(p, "2(x + 1) = 2x + 2", Answer::EveryNumber));
    }
}
