use crate::compare::{compare, Difference};
use crate::model::{ClassDiagram, Multiplicity, RelationKind};
use crate::validate::validate;

/// A diagram with one known mistake, for "find the mistake" exercises.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Altered {
    /// Diagram to show. It is drawable, but it does not match the statement any more.
    pub diagram: ClassDiagram,
    /// The only mistake.
    pub mistake: Difference,
}

/// Changes one thing in a valid diagram. The change is kept only if the corrector finds
/// exactly one mistake in it, so the correction is always certain. `None` when nothing fits.
pub fn introduce_mistake(diagram: &ClassDiagram, seed: u64) -> Option<Altered> {
    if !validate(diagram).is_empty() {
        return None;
    }
    let mut candidates: Vec<ClassDiagram> = Vec::new();
    let mut with = |change: &dyn Fn(&mut ClassDiagram)| {
        let mut copy = diagram.clone();
        change(&mut copy);
        candidates.push(copy);
    };
    for (i, relation) in diagram.relations.iter().enumerate() {
        with(&|d| {
            let r = &mut d.relations[i];
            std::mem::swap(&mut r.from, &mut r.to);
        });
        let confused = match relation.kind {
            RelationKind::Composition => RelationKind::Aggregation,
            RelationKind::Aggregation => RelationKind::Composition,
            RelationKind::Realization => RelationKind::Dependency,
            RelationKind::Association => RelationKind::Aggregation,
            _ => RelationKind::Association,
        };
        with(&|d| d.relations[i].kind = confused);
        if relation.kind.links_instances() {
            let other = |m: Multiplicity| Multiplicity {
                max: if m.max.is_none() { Some(1) } else { None },
                ..m
            };
            with(&|d| {
                let r = &mut d.relations[i];
                r.to_multiplicity = r.to_multiplicity.map(other);
            });
            with(&|d| {
                let r = &mut d.relations[i];
                r.from_multiplicity = r.from_multiplicity.map(other);
            });
        }
    }
    for (i, class) in diagram.classes.iter().enumerate() {
        if !class.attributes.is_empty() {
            with(&|d| {
                d.classes[i].attributes.remove(0);
            });
        }
    }
    let count = candidates.len().max(1);
    // Fibonacci hashing spreads neighbouring seeds.
    let start = (seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32) as usize % count;
    (0..candidates.len())
        .map(|k| &candidates[(start + k) % count])
        .find_map(|altered| {
            let mut mistakes = compare(diagram, altered);
            (validate(altered).is_empty() && mistakes.len() == 1).then(|| Altered {
                diagram: altered.clone(),
                mistake: mistakes.remove(0),
            })
        })
}
