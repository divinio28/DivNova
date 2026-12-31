use crate::model::{ClassDiagram, ClassKind, Multiplicity, RelationKind};
use std::fmt::Write;

/// The diagram told in French, one sentence for each fact. The exercise text comes from the
/// same structure as its correction, so the two cannot disagree.
pub fn statement(diagram: &ClassDiagram) -> Vec<String> {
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
                _ => parts.push(format!("{many} {}", list(&names))),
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

fn list(names: &[String]) -> String {
    let (last, first) = names.split_last().expect("two names at least");
    format!("{} et {last}", first.join(", "))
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
