//! Exact calculation: exercises, their solutions, and the correction of an answer.
//!
//! No language model and no floating point number: [`number`] holds exact fractions.
//! A [`Skill`], a difficulty and a seed give an [`Exercise`] with its statement, its
//! steps and the results of the usual mistakes. The same three always give the same
//! exercise, so an identifier is enough to find it again.
//!
//! Before an exercise leaves this crate, [`audit`] reads what the learner will see
//! and works it out again in another way. The project also checks thousands of
//! exercises with a program written in another language, see `scripts/math`.

mod audit;
mod calculation;
mod check;
mod equation;
mod exercise;
mod expr;
mod generate;
mod number;
mod rng;
mod skill;

pub use audit::audit;
pub use calculation::{second_reading, Calculation};
pub use check::{check, Verdict};
pub use exercise::{Answer, Exercise, Mistake, Part, Step};
pub use generate::{from_id, generate, similar};
pub use number::{show, Ratio};
pub use skill::{Domain, Skill};

/// Picks the text of a language, with the usual format arguments.
macro_rules! say {
    ($language:expr, $french:literal, $english:literal $(, $name:ident = $value:expr)* $(,)?) => {
        match $language {
            text_engine::Language::French => format!($french $(, $name = $value)*),
            text_engine::Language::English => format!($english $(, $name = $value)*),
        }
    };
}
pub(crate) use say;
