//! Progress of a learner, notion by notion.
//!
//! Nothing here is learned by a model, and nothing is stored: [`memory`] reads the
//! list of past answers and says, for each notion, what they prove. The same answers
//! at the same time always give the same result, so a level can be explained and
//! checked. [`choose`] then decides what to ask, with one rule for every subject: [`plan`]
//! applies it to a course, [`topics`] to a list of skills.
//!
//! There is no overall mark. A chapter, a course or a subject is described by how
//! many of its notions reached each level.

pub mod choose;
pub mod memory;
pub mod plan;
pub mod topics;

pub use activity::{Activity, Attempt, Kind};
pub use choose::{step, Urgency};
pub use memory::{overall, study, Level, Skill};
pub use plan::{next_step, progress, Learner, Mode, Progress, Reason, Request, SkillReport, Step, Support};
pub use topics::{next_topic, Choice, Topic};
