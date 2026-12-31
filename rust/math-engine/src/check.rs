//! Correction of an answer.

use crate::exercise::{Answer, Exercise, Part};
use crate::number::{gcd, show, Ratio};
use crate::say;
use text_engine::Language;

/// Letters a learner may type after a number, longest first.
const UNITS: &[&str] = &[
    "km/h", "m/s", "mm²", "cm²", "dm²", "km²", "m²", "cm³", "dm³", "m³", "mm2", "cm2", "dm2", "km2", "m2", "cm3",
    "dm3", "m3", "dam", "dag", "min", "mm", "cm", "dm", "hm", "km", "mg", "cg", "dg", "hg", "kg", "mL", "cL", "dL",
    "hL", "ha", "m", "g", "t", "L", "s", "h", "€", "%",
];

/// What the correction says of an answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Right.
    Right,
    /// Right value, in a form that is not the one asked for: not counted as wrong.
    Almost(String),
    /// Wrong, with what went wrong.
    Wrong(String),
    /// Not a number: nothing is counted.
    Unreadable(String),
}

/// What was typed: a number and perhaps a unit, or a special answer.
enum Typed {
    Number(Ratio, bool, Option<String>),
    None,
    Every,
}

fn read(text: &str) -> Option<Typed> {
    let text = text.trim();
    // `x = 3` is a natural answer to an equation.
    let text = match text.split_once('=') {
        Some((x, value)) if x.trim().eq_ignore_ascii_case("x") => value.trim(),
        Some(_) => return None,
        None => text,
    };
    match text.to_lowercase().as_str() {
        "∅" | "none" | "no solution" | "aucune" | "aucune solution" => return Some(Typed::None),
        "all" | "every number" | "tous" | "tous les nombres" | "ℝ" => return Some(Typed::Every),
        _ => {}
    }
    let (number, unit) = UNITS
        .iter()
        .find_map(|u| {
            text.strip_suffix(u)
                .map(|n| (n, Some(u.replace('2', "²").replace('3', "³"))))
        })
        .or_else(|| text.strip_prefix('€').map(|n| (n, Some("€".to_string()))))
        .unwrap_or((text, None));
    let reducible = number.split_once('/').is_some_and(|(n, d)| {
        let digits = |s: &str| s.trim().trim_start_matches(['-', '−', '–']).trim().parse::<i128>().ok();
        match (digits(n), digits(d)) {
            (Some(n), Some(d)) => gcd(n, d) > 1 || d == 1,
            _ => false,
        }
    });
    Some(Typed::Number(Ratio::read(number)?, reducible, unit))
}

/// Corrects the answer to one question of an exercise.
pub fn check(exercise: &Exercise, part: usize, typed: &str) -> Verdict {
    let l = exercise.language;
    let Some(part) = exercise.parts.get(part) else {
        return Verdict::Unreadable(String::new());
    };
    let Some(typed) = read(typed) else {
        return Verdict::Unreadable(say!(
            l,
            "Écrivez un nombre : par exemple 12, −3, 0,75 ou 3/4.",
            "Write a number, for instance 12, −3, 0.75 or 3/4."
        ));
    };
    match (part.answer, typed) {
        (Answer::NoSolution, Typed::None) | (Answer::EveryNumber, Typed::Every) => Verdict::Right,
        (Answer::Number(right) | Answer::Reduced(right), Typed::None | Typed::Every) => {
            let x = show(right, l);
            Verdict::Wrong(say!(
                l,
                "Cette équation a une solution, et une seule : les x ne disparaissent pas quand on les regroupe. Essayez {x}.",
                "This equation has one solution, and only one: the x do not vanish when they are gathered. Try {x}."
            ))
        }
        (Answer::NoSolution | Answer::EveryNumber, given) => Verdict::Wrong(special(part, &given, l)),
        (Answer::Number(right) | Answer::Reduced(right), Typed::Number(given, reducible, unit)) => {
            if let (Some(given), Some(wanted)) = (&unit, &part.unit) {
                if given != wanted {
                    return Verdict::Wrong(say!(
                        l,
                        "La réponse est demandée en {wanted}, pas en {given}.",
                        "The answer is wanted in {wanted}, not in {given}."
                    ));
                }
            }
            if given == right {
                if matches!(part.answer, Answer::Reduced(_)) && reducible {
                    return Verdict::Almost(say!(
                        l,
                        "La valeur est juste, mais la fraction peut encore être simplifiée.",
                        "The value is right, but the fraction can still be simplified."
                    ));
                }
                return Verdict::Right;
            }
            Verdict::Wrong(explain(part, given, right, l))
        }
    }
}

fn special(part: &Part, given: &Typed, l: Language) -> String {
    let end = part.steps.last().map_or("", |s| s.rule.as_str());
    match given {
        Typed::Number(x, ..) if part.answer == Answer::EveryNumber => {
            let x = show(*x, l);
            say!(
                l,
                "{x} convient, mais ce n'est pas le seul. {end}",
                "{x} works, but it is not the only one. {end}"
            )
        }
        _ => end.to_string(),
    }
}

/// Says which mistake gives this result, or else what can be proved about it.
fn explain(part: &Part, given: Ratio, right: Ratio, l: Language) -> String {
    if let Some(m) = part.mistakes.iter().find(|m| m.value == given) {
        return m.why.clone();
    }
    let equation = part.formula.as_ref().and_then(|f| crate::audit::sides(f, given));
    if let Some((left, right)) = equation {
        let (x, a, b) = (show(given, l), show(left, l), show(right, l));
        return say!(
            l,
            "Remplacez x par {x} dans l'équation : la gauche vaut {a} et la droite {b}. Elles devraient être égales.",
            "Replace x with {x} in the equation: the left side is {a} and the right side is {b}. They should be equal."
        );
    }
    if given == -right {
        return say!(
            l,
            "Le nombre est bon, mais pas son signe.",
            "The number is right, its sign is not."
        );
    }
    if right.inverse() == Some(given) {
        return say!(
            l,
            "Vous avez trouvé l'inverse : le numérateur et le dénominateur sont échangés.",
            "You found the inverse: the numerator and the denominator are swapped."
        );
    }
    let shift = (1..=3).find(|e| {
        let scale = Ratio::from(10i128.pow(*e));
        given == right * scale || given * scale == right
    });
    if shift.is_some() && !right.is_zero() {
        return say!(
            l,
            "Les chiffres sont bons, mais la virgule est mal placée.",
            "The digits are right, but the decimal point is in the wrong place."
        );
    }
    // Stopped too early: the result of a line before the last one.
    let reached = part.steps.iter().rev().skip(1).find(|s| {
        s.work
            .rsplit(" = ")
            .next()
            .and_then(crate::audit::exact)
            .is_some_and(|v| v == given)
    });
    if let Some(step) = reached {
        let work = &step.work;
        return say!(
            l,
            "C'est un résultat intermédiaire : {work}. Il reste une étape.",
            "That is a result on the way: {work}. There is one more step."
        );
    }
    let first = part.steps.first().map_or("", |s| s.work.as_str());
    if given > right {
        say!(
            l,
            "Le résultat est trop grand. Comparez votre première ligne avec celle-ci : {first}.",
            "The result is too large. Compare your first line with this one: {first}."
        )
    } else {
        say!(
            l,
            "Le résultat est trop petit. Comparez votre première ligne avec celle-ci : {first}.",
            "The result is too small. Compare your first line with this one: {first}."
        )
    }
}
