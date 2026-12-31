//! Expressions: writing them, and working them out one operation at a time.

use crate::exercise::{Mistake, Step};
use crate::number::{fraction, gcd, lcm, show, whole, Ratio};
use crate::say;
use text_engine::Language;

/// Operation between two numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

impl Op {
    fn sign(self) -> char {
        match self {
            Self::Add => '+',
            Self::Sub => '−',
            Self::Mul => '×',
            Self::Div => '÷',
        }
    }

    fn strength(self) -> u8 {
        match self {
            Self::Add | Self::Sub => 1,
            Self::Mul | Self::Div => 2,
        }
    }

    fn apply(self, a: Ratio, b: Ratio) -> Option<Ratio> {
        Some(match self {
            Self::Add => a + b,
            Self::Sub => a - b,
            Self::Mul => a * b,
            Self::Div => a.over(b)?,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Expr {
    /// A number.
    Num(Ratio),
    /// A fraction as written, perhaps not reduced.
    Frac(i128, i128),
    Bin(Op, Box<Expr>, Box<Expr>),
    Pow(Box<Expr>, u32),
}

use Expr::{Bin, Frac, Num, Pow};

pub(crate) fn int(n: i128) -> Expr {
    Num(Ratio::from(n))
}

pub(crate) fn bin(op: Op, a: Expr, b: Expr) -> Expr {
    Bin(op, Box::new(a), Box::new(b))
}

pub(crate) fn add(a: Expr, b: Expr) -> Expr {
    bin(Op::Add, a, b)
}

pub(crate) fn sub(a: Expr, b: Expr) -> Expr {
    bin(Op::Sub, a, b)
}

pub(crate) fn mul(a: Expr, b: Expr) -> Expr {
    bin(Op::Mul, a, b)
}

pub(crate) fn div(a: Expr, b: Expr) -> Expr {
    bin(Op::Div, a, b)
}

pub(crate) fn pow(a: Expr, exponent: u32) -> Expr {
    Pow(Box::new(a), exponent)
}

impl Expr {
    fn literal(&self) -> Option<Ratio> {
        match self {
            Num(v) => Some(*v),
            Frac(n, d) => Ratio::new(*n, *d),
            _ => None,
        }
    }

    /// Value, or `None` when it divides by zero.
    pub(crate) fn value(&self) -> Option<Ratio> {
        match self {
            Bin(op, a, b) => op.apply(a.value()?, b.value()?),
            Pow(a, e) => Some(a.value()?.pow(*e)),
            literal => literal.literal(),
        }
    }

    pub(crate) fn text(&self, language: Language) -> String {
        self.write(0, true, language)
    }

    /// `around` is the strength of what surrounds it, `first` whether it starts a group.
    fn write(&self, around: u8, first: bool, language: Language) -> String {
        let bracket = |yes: bool, text: String| if yes { format!("({text})") } else { text };
        match self {
            Num(v) => {
                let text = show(*v, language);
                let negative = v.numerator() < 0 && (!first || around >= 3);
                bracket(negative || (around >= 3 && text.contains('/')), text)
            }
            Frac(n, d) => bracket((*n < 0 && !first) || around >= 3, fraction(*n, *d)),
            Bin(op, a, b) => {
                let own = op.strength();
                let inside = own < around;
                let start = first || inside;
                let text = format!(
                    "{} {} {}",
                    a.write(own, start, language),
                    op.sign(),
                    // `a − (b + c)` and `a ÷ (b × c)` need their brackets.
                    b.write(own + u8::from(matches!(op, Op::Sub | Op::Div)), false, language)
                );
                bracket(inside, text)
            }
            Pow(a, e) => {
                let power = if *e == 2 { '²' } else { '³' };
                format!("{}{power}", a.write(3, false, language))
            }
        }
    }

    /// Next operation to do: inside the deepest brackets, then powers, then × and ÷,
    /// then + and −, from left to right.
    fn next(&mut self, depth: u8, around: u8) -> Option<(Rank, &mut Expr)> {
        let ready = match self {
            Pow(a, _) if a.literal().is_some() => Some((depth, 3)),
            Bin(op, a, b) if a.literal().is_some() && b.literal().is_some() => {
                Some((depth + u8::from(op.strength() < around), op.strength()))
            }
            _ => None,
        };
        if let Some(rank) = ready {
            return Some((rank, self));
        }
        match self {
            Num(_) | Frac(..) => None,
            Pow(a, _) => a.next(depth + 1, 0),
            Bin(op, a, b) => {
                let own = op.strength();
                let depth = depth + u8::from(own < around);
                let right = own + u8::from(matches!(op, Op::Sub | Op::Div));
                match (a.next(depth, own), b.next(depth, right)) {
                    (Some(l), Some(r)) => Some(if r.0 > l.0 { r } else { l }),
                    (l, r) => l.or(r),
                }
            }
        }
    }

    /// Where to start, without the result.
    pub(crate) fn hint(&self, language: Language) -> String {
        let mut e = self.clone();
        let Some((_, place)) = e.next(0, 0) else {
            return say!(
                language,
                "Cherchez un nombre qui divise à la fois le numérateur et le dénominateur.",
                "Look for a number that divides both the numerator and the denominator."
            );
        };
        let start = place.text(language);
        match place {
            Bin(Op::Add | Op::Sub, a, b) if parts(a).1 != parts(b).1 && matches!(**a, Frac(..)) => say!(
                language,
                "Commencez par {start} : cherchez d'abord un dénominateur commun.",
                "Start with {start}: look for a common denominator first."
            ),
            Bin(Op::Div, _, b) if matches!(**b, Frac(..)) => say!(
                language,
                "Commencez par {start} : par quoi peut-on remplacer cette division ?",
                "Start with {start}: what can this division be replaced with?"
            ),
            Bin(Op::Mul, a, b) if matches!(**a, Frac(..)) || matches!(**b, Frac(..)) => say!(
                language,
                "Commencez par {start} : numérateur avec numérateur, dénominateur avec dénominateur.",
                "Start with {start}: numerator with numerator, denominator with denominator."
            ),
            Bin(_, a, b) if !place_is_part(self) => {
                let negative = |e: &Expr| e.literal().is_some_and(|v| v.numerator() < 0);
                if negative(a) || negative(b) {
                    say!(
                        language,
                        "Trouvez d'abord le signe du résultat, puis le nombre.",
                        "Find the sign of the result first, then the number."
                    )
                } else {
                    say!(
                        language,
                        "Gardez en tête le sens du signe : ajoute-t-on ou enlève-t-on ?",
                        "Keep the meaning of the sign in mind: adding, or taking away?"
                    )
                }
            }
            _ => say!(language, "Commencez par {start}.", "Start with {start}."),
        }
    }

    /// Works everything out, one rule at a time.
    pub(crate) fn steps(&self, language: Language) -> Vec<Step> {
        let mut now = self.clone();
        let mut steps = Vec::new();
        loop {
            let before = now.text(language);
            let rule = match now.next(0, 0) {
                Some(((depth, _), place)) => {
                    let several = steps.is_empty() && place_is_part(self);
                    one_step(place, depth, several, language)
                }
                None => match reduce(&now) {
                    Some((reduced, by)) => {
                        now = reduced;
                        say!(
                            language,
                            "On simplifie : on divise le numérateur et le dénominateur par {by}.",
                            "Simplify: divide the numerator and the denominator by {by}."
                        )
                    }
                    None => break,
                },
            };
            let after = now.text(language);
            if after != before {
                steps.push(Step {
                    rule,
                    work: format!("{before} = {after}"),
                });
            }
        }
        steps
    }

    /// Numbers and signs in a row, brackets forgotten, powers already worked out.
    fn flat(&self, numbers: &mut Vec<Ratio>, signs: &mut Vec<Op>) -> Option<()> {
        match self {
            Bin(op, a, b) => {
                a.flat(numbers, signs)?;
                signs.push(*op);
                b.flat(numbers, signs)?;
            }
            other => numbers.push(other.value()?),
        }
        Some(())
    }

    /// Results of the usual mistakes about the order of operations.
    pub(crate) fn mistakes(&self, language: Language) -> Vec<Mistake> {
        let mut found = Vec::new();
        let (mut numbers, mut signs) = (Vec::new(), Vec::new());
        if self.flat(&mut numbers, &mut signs).is_none() {
            return found;
        }
        let mut add = |value: Option<Ratio>, why: String| {
            if let Some(value) = value {
                found.push(Mistake { value, why });
            }
        };
        let first = numbers.first().copied();
        // Brackets forgotten, the order being right otherwise.
        let forgotten = {
            let (mut n, mut s) = (numbers.clone(), signs.clone());
            let mut ok = true;
            for strength in [2, 1] {
                while let Some(i) = s.iter().position(|o| o.strength() == strength) {
                    match s[i].apply(n[i], n[i + 1]) {
                        Some(v) => n[i] = v,
                        None => {
                            ok = false;
                            break;
                        }
                    }
                    n.remove(i + 1);
                    s.remove(i);
                }
            }
            ok.then(|| n[0])
        };
        if self.has_brackets(0) {
            add(
                forgotten,
                say!(
                    language,
                    "Vous n'avez pas tenu compte des parenthèses : ce qu'elles contiennent se calcule d'abord.",
                    "You left out the brackets: what they hold is worked out first."
                ),
            );
        }
        let in_a_row = signs
            .iter()
            .zip(numbers.iter().skip(1))
            .try_fold(first, |sum, (op, n)| sum.map(|s| op.apply(s, *n)))
            .flatten();
        add(
            in_a_row,
            say!(
                language,
                "Vous avez calculé de gauche à droite. Les multiplications et les divisions passent avant les additions et les soustractions.",
                "You worked from left to right. Multiplications and divisions come before additions and subtractions."
            ),
        );
        if let Some(doubled) = self.with_doubled_powers() {
            add(
                doubled.value(),
                say!(
                    language,
                    "Une puissance n'est pas un produit par l'exposant : 5² vaut 5 × 5, pas 5 × 2.",
                    "A power is not a product by the exponent: 5² is 5 × 5, not 5 × 2."
                ),
            );
        }
        found
    }

    fn has_brackets(&self, around: u8) -> bool {
        match self {
            Bin(op, a, b) => {
                let own = op.strength();
                own < around || a.has_brackets(own) || b.has_brackets(own + u8::from(matches!(op, Op::Sub | Op::Div)))
            }
            Pow(a, _) => matches!(**a, Bin(..)),
            _ => false,
        }
    }

    fn with_doubled_powers(&self) -> Option<Expr> {
        match self {
            Pow(a, e) => Some(mul((**a).clone(), int(i128::from(*e)))),
            Bin(op, a, b) => {
                let (l, r) = (a.with_doubled_powers(), b.with_doubled_powers());
                (l.is_some() || r.is_some()).then(|| {
                    bin(
                        *op,
                        l.unwrap_or_else(|| (**a).clone()),
                        r.unwrap_or_else(|| (**b).clone()),
                    )
                })
            }
            _ => None,
        }
    }
}

/// Depth of the brackets, then strength of the operation.
type Rank = (u8, u8);

/// Whether the expression holds more than one operation.
fn place_is_part(e: &Expr) -> bool {
    match e {
        Bin(_, a, b) => a.literal().is_none() || b.literal().is_none(),
        Pow(a, _) => a.literal().is_none(),
        _ => false,
    }
}

/// Reduces a fraction by its smallest common prime, as one does by hand.
fn reduce(e: &Expr) -> Option<(Expr, i128)> {
    let Frac(n, d) = e else { return None };
    let g = gcd(*n, *d);
    if g > 1 {
        let by = (2..=g).find(|p| g % p == 0)?;
        return Some((Frac(n / by, d / by), by));
    }
    None
}

/// The two parts of a number written as a fraction.
fn parts(e: &Expr) -> (i128, i128) {
    match e {
        Frac(n, d) => (*n, *d),
        other => other.literal().map_or((0, 1), |v| (v.numerator(), v.denominator())),
    }
}

/// Does the operation at `place`, whose operands are numbers, and says why.
fn one_step(place: &mut Expr, depth: u8, several: bool, language: Language) -> String {
    let why_first = |strength: u8| match (several, depth > 0, strength) {
        (false, ..) => String::new(),
        (_, true, _) => say!(language, "D'abord les parenthèses. ", "Brackets first. "),
        (_, _, 3) => say!(language, "D'abord les puissances. ", "Powers first. "),
        (_, _, 2) => say!(
            language,
            "D'abord les multiplications et les divisions, de gauche à droite. ",
            "Multiplications and divisions first, from left to right. "
        ),
        _ => String::new(),
    };
    match place.clone() {
        Pow(a, e) => {
            let base = a.literal().unwrap_or(Ratio::ZERO);
            let shown = a.write(2, false, language);
            let product = vec![shown; e as usize].join(" × ");
            *place = Num(base.pow(e));
            let result = show(base.pow(e), language);
            let first = why_first(3);
            say!(
                language,
                "{first}La puissance : {product} = {result}.",
                "{first}The power: {product} = {result}."
            )
        }
        Bin(op, a, b) => {
            let first = why_first(op.strength());
            let (x, y) = (a.literal().unwrap_or(Ratio::ZERO), b.literal().unwrap_or(Ratio::ZERO));
            let is_fraction = |e: &Expr, v: Ratio| matches!(e, Frac(..)) || v.decimals().is_none_or(|p| p > 4);
            let ends = |v: Ratio| v.decimals().is_some_and(|p| p <= 2);
            let plain =
                !is_fraction(&a, x) && !is_fraction(&b, y) && (op != Op::Div || op.apply(x, y).is_some_and(ends));
            if plain {
                let value = op.apply(x, y).unwrap_or(Ratio::ZERO);
                *place = Num(value);
                let done = format!("{} = {}", bin(op, *a, *b).text(language), show(value, language));
                let sign = sign_rule(op, x, y, language);
                return say!(
                    language,
                    "{first}On calcule {done}.{sign}",
                    "{first}Work out {done}.{sign}"
                );
            }
            let ((an, ad), (bn, bd)) = (parts(&a), parts(&b));
            match op {
                Op::Add | Op::Sub if ad == bd => {
                    let n = if op == Op::Add { an + bn } else { an - bn };
                    *place = settle(n, ad);
                    say!(
                        language,
                        "{first}Même dénominateur : on calcule avec les numérateurs et on garde {ad}.",
                        "{first}Same denominator: work with the numerators and keep {ad}."
                    )
                }
                Op::Add | Op::Sub => {
                    let common = lcm(ad, bd);
                    *place = bin(op, Frac(an * (common / ad), common), Frac(bn * (common / bd), common));
                    if ad == 1 || bd == 1 {
                        let n = whole(if ad == 1 { an } else { bn });
                        return say!(
                            language,
                            "{first}On écrit {n} avec le même dénominateur, {common}.",
                            "{first}Write {n} with the same denominator, {common}."
                        );
                    }
                    say!(
                        language,
                        "{first}On met au même dénominateur : {common} est un multiple de {ad} et de {bd}.",
                        "{first}Use the same denominator: {common} is a multiple of {ad} and of {bd}."
                    )
                }
                Op::Mul => {
                    *place = settle(an * bn, ad * bd);
                    say!(
                        language,
                        "{first}On multiplie les numérateurs entre eux et les dénominateurs entre eux.",
                        "{first}Multiply the numerators together and the denominators together."
                    )
                }
                Op::Div => {
                    let (n, d) = if bn < 0 { (-bd, -bn) } else { (bd, bn) };
                    *place = mul((*a).clone(), if d == 1 { int(n) } else { Frac(n, d) });
                    let (from, to) = (fraction(bn, bd), fraction(n, d));
                    say!(
                        language,
                        "{first}Diviser par {from} revient à multiplier par son inverse, {to}.",
                        "{first}Dividing by {from} is multiplying by its inverse, {to}."
                    )
                }
            }
        }
        _ => String::new(),
    }
}

/// A fraction, or a whole number when the denominator is 1 or the numerator 0.
fn settle(n: i128, d: i128) -> Expr {
    if n % d == 0 {
        int(n / d)
    } else {
        Frac(n, d)
    }
}

fn sign_rule(op: Op, a: Ratio, b: Ratio, language: Language) -> String {
    let negative = |r: Ratio| r.numerator() < 0;
    match op {
        Op::Mul | Op::Div if negative(a) && negative(b) => {
            say!(
                language,
                " Deux signes moins donnent un plus.",
                " Two minus signs give a plus."
            )
        }
        Op::Mul | Op::Div if negative(a) != negative(b) && !a.is_zero() && !b.is_zero() => {
            say!(
                language,
                " Un seul signe moins : le résultat est négatif.",
                " One minus sign only: the result is negative."
            )
        }
        Op::Sub if negative(b) => {
            say!(
                language,
                " Soustraire un nombre négatif revient à ajouter son opposé.",
                " Subtracting a negative number is adding its opposite."
            )
        }
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FR: Language = Language::French;

    fn last(e: &Expr) -> String {
        e.steps(FR)
            .last()
            .unwrap()
            .work
            .rsplit(" = ")
            .next()
            .unwrap()
            .to_string()
    }

    #[test]
    fn brackets_are_written_only_where_they_matter() {
        let e = mul(add(int(2), int(3)), int(4));
        assert_eq!(e.text(FR), "(2 + 3) × 4");
        assert_eq!(sub(int(9), sub(int(5), int(1))).text(FR), "9 − (5 − 1)");
        assert_eq!(sub(sub(int(9), int(5)), int(1)).text(FR), "9 − 5 − 1");
        assert_eq!(add(int(-3), int(-4)).text(FR), "−3 + (−4)");
        assert_eq!(pow(int(-3), 2).text(FR), "(−3)²");
        assert_eq!(pow(Frac(2, 3), 2).text(FR), "(2/3)²");
        assert_eq!(mul(int(-2), pow(int(3), 2)).text(FR), "−2 × 3²");
    }

    #[test]
    fn operations_are_done_in_the_right_order() {
        let e = sub(
            add(int(2), mul(int(3), pow(add(int(1), int(1)), 2))),
            div(int(8), int(4)),
        );
        assert_eq!(e.text(FR), "2 + 3 × (1 + 1)² − 8 ÷ 4");
        let works: Vec<String> = e.steps(FR).into_iter().map(|s| s.work).collect();
        assert_eq!(works[0], "2 + 3 × (1 + 1)² − 8 ÷ 4 = 2 + 3 × 2² − 8 ÷ 4");
        assert_eq!(works[1], "2 + 3 × 2² − 8 ÷ 4 = 2 + 3 × 4 − 8 ÷ 4");
        assert_eq!(works[2], "2 + 3 × 4 − 8 ÷ 4 = 2 + 12 − 8 ÷ 4");
        assert_eq!(works.last().unwrap(), "14 − 2 = 12");
    }

    #[test]
    fn fractions_are_worked_out_as_by_hand() {
        let works = |e: Expr| e.steps(FR).into_iter().map(|s| s.work).collect::<Vec<_>>();
        assert_eq!(
            works(add(Frac(1, 6), Frac(1, 3))),
            ["1/6 + 1/3 = 1/6 + 2/6", "1/6 + 2/6 = 3/6", "3/6 = 1/2"]
        );
        assert_eq!(works(div(Frac(3, 4), Frac(-2, 5)))[0], "3/4 ÷ (−2/5) = 3/4 × (−5/2)");
        assert_eq!(works(Frac(24, 36)), ["24/36 = 12/18", "12/18 = 6/9", "6/9 = 2/3"]);
        assert_eq!(last(&sub(Frac(1, 2), Frac(1, 2))), "0");
        assert_eq!(last(&mul(Frac(3, 4), int(4))), "3");
        assert_eq!(last(&div(Frac(3, 4), int(2))), "3/8");
    }

    #[test]
    fn a_division_by_zero_has_no_value() {
        assert_eq!(div(int(3), sub(int(2), int(2))).value(), None);
    }
}
