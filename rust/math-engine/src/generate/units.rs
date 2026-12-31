//! Conversions and calculations with units.

use super::{mistake, step, Maker};
use crate::exercise::{Answer, Part, Step};
use crate::number::Ratio;
use crate::say;
use crate::skill::Skill;

/// Units of one kind, with their size in the smallest one.
type Scale = &'static [(&'static str, i128)];

const LENGTH: Scale = &[
    ("mm", 1),
    ("cm", 10),
    ("dm", 100),
    ("m", 1000),
    ("dam", 10_000),
    ("hm", 100_000),
    ("km", 1_000_000),
];
const MASS: Scale = &[
    ("mg", 1),
    ("cg", 10),
    ("dg", 100),
    ("g", 1000),
    ("dag", 10_000),
    ("hg", 100_000),
    ("kg", 1_000_000),
    ("t", 1_000_000_000),
];
const CAPACITY: Scale = &[("mL", 1), ("cL", 10), ("dL", 100), ("L", 1000), ("hL", 100_000)];
const AREA: Scale = &[
    ("mm²", 1),
    ("cm²", 100),
    ("dm²", 10_000),
    ("m²", 1_000_000),
    ("ha", 10_000_000_000),
    ("km²", 1_000_000_000_000),
];
const VOLUME: Scale = &[("cm³", 1), ("dm³", 1000), ("m³", 1_000_000)];

pub(super) fn part(skill: Skill, m: &mut Maker) -> Part {
    match skill {
        Skill::Convert => {
            let scale = m.rng.pick(&[LENGTH, MASS, CAPACITY]);
            convert(m, scale, 1000)
        }
        Skill::ConvertArea => {
            let scale = if m.rng.int(0, 2) == 0 { VOLUME } else { AREA };
            convert(m, scale, 1_000_000)
        }
        Skill::ConvertTime => time(m),
        Skill::UnitSum => sum(m),
        _ => speed(m),
    }
}

fn whole(n: i128) -> Ratio {
    Ratio::from(n)
}

/// A number to convert, with more decimals when it is harder.
fn quantity(m: &mut Maker) -> Ratio {
    match m.difficulty {
        1 => whole(m.rng.int(2, 60)),
        2 => whole(m.rng.int(2, 500)) / 10,
        3 => whole(m.rng.int(2, 900)) / m.rng.pick(&[1, 10, 100]),
        _ => whole(m.rng.int(11, 9000)) / m.rng.pick(&[10, 100, 1000]),
    }
}

/// How one unit is worth another, always with a whole number.
fn worth(m: &Maker, large: &str, small: &str, factor: i128) -> String {
    let f = m.n(whole(factor));
    format!("1 {large} = {f} {small}")
}

/// Working of a conversion: multiply towards a smaller unit, divide otherwise.
fn conversion(m: &Maker, value: Ratio, from: (&str, i128), to: (&str, i128)) -> (Ratio, Step) {
    let l = m.language;
    let down = from.1 >= to.1;
    let factor = if down { from.1 / to.1 } else { to.1 / from.1 };
    let result = if down { value * whole(factor) } else { value / factor };
    let (tv, tf, tr) = (m.n(value), m.n(whole(factor)), m.n(result));
    let (from, to) = (from.0, to.0);
    let rule = if down {
        let worth = worth(m, from, to, factor);
        say!(
            l,
            "{worth}. L'unité d'arrivée est plus petite : il en faut plus, on multiplie.",
            "{worth}. The new unit is smaller: more are needed, so multiply."
        )
    } else {
        let worth = worth(m, to, from, factor);
        say!(
            l,
            "{worth}. L'unité d'arrivée est plus grande : il en faut moins, on divise.",
            "{worth}. The new unit is larger: fewer are needed, so divide."
        )
    };
    let sign = if down { '×' } else { '÷' };
    (result, step(rule, format!("{tv} {sign} {tf} = {tr}")))
}

fn convert(m: &mut Maker, scale: Scale, most: i128) -> Part {
    let l = m.language;
    let usual = |u: &str| !matches!(u, "dam" | "hm" | "cg" | "dg" | "dag" | "hg" | "dm");
    let (from, to, value) = loop {
        let (i, j) = (
            m.rng.int(0, scale.len() as i128 - 1) as usize,
            m.rng.int(0, scale.len() as i128 - 1) as usize,
        );
        let (from, to) = (scale[i], scale[j]);
        let value = quantity(m);
        let down = from.1 > to.1;
        let factor = if down { from.1 / to.1 } else { to.1 / from.1 };
        // First towards a smaller unit, with usual units.
        let easy = m.difficulty > 1 || (down && usual(from.0) && usual(to.0));
        let far = if m.difficulty < 3 { most } else { most * 1000 };
        // Five decimals or a very long number would test patience, not units.
        let result = if down { value * whole(factor) } else { value / factor };
        let readable = result.decimals().is_some_and(|d| d <= 4) && result < whole(1_000_000_000);
        if i != j && easy && factor <= far && readable {
            break (from, to, value);
        }
    };
    let (result, first) = conversion(m, value, from, to);
    let down = from.1 > to.1;
    let factor = if down { from.1 / to.1 } else { to.1 / from.1 };
    let (f, tv) = (m.n(whole(factor)), m.n(value));
    let mut mistakes = vec![mistake(
        if down { value / factor } else { value * whole(factor) },
        if down {
            say!(
                l,
                "Vous avez divisé au lieu de multiplier : {to} est plus petit que {from}, il en faut donc plus.",
                "You divided instead of multiplying: {to} is smaller than {from}, so more are needed.",
                from = from.0,
                to = to.0
            )
        } else {
            say!(
                l,
                "Vous avez multiplié au lieu de diviser : {to} est plus grand que {from}, il en faut donc moins.",
                "You multiplied instead of dividing: {to} is larger than {from}, so fewer are needed.",
                from = from.0,
                to = to.0
            )
        },
    )];
    // The factor of lengths used for areas or volumes.
    let power = if from.0.ends_with('²') || to.0.ends_with('²') {
        2
    } else {
        u32::from(from.0.ends_with('³')) * 3
    };
    if power > 0 && from.0 != "ha" && to.0 != "ha" {
        let base = (1..=6).map(|e| 10i128.pow(e)).find(|b| b.pow(power) == factor);
        if let Some(base) = base {
            let tb = m.n(whole(base));
            mistakes.push(mistake(
                if down { value * whole(base) } else { value / base },
                if power == 2 {
                    say!(
                        l,
                        "Vous avez utilisé {tb}, le rapport entre les longueurs. Pour des aires, il faut {tb} × {tb} = {f}.",
                        "You used {tb}, which is for lengths. For areas, use {tb} × {tb} = {f}."
                    )
                } else {
                    say!(
                        l,
                        "Vous avez utilisé {tb}, le rapport entre les longueurs. Pour des volumes, il faut {tb} × {tb} × {tb} = {f}.",
                        "You used {tb}, which is for lengths. For volumes, use {tb} × {tb} × {tb} = {f}."
                    )
                },
            ));
        }
    }
    for (wrong, more) in [(10, true), (10, false), (100, true), (100, false)] {
        mistakes.push(mistake(
            if more { result * whole(wrong) } else { result / wrong },
            say!(
                l,
                "Les chiffres sont bons, mais pas la place de la virgule. Reprenez le rapport entre les deux unités : {f}.",
                "The digits are right, the decimal point is not. Check the factor between the two units again: {f}."
            ),
        ));
    }
    Part::new(
        say!(
            l,
            "Convertissez {tv} {from} en {to}.",
            "Convert {tv} {from} to {to}.",
            from = from.0,
            to = to.0
        ),
        Answer::Number(result),
        vec![first],
        mistakes,
    )
    .unit(to.0)
    .hint(say!(
        l,
        "Combien de fois la plus petite des deux unités tient-elle dans la plus grande ?",
        "How many times does the smaller of the two units fit in the larger one?"
    ))
}

fn time(m: &mut Maker) -> Part {
    let l = m.language;
    let minutes = |m: &mut Maker| 5 * m.rng.int(1, 11);
    match m.difficulty {
        1 => {
            let (from, to, factor) =
                m.rng
                    .pick(&[("h", "min", 60), ("min", "s", 60), ("h", "s", 3600), ("days", "h", 24)]);
            let n = m.rng.int(2, if factor == 3600 { 5 } else { 12 });
            let from = if from == "days" {
                say!(l, "jours", "days")
            } else {
                from.to_string()
            };
            let one = if factor == 24 {
                say!(l, "1 jour", "1 day")
            } else {
                format!("1 {from}")
            };
            let (tn, tf, value) = (m.n(whole(n)), m.n(whole(factor)), whole(n * factor));
            let tv = m.n(value);
            Part::new(
                say!(l, "Convertissez {tn} {from} en {to}.", "Convert {tn} {from} to {to}."),
                Answer::Number(value),
                vec![step(
                    say!(l, "{one} = {tf} {to} : on multiplie.", "{one} = {tf} {to}: multiply."),
                    format!("{tn} × {tf} = {tv}"),
                )],
                vec![hundred(m, whole(n * 100))],
            )
            .unit(to)
            .hint(say!(
                l,
                "Combien de {to} y a-t-il dans {one} ?",
                "How many {to} are there in {one}?"
            ))
        }
        2 => {
            let (h, min) = (m.rng.int(1, 9), minutes(m));
            let value = whole(h * 60 + min);
            let (tv, th, inside) = (m.n(value), h, m.n(whole(h * 60)));
            Part::new(
                say!(
                    l,
                    "Convertissez {th} h {min} min en minutes.",
                    "Convert {th} h {min} min to minutes."
                ),
                Answer::Number(value),
                vec![
                    step(
                        say!(l, "Une heure compte 60 minutes.", "An hour has 60 minutes."),
                        format!("{th} × 60 = {inside}"),
                    ),
                    step(
                        say!(l, "On ajoute les minutes.", "Add the minutes."),
                        format!("{inside} + {min} = {tv}"),
                    ),
                ],
                vec![
                    hundred(m, whole(h * 100 + min)),
                    mistake(
                        whole(h * 60),
                        say!(
                            l,
                            "Vous avez oublié d'ajouter les {min} minutes.",
                            "You forgot to add the {min} minutes."
                        ),
                    ),
                    mistake(
                        whole(h + min),
                        say!(
                            l,
                            "Vous avez ajouté des heures et des minutes sans les convertir.",
                            "You added hours and minutes without converting them."
                        ),
                    ),
                ],
            )
            .unit("min")
        }
        3 => {
            // A decimal number of hours is not hours and minutes.
            let quarters = m.rng.int(1, 9);
            let hours = whole(quarters) + whole(m.rng.pick(&[25, 50, 75, 20, 40, 60, 80, 10, 30, 70, 90])) / 100;
            let value = hours * whole(60);
            let (th, tv) = (m.n(hours), m.n(value));
            let decimals = hours - whole(quarters);
            Part::new(
                say!(l, "Convertissez {th} h en minutes.", "Convert {th} h to minutes."),
                Answer::Number(value),
                vec![step(
                    say!(
                        l,
                        "Une heure compte 60 minutes : on multiplie.",
                        "An hour has 60 minutes: multiply."
                    ),
                    format!("{th} × 60 = {tv}"),
                )],
                vec![
                    mistake(
                        whole(quarters * 60) + decimals * whole(100),
                        say!(
                            l,
                            "Les décimales d'une heure ne sont pas des minutes : 0,5 h vaut 30 minutes, pas 50.",
                            "The decimals of an hour are not minutes: 0.5 h is 30 minutes, not 50."
                        ),
                    ),
                    hundred(m, hours * whole(100)),
                ],
            )
            .unit("min")
        }
        _ => {
            let (h1, m1, h2, m2) = (m.rng.int(1, 6), minutes(m), m.rng.int(1, 6), minutes(m));
            let (a, b) = (h1 * 60 + m1, h2 * 60 + m2);
            let value = whole(a + b);
            let (ta, tb, tv) = (m.n(whole(a)), m.n(whole(b)), m.n(value));
            Part::new(
                say!(
                    l,
                    "Un travail dure {h1} h {m1} min, un autre {h2} h {m2} min. Combien de minutes durent-ils en tout ?",
                    "One job takes {h1} h {m1} min, another {h2} h {m2} min. How many minutes do they take in all?"
                ),
                Answer::Number(value),
                vec![
                    step(
                        say!(l, "On convertit la première durée.", "Convert the first duration."),
                        format!("{h1} × 60 + {m1} = {ta}"),
                    ),
                    step(
                        say!(l, "On convertit la seconde.", "Convert the second one."),
                        format!("{h2} × 60 + {m2} = {tb}"),
                    ),
                    step(say!(l, "On ajoute.", "Add."), format!("{ta} + {tb} = {tv}")),
                ],
                vec![
                    hundred(m, whole((h1 + h2) * 100 + m1 + m2)),
                    mistake(
                        whole((h1 + h2) * 60),
                        say!(l, "Vous avez oublié les minutes.", "You forgot the minutes."),
                    ),
                ],
            )
            .unit("min")
        }
    }
}

fn hundred(m: &Maker, value: Ratio) -> crate::exercise::Mistake {
    let l = m.language;
    mistake(
        value,
        say!(
            l,
            "Vous avez compté 100 au lieu de 60 (ou de 24) : les durées ne sont pas décimales.",
            "You counted 100 instead of 60 (or 24): durations are not decimal."
        ),
    )
}

fn sum(m: &mut Maker) -> Part {
    let l = m.language;
    let scale = m.rng.pick(&[LENGTH, MASS, CAPACITY]);
    let usual: Vec<(&str, i128)> = scale
        .iter()
        .copied()
        .filter(|(u, _)| !matches!(*u, "dam" | "hm" | "cg" | "dg" | "dag" | "hg" | "dm" | "hL" | "mg" | "t"))
        .collect();
    let (large, small) = loop {
        let (a, b) = (m.rng.pick(&usual), m.rng.pick(&usual));
        if a.1 > b.1 && a.1 / b.1 <= 1000 {
            break (a, b);
        }
    };
    let factor = large.1 / small.1;
    let a = if m.difficulty == 1 {
        m.rng.ratio(2, 20)
    } else {
        whole(m.rng.int(11, 99)) / 10
    };
    let b = whole(m.rng.int(2, factor.min(95)) * if factor == 1000 { 10 } else { 1 });
    let minus = m.difficulty > 2 && m.rng.coin() && a * whole(factor) > b;
    // In the small unit first, then in the large one.
    let in_large = match m.difficulty {
        1 => false,
        2 => m.rng.coin(),
        _ => true,
    };
    let (to, other) = if in_large { (large, small) } else { (small, large) };
    let (moved, first) = conversion(m, if in_large { b } else { a }, other, to);
    let (x, y) = if in_large { (a, moved) } else { (moved, b) };
    let signed = |v: Ratio| if minus { -v } else { v };
    let sign = if minus { '−' } else { '+' };
    let once = x + signed(y);
    let (ta, tb, tx, ty, to1) = (m.n(a), m.n(b), m.n(x), m.n(y), m.n(once));
    let mut steps = vec![
        first,
        step(
            say!(
                l,
                "Les deux quantités ont la même unité : on calcule.",
                "Both amounts have the same unit: work it out."
            ),
            format!("{tx} {sign} {ty} = {to1}"),
        ),
    ];
    let mut value = once;
    let mut formula = format!("{ta} {} {sign} {tb} {}", large.0, small.0);
    if m.difficulty == 4 {
        let times = m.rng.int(2, 9);
        value = once * whole(times);
        formula = format!("{times} × ({formula})");
        let tv = m.n(value);
        steps.push(step(
            say!(
                l,
                "On multiplie le résultat par {times}.",
                "Multiply the result by {times}."
            ),
            format!("{to1} × {times} = {tv}"),
        ));
    }
    let to = to.0;
    let mistakes = vec![
        mistake(
            a + signed(b),
            say!(
                l,
                "Vous avez calculé avec {ta} et {tb} sans les mettre dans la même unité.",
                "You worked with {ta} and {tb} without giving them the same unit."
            ),
        ),
        mistake(
            once,
            say!(
                l,
                "Il reste à multiplier par le nombre devant la parenthèse.",
                "It still has to be multiplied by the number before the bracket."
            ),
        ),
        mistake(
            x - signed(y),
            say!(
                l,
                "Vous avez confondu l'addition et la soustraction.",
                "You mixed up addition and subtraction."
            ),
        ),
    ];
    Part::new(
        say!(
            l,
            "Calculez et donnez le résultat en {to}.",
            "Work out and give the result in {to}."
        ),
        Answer::Number(value),
        steps,
        mistakes,
    )
    .formula(formula)
    .unit(to)
}

fn speed(m: &mut Maker) -> Part {
    let l = m.language;
    let v = match m.difficulty {
        1 => m.rng.int(3, 20) * 5,
        _ => m.rng.int(2, 24) * 6,
    };
    match m.difficulty {
        1 => {
            let t = m.rng.int(2, 9);
            let value = whole(v * t);
            let tv = m.n(value);
            Part::new(
                say!(
                    l,
                    "On avance à {v} km/h pendant {t} h. Quelle distance parcourt-on ?",
                    "Something moves at {v} km/h for {t} h. What distance does it cover?"
                ),
                Answer::Number(value),
                vec![step(
                    say!(
                        l,
                        "{v} km/h veut dire {v} km chaque heure : distance = vitesse × durée.",
                        "{v} km/h means {v} km every hour: distance = speed × time."
                    ),
                    format!("{v} × {t} = {tv}"),
                )],
                vec![
                    mistake(
                        whole(v) / t,
                        say!(
                            l,
                            "Vous avez divisé : la distance augmente avec la durée, on multiplie.",
                            "You divided: distance grows with time, so multiply."
                        ),
                    ),
                    mistake(
                        whole(v + t),
                        say!(
                            l,
                            "On n'ajoute pas une vitesse et une durée : on les multiplie.",
                            "A speed and a time are not added: multiply them."
                        ),
                    ),
                ],
            )
            .unit("km")
        }
        2 => {
            let t = m.rng.int(2, 9);
            let d = v * t;
            let td = m.n(whole(d));
            Part::new(
                say!(
                    l,
                    "On parcourt {td} km en {t} h. Quelle est la vitesse moyenne ?",
                    "{td} km are covered in {t} h. What is the average speed?"
                ),
                Answer::Number(whole(v)),
                vec![step(
                    say!(
                        l,
                        "La vitesse dit combien de kilomètres on fait en une heure : distance ÷ durée.",
                        "Speed says how many kilometres are covered in one hour: distance ÷ time."
                    ),
                    format!("{td} ÷ {t} = {v}"),
                )],
                vec![mistake(
                    whole(d * t),
                    say!(
                        l,
                        "Vous avez multiplié : la vitesse est la distance divisée par la durée.",
                        "You multiplied: speed is distance divided by time."
                    ),
                )],
            )
            .unit("km/h")
        }
        3 => {
            let min = m.rng.pick(&[10, 15, 20, 30, 40, 45, 50, 70, 80, 90, 100, 150]);
            let value = whole(v) * whole(min) / 60;
            let far = whole(v * min);
            let (tv, tf) = (m.n(value), m.n(far));
            Part::new(
                say!(
                    l,
                    "On avance à {v} km/h pendant {min} minutes. Quelle distance parcourt-on ?",
                    "Something moves at {v} km/h for {min} minutes. What distance does it cover?"
                ),
                Answer::Number(value),
                vec![
                    step(
                        say!(
                            l,
                            "La vitesse est par heure et la durée en minutes. On multiplie, puis on divise par 60.",
                            "The speed is per hour and the time in minutes. Multiply, then divide by 60."
                        ),
                        format!("{v} × {min} = {tf}"),
                    ),
                    step(
                        say!(l, "On revient aux heures.", "Go back to hours."),
                        format!("{tf} ÷ 60 = {tv}"),
                    ),
                ],
                vec![
                    mistake(
                        far,
                        say!(
                            l,
                            "La durée est en minutes et la vitesse par heure : il fallait convertir.",
                            "The time is in minutes and the speed per hour: a conversion was needed."
                        ),
                    ),
                    mistake(
                        whole(v) * whole(min) / 100,
                        say!(
                            l,
                            "Une heure compte 60 minutes, pas 100.",
                            "An hour has 60 minutes, not 100."
                        ),
                    ),
                ],
            )
            .unit("km")
        }
        _ => {
            let up = m.rng.coin();
            let k = m.rng.int(1, 40);
            let (from, to, value, result) = if up {
                ("m/s", "km/h", whole(k) / 2, whole(k * 18) / 10)
            } else {
                ("km/h", "m/s", whole(k * 18) / 10, whole(k) / 2)
            };
            let (tv, tr) = (m.n(value), m.n(result));
            let steps = if up {
                let hour = m.n(value * whole(3600));
                vec![
                    step(
                        say!(
                            l,
                            "Une heure compte 3600 secondes : on cherche les mètres parcourus en une heure.",
                            "An hour has 3600 seconds: find the metres covered in one hour."
                        ),
                        format!("{tv} × 3600 = {hour}"),
                    ),
                    step(
                        say!(
                            l,
                            "1 km = 1000 m : on passe en kilomètres.",
                            "1 km = 1000 m: turn them into kilometres."
                        ),
                        format!("{hour} ÷ 1000 = {tr}"),
                    ),
                ]
            } else {
                let metres = m.n(value * whole(1000));
                vec![
                    step(
                        say!(
                            l,
                            "1 km = 1000 m : on cherche les mètres parcourus en une heure.",
                            "1 km = 1000 m: find the metres covered in one hour."
                        ),
                        format!("{tv} × 1000 = {metres}"),
                    ),
                    step(
                        say!(
                            l,
                            "Une heure compte 3600 secondes : on cherche les mètres en une seconde.",
                            "An hour has 3600 seconds: find the metres in one second."
                        ),
                        format!("{metres} ÷ 3600 = {tr}"),
                    ),
                ]
            };
            let factor = whole(36) / 10;
            let wrong = if up { value.over(factor) } else { Some(value * factor) };
            Part::new(
                say!(l, "Convertissez {tv} {from} en {to}.", "Convert {tv} {from} to {to}."),
                Answer::Number(result),
                steps,
                wrong
                    .map(|v| {
                        mistake(
                            v,
                            say!(
                                l,
                                "Vous êtes allé dans le mauvais sens : 1 m/s vaut plus de 1 km/h.",
                                "You went the wrong way: 1 m/s is more than 1 km/h."
                            ),
                        )
                    })
                    .into_iter()
                    .collect(),
            )
            .unit(to)
        }
    }
}
