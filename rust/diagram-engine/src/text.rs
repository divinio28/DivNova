use crate::model::{ClassDiagram, ClassKind, Multiplicity, RelationKind};
use std::fmt::Write;
use text_engine::Language;

/// The diagram told in words, one sentence for each fact. The exercise text comes from the
/// same structure as its correction, so the two cannot disagree.
pub fn statement(diagram: &ClassDiagram, language: Language) -> Vec<String> {
    match language {
        Language::French => french(diagram),
        Language::English => english(diagram),
    }
}

fn english(diagram: &ClassDiagram) -> Vec<String> {
    let mut out = Vec::new();
    for c in &diagram.classes {
        let what = match c.kind {
            ClassKind::Class => "The class",
            ClassKind::Abstract => "The abstract class",
            ClassKind::Interface => "The interface",
        };
        let operations: Vec<String> = c.operations.iter().map(|o| format!("{}()", o.name)).collect();
        let attributes: Vec<String> = c.attributes.iter().map(|a| a.name.clone()).collect();
        let mut parts = Vec::new();
        for (names, noun) in [(attributes, "attribute"), (operations, "operation")] {
            match names.len() {
                0 => {}
                1 => parts.push(format!("the {noun} {}", names[0])),
                _ => parts.push(format!("the {noun}s {}", list(&names, "and"))),
            }
        }
        out.push(match parts.len() {
            0 => format!("{what} {} is given without details.", c.name),
            _ => format!("{what} {} has {}.", c.name, parts.join(" and ")),
        });
    }
    for r in &diagram.relations {
        let (a, b) = (&r.from, &r.to);
        let mut line = match r.kind {
            RelationKind::Inheritance => format!("{a} is a kind of {b}: it inherits from it."),
            RelationKind::Realization => format!("{a} realizes the interface {b}."),
            RelationKind::Dependency => format!("{a} uses {b} without keeping a lasting link."),
            RelationKind::Composition => format!("{a} is composed of {b}: the part disappears with the whole."),
            RelationKind::Aggregation => format!("{a} groups instances of {b}, which can exist on their own."),
            RelationKind::Association => format!("{a} and {b} are associated."),
        };
        for (one, other, m) in [(a, b, r.to_multiplicity), (b, a, r.from_multiplicity)] {
            if let Some(m) = m {
                let _ = write!(
                    line,
                    " An instance of {one} is linked to {} of {other}.",
                    english_amount(m)
                );
            }
        }
        out.push(line);
    }
    out
}

fn english_amount(m: Multiplicity) -> String {
    let instances = |n: u32| {
        if n == 1 {
            "1 instance".to_owned()
        } else {
            format!("{n} instances")
        }
    };
    match (m.min, m.max) {
        (0, None) => "any number of instances".to_owned(),
        (n, None) => format!("at least {}", instances(n)),
        (a, Some(b)) if a == b => format!("exactly {}", instances(a)),
        (0, Some(n)) => format!("at most {}", instances(n)),
        (a, Some(b)) => format!("{a} to {b} instances"),
    }
}

fn french(diagram: &ClassDiagram) -> Vec<String> {
    let mut out = Vec::new();
    for c in &diagram.classes {
        let what = match c.kind {
            ClassKind::Class => "La classe",
            ClassKind::Abstract => "La classe abstraite",
            ClassKind::Interface => "L'interface",
        };
        let operations: Vec<String> = c.operations.iter().map(|o| format!("{}()", o.name)).collect();
        let attributes: Vec<String> = c.attributes.iter().map(|a| a.name.clone()).collect();
        let mut parts = Vec::new();
        for (names, one, many) in [
            (attributes, "l'attribut", "les attributs"),
            (operations, "l'opération", "les opérations"),
        ] {
            match names.len() {
                0 => {}
                1 => parts.push(format!("{one} {}", names[0])),
                _ => parts.push(format!("{many} {}", list(&names, "et"))),
            }
        }
        out.push(match parts.len() {
            0 => format!("{what} {} est décrite sans détail.", c.name),
            _ => format!("{what} {} possède {}.", c.name, parts.join(" et ")),
        });
    }
    for r in &diagram.relations {
        let (a, b) = (&r.from, &r.to);
        let mut line = match r.kind {
            RelationKind::Inheritance => format!("{a} est une sorte de {b} : elle hérite de cette classe."),
            RelationKind::Realization => format!("{a} réalise l'interface {b}."),
            RelationKind::Dependency => format!("{a} utilise {b} sans garder de lien durable."),
            RelationKind::Composition => format!("{a} est composée de {b} : la partie disparaît avec le tout."),
            RelationKind::Aggregation => format!("{a} regroupe des instances de {b}, qui peuvent exister seules."),
            RelationKind::Association => format!("{a} et {b} sont associées."),
        };
        for (one, other, m) in [(a, b, r.to_multiplicity), (b, a, r.from_multiplicity)] {
            if let Some(m) = m {
                let _ = write!(line, " Une instance de {one} est liée à {} de {other}.", amount(m));
            }
        }
        out.push(line);
    }
    out
}

fn list(names: &[String], and: &str) -> String {
    let (last, first) = names.split_last().expect("two names at least");
    format!("{} {and} {last}", first.join(", "))
}

fn amount(m: Multiplicity) -> String {
    let plural = |n: u32| if n > 1 { "instances" } else { "instance" };
    match (m.min, m.max) {
        (0, None) => "un nombre quelconque d'instances".to_owned(),
        (1, None) => "au moins une instance".to_owned(),
        (n, None) => format!("au moins {n} instances"),
        (0, Some(1)) => "au plus une instance".to_owned(),
        (1, Some(1)) => "exactement une instance".to_owned(),
        (0, Some(n)) => format!("au plus {n} {}", plural(n)),
        (a, Some(b)) if a == b => format!("exactement {a} {}", plural(a)),
        (a, Some(b)) => format!("{a} à {b} instances"),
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
        let _ = writeln!(
            out,
            "  C{a} {}{arrow} {}C{b}{label}",
            number(r.from_multiplicity),
            number(r.to_multiplicity)
        );
    }
    out
}
