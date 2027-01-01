//! Exercises about UML diagrams. Same rules as the rest of the bridge: types are converted, nothing is decided.

use crate::training::choose;
use crate::{ActivityInfo, AttemptRecord, CoreError, CourseLanguage, SessionMode, StepReason, TrainingArea};
use diagram_engine::{
    kind_name, Anchor, Exercise, Highlights, LayoutError, Relation, RelationKind, Scene, Skill, Target, Task,
    TextStyle, Verdict, NUMBERS,
};
use std::sync::Arc;
use text_engine::Language;

/// What the learner does, see `diagram_engine::Task`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
#[allow(missing_docs)]
pub enum DiagramTask {
    FindMistake,
    Complete,
    Build,
}

/// Class or link that can be pointed at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, uniffi::Enum)]
#[allow(missing_docs)]
pub enum DiagramTarget {
    Class { index: u32 },
    Link { index: u32 },
}

/// Kind of a link, in the order of [`diagram_link_names`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
#[allow(missing_docs)]
pub enum DiagramLinkKind {
    Association,
    Aggregation,
    Composition,
    Inheritance,
    Realization,
    Dependency,
}

/// Link added by the learner. Numbers are positions in [`diagram_numbers`].
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
#[allow(missing_docs)]
pub struct DiagramLink {
    pub kind: DiagramLinkKind,
    pub from: u32,
    pub to: u32,
    pub from_number: Option<u32>,
    pub to_number: Option<u32>,
}

/// Hidden part and its choices.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
#[allow(missing_docs)]
pub struct DiagramHole {
    pub question: String,
    pub options: Vec<String>,
}

/// Position in the drawing.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
#[allow(missing_docs)]
pub struct DiagramPoint {
    pub x: f32,
    pub y: f32,
}

/// A class: its frame, and the lines between its parts.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
#[allow(missing_docs)]
pub struct DiagramBox {
    pub index: u32,
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
    pub separators: Vec<f32>,
    pub wrong: bool,
}

/// A link, from its first class to the second.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
#[allow(missing_docs)]
pub struct DiagramLine {
    pub index: u32,
    pub points: Vec<DiagramPoint>,
    pub dashed: bool,
    pub wrong: bool,
}

/// Symbol at the end of a link.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
#[allow(missing_docs)]
pub struct DiagramMark {
    pub index: u32,
    pub points: Vec<DiagramPoint>,
    pub closed: bool,
    pub filled: bool,
    pub wrong: bool,
}

/// Where a text sits around its position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
#[allow(missing_docs)]
pub enum DiagramAnchor {
    Start,
    Middle,
    End,
}

/// A text. `y` is its baseline.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
#[allow(missing_docs)]
pub struct DiagramText {
    pub x: f32,
    pub y: f32,
    pub anchor: DiagramAnchor,
    pub size: f32,
    pub bold: bool,
    pub italic: bool,
    pub text: String,
    pub wrong: bool,
}

/// Drawing made of simple shapes.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
#[allow(missing_docs)]
pub struct DiagramScene {
    pub width: f32,
    pub height: f32,
    pub boxes: Vec<DiagramBox>,
    pub lines: Vec<DiagramLine>,
    pub marks: Vec<DiagramMark>,
    pub texts: Vec<DiagramText>,
}

/// Correction, with the drawing that shows the mistakes.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
#[allow(missing_docs)]
pub struct DiagramVerdict {
    pub correct: bool,
    pub explanations: Vec<String>,
    pub scene: DiagramScene,
    /// Stable names of the skills to work on.
    pub missed: Vec<String>,
}

/// Drawing of the links added so far, or the reason why the last one cannot exist.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
#[allow(missing_docs)]
pub enum DiagramPreview {
    Drawn { scene: DiagramScene },
    Refused { reason: String },
}

fn language(language: CourseLanguage) -> Language {
    match language {
        CourseLanguage::French => Language::French,
        CourseLanguage::English => Language::English,
    }
}

const KINDS: [RelationKind; 6] = [
    RelationKind::Association,
    RelationKind::Aggregation,
    RelationKind::Composition,
    RelationKind::Inheritance,
    RelationKind::Realization,
    RelationKind::Dependency,
];

/// Names of the kinds of links, in the order of [`DiagramLinkKind`].
#[uniffi::export]
pub fn diagram_link_names(language: CourseLanguage) -> Vec<String> {
    KINDS
        .map(|k| kind_name(k, self::language(language)).to_owned())
        .to_vec()
}

/// Numbers that can be written at the end of a link.
#[uniffi::export]
pub fn diagram_numbers() -> Vec<String> {
    NUMBERS.map(str::to_owned).to_vec()
}

fn scene(scene: Scene, wrong: &Highlights) -> DiagramScene {
    let points = |points: &[diagram_engine::Point]| points.iter().map(|p| DiagramPoint { x: p.x, y: p.y }).collect();
    let link = |i: usize| wrong.relations.contains(&i);
    DiagramScene {
        width: scene.width,
        height: scene.height,
        boxes: scene
            .shapes
            .iter()
            .map(|s| DiagramBox {
                index: s.class as u32,
                left: s.rect.x,
                top: s.rect.y,
                width: s.rect.width,
                height: s.rect.height,
                separators: s.separators.clone(),
                wrong: wrong.classes.contains(&s.class),
            })
            .collect(),
        lines: scene
            .wires
            .iter()
            .map(|w| DiagramLine {
                index: w.relation as u32,
                points: points(&w.points),
                dashed: w.dashed,
                wrong: link(w.relation),
            })
            .collect(),
        marks: scene
            .marks
            .iter()
            .map(|m| DiagramMark {
                index: m.relation as u32,
                points: points(&m.points),
                closed: m.closed,
                filled: m.filled,
                wrong: link(m.relation),
            })
            .collect(),
        texts: scene
            .labels
            .into_iter()
            .map(|l| DiagramText {
                x: l.at.x,
                y: l.at.y,
                anchor: match l.anchor {
                    Anchor::Start => DiagramAnchor::Start,
                    Anchor::Middle => DiagramAnchor::Middle,
                    Anchor::End => DiagramAnchor::End,
                },
                size: l.style.size(),
                bold: matches!(l.style, TextStyle::Name | TextStyle::AbstractName),
                italic: l.style == TextStyle::AbstractName,
                text: l.text,
                wrong: l.relation.is_some_and(link),
            })
            .collect(),
    }
}

impl From<LayoutError> for CoreError {
    fn from(error: LayoutError) -> Self {
        Self::Internal {
            detail: format!("diagram: {error:?}"),
        }
    }
}

fn verdict(verdict: Result<Verdict, LayoutError>) -> Result<DiagramVerdict, CoreError> {
    let v = verdict?;
    Ok(DiagramVerdict {
        correct: v.correct,
        explanations: v.explanations,
        scene: scene(v.scene, &v.highlights),
        missed: v.missed.iter().map(|s| s.id().to_owned()).collect(),
    })
}

/// An exercise. Its subject belongs to DivNova, not to a course of the learner.
#[derive(uniffi::Object)]
pub struct DiagramExercise {
    inner: Exercise,
}

/// Builds an exercise. Successive seeds change the subject.
#[uniffi::export]
pub fn diagram_exercise(
    task: DiagramTask,
    language: CourseLanguage,
    seed: u64,
) -> Result<Arc<DiagramExercise>, CoreError> {
    let task = match task {
        DiagramTask::FindMistake => Task::FindMistake,
        DiagramTask::Complete => Task::Complete,
        DiagramTask::Build => Task::Build,
    };
    let inner = Exercise::new(task, self::language(language), seed).ok_or(CoreError::Internal {
        detail: "no diagram exercise".into(),
    })?;
    Ok(Arc::new(DiagramExercise { inner }))
}

/// Short explanation of a skill, in the words of DivNova.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct SkillLesson {
    /// Name of the skill.
    pub name: String,
    /// What it means, how it is drawn, how not to confuse it.
    pub lines: Vec<String>,
}

/// Explanation of a diagram skill, or nothing when the name is unknown.
#[uniffi::export]
pub fn diagram_lesson(skill: String, language: CourseLanguage) -> Option<SkillLesson> {
    Skill::from_id(&skill).map(|s| lesson(s, language.into()))
}

fn lesson(skill: Skill, language: Language) -> SkillLesson {
    SkillLesson {
        name: skill.name(language).to_owned(),
        lines: skill.lesson(language).map(str::to_owned).to_vec(),
    }
}

/// Next exercise of a session.
#[derive(uniffi::Record)]
pub struct DiagramTurn {
    /// Exercise.
    pub exercise: Arc<DiagramExercise>,
    /// Its task.
    pub task: DiagramTask,
    /// To read first, when the skill is new or was never known.
    pub lesson: Option<SkillLesson>,
    /// Why this one.
    pub reason: StepReason,
    /// Position in the session, from 1.
    pub position: u32,
    /// Expected length of the session.
    pub length: u32,
}

/// Next exercise, or nothing when the session is over. `skill` keeps to one skill.
#[uniffi::export]
pub fn diagram_next(
    skill: Option<String>,
    mode: SessionMode,
    records: Vec<AttemptRecord>,
    answered: u32,
    now: i64,
    seed: u64,
    language: CourseLanguage,
) -> Option<DiagramTurn> {
    let (choice, seen) = choose(TrainingArea::Diagrams, skill.as_deref(), mode, records, answered, now)?;
    let chosen = Skill::ALL[choice.topic];
    let seen: Vec<&str> = seen.iter().map(String::as_str).collect();
    let seed = seed.wrapping_add(u64::from(answered) * 1000);
    let inner = Exercise::about(chosen, choice.difficulty, language.into(), seed, &seen)?;
    Some(DiagramTurn {
        task: match inner.task {
            Task::FindMistake => DiagramTask::FindMistake,
            Task::Complete => DiagramTask::Complete,
            Task::Build => DiagramTask::Build,
        },
        exercise: Arc::new(DiagramExercise { inner }),
        lesson: choice.explain.then(|| lesson(chosen, language.into())),
        reason: choice.reason.into(),
        position: choice.position as u32,
        length: choice.length as u32,
    })
}

impl DiagramExercise {
    /// Links with class names. `None` when a position does not exist.
    fn relations(&self, links: &[DiagramLink]) -> Option<Vec<Relation>> {
        let names = self.inner.class_names();
        let number = |i: Option<u32>| match i {
            None => Some(None),
            Some(i) => NUMBERS.get(i as usize)?.parse().ok().map(Some),
        };
        links
            .iter()
            .map(|l| {
                Some(Relation {
                    kind: KINDS[l.kind as usize],
                    from: names.get(l.from as usize)?.clone(),
                    to: names.get(l.to as usize)?.clone(),
                    from_multiplicity: number(l.from_number)?,
                    to_multiplicity: number(l.to_number)?,
                    label: String::new(),
                })
            })
            .collect()
    }
}

fn unknown() -> CoreError {
    CoreError::Internal {
        detail: "unknown class or number".into(),
    }
}

#[uniffi::export]
impl DiagramExercise {
    /// What to remember of it.
    pub fn activity(&self) -> ActivityInfo {
        ActivityInfo::of(&self.inner)
    }

    /// Name of the subject.
    pub fn topic(&self) -> String {
        self.inner.topic.clone()
    }

    /// Text to read, one sentence for each fact.
    pub fn statement(&self) -> Vec<String> {
        self.inner.statement.clone()
    }

    /// Hidden parts to choose, for `Complete`.
    pub fn holes(&self) -> Vec<DiagramHole> {
        let hole = |h: &diagram_engine::Hole| DiagramHole {
            question: h.question.clone(),
            options: h.options.clone(),
        };
        self.inner.holes.iter().map(hole).collect()
    }

    /// Names of the classes, in the order of `DiagramTarget.Class`.
    pub fn class_names(&self) -> Vec<String> {
        self.inner.class_names()
    }

    /// Names of the links, in the order of `DiagramTarget.Link`: "Client – Commande".
    pub fn link_names(&self) -> Vec<String> {
        self.inner
            .relation_ends()
            .into_iter()
            .map(|(a, b)| format!("{a} – {b}"))
            .collect()
    }

    /// Drawing shown with the question.
    pub fn scene(&self) -> Result<DiagramScene, CoreError> {
        Ok(scene(self.inner.scene()?, &Highlights::default()))
    }

    /// The right diagram, to show after the correction.
    pub fn solution(&self) -> Result<DiagramScene, CoreError> {
        Ok(scene(self.inner.solution_scene()?, &Highlights::default()))
    }

    /// Grades "find the mistake".
    pub fn check_target(&self, target: DiagramTarget) -> Result<DiagramVerdict, CoreError> {
        verdict(self.inner.check_target(match target {
            DiagramTarget::Class { index } => Target::Class(index as usize),
            DiagramTarget::Link { index } => Target::Relation(index as usize),
        }))
    }

    /// Grades "complete": one choice for each hole.
    pub fn check_choices(&self, choices: Vec<u32>) -> Result<DiagramVerdict, CoreError> {
        let choices: Vec<_> = choices.into_iter().map(|c| Some(c as usize)).collect();
        verdict(self.inner.check_choices(&choices))
    }

    /// Draws the links added so far.
    pub fn preview(&self, links: Vec<DiagramLink>) -> Result<DiagramPreview, CoreError> {
        let relations = self.relations(&links).ok_or_else(unknown)?;
        Ok(match self.inner.preview(&relations) {
            Ok(drawn) => DiagramPreview::Drawn {
                scene: scene(drawn, &Highlights::default()),
            },
            Err(reason) => DiagramPreview::Refused { reason },
        })
    }

    /// Grades "build".
    pub fn check_links(&self, links: Vec<DiagramLink>) -> Result<DiagramVerdict, CoreError> {
        let relations = self.relations(&links).ok_or_else(unknown)?;
        verdict(self.inner.check_links(&relations))
    }
}
