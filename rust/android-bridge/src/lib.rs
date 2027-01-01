//! Interface seen by Kotlin.
//!
//! Rules of this layer:
//! - it converts types and holds no logic;
//! - text positions are UTF-16 offsets, the unit of Kotlin strings, while the
//!   engine works in bytes;
//! - calls block: Kotlin must run them away from the UI thread;
//! - a panic becomes a Kotlin `InternalException`, never a crash.
//!
//! Changes that break Kotlin code must increase [`api_version`].

use divcore::{self as core, Document, Engine, KnowledgeBase, SourceRef, Span, Watch};
use document_parser::Limits;
use exercise_engine::{self as exercises, Body, Exercise};
use std::sync::{Arc, OnceLock};

mod diagram;
mod math;
mod progress;
mod time;
mod training;
mod worksheet;

pub use diagram::*;
pub use math::*;
pub use progress::*;
pub use time::*;
pub use training::*;
pub use worksheet::*;

uniffi::setup_scaffolding!();

/// Version of this interface.
#[uniffi::export]
pub fn api_version() -> u32 {
    6
}

/// Version of the engine.
#[uniffi::export]
pub fn engine_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Failure of an import or an analysis.
#[derive(Debug, PartialEq, uniffi::Error)]
pub enum CoreError {
    /// The file exceeds the limit.
    TooLarge {
        /// Limit in bytes.
        limit: u64,
    },
    /// Reading it would take more memory or time than a phone can give.
    TooComplex {
        /// Limit that was reached, for a log.
        detail: String,
    },
    /// Stopped on request.
    Cancelled,
    /// Unknown format.
    UnsupportedFormat,
    /// Damaged file.
    Malformed {
        /// Technical detail, for a log rather than for the user.
        detail: String,
    },
    /// Password needed.
    PasswordProtected,
    /// No text, for instance a scan.
    NoText,
    /// Reading failed.
    Io {
        /// Technical detail.
        detail: String,
    },
    /// Defect of the engine; the result was withheld.
    Internal {
        /// Technical detail.
        detail: String,
    },
}

impl std::fmt::Display for CoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for CoreError {}

impl From<core::DivError> for CoreError {
    fn from(error: core::DivError) -> Self {
        use core::DivError as E;
        match error {
            E::TooLarge { limit } => Self::TooLarge { limit },
            E::TooComplex(detail) => Self::TooComplex { detail },
            E::Cancelled => Self::Cancelled,
            E::UnsupportedFormat => Self::UnsupportedFormat,
            E::Malformed(detail) => Self::Malformed { detail },
            E::PasswordProtected => Self::PasswordProtected,
            E::NoText => Self::NoText,
            E::Io(detail) => Self::Io { detail },
            E::InvalidArgument(detail) | E::Integrity(detail) => Self::Internal { detail },
        }
    }
}

/// Language of a course.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Enum)]
#[allow(missing_docs)]
pub enum CourseLanguage {
    French,
    English,
}

/// Place in the document.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Source {
    /// Page number from 1.
    pub page: u32,
    /// First UTF-16 unit in the page text.
    pub start: u32,
    /// End (excluded) in UTF-16 units.
    pub end: u32,
}

/// Rectangle in fractions of the page, origin at the top left.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
#[allow(missing_docs)]
pub struct Region {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

fn region(b: core::BBox) -> Region {
    Region {
        left: b.x0,
        top: b.y0,
        right: b.x1,
        bottom: b.y1,
    }
}

/// Role of a block, see `divcore::BlockKind`.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
#[allow(missing_docs)]
pub enum BlockType {
    Heading { level: u8 },
    Paragraph,
    ListItem,
    FormulaCandidate,
    TableCandidate,
    ContentsEntry,
    Furniture,
}

/// Block of a page.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
#[allow(missing_docs)]
pub struct PageBlock {
    pub kind: BlockType,
    pub text: String,
}

/// Reading problem of a page, see `divcore::PageIssue`.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
#[allow(missing_docs)]
pub enum ReadingIssue {
    LikelyScanned,
    NoText,
    MultiColumn,
    ImagesNotAnalyzed { count: u32 },
    RotatedTextSkipped,
    ExtractionFailed { detail: String },
}

/// Text of a page.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
#[allow(missing_docs)]
pub struct PageContent {
    pub number: u32,
    pub blocks: Vec<PageBlock>,
    pub issues: Vec<ReadingIssue>,
    /// Some formulas of the page may be misread in its text.
    pub doubtful: bool,
}

/// Role of a sentence, see `divcore::SentenceKind`.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Enum)]
#[allow(missing_docs)]
pub enum SentenceRole {
    Definition,
    Example,
    Causal,
    Rule,
    Question,
    Statement,
}

/// Exact quotation of the document.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Quote {
    /// Text of the document (words cut at line ends are joined).
    pub text: String,
    /// Place.
    pub source: Source,
    /// Role found by the engine.
    pub role: SentenceRole,
    /// Parts of the page to show as pictures, because a formula of the sentence may be
    /// misread. Empty when nothing is in doubt.
    pub originals: Vec<Region>,
}

/// Section of the course.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Chapter {
    /// Index to pass to the other functions.
    pub index: u32,
    /// Title, absent for text placed before the first heading.
    pub title: Option<String>,
    /// Depth from 1, 0 when untitled.
    pub level: u8,
    /// First page.
    pub page: u32,
    /// Number of sentences directly under this title.
    pub sentence_count: u32,
    /// Number of sentences under this title and the ones below it.
    pub total_sentences: u32,
    /// Numbers of the series that were expected before this title and not found.
    pub missing_before: Vec<u32>,
}

/// Concept in a list.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ConceptItem {
    /// Index to pass to [`Course::concept`].
    pub index: u32,
    /// Written form.
    pub label: String,
    /// Number of mentions.
    pub mentions: u32,
    /// Whether the course defines it.
    pub defined: bool,
    /// Pages that mention it.
    pub pages: Vec<u32>,
}

/// What is kept about a notion to recognise it after another analysis.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct NotionMark {
    /// Written form, which may change.
    pub label: String,
    /// Stems of its words.
    pub stems: String,
    /// Marks of the sentences that define it.
    pub definitions: Vec<String>,
}

/// Notion of this analysis, and its place in the list of known ones.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct NotionFound {
    /// What is known about it now.
    pub mark: NotionMark,
    /// Position in the list that was given, or nothing for a new notion.
    pub known: Option<u32>,
}

/// Kind of link, see `divcore::RelationKind`.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Enum)]
#[allow(missing_docs)]
pub enum LinkKind {
    IsA,
    Contains,
    Produces,
    Causes,
    Uses,
    Requires,
}

/// Link deduced by the engine; `evidence` is the sentence it relies on.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
#[allow(missing_docs)]
pub struct Link {
    pub from_concept: u32,
    pub from_label: String,
    pub kind: LinkKind,
    pub to_concept: u32,
    pub to_label: String,
    pub method: String,
    pub evidence: Quote,
}

/// Study sheet of a concept.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
#[allow(missing_docs)]
pub struct ConceptDetail {
    pub concept: ConceptItem,
    pub definitions: Vec<Quote>,
    pub key_sentences: Vec<Quote>,
    pub examples: Vec<Quote>,
    pub links: Vec<Link>,
    pub related: Vec<ConceptItem>,
}

/// Kind of exercise, see `exercise_engine::Kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
#[allow(missing_docs)]
pub enum ExerciseKind {
    Choice,
    TrueFalse,
    FillBlanks,
    Matching,
    Recall,
}

impl From<exercises::Kind> for ExerciseKind {
    fn from(kind: exercises::Kind) -> Self {
        match kind {
            exercises::Kind::Choice => Self::Choice,
            exercises::Kind::TrueFalse => Self::TrueFalse,
            exercises::Kind::FillBlanks => Self::FillBlanks,
            exercises::Kind::Matching => Self::Matching,
            exercises::Kind::Recall => Self::Recall,
        }
    }
}

impl From<ExerciseKind> for exercises::Kind {
    fn from(kind: ExerciseKind) -> Self {
        match kind {
            ExerciseKind::Choice => Self::Choice,
            ExerciseKind::TrueFalse => Self::TrueFalse,
            ExerciseKind::FillBlanks => Self::FillBlanks,
            ExerciseKind::Matching => Self::Matching,
            ExerciseKind::Recall => Self::Recall,
        }
    }
}

/// Sentence with a gap, and the full sentence that proves the answer.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
#[allow(missing_docs)]
pub struct Clue {
    pub before: String,
    pub after: String,
    pub full: Quote,
}

/// Possible answer, with what the course says of it to explain a mistake.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
#[allow(missing_docs)]
pub struct AnswerTerm {
    pub label: String,
    pub definition: Option<Quote>,
}

/// Content of an exercise, see `exercise_engine::Body`.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
#[allow(missing_docs)]
pub enum ExerciseContent {
    Choice {
        clue: Clue,
        options: Vec<AnswerTerm>,
        correct: u32,
    },
    TrueFalse {
        clue: Clue,
        proposed: AnswerTerm,
        answer: AnswerTerm,
        truth: bool,
    },
    FillBlanks {
        clues: Vec<Clue>,
        bank: Vec<String>,
        answers: Vec<u32>,
    },
    Matching {
        terms: Vec<AnswerTerm>,
        clues: Vec<Clue>,
        answers: Vec<u32>,
    },
    /// The term is written. Its first letter and its number of words are given, so
    /// that a synonym is not mistaken for ignorance.
    Recall {
        clue: Clue,
        answer: AnswerTerm,
        first_letter: String,
        words: u32,
    },
}

/// Exercise whose answer is in the course.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ExerciseItem {
    /// Stable identifier.
    pub id: String,
    /// Notions practised.
    pub notions: Vec<String>,
    /// From 1 (recognise) to 4 (recall without help).
    pub difficulty: u8,
    /// Content.
    pub content: ExerciseContent,
}

/// What the learner wants to practise, see `exercise_engine::Request`.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
#[allow(missing_docs)]
pub struct PracticeRequest {
    pub chapter: Option<u32>,
    pub concept: Option<u32>,
    pub kinds: Vec<ExerciseKind>,
    pub count: u32,
    pub weak_notions: Vec<String>,
    pub seen: Vec<String>,
    pub seed: u64,
}

/// Exercises, and how many the course supports for this request.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
#[allow(missing_docs)]
pub struct PracticeSet {
    pub exercises: Vec<ExerciseItem>,
    pub available: u32,
}

/// Definition in two exact parts.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
#[allow(missing_docs)]
pub struct DefinitionParts {
    pub category: String,
    pub detail: String,
}

/// Notion to know before another one.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
#[allow(missing_docs)]
pub struct NeededNotion {
    pub label: String,
    pub definition: Quote,
}

/// One notion explained, see `lesson_engine::Notion`.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
#[allow(missing_docs)]
pub struct NotionLesson {
    pub concept: ConceptItem,
    pub definition: Option<Quote>,
    pub parts: Option<DefinitionParts>,
    pub needs: Vec<NeededNotion>,
    pub facts: Vec<Quote>,
    pub examples: Vec<Quote>,
    pub links: Vec<Link>,
    pub check: Option<ExerciseItem>,
}

/// Step of a lesson, see `lesson_engine::Step`.
// UniFFI needs plain records, and these values are only copied to Kotlin.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
#[allow(missing_docs)]
pub enum LessonStep {
    Overview {
        notions: Vec<ConceptItem>,
    },
    Notion {
        lesson: NotionLesson,
    },
    Reading {
        quotes: Vec<Quote>,
        part: u32,
        parts: u32,
    },
    Recap {
        quotes: Vec<Quote>,
        questions: Vec<ExerciseItem>,
    },
}

/// How many words of a question the course contains, see `divcore::Coverage`.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Enum)]
#[allow(missing_docs)]
pub enum WordCoverage {
    Full,
    Partial,
    None,
}

/// Passages found for a question.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
#[allow(missing_docs)]
pub struct Answer {
    pub coverage: WordCoverage,
    pub passages: Vec<Quote>,
    pub unknown_words: Vec<String>,
}

/// General facts about an analysed course.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct CourseInfo {
    /// Language used for the analysis.
    pub language: CourseLanguage,
    /// Number of pages.
    pub page_count: u32,
    /// False when page numbers do not exist in the source and must be hidden.
    pub paginated: bool,
    /// Number of sentences.
    pub sentence_count: u32,
    /// Number of definitions.
    pub definition_count: u32,
    /// Method that labelled the sentences.
    pub classifier: String,
}

/// What the vocabulary of a course says about its subject.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct SubjectGuess {
    /// Stable name of the subject, or nothing when the course does not say enough.
    pub subject: Option<String>,
    /// Whether many words point to it and no other subject is close.
    pub sure: bool,
    /// Subjects with the most evidence, best first, to help the learner choose.
    pub suggestions: Vec<String>,
    /// Words of the course that point to the first suggestion.
    pub words: Vec<String>,
}

/// Every subject the core knows, in the order to show them.
#[uniffi::export]
pub fn subjects() -> Vec<String> {
    core::Subject::ALL.iter().map(|s| s.id().to_string()).collect()
}

/// Analysed course. Immutable, safe to share between threads.
#[derive(uniffi::Object)]
pub struct Course {
    document: Document,
    knowledge: KnowledgeBase,
    /// Read once, the first time it is asked for.
    timeline: OnceLock<chronology_engine::Timeline>,
}

/// Opens and analyses a file of the application's private storage.
#[uniffi::export]
pub fn open_course(path: String, language: Option<CourseLanguage>) -> Result<Arc<Course>, CoreError> {
    Opening::new().open(path, language)
}

/// Analyses a text typed or pasted by the user.
#[uniffi::export]
pub fn analyze_text(text: String, language: Option<CourseLanguage>) -> Result<Arc<Course>, CoreError> {
    let limits = Limits::default();
    let document = document_parser::parse_with(text.into_bytes(), &limits, &Watch::default())?;
    course(document, language, &Watch::with_limit(limits.time))
}

/// One opening, that another thread can stop.
#[derive(uniffi::Object)]
pub struct Opening {
    watch: Watch,
}

#[uniffi::export]
impl Opening {
    /// Nothing is read yet.
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            watch: Watch::default(),
        })
    }

    /// Opens and analyses a file of the application's private storage.
    pub fn open(&self, path: String, language: Option<CourseLanguage>) -> Result<Arc<Course>, CoreError> {
        let limits = Limits::default();
        let watch = self.watch.limited(limits.time);
        let document = document_parser::parse_file_with(path.as_ref(), &limits, &watch)?;
        course(document, language, &watch)
    }

    /// Stops the opening: it ends soon after with `Cancelled`.
    pub fn stop(&self) {
        self.watch.stop();
    }
}

fn course(document: Document, language: Option<CourseLanguage>, watch: &Watch) -> Result<Arc<Course>, CoreError> {
    let language = language.map(|l| match l {
        CourseLanguage::French => core::Language::French,
        CourseLanguage::English => core::Language::English,
    });
    let knowledge = Engine::default().analyze_with(&document, language, watch)?;
    Ok(Arc::new(Course {
        document,
        knowledge,
        timeline: OnceLock::new(),
    }))
}

#[uniffi::export]
impl Course {
    /// General facts.
    pub fn info(&self) -> CourseInfo {
        CourseInfo {
            language: match self.knowledge.language() {
                core::Language::French => CourseLanguage::French,
                core::Language::English => CourseLanguage::English,
            },
            page_count: self.document.pages().len() as u32,
            paginated: self.document.is_paginated(),
            sentence_count: self.knowledge.sentences().len() as u32,
            definition_count: self.knowledge.definitions().len() as u32,
            classifier: self.knowledge.classifier().to_string(),
        }
    }

    /// Subject of the course, from its words and from the title given by the learner or the file.
    pub fn subject(&self, title: String) -> SubjectGuess {
        let found = self.knowledge.subject(&title);
        SubjectGuess {
            subject: found.subject.map(|(s, _)| s.id().to_string()),
            sure: matches!(found.subject, Some((_, core::Confidence::Sure))),
            suggestions: found
                .candidates
                .iter()
                .take(3)
                .map(|c| c.subject.id().to_string())
                .collect(),
            words: found
                .candidates
                .first()
                .map_or_else(Vec::new, |c| c.words.iter().take(6).cloned().collect()),
        }
    }

    /// Text and reading problems of a page (from 1), or nothing if it does not exist.
    pub fn page(&self, number: u32) -> Option<PageContent> {
        let page = self.document.page(number)?;
        let blocks = page.blocks.iter().map(|b| PageBlock {
            kind: match b.kind {
                core::BlockKind::Heading { level } => BlockType::Heading { level },
                core::BlockKind::Paragraph => BlockType::Paragraph,
                core::BlockKind::ListItem => BlockType::ListItem,
                core::BlockKind::FormulaCandidate => BlockType::FormulaCandidate,
                core::BlockKind::TableCandidate => BlockType::TableCandidate,
                core::BlockKind::ContentsEntry => BlockType::ContentsEntry,
                core::BlockKind::Furniture => BlockType::Furniture,
            },
            text: b.span.slice(&page.text).unwrap_or_default().to_string(),
        });
        Some(PageContent {
            number,
            blocks: blocks.collect(),
            issues: page.issues.iter().map(issue).collect(),
            doubtful: !page.doubtful.is_empty(),
        })
    }

    /// Plan of the course.
    pub fn chapters(&self) -> Vec<Chapter> {
        let mut counts = vec![0u32; self.knowledge.sections().len()];
        self.knowledge.sentences().iter().for_each(|s| counts[s.section] += 1);
        let total = |i: usize| self.knowledge.section_range(i).map(|s| counts[s]).sum();
        self.knowledge
            .sections()
            .iter()
            .enumerate()
            .map(|(i, s)| Chapter {
                index: i as u32,
                title: s.title.as_ref().map(|t| t.0.clone()),
                level: s.level,
                page: s.page,
                sentence_count: counts[i],
                total_sentences: total(i),
                missing_before: s.missing_before.clone(),
            })
            .collect()
    }

    /// Sentences of a chapter, in order.
    pub fn chapter_sentences(&self, chapter: u32) -> Vec<Quote> {
        let sentences = self.knowledge.sentences();
        (0..sentences.len())
            .filter(|i| sentences[*i].section == chapter as usize)
            .map(|i| self.quote(i))
            .collect()
    }

    /// Most central sentences of a chapter, or of the whole course.
    pub fn summary(&self, chapter: Option<u32>, max_sentences: u32) -> Vec<Quote> {
        self.quotes(
            self.knowledge
                .summary(chapter.map(|c| c as usize), max_sentences as usize),
        )
    }

    /// Definitions written in the course, as (term, sentence).
    pub fn definitions(&self) -> Vec<TermDefinition> {
        self.knowledge
            .definitions()
            .iter()
            .map(|d| TermDefinition {
                term: d.term.clone(),
                term_source: self.source(d.term_source),
                sentence: self.quote(d.sentence),
            })
            .collect()
    }

    /// Concepts, most important first.
    pub fn concepts(&self, limit: u32) -> Vec<ConceptItem> {
        (0..self.knowledge.concepts().len().min(limit as usize))
            .map(|i| self.item(i))
            .collect()
    }

    /// Every concept in the order of [`Self::concepts`], recognised among the known notions.
    pub fn recognise_notions(&self, known: Vec<NotionMark>) -> Vec<NotionFound> {
        let known: Vec<core::NotionTrace> = known
            .into_iter()
            .map(|n| core::NotionTrace {
                label: n.label,
                stems: n.stems,
                definitions: n.definitions,
            })
            .collect();
        self.knowledge
            .recognise(&known)
            .into_iter()
            .enumerate()
            .filter_map(|(c, found)| {
                let trace = self.knowledge.trace(c)?;
                Some(NotionFound {
                    mark: NotionMark {
                        label: trace.label,
                        stems: trace.stems,
                        definitions: trace.definitions,
                    },
                    known: found.map(|k| k as u32),
                })
            })
            .collect()
    }

    /// Index of the concept written this way, or with the same words in another form.
    pub fn concept_named(&self, label: String) -> Option<u32> {
        self.knowledge.concept_named(&label).map(|c| c as u32)
    }

    /// Study sheet of a concept.
    pub fn concept(&self, index: u32) -> Option<ConceptDetail> {
        let sheet = self.knowledge.concept_sheet(index as usize)?;
        Some(ConceptDetail {
            concept: self.item(sheet.concept),
            definitions: self.quotes(sheet.definitions),
            key_sentences: self.quotes(sheet.key_sentences),
            examples: self.quotes(sheet.examples),
            links: sheet.relations.into_iter().map(|r| self.link(r)).collect(),
            related: sheet.related.into_iter().map(|(c, _)| self.item(c)).collect(),
        })
    }

    /// Lesson about a chapter and what is under it. The seed changes the questions.
    pub fn lesson(&self, chapter: u32, seed: u64) -> Vec<LessonStep> {
        use lesson_engine::Step;
        lesson_engine::lesson(&self.document, &self.knowledge, chapter as usize, seed)
            .into_iter()
            .map(|step| match step {
                Step::Overview(c) => LessonStep::Overview {
                    notions: c.into_iter().map(|c| self.item(c)).collect(),
                },
                Step::Notion(n) => LessonStep::Notion {
                    lesson: self.notion(*n),
                },
                Step::Reading { sentences, part, parts } => LessonStep::Reading {
                    quotes: self.quotes(sentences),
                    part: part as u32,
                    parts: parts as u32,
                },
                Step::Recap { sentences, questions } => LessonStep::Recap {
                    quotes: self.quotes(sentences),
                    questions: questions.into_iter().map(|e| self.exercise(e)).collect(),
                },
            })
            .collect()
    }

    /// Exercises for one learner. Fewer than asked, or none, when the course does
    /// not guarantee more answers.
    pub fn practice(&self, request: PracticeRequest) -> PracticeSet {
        let request = exercises::Request {
            section: request.chapter.map(|c| c as usize),
            concept: request.concept.map(|c| c as usize),
            kinds: request.kinds.iter().map(|k| (*k).into()).collect(),
            count: request.count as usize,
            weak: request.weak_notions,
            seen: request.seen,
            seed: request.seed,
        };
        let selection = exercises::select(&self.document, &self.knowledge, &request);
        PracticeSet {
            exercises: selection.exercises.into_iter().map(|e| self.exercise(e)).collect(),
            available: selection.available as u32,
        }
    }

    /// Passages of the course that share words with a question.
    pub fn ask(&self, question: String, limit: u32) -> Answer {
        let result = self.knowledge.search(&question, limit as usize);
        Answer {
            coverage: match result.coverage {
                core::Coverage::Full => WordCoverage::Full,
                core::Coverage::Partial => WordCoverage::Partial,
                core::Coverage::None => WordCoverage::None,
            },
            passages: result.hits.iter().map(|h| self.quote(h.sentence)).collect(),
            unknown_words: result.unknown_words,
        }
    }

    /// Rectangles to highlight on the page image. Empty for plain text.
    pub fn regions(&self, source: Source) -> Vec<Region> {
        let Some(page) = self.document.page(source.page) else {
            return Vec::new();
        };
        let (start, end) = (
            byte_offset(&page.text, source.start),
            byte_offset(&page.text, source.end),
        );
        if start >= end {
            return Vec::new();
        }
        let place = SourceRef {
            page: source.page,
            span: Span::new(start, end),
        };
        self.document.regions(place).into_iter().map(region).collect()
    }

    /// Text of a page as one string, the one [`Source`] offsets refer to.
    pub fn page_text(&self, number: u32) -> Option<String> {
        self.document.page(number).map(|p| p.text.clone())
    }
}

/// Definition with its term.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct TermDefinition {
    /// Term as written.
    pub term: String,
    /// Place of the term.
    pub term_source: Source,
    /// Sentence that defines it.
    pub sentence: Quote,
}

impl Course {
    fn exercise(&self, e: Exercise) -> ExerciseItem {
        let clue = |m: exercises::Masked| Clue {
            full: self.quote(m.sentence),
            before: m.before,
            after: m.after,
        };
        let term = |t: exercises::Term| AnswerTerm {
            label: t.label,
            definition: t.definition.map(|d| self.quote(d)),
        };
        let indexes = |v: Vec<usize>| v.into_iter().map(|i| i as u32).collect();
        ExerciseItem {
            notions: e
                .concepts
                .iter()
                .map(|c| self.knowledge.concepts()[*c].label.clone())
                .collect(),
            id: e.id,
            difficulty: e.difficulty,
            content: match e.body {
                Body::Choice {
                    clue: c,
                    options,
                    correct,
                } => ExerciseContent::Choice {
                    clue: clue(c),
                    options: options.into_iter().map(term).collect(),
                    correct: correct as u32,
                },
                Body::TrueFalse {
                    clue: c,
                    proposed,
                    answer,
                } => ExerciseContent::TrueFalse {
                    clue: clue(c),
                    truth: proposed.concept == answer.concept,
                    proposed: term(proposed),
                    answer: term(answer),
                },
                Body::FillBlanks { clues, bank, answers } => ExerciseContent::FillBlanks {
                    clues: clues.into_iter().map(clue).collect(),
                    bank,
                    answers: indexes(answers),
                },
                Body::Matching { terms, clues, answers } => ExerciseContent::Matching {
                    terms: terms.into_iter().map(term).collect(),
                    clues: clues.into_iter().map(clue).collect(),
                    answers: indexes(answers),
                },
                Body::Recall { clue: c, answer } => ExerciseContent::Recall {
                    clue: clue(c),
                    first_letter: answer.label.chars().next().map_or_else(String::new, |c| c.to_string()),
                    words: answer.label.split_whitespace().count() as u32,
                    answer: term(answer),
                },
            },
        }
    }

    fn notion(&self, n: lesson_engine::Notion) -> NotionLesson {
        NotionLesson {
            concept: self.item(n.concept),
            definition: n.definition.map(|s| self.quote(s)),
            parts: n.parts.map(|p| DefinitionParts {
                category: p.category,
                detail: p.detail,
            }),
            needs: n
                .needs
                .into_iter()
                .map(|(c, s)| NeededNotion {
                    label: self.knowledge.concepts()[c].label.clone(),
                    definition: self.quote(s),
                })
                .collect(),
            facts: self.quotes(n.facts),
            examples: self.quotes(n.examples),
            links: n.links.into_iter().map(|l| self.link(l)).collect(),
            check: n.check.map(|e| self.exercise(e)),
        }
    }

    fn source(&self, s: SourceRef) -> Source {
        let text = self.document.page(s.page).map_or("", |p| p.text.as_str());
        Source {
            page: s.page,
            start: utf16_offset(text, s.span.start),
            end: utf16_offset(text, s.span.end),
        }
    }

    fn quote(&self, index: usize) -> Quote {
        let s = &self.knowledge.sentences()[index];
        Quote {
            text: s.text.clone(),
            source: self.source(s.source),
            role: match s.kind {
                core::SentenceKind::Definition => SentenceRole::Definition,
                core::SentenceKind::Example => SentenceRole::Example,
                core::SentenceKind::Causal => SentenceRole::Causal,
                core::SentenceKind::Rule => SentenceRole::Rule,
                core::SentenceKind::Question => SentenceRole::Question,
                core::SentenceKind::Statement => SentenceRole::Statement,
            },
            originals: self.document.originals(s.source).into_iter().map(region).collect(),
        }
    }

    fn quotes(&self, indexes: Vec<usize>) -> Vec<Quote> {
        indexes.into_iter().map(|i| self.quote(i)).collect()
    }

    fn item(&self, index: usize) -> ConceptItem {
        let c = &self.knowledge.concepts()[index];
        let mut pages: Vec<u32> = c.mentions.iter().map(|m| m.1.page).collect();
        pages.dedup();
        ConceptItem {
            index: index as u32,
            label: c.label.clone(),
            mentions: c.mentions.len() as u32,
            defined: !c.definitions.is_empty(),
            pages,
        }
    }

    fn link(&self, index: usize) -> Link {
        let r = &self.knowledge.relations()[index];
        let label = |c: usize| self.knowledge.concepts()[c].label.clone();
        let method = match &r.provenance {
            core::Provenance::Inferred { method, .. } | core::Provenance::Generated { method, .. } => method.clone(),
            core::Provenance::Extracted(_) => String::new(),
        };
        Link {
            from_concept: r.from as u32,
            from_label: label(r.from),
            kind: match r.kind {
                core::RelationKind::IsA => LinkKind::IsA,
                core::RelationKind::Contains => LinkKind::Contains,
                core::RelationKind::Produces => LinkKind::Produces,
                core::RelationKind::Causes => LinkKind::Causes,
                core::RelationKind::Uses => LinkKind::Uses,
                core::RelationKind::Requires => LinkKind::Requires,
            },
            to_concept: r.to as u32,
            to_label: label(r.to),
            method,
            evidence: self.quote(r.sentence),
        }
    }
}

fn issue(issue: &core::PageIssue) -> ReadingIssue {
    match issue {
        core::PageIssue::LikelyScanned => ReadingIssue::LikelyScanned,
        core::PageIssue::NoText => ReadingIssue::NoText,
        core::PageIssue::MultiColumn => ReadingIssue::MultiColumn,
        core::PageIssue::ImagesNotAnalyzed(count) => ReadingIssue::ImagesNotAnalyzed { count: *count },
        core::PageIssue::RotatedTextSkipped => ReadingIssue::RotatedTextSkipped,
        core::PageIssue::ExtractionFailed(detail) => ReadingIssue::ExtractionFailed { detail: detail.clone() },
    }
}

fn utf16_offset(text: &str, byte: usize) -> u32 {
    text.get(..byte).map_or(0, |t| t.encode_utf16().count()) as u32
}

/// Byte offset of a UTF-16 offset; the end of the text when out of range.
fn byte_offset(text: &str, utf16: u32) -> usize {
    let mut units = 0;
    for (byte, c) in text.char_indices() {
        if units >= utf16 {
            return byte;
        }
        units += c.len_utf16() as u32;
    }
    text.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offsets_are_utf16() {
        let course = analyze_text("Le 𝑥 est noté ici. La cellule est l'unité du vivant.".into(), None).unwrap();
        let d = &course.definitions()[0];
        let units: Vec<u16> = course.page_text(1).unwrap().encode_utf16().collect();
        let cut = &units[d.term_source.start as usize..d.term_source.end as usize];
        assert_eq!(String::from_utf16(cut).unwrap(), "cellule");
        assert_eq!(byte_offset("𝑥é", 2), 4);
        assert_eq!(utf16_offset("𝑥é", 4), 2);
    }

    #[test]
    fn out_of_range_requests_are_harmless() {
        let course = analyze_text("La cellule est l'unité du vivant.".into(), Some(CourseLanguage::French)).unwrap();
        assert!(course.page(0).is_none() && course.page(9).is_none() && course.concept(999).is_none());
        assert!(course.chapter_sentences(99).is_empty());
        assert!(course
            .regions(Source {
                page: 1,
                start: 50,
                end: 4
            })
            .is_empty());
        assert_eq!(analyze_text("  ".into(), None).err(), Some(CoreError::NoText));
    }
}
