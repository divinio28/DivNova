//! Equations of the first degree, solved by doing the same thing to both sides.

use crate::exercise::{Answer, Mistake, Step};
use crate::number::{lcm, show, Ratio};
use crate::say;
use text_engine::Language;

/// One side: as written, and as `a x + b`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Side {
    pub(crate) text: String,
    pub(crate) a: Ratio,
    pub(crate) b: Ratio,
}

/// `3x + 5`, `−x`, `2/3 x − 1`, `7`.
pub(crate) fn linear(a: Ratio, b: Ratio, language: Language) -> String {
    let unknown = |a: Ratio| {
        if a == Ratio::ONE {
            "x".to_string()
        } else if a.is_whole() {
            format!("{}x", show(a, language))
        } else {
            let (n, d) = (a.numerator(), a.denominator());
            format!("{n}/{d} x")
        }
    };
    if a.is_zero() {
        return show(b, language);
    }
    let sign = if a.numerator() < 0 { "−" } else { "" };
    let first = format!("{sign}{}", unknown(a.abs()));
    match b.numerator() {
        0 => first,
        n if n > 0 => format!("{first} + {}", show(b, language)),
        _ => format!("{first} − {}", show(b.abs(), language)),
    }
}

impl Side {
    pub(crate) fn linear(a: Ratio, b: Ratio, language: Language) -> Self {
        Self {
            text: linear(a, b, language),
            a,
            b,
        }
    }

    /// Value for a given x.
    pub(crate) fn at(&self, x: Ratio) -> Ratio {
        self.a * x + self.b
    }

    fn times(&self, k: Ratio, language: Language) -> Self {
        Self::linear(self.a * k, self.b * k, language)
    }
}

pub(crate) struct Equation {
    pub(crate) left: Side,
    pub(crate) right: Side,
}

impl Equation {
    pub(crate) fn text(&self) -> String {
        format!("{} = {}", self.left.text, self.right.text)
    }

    pub(crate) fn answer(&self) -> Answer {
        let (a, b) = (self.left.a - self.right.a, self.right.b - self.left.b);
        match b.over(a) {
            Some(x) => Answer::Number(x),
            None if b.is_zero() => Answer::EveryNumber,
            None => Answer::NoSolution,
        }
    }

    /// Same operation on both sides until x is alone, then the check.
    pub(crate) fn steps(&self, language: Language) -> Vec<Step> {
        let mut steps: Vec<Step> = Vec::new();
        let (mut l, mut r) = (self.left.clone(), self.right.clone());
        let mut push = |rule: String, l: &Side, r: &Side| {
            let work = format!("{} = {}", l.text, r.text);
            if steps.last().is_none_or(|s: &Step| s.work != work) {
                steps.push(Step { rule, work });
            }
        };
        let (plain_l, plain_r) = (Side::linear(l.a, l.b, language), Side::linear(r.a, r.b, language));
        let has_brackets = l.text.contains('(') || r.text.contains('(');
        if has_brackets {
            (l, r) = (plain_l, plain_r);
            push(
                say!(
                    language,
                    "On développe : le nombre devant la parenthèse multiplie chaque terme. Puis on réduit chaque côté.",
                    "Expand: the number before the bracket multiplies every term. Then reduce each side."
                ),
                &l,
                &r,
            );
        }
        let common = [l.a, l.b, r.a, r.b].iter().fold(1, |m, v| lcm(m, v.denominator()));
        if common > 1 {
            let k = Ratio::from(common);
            (l, r) = (l.times(k, language), r.times(k, language));
            push(
                say!(
                    language,
                    "Pour enlever les dénominateurs, on multiplie chaque terme des deux côtés par {common}.",
                    "To remove the denominators, multiply every term on both sides by {common}."
                ),
                &l,
                &r,
            );
        }
        if !r.a.is_zero() {
            let term = linear(r.a.abs(), Ratio::ZERO, language);
            let adds = r.a.numerator() < 0;
            l = Side::linear(l.a - r.a, l.b, language);
            r = Side::linear(Ratio::ZERO, r.b, language);
            push(
                if adds {
                    say!(
                        language,
                        "On ajoute {term} des deux côtés pour regrouper les x à gauche.",
                        "Add {term} to both sides to gather the x on the left."
                    )
                } else {
                    say!(
                        language,
                        "On soustrait {term} des deux côtés pour regrouper les x à gauche.",
                        "Subtract {term} from both sides to gather the x on the left."
                    )
                },
                &l,
                &r,
            );
        }
        if l.a.is_zero() {
            let (left, right) = (l.text, r.text);
            steps.push(Step {
                rule: if l.b == r.b {
                    say!(
                        language,
                        "Les x ont disparu et {left} = {right} est toujours vrai : tous les nombres sont solutions.",
                        "The x are gone and {left} = {right} is always true: every number is a solution."
                    )
                } else {
                    say!(
                        language,
                        "Les x ont disparu et {left} = {right} est faux : aucun nombre n'est solution.",
                        "The x are gone and {left} = {right} is false: no number is a solution."
                    )
                },
                work: String::new(),
            });
            return steps;
        }
        if !l.b.is_zero() {
            let term = show(l.b.abs(), language);
            let adds = l.b.numerator() < 0;
            r = Side::linear(Ratio::ZERO, r.b - l.b, language);
            l = Side::linear(l.a, Ratio::ZERO, language);
            push(
                if adds {
                    say!(
                        language,
                        "On ajoute {term} des deux côtés.",
                        "Add {term} to both sides."
                    )
                } else {
                    say!(
                        language,
                        "On soustrait {term} des deux côtés.",
                        "Subtract {term} from both sides."
                    )
                },
                &l,
                &r,
            );
        }
        if l.a != Ratio::ONE {
            let by = show(l.a, language);
            r = Side::linear(Ratio::ZERO, r.b / l.a.numerator(), language);
            l = Side::linear(Ratio::ONE, Ratio::ZERO, language);
            push(
                say!(
                    language,
                    "On divise les deux côtés par {by}.",
                    "Divide both sides by {by}."
                ),
                &l,
                &r,
            );
        }
        let x = show(r.b, language);
        let (left, _) = self.replaced(r.b, language);
        steps.push(Step {
            rule: say!(
                language,
                "Vérification : si x vaut {x}, chaque côté de l'équation de départ vaut {left}.",
                "Check: when x is {x}, each side of the first equation is {left}."
            ),
            work: String::new(),
        });
        steps
    }

    /// What replacing x gives on each side.
    pub(crate) fn replaced(&self, x: Ratio, language: Language) -> (String, String) {
        (show(self.left.at(x), language), show(self.right.at(x), language))
    }

    /// Results of the usual mistakes.
    pub(crate) fn mistakes(&self, language: Language) -> Vec<Mistake> {
        let (l, r) = (&self.left, &self.right);
        let mut found = Vec::new();
        let mut add = |n: Ratio, d: Ratio, why: String| {
            if let Some(value) = n.over(d) {
                found.push(Mistake { value, why });
            }
        };
        let a = l.a - r.a;
        if !l.b.is_zero() {
            add(
                r.b + l.b,
                a,
                say!(
                    language,
                    "Erreur de signe : pour enlever un terme d'un côté, on fait l'opération contraire des deux côtés.",
                    "Sign error: to remove a term from one side, do the opposite operation on both sides."
                ),
            );
        }
        if !r.a.is_zero() {
            add(
                r.b - l.b,
                l.a + r.a,
                say!(
                    language,
                    "Les x de droite passent à gauche avec l'opération contraire : il fallait les soustraire, pas les ajouter.",
                    "The x on the right go to the left with the opposite operation: subtract them instead of adding them."
                ),
            );
        }
        if a != Ratio::ONE {
            add(
                r.b - l.b,
                Ratio::ONE,
                say!(
                    language,
                    "Il restait une étape : diviser par le nombre qui multiplie x.",
                    "One step was left: divide by the number that multiplies x."
                ),
            );
            add(
                r.b - l.b - a,
                Ratio::ONE,
                say!(
                    language,
                    "Le nombre devant x le multiplie : pour l'enlever on divise, on ne soustrait pas.",
                    "The number before x multiplies it: divide to remove it, do not subtract."
                ),
            );
        }
        add(
            l.b - r.b,
            a,
            say!(
                language,
                "Le nombre est bon, mais pas son signe. Reprenez les signes ligne par ligne.",
                "The number is right, its sign is not. Go through the signs line by line."
            ),
        );
        found
    }
}
