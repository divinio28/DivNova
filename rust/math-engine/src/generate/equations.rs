//! Equations of the first degree.

use super::Maker;
use crate::equation::{linear, Equation, Side};
use crate::exercise::Part;
use crate::number::{gcd, show, Ratio};
use crate::say;
use crate::skill::Skill;

pub(super) fn part(skill: Skill, m: &mut Maker) -> Part {
    let equation = match skill {
        Skill::OneStep => one_step(m),
        Skill::TwoSteps => two_steps(m),
        Skill::BothSides => both_sides(m),
        Skill::EquationBrackets => brackets(m),
        _ => fractions(m),
    };
    let l = m.language;
    let question = say!(
        l,
        "Résolvez cette équation : que vaut x ?",
        "Solve this equation: what is x?"
    );
    let hint = match skill {
        Skill::OneStep => say!(
            l,
            "Quelle opération, faite des deux côtés, laisserait x tout seul ?",
            "Which operation, done on both sides, would leave x alone?"
        ),
        Skill::TwoSteps => say!(
            l,
            "Enlevez d'abord le nombre ajouté à x ou soustrait. Divisez ensuite.",
            "First remove the number added to x or subtracted. Then divide."
        ),
        Skill::BothSides => say!(
            l,
            "Regroupez les x d'un côté et les nombres de l'autre.",
            "Gather the x on one side and the numbers on the other."
        ),
        Skill::EquationBrackets => say!(
            l,
            "Commencez par développer les parenthèses.",
            "Start by expanding the brackets."
        ),
        _ => say!(
            l,
            "Multipliez les deux côtés par un même nombre pour enlever les dénominateurs.",
            "Multiply both sides by the same number to remove the denominators."
        ),
    };
    Part::new(question, equation.answer(), equation.steps(l), equation.mistakes(l))
        .formula(equation.text())
        .hint(hint)
}

fn whole(n: i128) -> Ratio {
    Ratio::from(n)
}

fn sides(m: &Maker, a: i128, b: i128, c: i128, d: i128) -> Equation {
    Equation {
        left: Side::linear(whole(a), whole(b), m.language),
        right: Side::linear(whole(c), whole(d), m.language),
    }
}

/// The solution: whole and positive, then negative, then a fraction.
fn root(m: &mut Maker) -> i128 {
    if m.difficulty == 1 {
        m.rng.int(1, 12)
    } else {
        m.rng.signed(12)
    }
}

fn one_step(m: &mut Maker) -> Equation {
    let x = root(m);
    let a = m.rng.int(2, 12);
    match (m.difficulty, m.rng.int(0, 2)) {
        (1, 0) | (2, 0) => sides(m, 1, a, 0, x + a),
        (1, 1) | (2, 1) => sides(m, 1, -a, 0, x - a),
        (1 | 2, _) => sides(m, a, 0, 0, a * x),
        (3, 0) => sides(m, -a, 0, 0, a * x),
        (3, _) => {
            // The unknown on the right.
            let e = sides(m, a, 0, 0, a * x);
            Equation {
                left: e.right,
                right: e.left,
            }
        }
        (_, _) => {
            // A solution that is not whole.
            let mut n = m.rng.signed(30);
            while n % a == 0 {
                n = m.rng.signed(30);
            }
            sides(m, a, 0, 0, n)
        }
    }
}

fn two_steps(m: &mut Maker) -> Equation {
    let x = root(m);
    let a = m.rng.int(2, m.by([6, 9, 12, 12]));
    let a = if m.difficulty > 2 && m.rng.coin() { -a } else { a };
    let b = if m.difficulty == 1 {
        m.rng.int(1, 12)
    } else {
        m.rng.signed(15)
    };
    let c = if m.difficulty == 4 {
        let mut c = m.rng.signed(30);
        while (c - b) % a == 0 {
            c = m.rng.signed(30);
        }
        c
    } else {
        a * x + b
    };
    sides(m, a, b, 0, c)
}

fn both_sides(m: &mut Maker) -> Equation {
    let x = root(m);
    let c = if m.difficulty > 2 {
        m.rng.signed(9)
    } else {
        m.rng.int(1, 6)
    };
    let gap = if m.difficulty > 2 {
        m.rng.signed(8)
    } else {
        m.rng.int(1, 6)
    };
    let a = if c + gap == 0 { c + gap + 1 } else { c + gap };
    let b = if m.difficulty == 1 {
        m.rng.int(1, 12)
    } else {
        m.rng.signed(15)
    };
    match m.difficulty {
        4 => match m.rng.int(0, 3) {
            0 => {
                let other = b + m.rng.signed(9);
                sides(m, c, b, c, other)
            }
            1 => {
                // Written differently, yet the same on both sides.
                let k = m.rng.int(2, 5);
                let same = linear(whole(c), whole(b), m.language);
                Equation {
                    left: Side {
                        text: format!("{k}({same})"),
                        a: whole(k * c),
                        b: whole(k * b),
                    },
                    right: Side::linear(whole(k * c), whole(k * b), m.language),
                }
            }
            _ => {
                let d = m.rng.signed(20);
                sides(m, a, b, c, d)
            }
        },
        _ => sides(m, a, b, c, a * x + b - c * x),
    }
}

fn bracket(m: &Maker, k: i128, a: i128, b: i128) -> Side {
    let inside = linear(whole(a), whole(b), m.language);
    Side {
        text: format!("{}({inside})", show(whole(k), m.language)),
        a: whole(k * a),
        b: whole(k * b),
    }
}

fn brackets(m: &mut Maker) -> Equation {
    let x = root(m);
    let k = m.rng.int(2, 7);
    let k = if m.difficulty > 2 && m.rng.coin() { -k } else { k };
    let b = if m.difficulty == 1 {
        m.rng.int(1, 9)
    } else {
        m.rng.signed(9)
    };
    let a = if m.difficulty == 1 { 1 } else { m.rng.int(1, 4) };
    let left = bracket(m, k, a, b);
    let value = k * (a * x + b);
    let right = match m.difficulty {
        1 | 2 => Side::linear(Ratio::ZERO, whole(value), m.language),
        3 => {
            let mut c = m.rng.signed(9);
            while c == k * a {
                c = m.rng.signed(9);
            }
            Side::linear(whole(c), whole(value - c * x), m.language)
        }
        _ => {
            let (j, e) = (m.rng.int(2, 6), m.rng.signed(6));
            let e = if j == k * a { e * 2 } else { e };
            bracket(m, j, 1, e)
        }
    };
    Equation { left, right }
}

fn fractions(m: &mut Maker) -> Equation {
    let l = m.language;
    let x = root(m);
    let d = m.rng.int(2, m.by([5, 8, 9, 9]));
    let b = if m.difficulty == 1 {
        m.rng.int(1, 9)
    } else {
        m.rng.signed(9)
    };
    let tail = |b: i128| {
        if b < 0 {
            format!("− {}", -b)
        } else {
            format!("+ {b}")
        }
    };
    let right = |v: Ratio| Side::linear(Ratio::ZERO, v, l);
    let Some(part) = Ratio::new(1, d) else {
        return sides(m, 1, 0, 0, 1);
    };
    match m.difficulty {
        // x/4 + 3 = 5
        1 | 2 => Equation {
            left: Side {
                text: format!("x/{d} {}", tail(b)),
                a: part,
                b: whole(b),
            },
            right: right(whole(x + b)),
        },
        3 => {
            let mut n = m.rng.int(2, 9);
            while gcd(n, d) != 1 {
                n = m.rng.int(2, 9);
            }
            let a = part * whole(n);
            Equation {
                left: Side::linear(a, whole(b), l),
                right: right(whole(n * x + b)),
            }
        }
        _ => {
            // x/3 + x/4 = 7
            let mut e = m.rng.int(2, 9);
            while e == d {
                e = m.rng.int(2, 9);
            }
            let sum = m.rng.coin();
            let other = Ratio::new(if sum { 1 } else { -1 }, e).unwrap_or(Ratio::ONE);
            Equation {
                left: Side {
                    text: format!("x/{d} {} x/{e}", if sum { '+' } else { '−' }),
                    a: part + other,
                    b: Ratio::ZERO,
                },
                right: right(whole(m.rng.signed(12))),
            }
        }
    }
}
