use crate::model::{ClassDiagram, ClassKind, Multiplicity, RelationKind};
use std::collections::HashSet;

/// A rule of UML that the diagram breaks. Numbers are positions in the diagram.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// No class at all.
    Empty,
    /// A name is missing or holds a line break or a symbol of the notation.
    InvalidName(String),
    /// Two classes have the same name.
    DuplicateClass(String),
    /// Two attributes, or two operations with the same parameter types, have the same name.
    DuplicateMember {
        /// Class.
        class: String,
        /// Member.
        member: String,
    },
    /// An interface only announces operations.
    InterfaceWithAttributes(String),
    /// A relation names a class that does not exist.
    UnknownClass {
        /// Relation.
        relation: usize,
        /// Missing class.
        name: String,
    },
    /// Two relations say the same thing.
    DuplicateRelation(usize),
    /// A class would inherit from itself, directly or not.
    InheritanceCycle(Vec<String>),
    /// A class would contain itself, directly or not, without any way to stop.
    EndlessComposition(Vec<String>),
    /// Inheritance joins two classes or two interfaces, not one of each.
    InheritanceBetweenKinds(usize),
    /// A realization goes from a class to an interface.
    RealizationWithoutInterface(usize),
    /// Lower bound above the upper one, or an upper bound of zero.
    ImpossibleMultiplicity(usize),
    /// Inheritance, realization and dependency do not link instances.
    MultiplicityWithoutInstances(usize),
    /// A part belongs to one whole at most.
    SharedComposition(usize),
}

/// Every broken rule. An empty list means that the diagram can be drawn.
pub fn validate(diagram: &ClassDiagram) -> Vec<Problem> {
    let mut found = Vec::new();
    if diagram.classes.is_empty() {
        found.push(Problem::Empty);
    }
    let mut names = HashSet::new();
    for class in &diagram.classes {
        check_name(&class.name, &mut found);
        if !names.insert(&class.name) {
            found.push(Problem::DuplicateClass(class.name.clone()));
        }
        if class.kind == ClassKind::Interface && !class.attributes.is_empty() {
            found.push(Problem::InterfaceWithAttributes(class.name.clone()));
        }
        let mut members = HashSet::new();
        let duplicate = |member: &str| Problem::DuplicateMember {
            class: class.name.clone(),
            member: member.to_owned(),
        };
        for a in &class.attributes {
            check_name(&a.name, &mut found);
            if !members.insert((a.name.clone(), None)) {
                found.push(duplicate(&a.name));
            }
        }
        for o in &class.operations {
            check_name(&o.name, &mut found);
            let types = o.parameters.iter().map(|p| p.kind.clone()).collect::<Vec<_>>();
            if !members.insert((o.name.clone(), Some(types))) {
                found.push(duplicate(&o.name));
            }
        }
    }
    let mut seen = HashSet::new();
    for (i, r) in diagram.relations.iter().enumerate() {
        let ends = [&r.from, &r.to].map(|name| {
            let class = diagram.index(name).map(|c| &diagram.classes[c]);
            if class.is_none() {
                found.push(Problem::UnknownClass {
                    relation: i,
                    name: name.clone(),
                });
            }
            class
        });
        // An association reads both ways: A–B and B–A are the same.
        let (mut a, mut b) = (r.from.clone(), r.to.clone());
        if r.kind == RelationKind::Association && a > b {
            std::mem::swap(&mut a, &mut b);
        }
        if !seen.insert((r.kind as u8, a, b, r.label.clone())) {
            found.push(Problem::DuplicateRelation(i));
        }
        if let [Some(from), Some(to)] = ends {
            let interfaces = [from, to].map(|c| c.kind == ClassKind::Interface);
            if r.kind == RelationKind::Inheritance && interfaces[0] != interfaces[1] {
                found.push(Problem::InheritanceBetweenKinds(i));
            }
            if r.kind == RelationKind::Realization && interfaces != [false, true] {
                found.push(Problem::RealizationWithoutInterface(i));
            }
        }
        let bounds = [r.from_multiplicity, r.to_multiplicity];
        let impossible = |m: Multiplicity| m.max.is_some_and(|max| max == 0 || m.min > max);
        if bounds.into_iter().flatten().any(impossible) {
            found.push(Problem::ImpossibleMultiplicity(i));
        }
        if !r.kind.links_instances() && bounds.iter().any(Option::is_some) {
            found.push(Problem::MultiplicityWithoutInstances(i));
        }
        if r.kind == RelationKind::Composition && bounds[0].is_some_and(|m| m.max != Some(1)) {
            found.push(Problem::SharedComposition(i));
        }
    }
    found.extend(cycle(diagram, |k, _| k == RelationKind::Inheritance).map(Problem::InheritanceCycle));
    // Only a part that is required at every level makes the chain endless: a folder may hold folders.
    let required = |k, to: Option<Multiplicity>| k == RelationKind::Composition && to.is_some_and(|m| m.min > 0);
    found.extend(cycle(diagram, required).map(Problem::EndlessComposition));
    found
}

fn check_name(name: &str, found: &mut Vec<Problem>) {
    let correct = |c: char| c.is_alphanumeric() || matches!(c, '_' | ' ' | '-' | '\'' | '’');
    if name.trim() != name || name.is_empty() || name.chars().count() > 60 || !name.chars().all(correct) {
        found.push(Problem::InvalidName(name.to_owned()));
    }
}

/// First cycle made of the chosen relations.
fn cycle(diagram: &ClassDiagram, keep: impl Fn(RelationKind, Option<Multiplicity>) -> bool) -> Option<Vec<String>> {
    let next: Vec<Vec<usize>> = diagram
        .classes
        .iter()
        .map(|c| {
            let of = diagram
                .relations
                .iter()
                .filter(|r| r.from == c.name && keep(r.kind, r.to_multiplicity));
            of.filter_map(|r| diagram.index(&r.to)).collect()
        })
        .collect();
    let mut done = vec![false; next.len()];
    for start in 0..next.len() {
        let (mut path, mut at) = (vec![start], vec![0]);
        while let Some(&node) = path.last() {
            let step = at.len() - 1;
            match next[node].get(at[step]) {
                _ if done[node] => {
                    path.pop();
                    at.pop();
                }
                None => {
                    done[node] = true;
                    path.pop();
                    at.pop();
                }
                Some(&to) => {
                    at[step] += 1;
                    if let Some(i) = path.iter().position(|&n| n == to) {
                        return Some(path[i..].iter().map(|&n| diagram.classes[n].name.clone()).collect());
                    }
                    path.push(to);
                    at.push(0);
                }
            }
        }
    }
    None
}
