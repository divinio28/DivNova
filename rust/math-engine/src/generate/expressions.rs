//! Order of operations and fractions: an expression to work out.

use super::{mistake, Maker};
use crate::exercise::{Answer, Mistake, Part};
use crate::expr::{add, bin, div, int, mul, pow, sub, Expr, Op};
use crate::number::{gcd, lcm, Ratio};
use crate::say;
use crate::skill::Skill;

pub(super) fn part(skill: Skill, m: &mut Maker) -> Part {
    let (expression, mistakes) = match skill {
        Skill::Priorities => (priorities(m), vec![]),
        Skill::Brackets => (brackets(m), vec![]),
        Skill::Powers => (powers(m), vec![]),
        Skill::Signed => signed(m),
        Skill::Simplify => simplify(m),
        Skill::AddFractions => add_fractions(m),
        Skill::MultiplyFractions => multiply(m),
        _ => divide(m),
    };
    let language = m.language;
    let fractions = skill.id().starts_with("fraction");
    // The generators never divide by zero; the audit would refuse the exercise.
    let value = expression.value().unwrap_or(Ratio::ZERO);
    let mut all = mistakes;
    all.extend(expression.mistakes(language));
    let question = match (skill, fractions) {
        (Skill::Simplify, _) => say!(
            language,
            "Simplifiez la fraction autant que possible.",
            "Simplify the fraction as much as possible."
        ),
        (_, true) => say!(
            language,
            "Calculez. Donnez une fraction simplifiée ou un nombre entier.",
            "Work out. Give a simplified fraction or a whole number."
        ),
        _ => say!(language, "Calculez.", "Work out."),
    };
    let answer = if fractions {
        Answer::Reduced(value)
    } else {
        Answer::Number(value)
    };
    Part::new(question, answer, expression.steps(language), all)
        .formula(expression.text(language))
        .hint(expression.hint(language))
}

/// A product, or a division that ends well.
fn strong(m: &mut Maker, max: i128) -> Expr {
    let (a, b) = (m.rng.int(2, max), m.rng.int(2, max));
    if m.rng.coin() {
        mul(int(a), int(b))
    } else {
        div(int(a * b), int(b))
    }
}

fn weak(m: &mut Maker) -> Op {
    m.rng.pick(&[Op::Add, Op::Sub])
}

fn priorities(m: &mut Maker) -> Expr {
    let max = m.by([9, 12, 12, 15]);
    let first = strong(m, max);
    // Large enough to keep the first two difficulties above zero.
    let n = int(m.rng.int(2, 20) + if m.difficulty < 3 { max * max } else { 0 });
    let op = weak(m);
    match m.difficulty {
        1 if m.rng.coin() => add(first, int(m.rng.int(2, 20))),
        1 => bin(op, n, first),
        2 => {
            let second = int(m.rng.int(2, 15));
            let last = weak(m);
            bin(last, bin(op, n, first), second)
        }
        3 => {
            let second = strong(m, max);
            let last = weak(m);
            if m.rng.coin() {
                bin(last, bin(op, n, first), second)
            } else {
                bin(op, first, second)
            }
        }
        _ => {
            // Three factors in a row, read from left to right.
            let (a, b, c) = (m.rng.int(2, 9), m.rng.int(2, 9), m.rng.int(2, 9));
            let row = if m.rng.coin() {
                mul(div(int(a * b), int(b)), int(c))
            } else {
                div(mul(int(a * c), int(b)), int(c))
            };
            let second = strong(m, max);
            let last = weak(m);
            bin(last, bin(op, n, row), second)
        }
    }
}

fn brackets(m: &mut Maker) -> Expr {
    let r = |m: &mut Maker, low, high| m.rng.int(low, high);
    let (a, b, c, d) = (r(m, 5, 20), r(m, 2, 9), r(m, 2, 9), r(m, 2, 9));
    let inside = if m.rng.coin() {
        add(int(a), int(b))
    } else {
        sub(int(a + b), int(b + 1))
    };
    match m.difficulty {
        1 if m.rng.coin() => mul(inside, int(c)),
        1 => mul(int(c), inside),
        2 => {
            let op = weak(m);
            if m.rng.coin() {
                bin(op, mul(int(c), inside), int(d))
            } else {
                sub(int(a + 40), inside)
            }
        }
        3 => {
            let other = sub(int(b + d), int(d - 1));
            if m.rng.coin() {
                mul(inside, other)
            } else {
                // (c × k − c × j) ÷ c
                let (k, j) = (r(m, 6, 12), r(m, 1, 5));
                add(div(sub(int(c * k), int(c * j)), int(c)), int(a))
            }
        }
        _ => {
            let deep = sub(int(a + b + c), add(int(b), int(c)));
            let op = weak(m);
            if m.rng.coin() {
                bin(op, mul(deep, int(d)), int(b))
            } else {
                mul(int(d), sub(int(a * 3), mul(int(2), sub(int(a), int(b.min(4))))))
            }
        }
    }
}

fn powers(m: &mut Maker) -> Expr {
    let (a, b, c) = (m.rng.int(2, 9), m.rng.int(2, 10), m.rng.int(2, 9));
    let small = m.rng.int(2, 5);
    let op = weak(m);
    match m.difficulty {
        1 if m.rng.coin() => add(pow(int(b), 2), int(a)),
        1 => bin(op, pow(int(b + 2), 2), int(a.min(4))),
        2 if m.rng.coin() => mul(int(a), pow(int(b), 2)),
        2 => add(pow(int(small), 3), mul(int(a), int(c))),
        3 if m.rng.coin() => bin(op, pow(add(int(a), int(small)), 2), int(c)),
        3 => bin(op, mul(int(a), pow(int(small), 2)), pow(int(c), 2)),
        _ if m.rng.coin() => bin(op, pow(int(small), 3), mul(int(a), pow(int(c), 2))),
        _ => bin(
            op,
            pow(sub(int(a), int(if a == b { b + 3 } else { b })), 2),
            mul(int(c), pow(int(small), 3)),
        ),
    }
}

fn signed(m: &mut Maker) -> (Expr, Vec<Mistake>) {
    let l = m.language;
    let (a, b, c, d) = (m.rng.int(2, 12), m.rng.int(2, 12), m.rng.int(2, 12), m.rng.int(2, 6));
    let e = match m.difficulty {
        1 if m.rng.coin() => sub(int(a), int(a + b)),
        1 => add(int(-a), int(b)),
        2 if m.rng.coin() => sub(int(m.rng.signed(12)), int(-b)),
        2 => mul(int(-a), int(m.rng.signed(12))),
        3 if m.rng.coin() => sub(mul(int(-a), int(-d)), int(b)),
        3 => add(sub(int(-a), int(-b)), mul(int(-c), int(d))),
        _ if m.rng.coin() => sub(mul(pow(int(-d), 2), int(m.rng.signed(9))), int(-c)),
        _ => add(mul(int(m.rng.signed(9)), sub(int(b), int(b + d))), pow(int(-d), 3)),
    };
    let value = e.value().unwrap_or(Ratio::ZERO);
    let mut found = vec![mistake(
        -value,
        say!(
            l,
            "Le nombre est bon, mais pas son signe. Reprenez les signes un par un.",
            "The number is right, its sign is not. Go through the signs one by one."
        ),
    )];
    if let Some(v) = without_signs(&e).value() {
        found.push(mistake(
            v,
            say!(
                l,
                "Vous avez laissé de côté les signes moins des nombres négatifs.",
                "You left out the minus signs of the negative numbers."
            ),
        ));
    }
    (e, found)
}

fn without_signs(e: &Expr) -> Expr {
    match e {
        Expr::Num(v) => Expr::Num(v.abs()),
        Expr::Frac(n, d) => Expr::Frac(n.abs(), *d),
        Expr::Bin(op, a, b) => bin(*op, without_signs(a), without_signs(b)),
        Expr::Pow(a, p) => pow(without_signs(a), *p),
    }
}

fn simplify(m: &mut Maker) -> (Expr, Vec<Mistake>) {
    let l = m.language;
    let (n, d) = m.rng.proper(m.by([7, 9, 12, 15]), m.difficulty == 4);
    let k = match m.difficulty {
        1 => m.rng.pick(&[2, 3, 5, 10]),
        2 => m.rng.int(2, 9),
        3 => m.rng.pick(&[6, 8, 9, 10, 12, 14, 15, 18]),
        _ => m.rng.pick(&[12, 15, 16, 18, 21, 24, 28, 30, 36]),
    };
    let wrong = |a: i128, b: i128, why: String| Ratio::new(a, b).map(|v| mistake(v, why));
    let found = [
        wrong(
            n,
            d * k,
            say!(
                l,
                "Vous n'avez divisé que le numérateur. Il faut diviser les deux par le même nombre.",
                "You divided the numerator only. Divide both by the same number."
            ),
        ),
        wrong(
            n * k,
            d,
            say!(
                l,
                "Vous n'avez divisé que le dénominateur. Il faut diviser les deux par le même nombre.",
                "You divided the denominator only. Divide both by the same number."
            ),
        ),
        wrong(
            d,
            n,
            say!(
                l,
                "Vous avez inversé la fraction.",
                "You turned the fraction upside down."
            ),
        ),
    ];
    (Expr::Frac(n * k, d * k), found.into_iter().flatten().collect())
}

/// Two denominators whose common multiple stays within reach.
fn denominators(m: &mut Maker) -> (i128, i128) {
    loop {
        let (a, b) = (m.rng.int(2, 12), m.rng.int(2, 12));
        let good = match m.difficulty {
            2 => a != b && (a % b == 0 || b % a == 0),
            _ => a % b != 0 && b % a != 0 && lcm(a, b) <= 60,
        };
        if good {
            return (a, b);
        }
    }
}

fn over(m: &mut Maker, d: i128) -> i128 {
    loop {
        let n = m.rng.int(1, d + 2);
        if gcd(n, d) == 1 {
            return n;
        }
    }
}

fn add_fractions(m: &mut Maker) -> (Expr, Vec<Mistake>) {
    let l = m.language;
    let (mut b, mut d) = if m.difficulty == 1 {
        let d = m.rng.int(3, 12);
        (d, d)
    } else {
        denominators(m)
    };
    let (mut a, mut c) = (over(m, b), over(m, d));
    let op = weak(m);
    if op == Op::Sub && m.difficulty < 4 && a * d < c * b {
        // No negative result before difficulty 4.
        (a, b, c, d) = (c, d, a, b);
    }
    let two = bin(op, Expr::Frac(a, b), Expr::Frac(c, d));
    let signed = |x: i128| if op == Op::Add { x } else { -x };
    let mut found = Vec::new();
    if let Some(v) = Ratio::new(a + signed(c), b + signed(d)) {
        found.push(mistake(
            v,
            say!(
                l,
                "Vous avez calculé avec les dénominateurs. Ils disent la taille des parts : il faut la même des deux côtés, et on la garde.",
                "You worked with the denominators. They give the size of the parts: it must be the same on both sides, and it is kept."
            ),
        ));
    }
    if b != d {
        for under in [b, d, lcm(b, d)] {
            if let Some(v) = Ratio::new(a + signed(c), under) {
                found.push(mistake(
                    v,
                    say!(
                        l,
                        "Vous avez changé les dénominateurs sans changer les numérateurs : une fraction garde sa valeur si on multiplie les deux par le même nombre.",
                        "You changed the denominators but not the numerators: a fraction keeps its value when both are multiplied by the same number."
                    ),
                ));
            }
        }
    }
    let opposite = bin(
        if op == Op::Add { Op::Sub } else { Op::Add },
        Expr::Frac(a, b),
        Expr::Frac(c, d),
    );
    if m.difficulty < 4 {
        if let Some(v) = opposite.value() {
            found.push(mistake(
                v,
                say!(
                    l,
                    "Vous avez confondu l'addition et la soustraction. Relisez le signe.",
                    "You mixed up addition and subtraction. Look at the sign again."
                ),
            ));
        }
        return (two, found);
    }
    let third = if m.rng.coin() {
        int(m.rng.int(1, 4))
    } else {
        Expr::Frac(over(m, b), b)
    };
    let last = weak(m);
    (bin(last, two, third), vec![])
}

fn multiply(m: &mut Maker) -> (Expr, Vec<Mistake>) {
    let l = m.language;
    let max = m.by([6, 9, 12, 12]);
    let (a, b) = m.rng.proper(max, m.difficulty > 2);
    let (c, d) = if m.difficulty == 1 {
        (m.rng.int(2, 9), 1)
    } else {
        m.rng.proper(max, m.difficulty > 2)
    };
    let second = if d == 1 { int(c) } else { Expr::Frac(c, d) };
    let mut found = Vec::new();
    if d == 1 {
        found.extend(Ratio::new(a * c, b * c).map(|v| {
            mistake(
                v,
                say!(
                    l,
                    "Vous avez multiplié le numérateur et le dénominateur par {c} : la fraction n'a pas changé. Seul le numérateur est multiplié.",
                    "You multiplied both the numerator and the denominator by {c}: the fraction did not change. Only the numerator is multiplied."
                ),
            )
        }));
    } else {
        found.extend(Ratio::new(a * d, b * c).map(|v| {
            mistake(
                v,
                say!(
                    l,
                    "Vous avez multiplié en croix, comme pour une division. Ici : numérateur par numérateur, dénominateur par dénominateur.",
                    "You multiplied across, as for a division. Here: numerator by numerator, denominator by denominator."
                ),
            )
        }));
    }
    if m.difficulty == 4 {
        let sign = if m.rng.coin() { -1 } else { 1 };
        let (e, f) = m.rng.proper(9, false);
        return (mul(mul(Expr::Frac(sign * a, b), second), Expr::Frac(e, f)), vec![]);
    }
    found.extend(add(Expr::Frac(a, b), second.clone()).value().map(|v| {
        mistake(
            v,
            say!(
                l,
                "Vous avez additionné au lieu de multiplier.",
                "You added instead of multiplying."
            ),
        )
    }));
    (mul(Expr::Frac(a, b), second), found)
}

fn divide(m: &mut Maker) -> (Expr, Vec<Mistake>) {
    let l = m.language;
    let max = m.by([6, 9, 12, 12]);
    let (a, b) = m.rng.proper(max, m.difficulty > 2);
    let (c, d) = match m.difficulty {
        1 => (m.rng.int(2, 6), 1),
        _ => m.rng.proper(max, m.difficulty > 2),
    };
    let sign = if m.difficulty == 4 { m.rng.pick(&[1, -1]) } else { 1 };
    let second = if d == 1 { int(c) } else { Expr::Frac(sign * c, d) };
    let e = if m.difficulty == 3 && m.rng.coin() {
        div(int(a), second.clone())
    } else {
        div(Expr::Frac(a, b), second.clone())
    };
    let mut found = Vec::new();
    if let Expr::Bin(_, first, _) = &e {
        found.extend(mul((**first).clone(), second.clone()).value().map(|v| {
            mistake(
                v,
                say!(
                    l,
                    "Vous avez multiplié sans inverser. Diviser par une fraction, c'est multiplier par son inverse.",
                    "You multiplied without inverting. Dividing by a fraction is multiplying by its inverse."
                ),
            )
        }));
    }
    found.extend(e.value().and_then(Ratio::inverse).map(|v| {
        mistake(
            v,
            say!(
                l,
                "Vous avez inversé la première fraction. C'est la seconde, celle par laquelle on divise, qu'il faut inverser.",
                "You inverted the first fraction. The second one, the one you divide by, is the one to invert."
            ),
        )
    }));
    (e, found)
}
