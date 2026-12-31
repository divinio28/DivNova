//! Percentages and proportion.

use super::{mistake, step, Maker};
use crate::exercise::{Answer, Part};
use crate::number::Ratio;
use crate::say;
use crate::skill::Skill;
use text_engine::Language;

const HUNDRED: Ratio = Ratio::whole(100);

pub(super) fn part(skill: Skill, m: &mut Maker) -> Part {
    match skill {
        Skill::Proportion => proportion(m),
        Skill::PercentOf => of(m),
        Skill::PercentRate => rate(m),
        Skill::PercentChange => change(m),
        _ => reverse(m),
    }
}

fn whole(n: i128) -> Ratio {
    Ratio::from(n)
}

/// A percentage, harder and harder to work out mentally.
fn percentage(m: &mut Maker) -> Ratio {
    match m.difficulty {
        1 => whole(m.rng.pick(&[10, 20, 25, 50])),
        2 => whole(5 * m.rng.int(1, 19)),
        3 => whole(m.rng.int(2, 98)),
        _ => whole(m.rng.int(2, 180)) / 2,
    }
}

fn of(m: &mut Maker) -> Part {
    let l = m.language;
    let p = percentage(m);
    let amount = match m.difficulty {
        1 => whole(20 * m.rng.int(1, 25)),
        2 => whole(20 * m.rng.int(2, 60)),
        3 => whole(m.rng.int(11, 900)),
        _ => whole(m.rng.int(30, 1500)) / 2,
    };
    let share = p / 100;
    let value = share * amount;
    let (tp, ta, ts, tv) = (m.n(p), m.n(amount), m.n(share), m.n(value));
    let steps = vec![
        step(
            say!(
                l,
                "{tp} % veut dire {tp} pour 100 : on divise par 100.",
                "{tp}% means {tp} out of 100: divide by 100."
            ),
            format!("{tp} ÷ 100 = {ts}"),
        ),
        step(
            say!(
                l,
                "On prend cette part de {ta} : on multiplie.",
                "Take this share of {ta}: multiply."
            ),
            format!("{ts} × {ta} = {tv}"),
        ),
    ];
    let mistakes = vec![
        mistake(
            p * amount,
            say!(
                l,
                "Vous avez oublié de diviser par 100 : {tp} % n'est pas {tp}, c'est {ts}.",
                "You forgot to divide by 100: {tp}% is not {tp}, it is {ts}."
            ),
        ),
        mistake(
            amount - value,
            say!(
                l,
                "Vous avez donné ce qui reste après avoir enlevé les {tp} %, pas les {tp} % eux-mêmes.",
                "You gave what is left once the {tp}% are taken away, not the {tp}% themselves."
            ),
        ),
        mistake(
            amount.over(p).unwrap_or(Ratio::ZERO),
            say!(
                l,
                "Vous avez divisé {ta} par {tp}. Il faut multiplier {ta} par {tp}, puis diviser par 100.",
                "You divided {ta} by {tp}. Multiply {ta} by {tp}, then divide by 100."
            ),
        ),
        mistake(
            amount - p,
            say!(
                l,
                "Vous avez soustrait {tp} : un pourcentage n'est pas une quantité, c'est une part.",
                "You subtracted {tp}: a percentage is not an amount, it is a share."
            ),
        ),
    ];
    Part::new(
        say!(l, "Calculez {tp} % de {ta}.", "Work out {tp}% of {ta}."),
        Answer::Number(value),
        steps,
        mistakes,
    )
}

fn rate(m: &mut Maker) -> Part {
    let l = m.language;
    let p = match m.difficulty {
        1 => whole(m.rng.pick(&[10, 20, 25, 50, 75])),
        _ => percentage(m),
    };
    // The part must be a whole number of people.
    let unit = p.denominator() * 100;
    let step_size = unit / crate::number::gcd(p.numerator(), unit);
    let most = (m.by([200, 400, 800, 1200]) / step_size).max(2);
    let mut total = whole(step_size * m.rng.int(1, most));
    if p * total / 100 < whole(2) {
        // Several people, so that the sentence stays in the plural.
        total = total * whole(2);
    }
    let some = p * total / 100;
    let (tp, tt, ts) = (m.n(p), m.n(total), m.n(some));
    let ratio = p / 100;
    let tr = m.n(ratio);
    let (fr, en) = m.rng.pick(&[
        (("élèves", "viennent à pied"), ("pupils", "come on foot")),
        (("graines plantées", "ont germé"), ("seeds planted", "have sprouted")),
        (
            ("personnes interrogées", "ont répondu oui"),
            ("people asked", "said yes"),
        ),
        (
            ("pièces contrôlées", "ont un défaut"),
            ("parts checked", "have a defect"),
        ),
    ]);
    let ((group, did), (group_en, did_en)) = (fr, en);
    let question = say!(
        l,
        "Sur {tt} {group}, {ts} {did}. Quel pourcentage cela représente-t-il ?",
        "Out of {tt} {group_en}, {ts} {did_en}. What percentage is that?"
    );
    let steps = vec![
        step(
            say!(
                l,
                "On calcule la part : la quantité divisée par le total.",
                "Work out the share: the amount divided by the total."
            ),
            format!("{ts} ÷ {tt} = {tr}"),
        ),
        step(
            say!(
                l,
                "On multiplie par 100 pour avoir un pourcentage.",
                "Multiply by 100 to get a percentage."
            ),
            format!("{tr} × 100 = {tp}"),
        ),
    ];
    let mistakes = vec![
        mistake(
            ratio,
            say!(
                l,
                "Vous avez la part, {tr}. Il reste à la multiplier par 100 pour l'écrire en pourcentage.",
                "You have the share, {tr}. Multiply it by 100 to write it as a percentage."
            ),
        ),
        mistake(
            total.over(some).unwrap_or(Ratio::ZERO) * HUNDRED,
            say!(
                l,
                "Vous avez divisé le total par la quantité. C'est l'inverse : la quantité se divise par le total.",
                "You divided the total by the amount. It is the other way round: divide the amount by the total."
            ),
        ),
        mistake(
            whole(100) - p,
            say!(
                l,
                "Vous avez donné le pourcentage des autres.",
                "You gave the percentage of the others."
            ),
        ),
        mistake(
            some,
            say!(
                l,
                "{ts} est la quantité. Le pourcentage dit combien cela ferait sur 100.",
                "{ts} is the amount. The percentage says how many that would be out of 100."
            ),
        ),
    ];
    Part::new(question, Answer::Number(p), steps, mistakes).unit("%")
}

/// Multiplier of an increase or of a reduction, and its working.
fn multiplier(m: &Maker, p: Ratio, up: bool) -> (Ratio, crate::exercise::Step) {
    let l = m.language;
    let share = p / 100;
    let k = if up { Ratio::ONE + share } else { Ratio::ONE - share };
    let (tp, ts, tk) = (m.n(p), m.n(share), m.n(k));
    let sign = if up { '+' } else { '−' };
    let rule = if up {
        say!(
            l,
            "Augmenter de {tp} %, c'est garder 100 % et ajouter {tp} % : on multiplie par {tk}.",
            "Increasing by {tp}% is keeping 100% and adding {tp}%: multiply by {tk}."
        )
    } else {
        say!(
            l,
            "Réduire de {tp} %, c'est garder 100 % moins {tp} % : on multiplie par {tk}.",
            "Reducing by {tp}% is keeping 100% minus {tp}%: multiply by {tk}."
        )
    };
    (k, step(rule, format!("1 {sign} {ts} = {tk}")))
}

fn change(m: &mut Maker) -> Part {
    let l = m.language;
    let up = m.rng.coin();
    let mut p = percentage(m);
    if !up && p >= HUNDRED {
        p = p / 2;
    }
    let price = whole(match m.difficulty {
        1 => 20 * m.rng.int(1, 25),
        2 => 20 * m.rng.int(2, 60),
        _ => 10 * m.rng.int(3, 90),
    });
    let (k, first) = multiplier(m, p, up);
    let value = price * k;
    let (tp, tn, tk, tv) = (m.n(p), m.n(price), m.n(k), m.n(value));
    let verb = |up: bool| match up {
        true => say!(l, "augmente de", "goes up by"),
        false => say!(l, "baisse de", "goes down by"),
    };
    let verb1 = verb(up);
    let one_way = if up { price - p } else { price + p };
    let as_amount = if up { price + p } else { price - p };
    if m.difficulty < 4 {
        let steps = vec![
            first,
            step(
                say!(l, "On multiplie la valeur de départ.", "Multiply the starting value."),
                format!("{tn} × {tk} = {tv}"),
            ),
        ];
        let share = m.n(price * p / 100);
        let mistakes = vec![
            mistake(
                as_amount,
                say!(
                    l,
                    "Vous avez traité {tp} % comme la quantité {tp}. Ici, {tp} % de {tn} valent {share}.",
                    "You treated {tp}% as the amount {tp}. Here, {tp}% of {tn} is {share}."
                ),
            ),
            mistake(
                price * p / 100,
                say!(
                    l,
                    "Vous avez trouvé la variation, {share}. Il reste à l'ajouter ou à l'enlever.",
                    "You found the change, {share}. It still has to be added or taken away."
                ),
            ),
            mistake(
                price * (Ratio::ONE + Ratio::ONE - k),
                say!(
                    l,
                    "Vous êtes allé dans l'autre sens. Relisez : la valeur {verb1} {tp} %.",
                    "You went the other way. Read again: the value {verb1} {tp}%."
                ),
            ),
            mistake(
                one_way,
                say!(
                    l,
                    "Un pourcentage est une part de {tn}, pas une quantité à enlever ou à ajouter telle quelle.",
                    "A percentage is a share of {tn}, not an amount to take away or add as it is."
                ),
            ),
        ];
        return Part::new(
            say!(
                l,
                "Une valeur de {tn} {verb1} {tp} %. Combien vaut-elle maintenant ?",
                "A value of {tn} {verb1} {tp}%. What is it now?"
            ),
            Answer::Number(value),
            steps,
            mistakes,
        )
        .hint(change_hint(l));
    }
    // Two changes in a row: they do not add up.
    let p = whole(m.rng.pick(&[10, 15, 20, 25, 30, 40, 50]));
    let q = whole(m.rng.pick(&[5, 10, 20, 25, 30, 50]));
    let then_up = m.rng.coin();
    let (k, first) = multiplier(m, p, up);
    let (j, second) = multiplier(m, q, then_up);
    let middle = price * k;
    let value = middle * j;
    let (tp, tq, tk, tj, tm, tv) = (m.n(p), m.n(q), m.n(k), m.n(j), m.n(middle), m.n(value));
    let verb2 = verb(then_up);
    let signed = |p: Ratio, up: bool| if up { p } else { -p };
    let total = signed(p, up) + signed(q, then_up);
    let steps = vec![
        first,
        step(
            say!(
                l,
                "Valeur après le premier changement.",
                "Value after the first change."
            ),
            format!("{tn} × {tk} = {tm}"),
        ),
        second,
        step(
            say!(
                l,
                "Le second pourcentage porte sur {tm}, pas sur {tn}.",
                "The second percentage applies to {tm}, not to {tn}."
            ),
            format!("{tm} × {tj} = {tv}"),
        ),
    ];
    let mistakes = vec![
        mistake(
            price * (HUNDRED + total) / 100,
            say!(
                l,
                "Vous avez combiné les deux pourcentages. Le second se calcule sur la nouvelle valeur, {tm} : ils ne s'ajoutent pas.",
                "You combined the two percentages. The second one applies to the new value, {tm}: they do not add up."
            ),
        ),
        mistake(
            middle,
            say!(
                l,
                "Vous vous êtes arrêté après le premier changement.",
                "You stopped after the first change."
            ),
        ),
    ];
    Part::new(
        say!(
            l,
            "Une valeur de {tn} {verb1} {tp} %, puis {verb2} {tq} %. Combien vaut-elle à la fin ?",
            "A value of {tn} {verb1} {tp}%, then {verb2} {tq}%. What is it in the end?"
        ),
        Answer::Number(value),
        steps,
        mistakes,
    )
    .hint(change_hint(l))
}

fn change_hint(l: Language) -> String {
    say!(
        l,
        "La valeur de départ compte pour 100 %. Combien de pour cent en a-t-on après le changement ?",
        "The starting value counts for 100%. What percentage of it is there after the change?"
    )
}

fn reverse(m: &mut Maker) -> Part {
    let l = m.language;
    let up = m.rng.coin();
    let p = match m.difficulty {
        1 => whole(m.rng.pick(&[10, 20, 50])),
        2 => whole(m.rng.pick(&[5, 10, 20, 25, 30, 40, 50])),
        3 => whole(5 * m.rng.int(1, 18)),
        _ => whole(m.rng.int(2, 90)),
    };
    let price = whole(m.by([20, 20, 20, 10]) * m.rng.int(1, 45));
    let (k, first) = multiplier(m, p, up);
    let now = price * k;
    let (tp, tn, tk, tv) = (m.n(p), m.n(now), m.n(k), m.n(price));
    let verb = match up {
        true => say!(l, "une augmentation", "an increase"),
        false => say!(l, "une réduction", "a reduction"),
    };
    let other = if up { Ratio::ONE - p / 100 } else { Ratio::ONE + p / 100 };
    let steps = vec![
        first,
        step(
            say!(
                l,
                "La valeur de départ a été multipliée par {tk}. Pour la retrouver, on divise.",
                "The original value was multiplied by {tk}. Divide to find it again."
            ),
            format!("{tn} ÷ {tk} = {tv}"),
        ),
    ];
    let mistakes = vec![
        mistake(
            now * other,
            say!(
                l,
                "Vous avez appliqué {tp} % à la valeur d'arrivée. Les {tp} % ont été calculés sur la valeur de départ, qui est différente.",
                "You applied {tp}% to the final value. The {tp}% were worked out on the original value, which is different."
            ),
        ),
        mistake(
            now * k,
            say!(
                l,
                "Vous avez multiplié par {tk} une deuxième fois. Pour revenir en arrière, il faut diviser.",
                "You multiplied by {tk} a second time. To go back, divide."
            ),
        ),
    ];
    Part::new(
        say!(
            l,
            "Après {verb} de {tp} %, une valeur est de {tn}. Combien valait-elle avant ?",
            "After {verb} of {tp}%, a value is {tn}. What was it before?"
        ),
        Answer::Number(price),
        steps,
        mistakes,
    )
    .hint(change_hint(l))
}

fn proportion(m: &mut Maker) -> Part {
    let l = m.language;
    let known = m.rng.int(2, m.by([5, 8, 12, 15]));
    let mut wanted = m.rng.int(2, m.by([10, 15, 25, 40]));
    while wanted == known {
        wanted += 1;
    }
    // One costs a whole number, then a decimal one.
    let one = match m.difficulty {
        1 | 2 => whole(m.rng.int(2, m.by([9, 25, 0, 0]))),
        3 => whole(m.rng.int(3, 60)) / 2,
        _ => whole(m.rng.int(5, 199)) / 4,
    };
    let (given, value) = (one * whole(known), one * whole(wanted));
    let (tk, tw, tg, to, tv) = (m.n(whole(known)), m.n(whole(wanted)), m.n(given), m.n(one), m.n(value));
    let question = match m.rng.int(0, 3) {
        0 => say!(
            l,
            "{tk} sacs identiques pèsent {tg} kg. Combien pèsent {tw} de ces sacs ?",
            "{tk} identical bags weigh {tg} kg. How much do {tw} of these bags weigh?"
        ),
        1 => say!(
            l,
            "Une machine fabrique {tg} mètres de fil en {tk} minutes, à vitesse constante. Combien en {tw} minutes ?",
            "A machine makes {tg} metres of wire in {tk} minutes, at a steady speed. How much in {tw} minutes?"
        ),
        2 => say!(
            l,
            "Sur un plan, {tk} cm représentent {tg} m. Combien de mètres représentent {tw} cm ?",
            "On a plan, {tk} cm stand for {tg} m. How many metres do {tw} cm stand for?"
        ),
        _ => say!(
            l,
            "{tk} litres de peinture couvrent {tg} m². Combien de m² couvrent {tw} litres ?",
            "{tk} litres of paint cover {tg} m². How many m² do {tw} litres cover?"
        ),
    };
    let steps = vec![
        step(
            say!(l, "On cherche d'abord la valeur pour 1.", "First find the value for 1."),
            format!("{tg} ÷ {tk} = {to}"),
        ),
        step(
            say!(l, "On multiplie par {tw}.", "Multiply by {tw}."),
            format!("{to} × {tw} = {tv}"),
        ),
    ];
    let mut mistakes = vec![
        mistake(
            given + whole(wanted - known),
            say!(
                l,
                "Vous avez ajouté l'écart entre {tk} et {tw}. Dans une situation de proportionnalité, on multiplie, on n'ajoute pas.",
                "You added the gap between {tk} and {tw}. In a proportion you multiply, you do not add."
            ),
        ),
        mistake(
            one,
            say!(
                l,
                "{to} est la valeur pour 1. Il reste à multiplier par {tw}.",
                "{to} is the value for 1. It still has to be multiplied by {tw}."
            ),
        ),
        mistake(
            given * whole(wanted),
            say!(
                l,
                "{tg} est la valeur pour {tk}, pas pour 1 : il fallait d'abord diviser par {tk}.",
                "{tg} is the value for {tk}, not for 1: divide by {tk} first."
            ),
        ),
    ];
    mistakes.extend((given * whole(known)).over(whole(wanted)).map(|v| {
        mistake(
            v,
            say!(
                l,
                "Vous avez fait le calcul à l'envers : plus il y en a, plus le résultat est grand.",
                "You worked the wrong way round: the more there are, the larger the result."
            ),
        )
    }));
    Part::new(question, Answer::Number(value), steps, mistakes)
}
