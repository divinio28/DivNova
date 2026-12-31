//! Everything the learner reads, in French and in English. The exercise text and the
//! explanations come from the same structure as the correction, so they cannot disagree.

use crate::compare::Difference;
use crate::model::{ClassDiagram, ClassKind, Multiplicity, Relation, RelationKind};
use crate::validate::Problem;
use std::fmt::Write;
use text_engine::Language;

/// Picks the text of a language, with the usual format arguments.
macro_rules! say {
    ($language:expr, $french:literal, $english:literal) => {
        match $language {
            Language::French => format!($french),
            Language::English => format!($english),
        }
    };
}

/// The diagram told in words: one sentence for each class, then for each relation.
pub fn statement(diagram: &ClassDiagram, language: Language) -> Vec<String> {
    let mut out = class_statement(diagram, language);
    out.extend(relation_statement(diagram, language));
    out
}

/// What each class holds.
pub(crate) fn class_statement(diagram: &ClassDiagram, language: Language) -> Vec<String> {
    let french = language == Language::French;
    let describe = |c: &crate::model::Class| {
        let what = noun(c.kind, french);
        let name = &c.name;
        let attributes: Vec<String> = c.attributes.iter().map(|a| a.name.clone()).collect();
        let operations: Vec<String> = c.operations.iter().map(|o| format!("{}()", o.name)).collect();
        let nouns = match french {
            true => [("l'attribut", "les attributs"), ("l'opération", "les opérations")],
            false => [("the attribute", "the attributes"), ("the operation", "the operations")],
        };
        let and = if french { "et" } else { "and" };
        let parts: Vec<String> = [attributes, operations]
            .iter()
            .zip(nouns)
            .filter(|(names, _)| !names.is_empty())
            .map(|(names, (one, many))| format!("{} {}", if names.len() == 1 { one } else { many }, list(names, and)))
            .collect();
        let held = parts.join(if french { " et " } else { " and " });
        if held.is_empty() {
            return say!(
                language,
                "{what} {name} est décrite sans détail.",
                "{what} {name} is given without details."
            );
        }
        say!(language, "{what} {name} possède {held}.", "{what} {name} has {held}.")
    };
    diagram.classes.iter().map(describe).collect()
}

/// How the classes are linked, and by how many instances.
pub(crate) fn relation_statement(diagram: &ClassDiagram, language: Language) -> Vec<String> {
    diagram
        .relations
        .iter()
        .map(|r| {
            let mut line = meaning(r, language);
            for (one, other, m) in [
                (&r.from, &r.to, r.to_multiplicity),
                (&r.to, &r.from, r.from_multiplicity),
            ] {
                if let Some(m) = m {
                    let _ = write!(line, " {}", counting(one, other, m, language));
                }
            }
            line
        })
        .collect()
}

fn noun(kind: ClassKind, french: bool) -> &'static str {
    match (kind, french) {
        (ClassKind::Class, true) => "La classe",
        (ClassKind::Class, false) => "The class",
        (ClassKind::Abstract, true) => "La classe abstraite",
        (ClassKind::Abstract, false) => "The abstract class",
        (ClassKind::Interface, true) => "L'interface",
        (ClassKind::Interface, false) => "The interface",
    }
}

fn list(names: &[String], and: &str) -> String {
    match names.split_last() {
        Some((last, first)) if !first.is_empty() => format!("{} {and} {last}", first.join(", ")),
        _ => names.concat(),
    }
}

/// "de Livre", "d'Auteur". The h of the built-in names is silent.
pub(crate) fn of(name: &str) -> String {
    let vowel = name
        .chars()
        .next()
        .is_some_and(|c| "aeiouyhéèêàâîôû".contains(c.to_lowercase().next().unwrap_or(c)));
    format!("{}{name}", if vowel { "d'" } else { "de " })
}

/// What a relation says, without its multiplicities.
fn meaning(r: &Relation, language: Language) -> String {
    let (a, b, label) = (&r.from, &r.to, &r.label);
    let of_b = of(b);
    match r.kind {
        RelationKind::Inheritance => say!(
            language,
            "La classe {a} est une sorte {of_b} : elle hérite de cette classe.",
            "The class {a} is a kind of {b}: it inherits from it."
        ),
        RelationKind::Realization => say!(
            language,
            "La classe {a} réalise l'interface {b}.",
            "The class {a} realizes the interface {b}."
        ),
        RelationKind::Dependency => say!(
            language,
            "La classe {a} utilise {b} sans garder de lien durable.",
            "The class {a} uses {b} without keeping a lasting link."
        ),
        RelationKind::Composition => say!(
            language,
            "La classe {a} est composée {of_b} : la partie disparaît avec le tout.",
            "The class {a} is composed of {b}: the part disappears with the whole."
        ),
        RelationKind::Aggregation => say!(
            language,
            "La classe {a} regroupe des instances {of_b}, qui peuvent exister seules.",
            "The class {a} groups instances of {b}, which can exist on their own."
        ),
        RelationKind::Association if label.is_empty() => {
            say!(
                language,
                "Les classes {a} et {b} sont associées.",
                "The classes {a} and {b} are associated."
            )
        }
        RelationKind::Association => say!(
            language,
            "Les classes {a} et {b} sont liées par l'association «\u{a0}{label}\u{a0}».",
            "The classes {a} and {b} are linked by the association “{label}”."
        ),
    }
}

/// "Une instance de Commande est liée à au moins une instance de LigneCommande."
fn counting(one: &str, other: &str, m: Multiplicity, language: Language) -> String {
    let amount = amount(m, language);
    let (of_one, of_other) = (of(one), of(other));
    say!(
        language,
        "Une instance {of_one} est liée à {amount} {of_other}.",
        "One instance of {one} is linked to {amount} of {other}."
    )
}

fn amount(m: Multiplicity, language: Language) -> String {
    let count = |n: u32| match (language, n) {
        (Language::French, 1) => "une instance".to_owned(),
        (Language::English, 1) => "one instance".to_owned(),
        (_, n) => format!("{n} instances"),
    };
    match (m.min, m.max) {
        (0, None) => say!(language, "un nombre quelconque d'instances", "any number of instances"),
        (n, None) => {
            let n = count(n);
            say!(language, "au moins {n}", "at least {n}")
        }
        (a, Some(b)) if a == b => {
            let n = count(a);
            say!(language, "exactement {n}", "exactly {n}")
        }
        (0, Some(n)) => {
            let n = count(n);
            say!(language, "au plus {n}", "at most {n}")
        }
        (a, Some(b)) => say!(language, "{a} à {b} instances", "{a} to {b} instances"),
    }
}

/// Name of a kind of relation.
pub fn kind_name(kind: RelationKind, language: Language) -> &'static str {
    let french = language == Language::French;
    match kind {
        RelationKind::Association => "association",
        RelationKind::Aggregation => ["aggregation", "agrégation"][usize::from(french)],
        RelationKind::Composition => "composition",
        RelationKind::Inheritance => ["inheritance", "héritage"][usize::from(french)],
        RelationKind::Realization => ["realization", "réalisation"][usize::from(french)],
        RelationKind::Dependency => ["dependency", "dépendance"][usize::from(french)],
    }
}

fn class_kind_name(kind: ClassKind, language: Language) -> &'static str {
    match (kind, language) {
        (ClassKind::Class, Language::French) => "une classe",
        (ClassKind::Class, Language::English) => "a class",
        (ClassKind::Abstract, Language::French) => "une classe abstraite",
        (ClassKind::Abstract, Language::English) => "an abstract class",
        (ClassKind::Interface, Language::French) => "une interface",
        (ClassKind::Interface, Language::English) => "an interface",
    }
}

/// Why something is wrong and what was expected.
pub fn explain(mistake: &Difference, language: Language) -> String {
    match mistake {
        Difference::MissingClass(name) => {
            say!(language, "Il manque la classe {name}.", "The class {name} is missing.")
        }
        Difference::ExtraClass(name) => {
            say!(
                language,
                "L'énoncé ne parle pas de la classe {name}.",
                "The text does not mention the class {name}."
            )
        }
        Difference::WrongClassKind { class, expected, found } => {
            let (right, wrong) = (class_kind_name(*expected, language), class_kind_name(*found, language));
            say!(
                language,
                "{class} est {right}, pas {wrong}.",
                "{class} is {right}, not {wrong}."
            )
        }
        Difference::MissingMember { class, member } => say!(
            language,
            "Il manque «\u{a0}{member}\u{a0}» dans {class}.",
            "“{member}” is missing from {class}."
        ),
        Difference::ExtraMember { class, member } => say!(
            language,
            "L'énoncé ne place pas «\u{a0}{member}\u{a0}» dans {class}.",
            "The text does not put “{member}” in {class}."
        ),
        Difference::MissingRelation(r) => {
            let (a, b, why) = (&r.from, &r.to, meaning(r, language));
            say!(
                language,
                "Il manque un lien entre {a} et {b}. {why}",
                "A link is missing between {a} and {b}. {why}"
            )
        }
        Difference::ExtraRelation(r) => {
            let (a, b) = (&r.from, &r.to);
            say!(
                language,
                "L'énoncé ne demande pas ce lien entre {a} et {b}.",
                "The text does not ask for this link between {a} and {b}."
            )
        }
        Difference::WrongRelationKind { expected, found } => {
            let (a, b, why) = (&expected.from, &expected.to, meaning(expected, language));
            let (right, wrong) = (kind_name(expected.kind, language), kind_name(found.kind, language));
            say!(
                language,
                "Entre {a} et {b}, le lien attendu est : {right}, et non : {wrong}. {why}",
                "Between {a} and {b}, the expected link is: {right}, not: {wrong}. {why}"
            )
        }
        Difference::ReversedRelation(r) => {
            let (a, b, why) = (&r.from, &r.to, meaning(r, language));
            say!(
                language,
                "Le lien entre {a} et {b} est à l'envers. {why}",
                "The link between {a} and {b} is the wrong way round. {why}"
            )
        }
        Difference::WrongMultiplicity { expected, near, found } => {
            let at_start = near == &expected.from;
            let (other, right) = match at_start {
                true => (&expected.to, expected.from_multiplicity),
                false => (&expected.from, expected.to_multiplicity),
            };
            let Some(right) = right else { return String::new() };
            let why = counting(other, near, right, language);
            let of_near = of(near);
            match found {
                Some(wrong) => say!(
                    language,
                    "Près {of_near}, il faut {right} et non {wrong}. {why}",
                    "Near {near}, it should be {right}, not {wrong}. {why}"
                ),
                None => say!(
                    language,
                    "Près {of_near}, il faut {right}. {why}",
                    "Near {near}, it should be {right}. {why}"
                ),
            }
        }
    }
}

/// Why a diagram cannot exist, whatever the exercise asks for.
pub fn explain_problem(problem: &Problem, diagram: &ClassDiagram, language: Language) -> String {
    let ends = |i: usize| {
        diagram
            .relations
            .get(i)
            .map_or((String::new(), String::new()), |r| (r.from.clone(), r.to.clone()))
    };
    match problem {
        Problem::InheritanceCycle(names) | Problem::EndlessComposition(names) => {
            let path = names
                .iter()
                .chain(names.first())
                .cloned()
                .collect::<Vec<_>>()
                .join(" → ");
            match problem {
                Problem::InheritanceCycle(_) => say!(
                    language,
                    "Une classe hériterait d'elle-même : {path}.",
                    "A class would inherit from itself: {path}."
                ),
                _ => say!(
                    language,
                    "Une classe se contiendrait elle-même sans fin : {path}.",
                    "A class would contain itself endlessly: {path}."
                ),
            }
        }
        Problem::DuplicateRelation(i) => {
            let (a, b) = ends(*i);
            say!(
                language,
                "Ce lien entre {a} et {b} existe déjà.",
                "This link between {a} and {b} already exists."
            )
        }
        Problem::InheritanceBetweenKinds(_) => say!(
            language,
            "Une classe n'hérite pas d'une interface : elle la réalise.",
            "A class does not inherit from an interface: it realizes it."
        ),
        Problem::RealizationWithoutInterface(i) => {
            let (_, b) = ends(*i);
            say!(
                language,
                "Une réalisation va d'une classe vers une interface, et {b} doit donc être une interface.",
                "A realization goes from a class to an interface, so {b} must be an interface."
            )
        }
        Problem::SharedComposition(_) => say!(
            language,
            "Dans une composition, une partie appartient à un seul tout : 1 ou 0..1 du côté du tout.",
            "In a composition, a part belongs to a single whole: 1 or 0..1 on the side of the whole."
        ),
        Problem::ImpossibleMultiplicity(_) | Problem::MultiplicityWithoutInstances(_) => say!(
            language,
            "Ce nombre n'a pas de sens pour ce lien.",
            "This number makes no sense for this link."
        ),
        Problem::Empty
        | Problem::InvalidName(_)
        | Problem::DuplicateClass(_)
        | Problem::DuplicateMember { .. }
        | Problem::InterfaceWithAttributes(_)
        | Problem::UnknownClass { .. } => {
            say!(
                language,
                "Ce diagramme ne respecte pas les règles d'UML.",
                "This diagram breaks the rules of UML."
            )
        }
    }
}

/// The diagram in Mermaid notation, to export it or to have another tool read it.
pub fn mermaid(diagram: &ClassDiagram) -> String {
    let mut out = String::from("classDiagram\n");
    for (i, c) in diagram.classes.iter().enumerate() {
        let _ = writeln!(out, "  class C{i}[\"{}\"] {{", c.name);
        match c.kind {
            ClassKind::Class => {}
            ClassKind::Abstract => out.push_str("    <<abstract>>\n"),
            ClassKind::Interface => out.push_str("    <<interface>>\n"),
        }
        let operations = c.operations.iter().map(|o| o.signature());
        for member in c.attributes.iter().map(|a| a.signature()).chain(operations) {
            let _ = writeln!(out, "    {}", member.replacen(' ', "", 1));
        }
        out.push_str("  }\n");
    }
    for r in &diagram.relations {
        let (Some(a), Some(b)) = (diagram.index(&r.from), diagram.index(&r.to)) else {
            continue;
        };
        let arrow = match r.kind {
            RelationKind::Association => "--",
            RelationKind::Aggregation => "o--",
            RelationKind::Composition => "*--",
            RelationKind::Inheritance => "--|>",
            RelationKind::Realization => "..|>",
            RelationKind::Dependency => "..>",
        };
        let number = |m: Option<Multiplicity>| m.map_or(String::new(), |m| format!("\"{m}\" "));
        let label = if r.label.is_empty() {
            String::new()
        } else {
            format!(" : {}", r.label)
        };
        let (left, right) = (number(r.from_multiplicity), number(r.to_multiplicity));
        let _ = writeln!(out, "  C{a} {left}{arrow} {right}C{b}{label}");
    }
    out
}
