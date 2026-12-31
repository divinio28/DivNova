//! Builds exercises.

mod equations;
mod expressions;
mod percentages;
mod problems;
mod units;

use crate::audit::audit;
use crate::exercise::{Exercise, Mistake, Part, Step};
use crate::number::{show, Ratio};
use crate::rng::Rng;
use crate::skill::{Domain, Skill};
use text_engine::Language;

/// Seeds tried before giving up. The tests check that the first one is always enough.
const TRIES: u64 = 20;

/// Choices and language of the exercise being built.
pub(crate) struct Maker {
    pub(crate) rng: Rng,
    pub(crate) language: Language,
    pub(crate) difficulty: u8,
}

impl Maker {
    /// Exact writing in the language of the exercise.
    pub(crate) fn n(&self, value: Ratio) -> String {
        show(value, self.language)
    }

    /// The choice of the difficulty, from the easiest.
    pub(crate) fn by<T: Copy>(&self, values: [T; 4]) -> T {
        values[usize::from(self.difficulty) - 1]
    }
}

pub(crate) fn step(rule: String, work: String) -> Step {
    Step { rule, work }
}

pub(crate) fn mistake(value: Ratio, why: String) -> Mistake {
    Mistake { value, why }
}

/// Exercise of a skill. Difficulty goes from 1 to 4.
///
/// Returns `None` only if no seed near this one passes the second calculation, which
/// would be a defect: nothing unchecked is ever returned.
pub fn generate(skill: Skill, difficulty: u8, seed: u64, language: Language) -> Option<Exercise> {
    let difficulty = difficulty.clamp(1, 4);
    (0..TRIES)
        .map(|i| build(skill, difficulty, seed.wrapping_add(i), language))
        .find(|e| audit(e).is_ok())
}

/// The exercise before its second calculation.
pub(crate) fn build(skill: Skill, difficulty: u8, seed: u64, language: Language) -> Exercise {
    // The language is not part of the draw: both languages get the same numbers.
    let place = Skill::ALL.iter().position(|s| *s == skill).unwrap_or(0) as u64;
    let mut maker = Maker {
        rng: Rng::new(seed ^ (place << 48) ^ (u64::from(difficulty) << 56)),
        language,
        difficulty,
    };
    let (context, parts): (Option<String>, Vec<Part>) = match skill.domain() {
        Domain::Order | Domain::Fractions => (None, vec![expressions::part(skill, &mut maker)]),
        Domain::Percentages => (None, vec![percentages::part(skill, &mut maker)]),
        Domain::Units => (None, vec![units::part(skill, &mut maker)]),
        Domain::Equations => (None, vec![equations::part(skill, &mut maker)]),
        Domain::Problems => {
            let (context, parts) = problems::problem(skill, &mut maker);
            (Some(context), parts)
        }
    };
    let code = if language == Language::French { "fr" } else { "en" };
    Exercise {
        id: format!("{}:{difficulty}:{seed}:{code}", skill.id()),
        skill,
        difficulty,
        language,
        context,
        parts,
    }
}

/// The exercise an identifier stands for.
pub fn from_id(id: &str) -> Option<Exercise> {
    let mut fields = id.split(':');
    let skill = Skill::from_id(fields.next()?)?;
    let difficulty: u8 = fields.next()?.parse().ok().filter(|d| (1..=4).contains(d))?;
    let seed = fields.next()?.parse().ok()?;
    let language = match fields.next()? {
        "fr" => Language::French,
        "en" => Language::English,
        _ => return None,
    };
    if fields.next().is_some() {
        return None;
    }
    generate(skill, difficulty, seed, language)
}

/// Another exercise of the same skill and difficulty, with other numbers.
pub fn similar(exercise: &Exercise) -> Option<Exercise> {
    let seed: u64 = exercise.id.split(':').nth(2)?.parse().ok()?;
    let same = |e: &Exercise| {
        e.context == exercise.context
            && e.parts
                .iter()
                .map(|p| (&p.question, &p.formula))
                .eq(exercise.parts.iter().map(|p| (&p.question, &p.formula)))
    };
    (1..=50)
        .filter_map(|i| {
            generate(
                exercise.skill,
                exercise.difficulty,
                seed.wrapping_add(i),
                exercise.language,
            )
        })
        .find(|e| !same(e))
}
