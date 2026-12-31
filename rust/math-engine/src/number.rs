//! Exact numbers. No floating point anywhere: a result is right or wrong, never close.

use std::cmp::Ordering;
use std::ops::{Add, Div, Mul, Neg, Sub};
use text_engine::Language;

/// Digits accepted on each side of a number typed by a learner. Exercises stay far
/// below, so the operations of a correction cannot overflow.
const MAX_DIGITS: usize = 9;

/// Exact quotient of two whole numbers, always reduced, with a positive denominator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ratio {
    n: i128,
    d: i128,
}

/// Greatest common divisor, never negative.
pub(crate) fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 {
        a.abs()
    } else {
        gcd(b, a % b)
    }
}

pub(crate) fn lcm(a: i128, b: i128) -> i128 {
    a / gcd(a, b) * b
}

impl Ratio {
    /// Zero.
    pub const ZERO: Self = Self { n: 0, d: 1 };
    /// One.
    pub const ONE: Self = Self { n: 1, d: 1 };

    pub(crate) const fn whole(n: i128) -> Self {
        Self { n, d: 1 }
    }

    /// Quotient, or `None` when the denominator is zero.
    pub fn new(n: i128, d: i128) -> Option<Self> {
        let g = gcd(n, d);
        (d != 0).then(|| Self {
            n: n / g * d.signum(),
            d: d.abs() / g,
        })
    }

    /// Numerator, which carries the sign.
    pub fn numerator(self) -> i128 {
        self.n
    }

    /// Denominator, at least 1.
    pub fn denominator(self) -> i128 {
        self.d
    }

    /// Whether it is a whole number.
    pub fn is_whole(self) -> bool {
        self.d == 1
    }

    /// Whether it is zero.
    pub fn is_zero(self) -> bool {
        self.n == 0
    }

    /// `1 / self`, or `None` for zero.
    pub fn inverse(self) -> Option<Self> {
        Self::new(self.d, self.n)
    }

    /// Quotient, or `None` for a division by zero.
    pub fn over(self, other: Self) -> Option<Self> {
        other.inverse().map(|i| self * i)
    }

    /// Distance to zero.
    pub fn abs(self) -> Self {
        Self {
            n: self.n.abs(),
            d: self.d,
        }
    }

    /// Whole power.
    pub fn pow(self, exponent: u32) -> Self {
        (0..exponent).fold(Self::ONE, |p, _| p * self)
    }

    /// Number of decimals needed to write it exactly, or `None` when they never end.
    pub fn decimals(self) -> Option<usize> {
        let (mut d, mut twos, mut fives) = (self.d, 0, 0);
        while d % 2 == 0 {
            d /= 2;
            twos += 1;
        }
        while d % 5 == 0 {
            d /= 5;
            fives += 1;
        }
        (d == 1).then_some(twos.max(fives))
    }

    /// Reads what a learner typed: `3`, `-2/5`, `0,75`, `1.5`, `2 1/2`.
    pub fn read(text: &str) -> Option<Self> {
        let text = text.trim().replace(['−', '–'], "-");
        let (negative, body) = match text.strip_prefix('-') {
            Some(rest) => (true, rest.trim_start()),
            None => (false, text.strip_prefix('+').unwrap_or(&text)),
        };
        let whole = |s: &str| -> Option<i128> {
            let s = s.trim();
            (!s.is_empty() && s.len() <= MAX_DIGITS && s.bytes().all(|b| b.is_ascii_digit()))
                .then(|| s.parse().ok())
                .flatten()
        };
        let value = if let Some((top, bottom)) = body.split_once('/') {
            let bottom = bottom.trim();
            let (negative_bottom, bottom) = match bottom.strip_prefix('-') {
                Some(rest) => (-1, rest),
                None => (1, bottom),
            };
            let bottom = whole(bottom)?;
            let (units, top) = match top
                .trim()
                .rsplit_once(char::is_whitespace)
                .filter(|_| !top.contains('\u{a0}'))
            {
                // A mixed number: `2 1/2`. In `10 240/3` the space is between thousands.
                Some((units, part)) if part.len() != 3 || whole(part)? < bottom => (whole(units)?, whole(part)?),
                Some((thousands, part)) => (0, whole(&format!("{}{part}", thousands.trim()))?),
                None => (0, whole(&top.replace('\u{a0}', ""))?),
            };
            Self::from(units) + Self::new(top, bottom * negative_bottom)?
        } else {
            let compact: String = body.chars().filter(|c| !c.is_whitespace()).collect();
            match compact.split_once([',', '.']) {
                Some((units, decimals)) => {
                    let scale = 10i128.pow(u32::try_from(decimals.len()).ok().filter(|l| *l <= 9)?);
                    let units = if units.is_empty() { 0 } else { whole(units)? };
                    Self::new(units * scale + whole(decimals)?, scale)?
                }
                None => Self::from(whole(&compact)?),
            }
        };
        Some(if negative { -value } else { value })
    }
}

impl From<i128> for Ratio {
    fn from(n: i128) -> Self {
        Self { n, d: 1 }
    }
}

/// Reduces a quotient whose denominator is known not to be zero.
fn reduced(n: i128, d: i128) -> Ratio {
    let g = gcd(n, d);
    Ratio { n: n / g, d: d / g }
}

impl Add for Ratio {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        reduced(self.n * o.d + o.n * self.d, self.d * o.d)
    }
}

impl Sub for Ratio {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        self + -o
    }
}

impl Mul for Ratio {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        reduced(self.n * o.n, self.d * o.d)
    }
}

/// Exact quotient by a number that is not zero, see [`Ratio::over`] otherwise.
impl Div<i128> for Ratio {
    type Output = Self;
    fn div(self, o: i128) -> Self {
        reduced(self.n * o.signum(), self.d * o.abs())
    }
}

impl Neg for Ratio {
    type Output = Self;
    fn neg(self) -> Self {
        Self { n: -self.n, d: self.d }
    }
}

impl PartialOrd for Ratio {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Ratio {
    fn cmp(&self, o: &Self) -> Ordering {
        (self.n * o.d).cmp(&(o.n * self.d))
    }
}

/// Whole number, with a space between thousands from 10 000.
pub(crate) fn whole(n: i128) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && digits.len() > 4 && (digits.len() - i).is_multiple_of(3) {
            out.push('\u{a0}');
        }
        out.push(c);
    }
    if n < 0 {
        out.insert(0, '−');
    }
    out
}

/// Exact writing: whole, decimal when it ends within four decimals, fraction otherwise.
pub fn show(value: Ratio, language: Language) -> String {
    match value.decimals() {
        Some(0) => whole(value.n),
        Some(places) if places <= 4 => decimal(value, places, language),
        _ => fraction(value.n, value.d),
    }
}

/// Writing as a fraction, or as a whole number.
pub(crate) fn fraction(n: i128, d: i128) -> String {
    if d == 1 {
        whole(n)
    } else {
        format!("{}/{d}", whole(n))
    }
}

/// Decimal writing with a given number of decimals, which must be enough.
pub(crate) fn decimal(value: Ratio, places: usize, language: Language) -> String {
    let scale = (0..places).fold(1, |s, _| s * 10);
    let scaled = (value.n * scale / value.d).abs();
    let sign = if value.n < 0 { "−" } else { "" };
    let mark = if language == Language::French { ',' } else { '.' };
    if places == 0 {
        return whole(value.n / value.d);
    }
    format!("{sign}{}{mark}{:0places$}", whole(scaled / scale), scaled % scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(n: i128, d: i128) -> Ratio {
        Ratio::new(n, d).unwrap()
    }

    #[test]
    fn numbers_typed_in_every_usual_way_are_read() {
        for (text, value) in [
            ("3", r(3, 1)),
            (" -2/5 ", r(-2, 5)),
            ("−2 / 5", r(-2, 5)),
            ("2/-5", r(-2, 5)),
            ("0,75", r(3, 4)),
            (".5", r(1, 2)),
            ("1.50", r(3, 2)),
            ("2 1/2", r(5, 2)),
            ("-2 1/2", r(-5, 2)),
            ("12 500", r(12_500, 1)),
            ("+7", r(7, 1)),
            ("6/4", r(3, 2)),
            ("10\u{a0}240/3", r(10_240, 3)),
            ("1 100/101", r(201, 101)),
            ("20\u{a0}000/61", r(20_000, 61)),
        ] {
            assert_eq!(Ratio::read(text), Some(value), "{text}");
        }
        for text in [
            "",
            "-",
            "abc",
            "1/0",
            "3/",
            "/4",
            "1,2,3",
            "1/2/3",
            "--4",
            "12345678901234567890",
            "0x10",
            "1e9",
            "٣",
        ] {
            assert_eq!(Ratio::read(text), None, "{text}");
        }
    }

    #[test]
    fn numbers_are_written_exactly_in_both_languages() {
        assert_eq!(show(r(5, 4), Language::French), "1,25");
        assert_eq!(show(r(5, 4), Language::English), "1.25");
        assert_eq!(show(r(-7, 3), Language::French), "−7/3");
        assert_eq!(show(r(-1, 20), Language::French), "−0,05");
        assert_eq!(show(r(1_234_567, 1), Language::French), "1\u{a0}234\u{a0}567");
        assert_eq!(show(r(9999, 1), Language::English), "9999");
        assert_eq!(decimal(r(25, 2), 2, Language::English), "12.50");
        // What is written can always be read back.
        for n in -300..300 {
            for d in [1, 2, 3, 4, 5, 7, 8, 40, 125] {
                let value = r(n, d);
                assert_eq!(Ratio::read(&show(value, Language::French)), Some(value));
                assert_eq!(Ratio::read(&show(value, Language::English)), Some(value));
            }
        }
    }

    #[test]
    fn arithmetic_follows_its_laws() {
        let some: Vec<Ratio> = (-6..=6).flat_map(|n| (1..=5).map(move |d| r(n, d))).collect();
        for &a in &some {
            for &b in &some {
                assert_eq!(a + b, b + a);
                assert_eq!(a * b, b * a);
                assert_eq!((a + b) - b, a);
                if let Some(q) = a.over(b) {
                    assert_eq!(q * b, a);
                } else {
                    assert!(b.is_zero());
                }
                assert_eq!(a < b, (b - a).numerator() > 0);
                for &c in &some[..20] {
                    assert_eq!(a * (b + c), a * b + a * c);
                    assert_eq!((a + b) + c, a + (b + c));
                }
            }
        }
    }
}
