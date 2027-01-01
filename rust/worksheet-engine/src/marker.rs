//! Words that start an exercise or a solution, in French and in English.

/// What a marker starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Role {
    /// Exercise, or situation followed by questions.
    Exercise,
    /// Question, alone or about a situation.
    Question,
    /// Solution.
    Solution,
}

/// "Exercice 3 :", "Corrigé de l'exercice 2."
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Marker {
    pub role: Role,
    pub number: Option<String>,
    /// As written, without the punctuation.
    pub label: String,
    /// Bytes of the line taken by the marker.
    pub length: usize,
}

/// "Activité" and "Situation" are left out: in courses they are titles of lessons.
const EXERCISE: &[&str] = &["exercice", "exercise", "probleme", "problem", "enonce", "ex"];
const QUESTION: &[&str] = &["question", "q"];
const SOLUTION: &[&str] = &["corrige", "correction", "solution", "reponse", "answer"];
/// Small words between a solution and the exercise it is about.
const LINKS: &[&str] = &[
    "de",
    "l'exercice",
    "la",
    "question",
    "of",
    "to",
    "the",
    "for",
    "exercise",
    "exercice",
    "problem",
    "probleme",
    "du",
    "a",
];
/// Titles of a part that only holds solutions.
const ANNOUNCES: &[&str] = &[
    "corrige",
    "corriges",
    "correction",
    "corrections",
    "solutions",
    "solution",
    "reponses",
    "answers",
    "answer key",
    "elements de correction",
    "corrige type",
    "corrige des exercices",
    "correction des exercices",
    "solutions to the exercises",
    "answers to the exercises",
    "solutions des exercices",
];

/// Lower case without accents: capitals are often written without them ("PROBLEME 1").
fn lower(text: &str) -> String {
    let plain = |c: char| match c {
        'é' | 'è' | 'ê' => 'e',
        'à' | 'â' => 'a',
        '’' => '\'',
        c => c,
    };
    text.to_lowercase().chars().map(plain).collect()
}

/// Whether a title says that solutions follow.
pub(crate) fn announces_solutions(title: &str) -> bool {
    let plain = lower(title.trim().trim_end_matches([':', '.', ' ']));
    ANNOUNCES.contains(&plain.as_str())
}

/// A label that does not prove that something is asked.
pub(crate) fn needs_a_solution(label: &str) -> bool {
    lower(label) == "enonce"
}

/// Whether a text is one part of several: "b) …", "(2) …", "3. …".
pub(crate) fn is_part(text: &str) -> bool {
    let inside = text.trim_start().trim_start_matches('(');
    let name: String = inside.chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
    let numbered = name.len() <= 2 && name.bytes().all(|b| b.is_ascii_digit());
    let lettered = name.len() == 1 && name.bytes().all(|b| b.is_ascii_lowercase());
    !name.is_empty() && (numbered || lettered) && inside[name.len()..].starts_with([')', '.'])
}

/// "12", "3a", "IV": a number, never a word.
fn number(word: &str) -> Option<&str> {
    let word = word.trim_end_matches([':', '.', ')', ',', '-', '–', '°']);
    let arabic = word.starts_with(|c: char| c.is_ascii_digit())
        && word.len() <= 5
        && word.chars().all(|c| c.is_ascii_alphanumeric() || c == '.')
        && word.chars().filter(char::is_ascii_alphabetic).count() <= 1;
    let roman = !word.is_empty() && word.len() <= 5 && word.chars().all(|c| "IVX".contains(c));
    (arabic || roman).then_some(word)
}

/// Marker at the start of a line.
///
/// The word must be a title of its own: capital letter, then a number or a punctuation
/// mark. "exercices 1 et 2 de la fiche 3" and "Exercice difficile" start nothing.
pub(crate) fn read(line: &str) -> Option<Marker> {
    let bullet = line.len()
        - line
            .trim_start_matches(|c: char| c.is_whitespace() || "■●•▪►◆★*-–".contains(c))
            .len();
    let body = &line[bullet..];
    if !body.starts_with(char::is_uppercase) {
        return None;
    }
    // Words with their place, so that the marker can be cut exactly.
    let mut words: Vec<(usize, &str)> = Vec::new();
    let mut at = 0;
    for word in body.split_inclusive(char::is_whitespace).take(8) {
        if !word.trim().is_empty() {
            words.push((at, word.trim_end()));
        }
        at += word.len();
    }
    let (_, first) = *words.first()?;
    let bare = first.trim_end_matches([':', '.', ')']);
    let (name, glued) = match bare.find(|c: char| c.is_ascii_digit()) {
        // "Q3", "Ex2"
        Some(i) if i > 0 => (&bare[..i], Some(&bare[i..])),
        _ => (bare, None),
    };
    let name = lower(name);
    let role = [
        (EXERCISE, Role::Exercise),
        (QUESTION, Role::Question),
        (SOLUTION, Role::Solution),
    ]
    .into_iter()
    .find_map(|(list, role)| list.contains(&name.as_str()).then_some(role))?;
    let mut end = first.len();
    let mut found = glued.and_then(number).map(str::to_owned);
    let mut stopped = first.ends_with([':', '.', ')']) && glued.is_none();
    if found.is_none() && !stopped {
        for (start, word) in &words[1..] {
            let plain = lower(word.trim_end_matches([':', '.']));
            if matches!(*word, ":" | "." | "-" | "–" | "—") {
                end = start + word.len();
                stopped = true;
                break;
            }
            if matches!(plain.as_str(), "n°" | "no" | "nº" | "n") {
                continue;
            }
            if let Some(n) = number(word.trim_start_matches("n°").trim_start_matches("nº")) {
                found = Some(n.to_owned());
                end = start + word.len();
                break;
            }
            if role == Role::Solution && LINKS.contains(&plain.as_str()) {
                continue;
            }
            return None;
        }
    }
    if found.is_none() && !stopped && body.trim().len() > first.len() {
        return None;
    }
    // A letter on its own is a name or the head of a column: only "Q3" is a question.
    if (found.is_none() && name.len() <= 2) || (name.len() == 1 && glued.is_none()) {
        return None;
    }
    // Punctuation after the number: "3 :", "3 -".
    let tail = &body[end..];
    let skipped = tail.len()
        - tail
            .trim_start_matches(|c: char| c == ' ' || ":.-–—)".contains(c))
            .len();
    let label = body[..end]
        .trim_end_matches([' ', ':', '.', ')', '-', '–', '—'])
        .to_owned();
    Some(Marker {
        role,
        number: found,
        label,
        length: bullet + end + skipped,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn short(line: &str) -> Option<(Role, Option<String>, &str)> {
        read(line).map(|m| (m.role, m.number, line[m.length..].trim()))
    }

    #[test]
    fn markers_are_read_in_both_languages() {
        let n = |s: &str| Some(s.to_owned());
        for (line, role, number, rest) in [
            ("Exercice 3 : Calcule.", Role::Exercise, n("3"), "Calcule."),
            (
                "■ EXERCICE : Range ces nombres.",
                Role::Exercise,
                None,
                "Range ces nombres.",
            ),
            ("Exercise 12. Find x.", Role::Exercise, n("12"), "Find x."),
            ("Exercice n° 4", Role::Exercise, n("4"), ""),
            ("Exercice IV - Aires", Role::Exercise, n("IV"), "Aires"),
            ("PROBLEME 2", Role::Exercise, n("2"), ""),
            ("Q3. Why?", Role::Question, n("3"), "Why?"),
            ("Question 7 : Cite.", Role::Question, n("7"), "Cite."),
            ("Corrigé de l'exercice 1 : 5/6.", Role::Solution, n("1"), "5/6."),
            ("Solution to exercise 2: 4", Role::Solution, n("2"), "4"),
            ("Réponse 8 : Le cœur.", Role::Solution, n("8"), "Le cœur."),
            ("Solution : v = 8 m/s.", Role::Solution, None, "v = 8 m/s."),
            (
                "Problème : Un marchand achète.",
                Role::Exercise,
                None,
                "Un marchand achète.",
            ),
        ] {
            assert_eq!(short(line), Some((role, number, rest)), "{line}");
        }
    }

    #[test]
    fn ordinary_sentences_start_nothing() {
        for line in [
            "exercices 1 et 2 de la fiche 3 p. 83",
            "Les exercices utilisent souvent ces expressions.",
            "Exercice difficile pour les plus rapides",
            "Question de cours et méthode",
            "Solution aqueuse de chlorure de sodium",
            "Réponse immunitaire et vaccination",
            "Problème majeur de santé publique.",
            "Situation économique de 1929",
            "Q",
            "Q 1 1 1",
            "",
        ] {
            assert_eq!(read(line), None, "{line}");
        }
    }

    #[test]
    fn titles_announce_solutions() {
        assert!(announces_solutions("CORRIGÉS") && announces_solutions("Answers:"));
        assert!(!announces_solutions("Solutions aqueuses") && !announces_solutions("Exercices"));
    }
}
