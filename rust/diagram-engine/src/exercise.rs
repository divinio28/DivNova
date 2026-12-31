use crate::compare::{compare, Difference};
use crate::layout::{layout, LayoutError};
use crate::mistakes::introduce_mistake;
use crate::model::{ClassDiagram, Multiplicity, Relation, RelationKind};
use crate::scene::{Highlights, Place, Scene};
use crate::text::{class_statement, explain, explain_problem, kind_name, of, relation_statement, statement};
use crate::topics::topics;
use text_engine::Language;

/// What the learner does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Task {
    /// The diagram contradicts the text once: find where.
    FindMistake,
    /// Some links or numbers are hidden: choose them.
    Complete,
    /// Only the classes are drawn: add every link.
    Build,
}

/// Part of a diagram that can be pointed at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// Position of a class.
    Class(usize),
    /// Position of a relation.
    Relation(usize),
}

/// Something hidden in a "complete" exercise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hole {
    /// Relation concerned.
    relation: usize,
    /// Kind of relation, or number at one end.
    part: Place,
    /// Question asked, in the language of the exercise.
    pub question: String,
    /// Choices.
    pub options: Vec<String>,
    /// Position of the right choice.
    correct: usize,
}

/// Result of an answer.
#[derive(Debug, Clone, PartialEq)]
pub struct Verdict {
    /// Everything is right.
    pub correct: bool,
    /// One explanation for each mistake.
    pub explanations: Vec<String>,
    /// Diagram to show with the correction.
    pub scene: Scene,
    /// What to show in red on it.
    pub highlights: Highlights,
}

/// An exercise about a class diagram, with its text, its drawing and its correction.
#[derive(Debug, Clone, PartialEq)]
pub struct Exercise {
    /// Subject.
    pub topic: String,
    /// What is asked.
    pub task: Task,
    /// Text to read, one sentence for each fact.
    pub statement: Vec<String>,
    /// Hidden parts, for [`Task::Complete`].
    pub holes: Vec<Hole>,
    language: Language,
    solution: ClassDiagram,
    shown: ClassDiagram,
    mistake: Option<Difference>,
}

/// Numbers offered as choices. Every subject uses only these.
pub const NUMBERS: [&str; 4] = ["1", "0..1", "*", "1..*"];

const KINDS: [RelationKind; 6] = [
    RelationKind::Association,
    RelationKind::Aggregation,
    RelationKind::Composition,
    RelationKind::Inheritance,
    RelationKind::Realization,
    RelationKind::Dependency,
];

const HOLES: usize = 3;

struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) % n.max(1) as u64) as usize
    }

    fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            items.swap(i, self.below(i + 1));
        }
    }
}

impl Exercise {
    /// Builds an exercise. Successive seeds go through every subject before coming back to the first.
    pub fn new(task: Task, language: Language, seed: u64) -> Option<Self> {
        let mut all = topics(language)?;
        let topic = all.swap_remove((seed % all.len() as u64) as usize);
        let solution = topic.diagram;
        let mut exercise = Self {
            topic: topic.name,
            task,
            statement: match task {
                Task::FindMistake => statement(&solution, language),
                _ => relation_statement(&solution, language),
            },
            holes: Vec::new(),
            language,
            shown: solution.clone(),
            solution,
            mistake: None,
        };
        let mut random = Random(seed);
        match task {
            Task::FindMistake => {
                let altered = introduce_mistake(&exercise.solution, random.below(usize::MAX) as u64)?;
                // The sentences about the classes only help when a member is wrong.
                if !matches!(altered.mistake, Difference::MissingMember { .. }) && random.below(2) == 0 {
                    exercise
                        .statement
                        .drain(..class_statement(&exercise.solution, language).len());
                }
                exercise.shown = altered.diagram;
                exercise.mistake = Some(altered.mistake);
            }
            Task::Complete => exercise.hide(&mut random),
            Task::Build => exercise.shown.relations.clear(),
        }
        Some(exercise)
    }

    fn hide(&mut self, random: &mut Random) {
        let mut order: Vec<usize> = (0..self.solution.relations.len()).collect();
        random.shuffle(&mut order);
        for (k, i) in order.into_iter().take(HOLES).enumerate() {
            let r = self.solution.relations[i].clone();
            // The kind of the first link is always hidden, then numbers where there are some.
            let part = match (k == 0 || r.to_multiplicity.is_none(), random.below(2)) {
                (true, _) => Place::Name,
                (_, 0) => Place::From,
                _ => Place::To,
            };
            let (a, b) = (&r.from, &r.to);
            let french = self.language == Language::French;
            let (question, options, right) = if part == Place::Name {
                let mut kinds: Vec<RelationKind> = KINDS.into_iter().filter(|&k| k != r.kind).collect();
                random.shuffle(&mut kinds);
                kinds.truncate(3);
                kinds.push(r.kind);
                kinds.sort_by_key(|k| *k as u8);
                let names = kinds.iter().map(|&k| kind_name(k, self.language).to_owned()).collect();
                let question = match french {
                    true => format!("Quel lien va {} vers {b} ?", of(a)),
                    false => format!("Which link goes from {a} to {b}?"),
                };
                (question, names, kind_name(r.kind, self.language).to_owned())
            } else {
                let (near, other, number) = match part {
                    Place::From => (a, b, r.from_multiplicity),
                    _ => (b, a, r.to_multiplicity),
                };
                let question = match french {
                    true => format!("Combien d'instances {} pour une instance {} ?", of(near), of(other)),
                    false => format!("How many instances of {near} for one instance of {other}?"),
                };
                let number = number.map(|m| m.to_string()).unwrap_or_default();
                (question, NUMBERS.map(str::to_owned).to_vec(), number)
            };
            let Some(correct) = options.iter().position(|o: &String| *o == right) else {
                continue;
            };
            self.holes.push(Hole {
                relation: i,
                part,
                question,
                options,
                correct,
            });
        }
    }

    /// Names of the classes, in the order of [`Target::Class`].
    pub fn class_names(&self) -> Vec<String> {
        self.shown.classes.iter().map(|c| c.name.clone()).collect()
    }

    /// Ends of the relations being shown, in the order of [`Target::Relation`].
    pub fn relation_ends(&self) -> Vec<(String, String)> {
        self.shown
            .relations
            .iter()
            .map(|r| (r.from.clone(), r.to.clone()))
            .collect()
    }

    /// Drawing shown with the question.
    pub fn scene(&self) -> Result<Scene, LayoutError> {
        let mut hidden = self.shown.clone();
        for hole in self.holes.iter().filter(|h| h.part == Place::Name) {
            // Drawn as a plain line, so that nothing betrays its kind.
            let r = &mut hidden.relations[hole.relation];
            (r.kind, r.label) = (RelationKind::Association, "?".into());
        }
        let mut scene = layout(&hidden)?;
        for (k, hole) in self.holes.iter().enumerate() {
            let here = |l: &&mut crate::scene::Label| l.relation == Some(hole.relation) && l.place == hole.part;
            for label in scene.labels.iter_mut().filter(here) {
                label.text = format!("?{}", k + 1);
            }
        }
        Ok(scene)
    }

    /// The right diagram.
    pub fn solution_scene(&self) -> Result<Scene, LayoutError> {
        layout(&self.solution)
    }

    /// Grades a "find the mistake" answer.
    pub fn check_target(&self, target: Target) -> Result<Verdict, LayoutError> {
        let mistakes: Vec<Difference> = self.mistake.iter().cloned().collect();
        let highlights = Highlights::new(&self.shown, &mistakes);
        Ok(Verdict {
            correct: match target {
                Target::Class(i) => highlights.classes.contains(&i),
                Target::Relation(i) => highlights.relations.contains(&i),
            },
            explanations: mistakes.iter().map(|m| explain(m, self.language)).collect(),
            scene: self.scene()?,
            highlights,
        })
    }

    /// Grades the choices made for the holes, in order. A missing choice is wrong.
    pub fn check_choices(&self, choices: &[Option<usize>]) -> Result<Verdict, LayoutError> {
        let mut answer = self.solution.clone();
        let mut highlights = Highlights::default();
        for (k, hole) in self.holes.iter().enumerate() {
            let choice = choices.get(k).copied().flatten();
            if choice == Some(hole.correct) {
                continue;
            }
            highlights.relations.insert(hole.relation);
            let text = choice.and_then(|c| hole.options.get(c));
            let r = &mut answer.relations[hole.relation];
            match hole.part {
                Place::Name => {
                    let kind = KINDS
                        .into_iter()
                        .find(|&k| text.is_some_and(|t| t == kind_name(k, self.language)));
                    // Without an answer, any other kind makes the correction appear.
                    r.kind = kind.unwrap_or(match r.kind {
                        RelationKind::Association => RelationKind::Dependency,
                        _ => RelationKind::Association,
                    });
                }
                Place::From => r.from_multiplicity = text.and_then(|t| t.parse::<Multiplicity>().ok()),
                _ => r.to_multiplicity = text.and_then(|t| t.parse::<Multiplicity>().ok()),
            }
        }
        let mistakes = compare(&self.solution, &answer);
        Ok(Verdict {
            correct: highlights.relations.is_empty(),
            explanations: mistakes.iter().map(|m| explain(m, self.language)).collect(),
            scene: self.solution_scene()?,
            highlights,
        })
    }

    fn with_links(&self, links: &[Relation]) -> ClassDiagram {
        ClassDiagram {
            classes: self.solution.classes.clone(),
            relations: links.to_vec(),
        }
    }

    /// Draws the links added so far, or says why they cannot exist.
    pub fn preview(&self, links: &[Relation]) -> Result<Scene, String> {
        let diagram = self.with_links(links);
        layout(&diagram).map_err(|error| match error {
            LayoutError::Invalid(problems) => {
                let texts: Vec<String> = problems
                    .iter()
                    .map(|p| explain_problem(p, &diagram, self.language))
                    .collect();
                texts.join(" ")
            }
            LayoutError::TooLarge | LayoutError::Crowded => match self.language {
                Language::French => "Il y a trop de liens pour dessiner ce diagramme lisiblement.".to_owned(),
                Language::English => "There are too many links to draw this diagram clearly.".to_owned(),
            },
        })
    }

    /// Grades the links added to the classes.
    pub fn check_links(&self, links: &[Relation]) -> Result<Verdict, LayoutError> {
        let answer = self.with_links(links);
        let mistakes = compare(&self.solution, &answer);
        Ok(Verdict {
            correct: mistakes.is_empty(),
            explanations: mistakes.iter().map(|m| explain(m, self.language)).collect(),
            scene: layout(&answer)?,
            highlights: Highlights::new(&answer, &mistakes),
        })
    }
}
