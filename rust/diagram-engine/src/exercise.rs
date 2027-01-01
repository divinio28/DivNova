use crate::compare::{compare, Difference};
use crate::layout::{layout, LayoutError};
use crate::mistakes::introduce_mistake;
use crate::model::{ClassDiagram, Multiplicity, Relation, RelationKind};
use crate::scene::{Highlights, Place, Scene};
use crate::skill::Skill;
use crate::text::{class_statement, explain, explain_problem, kind_name, of, relation_statement, statement};
use crate::topics::topics;
use activity::{Activity, Kind};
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
    /// Points to work on, each one once.
    pub missed: Vec<Skill>,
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
    /// Difficulty, from 1 to 4.
    pub difficulty: u8,
    language: Language,
    seed: u64,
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
/// Draws tried to find an exercise about one skill.
const TRIES: u64 = 2_000;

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
        Self::build(task, HOLES, language, seed)
    }

    /// An exercise that practises a skill at a difficulty, or the closest that exists.
    /// `seen` holds the names of exercises not to give again.
    pub fn about(skill: Skill, difficulty: u8, language: Language, seed: u64, seen: &[&str]) -> Option<Self> {
        let (task, holes) = match (skill, difficulty) {
            (Skill::Members, _) | (_, 3) => (Task::FindMistake, 0),
            (_, 0 | 1) => (Task::Complete, 1),
            (_, 2) => (Task::Complete, HOLES),
            _ => (Task::Build, 0),
        };
        let fits = |e: &Self| e.practised().contains(&skill);
        let mut again = None;
        for i in 0..TRIES {
            let Some(e) = Self::build(task, holes, language, seed.wrapping_add(i)).filter(fits) else {
                continue;
            };
            if !seen.contains(&e.id().as_str()) {
                return Some(e);
            }
            again = again.or(Some(e));
        }
        again
    }

    /// The exercise with this name, see [`Activity::id`].
    pub fn from_id(id: &str) -> Option<Self> {
        let mut parts = id.strip_prefix("uml:")?.split(':');
        let (task, holes) = match parts.next()? {
            "find" => (Task::FindMistake, 0),
            "hole" => (Task::Complete, 1),
            "complete" => (Task::Complete, HOLES),
            "build" => (Task::Build, 0),
            _ => return None,
        };
        let language = match parts.next()? {
            "fr" => Language::French,
            "en" => Language::English,
            _ => return None,
        };
        let seed = parts.next()?.parse().ok()?;
        parts
            .next()
            .is_none()
            .then(|| Self::build(task, holes, language, seed))?
    }

    fn build(task: Task, holes: usize, language: Language, seed: u64) -> Option<Self> {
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
            difficulty: match task {
                Task::Complete if holes == 1 => 1,
                Task::Complete => 2,
                Task::FindMistake => 3,
                Task::Build => 4,
            },
            language,
            seed,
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
                if Skill::from(&altered.mistake) == Skill::Members {
                    exercise.difficulty = Skill::Members.hardest();
                }
                exercise.shown = altered.diagram;
                exercise.mistake = Some(altered.mistake);
            }
            Task::Complete => exercise.hide(holes, &mut random),
            Task::Build => exercise.shown.relations.clear(),
        }
        Some(exercise)
    }

    fn hide(&mut self, holes: usize, random: &mut Random) {
        let mut order: Vec<usize> = (0..self.solution.relations.len()).collect();
        random.shuffle(&mut order);
        for (k, i) in order.into_iter().take(holes).enumerate() {
            let r = self.solution.relations[i].clone();
            // Among several, the kind of the first link is always hidden, then numbers
            // where there are some.
            let kind = match holes {
                1 => random.below(2) == 0,
                _ => k == 0,
            };
            let part = match (kind || r.to_multiplicity.is_none(), random.below(2)) {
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

    /// Points the exercise practises, each one once.
    pub fn practised(&self) -> Vec<Skill> {
        let all: Vec<Skill> = match self.task {
            Task::FindMistake => self.mistake.iter().map(Skill::from).collect(),
            Task::Complete => self.holes.iter().map(|h| self.hole_skill(h)).collect(),
            Task::Build => {
                let counted = self.solution.relations.iter().any(|r| r.to_multiplicity.is_some());
                let kinds = self.solution.relations.iter().map(|r| r.kind.into());
                kinds.chain(counted.then_some(Skill::Multiplicity)).collect()
            }
        };
        once(all)
    }

    fn hole_skill(&self, hole: &Hole) -> Skill {
        match hole.part {
            Place::Name => self.solution.relations[hole.relation].kind.into(),
            _ => Skill::Multiplicity,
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
        let correct = match target {
            Target::Class(i) => highlights.classes.contains(&i),
            Target::Relation(i) => highlights.relations.contains(&i),
        };
        Ok(Verdict {
            correct,
            missed: if correct { Vec::new() } else { self.practised() },
            explanations: mistakes.iter().map(|m| explain(m, self.language)).collect(),
            scene: self.scene()?,
            highlights,
        })
    }

    /// Grades the choices made for the holes, in order. A missing choice is wrong.
    pub fn check_choices(&self, choices: &[Option<usize>]) -> Result<Verdict, LayoutError> {
        let mut answer = self.solution.clone();
        let mut highlights = Highlights::default();
        let mut missed = Vec::new();
        for (k, hole) in self.holes.iter().enumerate() {
            let choice = choices.get(k).copied().flatten();
            if choice == Some(hole.correct) {
                continue;
            }
            highlights.relations.insert(hole.relation);
            missed.push(self.hole_skill(hole));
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
            missed: once(missed),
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
            missed: once(mistakes.iter().map(Skill::from).collect()),
            explanations: mistakes.iter().map(|m| explain(m, self.language)).collect(),
            scene: layout(&answer)?,
            highlights: Highlights::new(&answer, &mistakes),
        })
    }
}

/// Each skill once, in the order to learn them.
fn once(mut skills: Vec<Skill>) -> Vec<Skill> {
    skills.sort_unstable();
    skills.dedup();
    skills
}

impl Activity for Exercise {
    fn id(&self) -> String {
        let task = match self.task {
            Task::FindMistake => "find",
            Task::Complete if self.holes.len() == 1 => "hole",
            Task::Complete => "complete",
            Task::Build => "build",
        };
        let language = match self.language {
            Language::French => "fr",
            Language::English => "en",
        };
        format!("uml:{task}:{language}:{}", self.seed)
    }

    fn skills(&self) -> Vec<String> {
        self.practised().into_iter().map(|s| s.id().to_owned()).collect()
    }

    fn kind(&self) -> Kind {
        match self.task {
            Task::Complete => Kind::Choice,
            Task::FindMistake => Kind::Matching,
            Task::Build => Kind::Recall,
        }
    }

    fn difficulty(&self) -> u8 {
        self.difficulty
    }

    /// The sentences of the text that settle the answer.
    fn proof(&self) -> Vec<String> {
        let sentences = relation_statement(&self.solution, self.language);
        match self.task {
            Task::FindMistake => self.mistake.iter().map(|m| explain(m, self.language)).collect(),
            Task::Complete => self.holes.iter().map(|h| sentences[h.relation].clone()).collect(),
            Task::Build => sentences,
        }
    }
}
