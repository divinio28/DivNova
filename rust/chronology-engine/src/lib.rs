//! Time in a course: dates, events, their order, and exercises about it.
//!
//! Everything comes from the document. [`dates`] reads what a sentence says of time;
//! [`timeline`] keeps each event with the exact sentence and page it comes from;
//! [`exercise`] only asks about an order that the dates prove. A date that is missing
//! or can be read in two ways is shown as such and never completed.
//!
//! No calendar of known events is used, so any subject works: a history course, the
//! eras of geology, the versions of a program, the steps of an experiment.

pub mod dates;
pub mod exercise;
pub mod timeline;

pub use dates::{Doubt, Interval, Precision, When};
pub use exercise::{check, correct, next_step, Exercise, Gap, Task, Verdict};
pub use timeline::{timeline, Event, Link, LinkKind, Sequence, Timeline, Unplaced, Why};
