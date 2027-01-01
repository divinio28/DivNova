//! UML diagrams held as structures, never as pictures.
//!
//! structure → [`validate`] → [`layout`] → a [`Scene`] that the app draws, or an SVG file.
//! A learner's diagram has the same structure, so [`compare`] explains each mistake
//! instead of comparing images, and names the [`Skill`] to work on. [`Exercise`] puts it all together. Class diagrams only, for now.

mod compare;
mod exercise;
mod layout;
mod mistakes;
mod model;
mod scene;
mod skill;
mod text;
mod topics;
mod validate;

pub use compare::{compare, Difference};
pub use exercise::{Exercise, Hole, Target, Task, Verdict, NUMBERS};
pub use layout::{layout, LayoutError, MAX_CLASSES};
pub use mistakes::{introduce_mistake, Altered};
pub use model::{
    Attribute, Class, ClassDiagram, ClassKind, Multiplicity, Operation, Parameter, Relation, RelationKind, Visibility,
};
pub use scene::{Anchor, Highlights, Label, Mark, Place, Point, Rect, Scene, Shape, TextStyle, Wire};
pub use skill::{Family, Skill};
pub use text::{explain, explain_problem, kind_name, mermaid, statement};
pub use topics::{topics, Topic};
pub use validate::{validate, Problem};
