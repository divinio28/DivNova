use crate::model::{Class, ClassDiagram, ClassKind, Multiplicity, Relation, RelationKind};
use text_engine::normalize::fold;

/// One mistake in an answer, precise enough to be explained and shown on the drawing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Difference {
    /// A class is missing.
    MissingClass(String),
    /// A class is not expected.
    ExtraClass(String),
    /// Class, abstract class or interface confused.
    WrongClassKind {
        /// Class.
        class: String,
        /// Right answer.
        expected: ClassKind,
        /// Answer given.
        found: ClassKind,
    },
    /// An attribute or an operation is missing.
    MissingMember {
        /// Class.
        class: String,
        /// Expected member.
        member: String,
    },
    /// An attribute or an operation is not expected there.
    ExtraMember {
        /// Class.
        class: String,
        /// Unexpected member.
        member: String,
    },
    /// A relation is missing.
    MissingRelation(Relation),
    /// A relation is not expected.
    ExtraRelation(Relation),
    /// The right classes are linked, but with another kind of relation.
    WrongRelationKind {
        /// Right answer.
        expected: Relation,
        /// Answer given.
        found: Relation,
    },
    /// Right relation, wrong way round.
    ReversedRelation(Relation),
    /// Right relation, wrong number near one class.
    WrongMultiplicity {
        /// Right answer.
        expected: Relation,
        /// Class near which the number is wrong.
        near: String,
        /// Answer given.
        found: Option<Multiplicity>,
    },
}

/// Compares an answer with the expected diagram. Case, accents and order do not count.
pub fn compare(expected: &ClassDiagram, answer: &ClassDiagram) -> Vec<Difference> {
    let mut out = Vec::new();
    for class in &expected.classes {
        match answer.classes.iter().find(|c| same(&c.name, &class.name)) {
            Some(found) => members(class, found, &mut out),
            None => out.push(Difference::MissingClass(class.name.clone())),
        }
    }
    let extra = answer
        .classes
        .iter()
        .filter(|c| !expected.classes.iter().any(|e| same(&e.name, &c.name)));
    out.extend(extra.map(|c| Difference::ExtraClass(c.name.clone())));
    relations(expected, answer, &mut out);
    out
}

fn same(a: &str, b: &str) -> bool {
    fold(a.trim()) == fold(b.trim())
}

fn members(expected: &Class, found: &Class, out: &mut Vec<Difference>) {
    let class = &expected.name;
    if expected.kind != found.kind {
        out.push(Difference::WrongClassKind {
            class: class.clone(),
            expected: expected.kind,
            found: found.kind,
        });
    }
    let names = |c: &Class| -> Vec<String> {
        let operations = c.operations.iter().map(|o| format!("{}()", o.name));
        c.attributes.iter().map(|a| a.name.clone()).chain(operations).collect()
    };
    let (wanted, given) = (names(expected), names(found));
    for member in wanted.iter().filter(|m| !given.iter().any(|g| same(g, m))) {
        out.push(Difference::MissingMember {
            class: class.clone(),
            member: member.clone(),
        });
    }
    for member in given.iter().filter(|m| !wanted.iter().any(|w| same(w, m))) {
        out.push(Difference::ExtraMember {
            class: class.clone(),
            member: member.clone(),
        });
    }
}

fn flip(r: &Relation) -> Relation {
    Relation {
        from: r.to.clone(),
        to: r.from.clone(),
        from_multiplicity: r.to_multiplicity,
        to_multiplicity: r.from_multiplicity,
        ..r.clone()
    }
}

fn relations(expected: &ClassDiagram, answer: &ClassDiagram, out: &mut Vec<Difference>) {
    let mut left: Vec<Option<Relation>> = answer.relations.iter().cloned().map(Some).collect();
    let mut open: Vec<&Relation> = expected.relations.iter().collect();
    let ends = |a: &Relation, b: &Relation| same(&a.from, &b.from) && same(&a.to, &b.to);
    // Exact relations are paired first, so that one mistake never hides behind another.
    for pass in 0..4 {
        open.retain(|wanted| {
            let wanted: &Relation = wanted;
            let fits = |found: &Relation| -> Option<Relation> {
                let direct = ends(wanted, found).then(|| found.clone());
                let turned = || ends(wanted, &flip(found)).then(|| flip(found));
                let numbers = |r: &Relation| {
                    (r.from_multiplicity, r.to_multiplicity) == (wanted.from_multiplicity, wanted.to_multiplicity)
                };
                let either = wanted.kind == RelationKind::Association;
                match pass {
                    0 | 1 if wanted.kind == found.kind => {
                        let ways = [direct, if either { turned() } else { None }];
                        ways.into_iter().flatten().find(|r| pass == 1 || numbers(r))
                    }
                    2 if wanted.kind == found.kind => turned(),
                    3 => direct.or_else(turned),
                    _ => None,
                }
            };
            let hit = left.iter().enumerate().find_map(|(i, r)| Some((i, fits(r.as_ref()?)?)));
            let Some((i, read)) = hit else { return true };
            let given = left[i].take().expect("found above");
            match pass {
                2 => out.push(Difference::ReversedRelation(wanted.clone())),
                3 => out.push(Difference::WrongRelationKind {
                    expected: wanted.clone(),
                    found: given,
                }),
                _ => {
                    let sides = [
                        (&wanted.from, wanted.from_multiplicity, read.from_multiplicity),
                        (&wanted.to, wanted.to_multiplicity, read.to_multiplicity),
                    ];
                    for (near, right, found) in sides {
                        if right.is_some() && right != found {
                            out.push(Difference::WrongMultiplicity {
                                expected: wanted.clone(),
                                near: near.clone(),
                                found,
                            });
                        }
                    }
                }
            }
            false
        });
    }
    out.extend(open.into_iter().cloned().map(Difference::MissingRelation));
    out.extend(left.into_iter().flatten().map(Difference::ExtraRelation));
}
