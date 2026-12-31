//! Problems solved one question at a time, each one using the result before.

use super::{mistake, step, Maker};
use crate::exercise::{Answer, Mistake, Part};
use crate::number::{decimal, Ratio};
use crate::say;
use crate::skill::Skill;
use text_engine::Language;

/// Situation, then questions.
pub(super) fn problem(skill: Skill, m: &mut Maker) -> (String, Vec<Part>) {
    match skill {
        Skill::Shopping => shopping(m),
        Skill::Recipe => recipe(m),
        Skill::Sharing => sharing(m),
        Skill::Trip => trip(m),
        _ => unknown(m),
    }
}

fn whole(n: i128) -> Ratio {
    Ratio::from(n)
}

/// `12,50 €` in French, `€12.50` in English.
fn money(value: Ratio, language: Language) -> String {
    let places = if value.is_whole() {
        0
    } else {
        2.max(value.decimals().unwrap_or(2))
    };
    let text = decimal(value, places, language);
    say!(language, "{text} €", "€{text}")
}

/// A question answered by one line of working.
fn ask(question: String, rule: String, work: String, value: Ratio, unit: &str, mistakes: Vec<Mistake>) -> Part {
    let hint = rule.clone();
    let part = Part::new(question, Answer::Number(value), vec![step(rule, work)], mistakes).hint(hint);
    if unit.is_empty() {
        part
    } else {
        part.unit(unit)
    }
}

fn shopping(m: &mut Maker) -> (String, Vec<Part>) {
    let l = m.language;
    let count = m.rng.int(2, m.by([5, 8, 12, 12]));
    let price = whole(m.rng.int(2, 40)) / m.by([1, 2, 2, 4]);
    let bag = whole(m.rng.int(10, 60));
    let off = m.rng.pick(&[10, 20, 25, 50]);
    let books = price * whole(count);
    let total = books + bag;
    let saved = total * whole(off) / 100;
    let paid = total - saved;
    let note = whole((paid.numerator() / paid.denominator() / 50 + 1) * 50);
    let (tprice, tbag, tnote) = (money(price, l), money(bag, l), money(note, l));
    let mut context = say!(
        l,
        "On achète {count} cahiers à {tprice} l'un et un sac à {tbag}.",
        "Someone buys {count} notebooks at {tprice} each and a bag at {tbag}."
    );
    if m.difficulty > 1 {
        context += &say!(
            l,
            " Le magasin accorde une réduction de {off} % sur le total.",
            " The shop takes {off}% off the total."
        );
    }
    if m.difficulty > 3 {
        context += &say!(l, " On paie avec {tnote}.", " They pay with {tnote}.");
    }
    let (np, nb, nbag, nt, ns, npaid, nnote) = (
        m.n(price),
        m.n(books),
        m.n(bag),
        m.n(total),
        m.n(saved),
        m.n(paid),
        m.n(note),
    );
    let share = m.n(whole(off) / 100);
    let mut parts = vec![
        ask(
            say!(l, "Combien coûtent les cahiers ?", "How much do the notebooks cost?"),
            say!(
                l,
                "On multiplie le prix d'un cahier par leur nombre.",
                "Multiply the price of one notebook by how many there are."
            ),
            format!("{count} × {np} = {nb}"),
            books,
            "€",
            vec![mistake(
                whole(count) + price,
                say!(
                    l,
                    "Vous avez ajouté le nombre de cahiers et leur prix : il faut les multiplier.",
                    "You added the number of notebooks and their price: multiply them."
                ),
            )],
        ),
        ask(
            say!(l, "Combien coûte le tout ?", "How much does everything cost?"),
            say!(l, "On ajoute le prix du sac.", "Add the price of the bag."),
            format!("{nb} + {nbag} = {nt}"),
            total,
            "€",
            vec![
                mistake(
                    price + bag,
                    say!(
                        l,
                        "Vous n'avez compté qu'un seul cahier.",
                        "You counted one notebook only."
                    ),
                ),
                mistake(
                    (price + bag) * whole(count),
                    say!(
                        l,
                        "Il y a {count} cahiers, mais un seul sac.",
                        "There are {count} notebooks, but only one bag."
                    ),
                ),
            ],
        ),
    ];
    if m.difficulty > 1 {
        parts.push(ask(
            say!(l, "De combien est la réduction ?", "How much is taken off?"),
            say!(
                l,
                "{off} % du total : on multiplie par {share}.",
                "{off}% of the total: multiply by {share}."
            ),
            format!("{nt} × {share} = {ns}"),
            saved,
            "€",
            vec![
                mistake(
                    whole(off),
                    say!(
                        l,
                        "{off} % n'est pas {off} € : c'est une part du total.",
                        "{off}% is not €{off}: it is a share of the total."
                    ),
                ),
                mistake(
                    paid,
                    say!(
                        l,
                        "C'est le prix après la réduction. On demande la réduction elle-même.",
                        "That is the price after the reduction. The question is about the reduction itself."
                    ),
                ),
            ],
        ));
        parts.push(ask(
            say!(l, "Combien paie-t-on ?", "How much is paid?"),
            say!(
                l,
                "On enlève la réduction du total.",
                "Take the reduction away from the total."
            ),
            format!("{nt} − {ns} = {npaid}"),
            paid,
            "€",
            vec![
                mistake(
                    total + saved,
                    say!(
                        l,
                        "Vous avez ajouté la réduction au lieu de l'enlever.",
                        "You added the reduction instead of taking it away."
                    ),
                ),
                mistake(
                    total - whole(off),
                    say!(
                        l,
                        "{off} % n'est pas {off} € : enlevez la réduction trouvée juste avant.",
                        "{off}% is not €{off}: take away the reduction found just before."
                    ),
                ),
            ],
        ));
    }
    if m.difficulty > 3 {
        parts.push(ask(
            say!(l, "Combien rend-on ?", "How much change is given?"),
            say!(
                l,
                "On enlève le prix payé de la somme donnée.",
                "Take the price away from the amount given."
            ),
            format!("{nnote} − {npaid} = {}", m.n(note - paid)),
            note - paid,
            "€",
            vec![mistake(
                (note - total).abs(),
                say!(l, "Vous avez oublié la réduction.", "You forgot the reduction."),
            )],
        ));
    }
    (context, parts)
}

fn recipe(m: &mut Maker) -> (String, Vec<Part>) {
    let l = m.language;
    let people = m.rng.int(2, m.by([4, 6, 8, 10]));
    let mut guests = m.rng.int(2, m.by([10, 12, 20, 45]));
    if guests == people {
        guests += 1;
    }
    let flour = 5 * m.rng.int(4, 20);
    let milk = whole(m.rng.int(3, 40)) * whole(5) / if m.difficulty > 2 { 2 } else { 1 };
    let (all_flour, all_milk) = (whole(flour * people), milk * whole(people));
    let (tf, tm) = (m.n(all_flour), m.n(all_milk));
    let context = say!(
        l,
        "Une recette pour {people} personnes demande {tf} g de farine et {tm} mL de lait. On la prépare pour {guests} personnes.",
        "A recipe for {people} people needs {tf} g of flour and {tm} mL of milk. It is prepared for {guests} people."
    );
    let need = whole(flour * guests);
    let (n1, n2, nm, nm2) = (m.n(whole(flour)), m.n(need), m.n(milk), m.n(milk * whole(guests)));
    let same = |given: Ratio| {
        mistake(
            given + whole(guests - people),
            say!(
                l,
                "Vous avez ajouté le nombre de personnes en plus. Il faut multiplier la part d'une personne.",
                "You added the number of extra people. Multiply the share of one person."
            ),
        )
    };
    let mut parts = vec![
        ask(
            say!(
                l,
                "Combien de farine faut-il pour une personne ?",
                "How much flour does one person need?"
            ),
            say!(
                l,
                "On partage la farine entre les {people} personnes de la recette.",
                "Share the flour between the {people} people of the recipe."
            ),
            format!("{tf} ÷ {people} = {n1}"),
            whole(flour),
            "g",
            vec![mistake(
                all_flour / guests,
                say!(
                    l,
                    "Vous avez partagé entre {guests} personnes : la quantité donnée est pour {people}.",
                    "You shared between {guests} people: the amount given is for {people}."
                ),
            )],
        ),
        ask(
            say!(
                l,
                "Combien de farine faut-il pour {guests} personnes ?",
                "How much flour do {guests} people need?"
            ),
            say!(
                l,
                "On multiplie la part d'une personne par {guests}.",
                "Multiply the share of one person by {guests}."
            ),
            format!("{n1} × {guests} = {n2}"),
            need,
            "g",
            vec![
                same(all_flour),
                mistake(
                    all_flour * whole(guests),
                    say!(
                        l,
                        "{tf} g est la quantité pour {people} personnes, pas pour une.",
                        "{tf} g is the amount for {people} people, not for one."
                    ),
                ),
            ],
        ),
    ];
    if m.difficulty > 1 {
        parts.push(ask(
            say!(
                l,
                "Combien de lait faut-il pour {guests} personnes ?",
                "How much milk do {guests} people need?"
            ),
            say!(
                l,
                "Même méthode : la part d'une personne, puis {guests} parts.",
                "Same method: the share of one person, then {guests} shares."
            ),
            format!("{tm} ÷ {people} × {guests} = {nm} × {guests} = {nm2}"),
            milk * whole(guests),
            "mL",
            vec![
                same(all_milk),
                mistake(
                    milk,
                    say!(
                        l,
                        "C'est la part d'une seule personne.",
                        "That is the share of one person only."
                    ),
                ),
            ],
        ));
    }
    if m.difficulty > 2 {
        let kilos = need / 1000;
        parts.push(ask(
            say!(
                l,
                "Combien cela fait-il de farine, en kilogrammes ?",
                "How much flour is that, in kilograms?"
            ),
            say!(
                l,
                "1 kg = 1000 g : on divise par 1000.",
                "1 kg = 1000 g: divide by 1000."
            ),
            format!("{n2} ÷ 1000 = {}", m.n(kilos)),
            kilos,
            "kg",
            vec![
                mistake(
                    need / 100,
                    say!(l, "1 kg vaut 1000 g, pas 100 g.", "1 kg is 1000 g, not 100 g."),
                ),
                mistake(
                    need * whole(1000),
                    say!(
                        l,
                        "Un kilogramme est plus grand qu'un gramme : il en faut moins, on divise.",
                        "A kilogram is larger than a gram: fewer are needed, so divide."
                    ),
                ),
            ],
        ));
    }
    (context, parts)
}

fn sharing(m: &mut Maker) -> (String, Vec<Part>) {
    let l = m.language;
    let max = m.by([4, 5, 6, 8]);
    let ((a, b), (c, d)) = (m.rng.proper(max, false), m.rng.proper(max, false));
    let area = b * d * m.rng.int(1, m.by([6, 10, 15, 20])) * 5;
    let (first, second) = (Ratio::ZERO + whole(a) / b, whole(c) / d);
    let vegetables = whole(area) * first;
    let rest = whole(area) - vegetables;
    let flowers = rest * second;
    let (ta, tv, tr, tf) = (m.n(whole(area)), m.n(vegetables), m.n(rest), m.n(flowers));
    let (one, two) = (format!("{a}/{b}"), format!("{c}/{d}"));
    let mut context = say!(
        l,
        "Un jardin mesure {ta} m². On en consacre {one} aux légumes.",
        "A garden covers {ta} m². {one} of it is used for vegetables."
    );
    if m.difficulty > 1 {
        context += &say!(
            l,
            " Puis on plante des fleurs sur {two} de ce qui reste.",
            " Then flowers are planted on {two} of what is left."
        );
    }
    let mut parts = vec![
        ask(
            say!(l, "Quelle est la surface des légumes ?", "What area do the vegetables cover?"),
            say!(l, "Prendre {one} d'une quantité, c'est la multiplier par {one}.", "Taking {one} of an amount is multiplying it by {one}."),
            format!("{ta} × {one} = {tv}"),
            vegetables,
            "m²",
            vec![
                mistake(
                    whole(area) / b,
                    say!(l, "Vous avez trouvé une seule part sur {b}. Il en faut {a}.", "You found one share out of {b}. {a} are needed."),
                ),
                mistake(
                    whole(area * b) / a,
                    say!(l, "Vous avez inversé la fraction : une partie du jardin ne peut pas être plus grande que le jardin.", "You turned the fraction upside down: a part of the garden cannot be larger than the garden."),
                ),
            ],
        ),
        ask(
            say!(l, "Quelle surface reste-t-il ?", "What area is left?"),
            say!(l, "On enlève les légumes de la surface totale.", "Take the vegetables away from the whole area."),
            format!("{ta} − {tv} = {tr}"),
            rest,
            "m²",
            vec![],
        ),
    ];
    if m.difficulty > 1 {
        parts.push(ask(
            say!(
                l,
                "Quelle est la surface des fleurs ?",
                "What area do the flowers cover?"
            ),
            say!(
                l,
                "La fraction porte sur ce qui reste, {tr} m², pas sur tout le jardin.",
                "The fraction applies to what is left, {tr} m², not to the whole garden."
            ),
            format!("{tr} × {two} = {tf}"),
            flowers,
            "m²",
            vec![
                mistake(
                    whole(area) * second,
                    say!(
                        l,
                        "Vous avez pris {two} de tout le jardin. L'énoncé dit : de ce qui reste.",
                        "You took {two} of the whole garden. The text says: of what is left."
                    ),
                ),
                mistake(
                    rest / d,
                    say!(
                        l,
                        "Vous avez trouvé une seule part sur {d}. Il en faut {c}.",
                        "You found one share out of {d}. {c} are needed."
                    ),
                ),
            ],
        ));
    }
    if m.difficulty > 2 {
        let part = flowers / area;
        let steps = vec![
            step(
                say!(
                    l,
                    "On écrit la surface des fleurs sur la surface totale.",
                    "Write the area of the flowers over the whole area."
                ),
                format!(
                    "{tf} ÷ {ta} = {}",
                    crate::number::fraction(part.numerator(), part.denominator())
                ),
            ),
            step(
                say!(
                    l,
                    "Autre chemin : ce qui reste du jardin, multiplié par {two}.",
                    "Another way: what is left of the garden, multiplied by {two}."
                ),
                format!(
                    "(1 − {one}) × {two} = {}",
                    crate::number::fraction(part.numerator(), part.denominator())
                ),
            ),
        ];
        let hint = say!(
            l,
            "Quelle surface, divisée par quelle autre ?",
            "Which area, divided by which other one?"
        );
        parts.push(
            Part::new(
                say!(
                    l,
                    "Quelle fraction du jardin entier les fleurs occupent-elles ? Simplifiez-la.",
                    "What fraction of the whole garden do the flowers cover? Simplify it."
                ),
                Answer::Reduced(part),
                steps,
                vec![
                    mistake(
                        second,
                        say!(
                            l,
                            "{two} est la part de ce qui reste, pas du jardin entier.",
                            "{two} is the share of what is left, not of the whole garden."
                        ),
                    ),
                    mistake(
                        first * second,
                        say!(
                            l,
                            "Vous avez multiplié par la part des légumes. Les fleurs sont prises sur le reste.",
                            "You multiplied by the share of the vegetables. The flowers are taken from the rest."
                        ),
                    ),
                ],
            )
            .hint(hint),
        );
    }
    (context, parts)
}

fn trip(m: &mut Maker) -> (String, Vec<Part>) {
    let l = m.language;
    let v = 12 * m.rng.int(3, 9);
    let minutes = m.rng.pick(m.by([
        &[60, 120, 180, 240][..],
        &[30, 60, 90, 120, 150],
        &[40, 45, 75, 80, 100, 105, 140],
        &[50, 55, 65, 70, 85, 95, 110, 125, 130],
    ]));
    let far = whole(v * minutes) / 60;
    let pause = 5 * m.rng.int(if m.difficulty > 2 { 4 } else { 2 }, 9);
    let all = minutes + pause;
    let (td, tv) = (m.n(far), v);
    let mut context = say!(
        l,
        "Un bus parcourt {td} km à {tv} km/h de moyenne.",
        "A bus covers {td} km at {tv} km/h on average."
    );
    if m.difficulty > 1 {
        context += &say!(
            l,
            " Il s'arrête ensuite {pause} minutes.",
            " It then stops for {pause} minutes."
        );
    }
    let hours = whole(minutes) / 60;
    let mut parts = vec![ask(
        say!(
            l,
            "Combien de minutes roule-t-il ?",
            "How many minutes does it drive for?"
        ),
        say!(
            l,
            "Durée = distance ÷ vitesse, en heures. On multiplie par 60 pour avoir des minutes.",
            "Time = distance ÷ speed, in hours. Multiply by 60 to get minutes."
        ),
        format!("{td} ÷ {tv} × 60 = {minutes}"),
        whole(minutes),
        "min",
        vec![
            mistake(
                hours,
                say!(
                    l,
                    "C'est la durée en heures. On la demande en minutes : multipliez par 60.",
                    "That is the time in hours. Minutes are wanted: multiply by 60."
                ),
            ),
            mistake(
                hours * whole(100),
                say!(
                    l,
                    "Une heure compte 60 minutes, pas 100.",
                    "An hour has 60 minutes, not 100."
                ),
            ),
            mistake(
                far * whole(v),
                say!(
                    l,
                    "Vous avez multiplié : une durée est la distance divisée par la vitesse.",
                    "You multiplied: a time is the distance divided by the speed."
                ),
            ),
        ],
    )];
    if m.difficulty > 1 {
        let ta = m.n(whole(all));
        parts.push(ask(
            say!(
                l,
                "Combien de minutes en tout, arrêt compris ?",
                "How many minutes in all, with the stop?"
            ),
            say!(l, "On ajoute l'arrêt.", "Add the stop."),
            format!("{minutes} + {pause} = {ta}"),
            whole(all),
            "min",
            vec![mistake(
                whole(minutes - pause),
                say!(
                    l,
                    "L'arrêt s'ajoute au temps de route.",
                    "The stop is added to the driving time."
                ),
            )],
        ));
    }
    if m.difficulty > 2 {
        let (h, rest) = (all / 60, all % 60);
        parts.push(
            ask(
                say!(
                    l,
                    "Dans cette durée, combien d'heures entières y a-t-il ?",
                    "How many whole hours are there in that time?"
                ),
                say!(
                    l,
                    "60 minutes tiennent {h} fois dans {all} minutes, et il reste {rest} minutes.",
                    "60 minutes fit {h} times in {all} minutes, and {rest} minutes are left."
                ),
                format!("({all} − {rest}) ÷ 60 = {h}"),
                whole(h),
                "h",
                vec![],
            )
            .hint(say!(
                l,
                "Combien de fois 60 minutes tiennent-elles dans {all} minutes ?",
                "How many times do 60 minutes fit in {all} minutes?"
            )),
        );
        parts.push(ask(
            say!(l, "Et combien de minutes en plus ?", "And how many more minutes?"),
            say!(l, "On enlève les heures entières.", "Take the whole hours away."),
            format!("{all} − {h} × 60 = {rest}"),
            whole(rest),
            "min",
            vec![],
        ));
    }
    if m.difficulty == 4 {
        let next = far * whole(3);
        let tn = m.n(next);
        parts.push(ask(
            say!(
                l,
                "À la même vitesse, combien de minutes de route pour {tn} km ?",
                "At the same speed, how many minutes of driving for {tn} km?"
            ),
            say!(
                l,
                "Trois fois la distance, à la même vitesse : trois fois la durée de route.",
                "Three times the distance, at the same speed: three times the driving time."
            ),
            format!("{minutes} × 3 = {}", m.n(whole(minutes * 3))),
            whole(minutes * 3),
            "min",
            vec![mistake(
                whole(all * 3),
                say!(
                    l,
                    "L'arrêt ne compte pas dans le temps de route.",
                    "The stop is not part of the driving time."
                ),
            )],
        ));
    }
    (context, parts)
}

fn unknown(m: &mut Maker) -> (String, Vec<Part>) {
    let l = m.language;
    if m.rng.coin() {
        // A rectangle known by its perimeter.
        let halves = if m.difficulty > 2 { 2 } else { 1 };
        let width = whole(m.rng.int(3, m.by([12, 25, 45, 90]))) / halves;
        let more = whole(m.rng.int(2, m.by([6, 12, 20, 30])));
        let length = width + more;
        let around = (width + length) * whole(2);
        let (tw, tm, tl, tp) = (m.n(width), m.n(more), m.n(length), m.n(around));
        let (half, twice) = (width + length, width * whole(2));
        let (th, tt) = (m.n(half), m.n(twice));
        let context = say!(
            l,
            "Le périmètre d'un rectangle est de {tp} cm. Sa longueur dépasse sa largeur de {tm} cm.",
            "The perimeter of a rectangle is {tp} cm. Its length is {tm} cm more than its width."
        );
        let mut parts = vec![
            ask(
                say!(
                    l,
                    "Combien font ensemble une largeur et une longueur ?",
                    "How much are one width and one length together?"
                ),
                say!(
                    l,
                    "Le périmètre compte deux largeurs et deux longueurs : on en prend la moitié.",
                    "The perimeter holds two widths and two lengths: take half of it."
                ),
                format!("{tp} ÷ 2 = {th}"),
                half,
                "cm",
                vec![mistake(
                    around / 4,
                    say!(
                        l,
                        "Diviser par 4 donnerait le côté d'un carré. Ici les côtés sont différents.",
                        "Dividing by 4 would give the side of a square. Here the sides are different."
                    ),
                )],
            ),
            Part::new(
                say!(
                    l,
                    "Si x est la largeur, la longueur est x + {tm}. Que vaut la largeur ?",
                    "If x is the width, the length is x + {tm}. What is the width?"
                ),
                Answer::Number(width),
                vec![
                    step(
                        say!(
                            l,
                            "On enlève {tm} : il reste deux fois la largeur.",
                            "Take {tm} away: twice the width is left."
                        ),
                        format!("{th} − {tm} = {tt}"),
                    ),
                    step(say!(l, "On divise par 2.", "Divide by 2."), format!("{tt} ÷ 2 = {tw}")),
                ],
                vec![
                    mistake(
                        half / 2,
                        say!(
                            l,
                            "Vous avez partagé en deux parts égales : la longueur a {tm} cm de plus.",
                            "You made two equal shares: the length has {tm} cm more."
                        ),
                    ),
                    mistake(
                        half / 2 - more,
                        say!(
                            l,
                            "Enlevez {tm} avant de partager en deux, pas après.",
                            "Take {tm} away before sharing in two, not after."
                        ),
                    ),
                    mistake(
                        length,
                        say!(l, "Vous avez trouvé la longueur.", "You found the length."),
                    ),
                    mistake(
                        twice,
                        say!(
                            l,
                            "C'est deux fois la largeur : il reste à diviser par 2.",
                            "That is twice the width: divide by 2."
                        ),
                    ),
                ],
            )
            .formula(format!("x + x + {tm} = {th}"))
            .hint(say!(
                l,
                "Regroupez les x : combien y en a-t-il ?",
                "Gather the x: how many are there?"
            ))
            .unit("cm"),
            ask(
                say!(l, "Que vaut la longueur ?", "What is the length?"),
                say!(l, "On ajoute {tm} à la largeur.", "Add {tm} to the width."),
                format!("{tw} + {tm} = {tl}"),
                length,
                "cm",
                vec![mistake(
                    width - more,
                    say!(
                        l,
                        "La longueur est plus grande que la largeur.",
                        "The length is larger than the width."
                    ),
                )],
            ),
        ];
        if m.difficulty > 1 {
            let area = width * length;
            parts.push(ask(
                say!(l, "Quelle est son aire ?", "What is its area?"),
                say!(l, "Aire = largeur × longueur.", "Area = width × length."),
                format!("{tw} × {tl} = {}", m.n(area)),
                area,
                "cm²",
                vec![
                    mistake(
                        half,
                        say!(
                            l,
                            "Vous avez ajouté les côtés : pour une aire, on les multiplie.",
                            "You added the sides: for an area, multiply them."
                        ),
                    ),
                    mistake(around, say!(l, "C'est le périmètre.", "That is the perimeter.")),
                ],
            ));
        }
        return (context, parts);
    }
    // Three shares, one of them several times another.
    let small = m.rng.int(4, m.by([15, 30, 60, 120]));
    let times = m.rng.int(2, m.by([3, 4, 6, 8]));
    let more = m.rng.int(2, m.by([10, 20, 40, 80]));
    let total = small + small * times + small + more;
    let (count, left) = (times + 2, total - more);
    let (tt, tl, ts) = (m.n(whole(total)), m.n(whole(left)), m.n(whole(small)));
    let context = say!(
        l,
        "Trois équipes ont planté {tt} arbres. La deuxième en a planté {times} fois plus que la première, et la troisième {more} de plus que la première.",
        "Three teams planted {tt} trees. The second one planted {times} times as many as the first, and the third one {more} more than the first."
    );
    let hint = say!(
        l,
        "Si x est le nombre de la première, écrivez les deux autres avec x.",
        "If x is the number of the first team, write the other two with x."
    );
    let (n2, n3) = (m.n(whole(small * times)), m.n(whole(small + more)));
    let parts = vec![
        ask(
            say!(
                l,
                "Avec x arbres pour la première équipe, combien de fois x compte-t-on en tout ?",
                "With x trees for the first team, how many times is x counted in all?"
            ),
            say!(
                l,
                "La première compte 1 fois x, la deuxième {times} fois, la troisième 1 fois.",
                "The first team counts x once, the second {times} times, the third once."
            ),
            format!("1 + {times} + 1 = {count}"),
            whole(count),
            "",
            vec![mistake(
                whole(times + 1),
                say!(
                    l,
                    "Vous avez oublié une équipe : elles sont trois.",
                    "You forgot one team: there are three."
                ),
            )],
        ),
        Part::new(
            say!(
                l,
                "Combien d'arbres la première équipe a-t-elle plantés ?",
                "How many trees did the first team plant?"
            ),
            Answer::Number(whole(small)),
            vec![
                step(
                    say!(
                        l,
                        "On enlève les {more} arbres en plus de la troisième équipe.",
                        "Take away the {more} extra trees of the third team."
                    ),
                    format!("{tt} − {more} = {tl}"),
                ),
                step(
                    say!(
                        l,
                        "Il reste {count} fois x : on divise.",
                        "{count} times x is left: divide."
                    ),
                    format!("{tl} ÷ {count} = {ts}"),
                ),
            ],
            vec![
                mistake(
                    whole(total) / count,
                    say!(
                        l,
                        "Vous avez oublié d'enlever les {more} arbres en plus avant de diviser.",
                        "You forgot to take away the {more} extra trees before dividing."
                    ),
                ),
                mistake(
                    whole(left) / 3,
                    say!(
                        l,
                        "Les équipes n'ont pas planté autant : il faut compter {count} fois x, pas 3.",
                        "The teams did not plant the same number: count x {count} times, not 3."
                    ),
                ),
            ],
        )
        .formula(format!("{count}x + {more} = {tt}"))
        .hint(hint),
        ask(
            say!(l, "Et la deuxième ?", "And the second one?"),
            say!(l, "On multiplie par {times}.", "Multiply by {times}."),
            format!("{ts} × {times} = {n2}"),
            whole(small * times),
            "",
            vec![mistake(
                whole(small + times),
                say!(
                    l,
                    "« {times} fois plus » se calcule avec une multiplication.",
                    "“{times} times as many” is a multiplication."
                ),
            )],
        ),
        ask(
            say!(l, "Et la troisième ?", "And the third one?"),
            say!(l, "On ajoute {more}.", "Add {more}."),
            format!("{ts} + {more} = {n3}"),
            whole(small + more),
            "",
            vec![mistake(
                whole(small * more),
                say!(
                    l,
                    "« {more} de plus » se calcule avec une addition.",
                    "“{more} more” is an addition."
                ),
            )],
        ),
    ];
    (context, parts)
}
