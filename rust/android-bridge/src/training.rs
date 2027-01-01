//! What every kind of training shares: an exercise that says what it practises, the
//! record of an answer, and the list of skills with their levels. See `activity`.

use crate::progress::attempts;
use crate::{AttemptRecord, CourseLanguage, ExerciseKind, MasteryLevel, SessionMode};
use activity::{Activity, Attempt, Kind};
use progress_engine::{next_topic, study, Choice, Topic};
use text_engine::Language;

/// Trainings that need no course. Each one is a catalogue of skills.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, uniffi::Enum)]
pub enum TrainingArea {
    /// Exact calculation.
    Calculation,
    /// UML class diagrams.
    Diagrams,
}

/// What an exercise says about itself, whatever its subject. See `activity::Activity`.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ActivityInfo {
    /// Stable name of the exercise.
    pub exercise: String,
    /// Stable names of the skills practised.
    pub skills: Vec<String>,
    /// How it is answered.
    pub kind: ExerciseKind,
    /// From 1 to 4.
    pub difficulty: u8,
    /// What shows that the expected answer is right.
    pub proof: Vec<String>,
}

impl ActivityInfo {
    pub(crate) fn of(activity: &dyn Activity) -> Self {
        Self {
            exercise: activity.id(),
            skills: activity.skills(),
            kind: activity.kind().into(),
            difficulty: activity.difficulty(),
            proof: activity.proof(),
        }
    }
}

impl Activity for ActivityInfo {
    fn id(&self) -> String {
        self.exercise.clone()
    }
    fn skills(&self) -> Vec<String> {
        self.skills.clone()
    }
    fn kind(&self) -> Kind {
        self.kind.into()
    }
    fn difficulty(&self) -> u8 {
        self.difficulty
    }
    fn proof(&self) -> Vec<String> {
        self.proof.clone()
    }
}

impl From<Attempt> for AttemptRecord {
    fn from(a: Attempt) -> Self {
        Self {
            exercise: a.exercise,
            notions: a.notions,
            missed: a.missed,
            kind: a.kind.map(Into::into),
            difficulty: a.difficulty,
            diagnostic: a.diagnostic,
            at: a.at,
        }
    }
}

/// What to store after an answer. `missed` names the skills that were wrong; when the
/// answer is wrong and it is empty, every skill of the exercise is to see again.
#[uniffi::export]
pub fn remember(activity: ActivityInfo, right: bool, missed: Vec<String>, diagnostic: bool, at: i64) -> AttemptRecord {
    activity.attempt(right, &missed, diagnostic, at).into()
}

/// Where a learner stands on one skill.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct TrainingSkill {
    /// Stable name.
    pub id: String,
    /// Name for the learner.
    pub name: String,
    /// Name of its family.
    pub family: String,
    /// Level proved by the answers.
    pub level: MasteryLevel,
    /// Whether the last answer was wrong.
    pub weak: bool,
    /// When to see it again, in milliseconds. Nothing if it was never met.
    pub next_review: Option<i64>,
    /// Right answers.
    pub right: u32,
    /// Wrong answers.
    pub wrong: u32,
}

/// One skill of a catalogue, whatever the engine it comes from.
struct Entry {
    id: &'static str,
    name: &'static str,
    family: usize,
    family_name: String,
    needs: Vec<&'static str>,
    hardest: u8,
}

fn catalogue(area: TrainingArea, language: Language) -> Vec<Entry> {
    match area {
        TrainingArea::Calculation => math_engine::Skill::ALL
            .iter()
            .map(|s| Entry {
                id: s.id(),
                name: s.name(language),
                family: s.domain() as usize,
                family_name: s.domain().name(language),
                needs: s.needs().iter().map(|n| n.id()).collect(),
                hardest: 4,
            })
            .collect(),
        TrainingArea::Diagrams => diagram_engine::Skill::ALL
            .iter()
            .map(|s| Entry {
                id: s.id(),
                name: s.name(language),
                family: s.family() as usize,
                family_name: s.family().name(language).to_owned(),
                needs: s.needs().iter().map(|n| n.id()).collect(),
                hardest: s.hardest(),
            })
            .collect(),
    }
}

/// Every skill of a training, in the order to learn them, with what past answers prove.
#[uniffi::export]
pub fn training_skills(
    area: TrainingArea,
    records: Vec<AttemptRecord>,
    language: CourseLanguage,
) -> Vec<TrainingSkill> {
    let skills = study(&attempts(records));
    catalogue(area, language.into())
        .into_iter()
        .map(|entry| {
            let skill = skills.get(entry.id).cloned().unwrap_or_default();
            TrainingSkill {
                id: entry.id.to_owned(),
                name: entry.name.to_owned(),
                family: entry.family_name,
                level: skill.level().into(),
                weak: skill.is_weak(),
                next_review: (skill.right + skill.wrong > 0).then(|| skill.next_review()),
                right: skill.right,
                wrong: skill.wrong,
            }
        })
        .collect()
}

/// Next skill to practise, and the exercises already answered, latest first.
pub(crate) fn choose(
    area: TrainingArea,
    skill: Option<&str>,
    mode: SessionMode,
    records: Vec<AttemptRecord>,
    answered: u32,
    now: i64,
) -> Option<(Choice, Vec<String>)> {
    /// Enough not to repeat an exercise for weeks.
    const REMEMBERED: usize = 200;
    let entries = catalogue(area, Language::French);
    let topics: Vec<Topic> = entries
        .iter()
        .map(|e| Topic {
            id: e.id,
            family: e.family,
            needs: &e.needs,
            hardest: e.hardest,
        })
        .collect();
    let records = attempts(records);
    let wanted = |t: &Topic| skill.is_none_or(|s| s == t.id);
    let choice = next_topic(&topics, wanted, &records, answered as usize, mode.into(), now)?;
    let seen = records.into_iter().rev().take(REMEMBERED).map(|a| a.exercise);
    Some((choice, seen.collect()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{diagram_next, math_next, DiagramTask};

    const LANGUAGES: [CourseLanguage; 2] = [CourseLanguage::French, CourseLanguage::English];

    /// A whole diagram session; `right` says whether the learner succeeds.
    fn session(past: &mut Vec<AttemptRecord>, mode: SessionMode, now: i64, right: bool) -> Vec<(DiagramTask, bool)> {
        let mut steps = Vec::new();
        while let Some(t) = diagram_next(
            None,
            mode,
            past.clone(),
            steps.len() as u32,
            now,
            now as u64 / 1000,
            CourseLanguage::French,
        ) {
            let activity = t.exercise.activity();
            assert!(activity::defects(&activity).is_empty());
            steps.push((t.task, t.lesson.is_some()));
            let diagnostic = mode == SessionMode::Diagnostic;
            past.push(remember(activity, right, vec![], diagnostic, now + steps.len() as i64));
        }
        steps
    }

    #[test]
    fn a_learner_progresses_on_diagrams_like_on_everything_else() {
        const DAY: i64 = 86_400_000;
        let mut past = Vec::new();
        let first = session(&mut past, SessionMode::Diagnostic, 0, false);
        assert_eq!(first.len(), 8, "each skill once");
        assert!(first.iter().all(|s| !s.1), "a diagnostic measures, it does not teach");
        // What was missed comes back first, explained.
        let second = session(&mut past, SessionMode::Adaptive, DAY, true);
        assert_eq!(second.len(), 10);
        assert!(second[0].1);
        for day in 2..40 {
            session(&mut past, SessionMode::Adaptive, day * DAY, true);
        }
        let exercises: Vec<&String> = past.iter().map(|a| &a.exercise).collect();
        let distinct: std::collections::HashSet<_> = exercises.iter().collect();
        assert!(distinct.len() * 10 > exercises.len() * 8, "exercises are renewed");
        for language in LANGUAGES {
            let skills = training_skills(TrainingArea::Diagrams, past.clone(), language);
            assert_eq!(skills.len(), 8);
            for s in &skills[1..] {
                assert!(
                    matches!(s.level, MasteryLevel::Advanced | MasteryLevel::Expert),
                    "{} {:?}",
                    s.id,
                    s.level
                );
            }
        }
        assert!(past.iter().any(|a| a.difficulty == 4), "diagrams end up being built");
    }

    #[test]
    fn every_catalogue_is_sound() {
        for area in [TrainingArea::Calculation, TrainingArea::Diagrams] {
            let [french, english] = LANGUAGES.map(|l| catalogue(area, l.into()));
            for (i, (f, e)) in french.iter().zip(&english).enumerate() {
                assert_eq!((f.id, &f.needs, f.hardest), (e.id, &e.needs, e.hardest));
                assert!(!f.name.is_empty() && !e.name.is_empty() && !e.family_name.is_empty());
                // Bases come first, so that nobody waits for a skill shown later.
                assert!(
                    f.needs.iter().all(|n| french[..i].iter().any(|b| b.id == *n)),
                    "{}",
                    f.id
                );
            }
        }
    }

    #[test]
    fn trainings_never_mix() {
        let turn = math_next(None, SessionMode::Adaptive, vec![], 0, 0, 1, CourseLanguage::English).unwrap();
        let record = remember(turn.exercise.activity, false, vec![], false, 1);
        assert_eq!(
            (&record.missed, record.kind),
            (&record.notions, Some(ExerciseKind::Recall))
        );
        let met = |area| {
            let skills = training_skills(area, vec![record.clone()], CourseLanguage::English);
            skills.iter().filter(|s| s.wrong > 0).count()
        };
        assert_eq!((met(TrainingArea::Calculation), met(TrainingArea::Diagrams)), (1, 0));
    }
}
