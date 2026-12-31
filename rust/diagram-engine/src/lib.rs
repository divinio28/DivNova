//! UML diagrams held as structures, never as pictures.
//!
//! structure → [`validate`] → [`layout`] → a [`Scene`] that the app draws, or an SVG file.
//! A learner's diagram has the same structure, so [`compare`] explains each mistake
//! instead of comparing images. Class diagrams only, for now.

mod compare;
mod layout;
mod mistakes;
mod model;
mod scene;
mod text;
mod validate;

pub use compare::{compare, Difference};
pub use layout::{layout, LayoutError, MAX_CLASSES};
pub use mistakes::{introduce_mistake, Altered};
pub use model::{
    Attribute, Class, ClassDiagram, ClassKind, Multiplicity, Operation, Parameter, Relation, RelationKind, Visibility,
};
pub use scene::{Anchor, Highlights, Label, Mark, Point, Rect, Scene, Shape, TextStyle, Wire};
pub use text::{mermaid, statement};
pub use validate::{validate, Problem};
