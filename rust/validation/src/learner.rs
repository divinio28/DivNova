//! A simulated learner, who uses the same functions as the application.
//!
//! It is a yardstick, not a person: it knows each skill up to some difficulty, guesses
//! beyond, and learns at a speed that the profile gives. It can show that questions
//! follow the answers and that levels tell a beginner from an expert. It cannot show
//! that a real learner would understand.

use divcore_bridge as app;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::Arc;

const DAY: i64 = 86_400_000;

struct Profile {
    /// Hardest difficulty known at the start, from 0 to 4.
    start: f64,
    /// What one more exercise adds.
    learns: f64,
    /// Days between two sessions.
    every: i64,
    sessions: u32,
    language: app::CourseLanguage,
    /// Keeps to the skills whose name starts like this.
    only: Option<String>,
}

struct Turn {
    record: Value,
    activity: app::ActivityInfo,
}

struct Pupil {
    profile: Profile,
    known: BTreeMap<String, f64>,
    past: Vec<app::AttemptRecord>,
    draw: u64,
    now: i64,
}

impl Pupil {
    fn chance(&mut self) -> f64 {
        self.draw = self.draw.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.draw;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Skills answered wrong, then what practising them taught.
    fn answer(&mut self, activity: &app::ActivityInfo) -> Vec<String> {
        let luck = match activity.kind {
            app::ExerciseKind::TrueFalse => 0.5,
            app::ExerciseKind::Choice => 0.25,
            app::ExerciseKind::FillBlanks | app::ExerciseKind::Matching => 0.1,
            app::ExerciseKind::Recall => 0.0,
        };
        let mut missed = Vec::new();
        for skill in &activity.skills {
            let known = *self.known.get(skill).unwrap_or(&self.profile.start);
            let sure = (known - f64::from(activity.difficulty) + 1.0).clamp(0.0, 1.0);
            if self.chance() > sure * 0.97 + (1.0 - sure) * luck {
                missed.push(skill.clone());
            }
            self.known.insert(skill.clone(), (known + self.profile.learns).min(4.0));
        }
        missed
    }

    fn session(
        &mut self,
        mode: app::SessionMode,
        number: u32,
        next: &dyn Fn(&Self, u32, app::SessionMode) -> Option<Turn>,
    ) -> Vec<Value> {
        let mut steps = Vec::new();
        while let Some(mut turn) = next(self, steps.len() as u32, mode) {
            let missed = self.answer(&turn.activity);
            turn.record["right"] = json!(missed.is_empty());
            turn.record["session"] = json!(number);
            let diagnostic = mode == app::SessionMode::Diagnostic;
            self.past.push(app::remember(
                turn.activity,
                missed.is_empty(),
                missed,
                diagnostic,
                self.now,
            ));
            self.now += 60_000;
            steps.push(turn.record);
            assert!(steps.len() < 60, "a session must end");
        }
        steps
    }
}

fn read_profile(path: &str) -> Profile {
    let text = std::fs::read_to_string(path).expect("the profile can be read");
    let v: Value = serde_json::from_str(&text).expect("the profile is JSON");
    let number = |name: &str| v[name].as_f64().unwrap_or_else(|| panic!("{name} is missing"));
    Profile {
        start: number("start"),
        learns: number("learns"),
        every: number("every_days") as i64,
        sessions: number("sessions") as u32,
        language: match v["language"].as_str() {
            Some("en") => app::CourseLanguage::English,
            _ => app::CourseLanguage::French,
        },
        only: v["only"].as_str().map(str::to_owned),
    }
}

fn quotes(n: &app::NotionLesson) -> Vec<&String> {
    let needs = n.needs.iter().map(|q| &q.definition);
    let all = n.definition.iter().chain(&n.facts).chain(&n.examples).chain(needs);
    all.map(|q| &q.text).collect()
}

pub(crate) fn play(area: &str, source: &str, profile: &str) -> Value {
    let profile = read_profile(profile);
    let language = profile.language;
    let only = profile.only.clone();
    let course: Option<Arc<app::Course>> =
        (area == "course").then(|| app::open_course(source.to_owned(), None).expect("the course opens"));
    let next = |p: &Pupil, answered: u32, mode: app::SessionMode| -> Option<Turn> {
        let seed = (p.now / DAY) as u64 + 11;
        let past = p.past.clone();
        // As a learner who touches one skill of a family before each session: the one
        // practised least so far.
        let chosen = only.as_ref().and_then(|start| {
            let area = if area == "diagrams" {
                app::TrainingArea::Diagrams
            } else {
                app::TrainingArea::Calculation
            };
            let earlier = past[..past.len() - answered as usize].to_vec();
            let skills = app::training_skills(area, earlier, language);
            let mine = skills.into_iter().filter(|s| s.id.starts_with(start.as_str()));
            mine.min_by_key(|s| s.right + s.wrong).map(|s| s.id)
        });
        match area {
            "course" => {
                let step = course.as_ref()?.next_step(mode, None, past, answered, p.now, seed)?;
                let mut record = crate::exercise(&step.exercise);
                record["reason"] = json!(format!("{:?}", step.reason));
                record["explanation"] = json!(step.before.iter().flat_map(quotes).collect::<Vec<_>>());
                record["after"] = json!(step.after.iter().flat_map(quotes).collect::<Vec<_>>());
                let text = |k: &str| record[k].as_str().unwrap_or_default().to_owned();
                let activity = app::ActivityInfo {
                    exercise: text("id"),
                    skills: step.exercise.notions.clone(),
                    kind: match text("kind").as_str() {
                        "choice" => app::ExerciseKind::Choice,
                        "true_false" => app::ExerciseKind::TrueFalse,
                        "fill" => app::ExerciseKind::FillBlanks,
                        "matching" => app::ExerciseKind::Matching,
                        _ => app::ExerciseKind::Recall,
                    },
                    difficulty: step.exercise.difficulty,
                    proof: vec![],
                };
                Some(Turn { record, activity })
            }
            "calculation" => {
                let turn = app::math_next(chosen, mode, past, answered, p.now, seed, language)?;
                let parts = &turn.exercise.parts;
                let question = parts
                    .iter()
                    .map(|p| format!("{} {}", p.question, p.formula.as_deref().unwrap_or("")))
                    .collect::<Vec<_>>();
                // The answer given by the engine must be accepted by the engine.
                let accepted = parts.iter().enumerate().all(|(i, part)| {
                    let verdict = app::math_check(turn.exercise.id.clone(), i as u32, part.solution.clone());
                    verdict == Some(app::MathVerdict::Right)
                });
                let steps = |e: &app::MathExercise| {
                    let all = e.parts.iter().flat_map(|p| &p.steps);
                    all.map(|s| format!("{} {}", s.rule, s.work)).collect::<Vec<_>>()
                };
                Some(Turn {
                    record: json!({
                        "id": turn.exercise.id, "kind": "calculation", "skills": turn.exercise.activity.skills,
                        "difficulty": turn.exercise.difficulty, "reason": format!("{:?}", turn.reason),
                        "question": format!("{} {}", turn.exercise.context.as_deref().unwrap_or(""), question.join(" ")),
                        "answer": parts.iter().map(|p| p.solution.as_str()).collect::<Vec<_>>().join(" | "),
                        "answer_accepted": accepted,
                        "explanation": turn.example.as_ref().map(steps).unwrap_or_default(),
                        "after": steps(&turn.exercise), "proof": turn.exercise.activity.proof,
                    }),
                    activity: turn.exercise.activity,
                })
            }
            _ => {
                let turn = app::diagram_next(chosen, mode, past, answered, p.now, seed, language)?;
                let activity = turn.exercise.activity();
                Some(Turn {
                    record: json!({
                        "id": activity.exercise, "kind": format!("{:?}", turn.task), "skills": activity.skills,
                        "difficulty": activity.difficulty, "reason": format!("{:?}", turn.reason),
                        "question": turn.exercise.statement().join(" "), "answer": "", "proof": activity.proof,
                        "explanation": turn.lesson.map(|l| l.lines).unwrap_or_default(), "after": activity.proof,
                    }),
                    activity,
                })
            }
        }
    };
    let mut pupil = Pupil {
        profile,
        known: BTreeMap::new(),
        past: Vec::new(),
        draw: 42,
        now: 20_000 * DAY,
    };
    let mut steps = pupil.session(app::SessionMode::Diagnostic, 0, &next);
    let mut levels = vec![stand(area, course.as_deref(), &pupil)];
    for number in 1..=pupil.profile.sessions {
        pupil.now += pupil.profile.every * DAY;
        steps.extend(pupil.session(app::SessionMode::Adaptive, number, &next));
        levels.push(stand(area, course.as_deref(), &pupil));
    }
    json!({ "area": area, "steps": steps, "levels": levels, "explained_by": if area == "course" { "quotation" } else { "divnova" } })
}

/// Level of each skill met or not, from 0 to 5.
fn stand(area: &str, course: Option<&app::Course>, p: &Pupil) -> Value {
    let past = p.past.clone();
    if let Some(c) = course {
        let all = c.progress(past, p.now).notions;
        return json!(all
            .iter()
            .map(|n| (n.notion.clone(), json!(n.level as u8)))
            .collect::<serde_json::Map<_, _>>());
    }
    let area = if area == "diagrams" {
        app::TrainingArea::Diagrams
    } else {
        app::TrainingArea::Calculation
    };
    let mine = |s: &app::TrainingSkill| p.profile.only.as_ref().is_none_or(|o| s.id.starts_with(o.as_str()));
    let all = app::training_skills(area, past, p.profile.language);
    json!(all
        .iter()
        .filter(|s| mine(s))
        .map(|s| (s.id.clone(), json!(s.level as u8)))
        .collect::<serde_json::Map<_, _>>())
}
