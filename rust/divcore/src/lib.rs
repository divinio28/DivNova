//! DivCore: from a parsed document to structured knowledge that can be read,
//! searched and traced back to its pages.
//!
//! ```text
//! Document (pages, blocks) -> Engine::analyze -> KnowledgeBase
//!                                                 |- outline, sentences
//!                                                 |- definitions, concepts, relations
//!                                                 |- summaries, concept sheets
//!                                                 `- lexical search with coverage
//! ```
//!
//! DivCore is made of rules and classical statistics. It selects, links and
//! locates what the document says. It does not write free text and it does not
//! understand language the way a large language model appears to.

pub mod document;
pub mod engine;
pub mod error;
pub mod knowledge;
pub mod model;
pub mod outline;
pub mod provenance;
pub mod subject;
mod watch;

pub use document::{BBox, Block, BlockKind, Document, Format, Line, Page, PageIssue};
pub use engine::Engine;
pub use error::DivError;
pub use knowledge::*;
pub use provenance::{Evidence, Provenance, SourceRef};
pub use subject::{Confidence, Recognition, Subject};
pub use text_engine::{Language, Span};
pub use watch::Watch;
