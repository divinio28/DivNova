//! What can be marked by comparing with the solution of the document.
//!
//! An answer is called right only when it is the same choice or the same number. Any
//! other difference proves nothing: a sentence can be right in other words, and the
//! learner compares with the solution.

/// How an answer can be marked.
#[derive(Debug, Clone, PartialEq)]
pub enum Check {
    /// One of several choices.
    Choice {
        /// Choices, as written.
        options: Vec<String>,
        /// The one the solution names.
        correct: usize,
    },
    /// True or false.
    TrueFalse {
        /// Right answer, when the solution gives it.
        truth: Option<bool>,
    },
    /// A number that ends the calculation of the solution.
    Number {
        /// As written in the solution.
        expected: String,
    },
    /// The learner compares with the solution.
    Compare,
}

/// What a comparison shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Same answer as the document.
    Same,
    /// Another choice than the one of the document.
    Other,
    /// Nothing can be concluded: the learner decides, solution in hand.
    Unsure,
}

pub(crate) fn of(statement: &str, solution: Option<&str>, doubtful: bool) -> Check {
    let start = statement.to_lowercase();
    if ["vrai ou faux", "true or false"].iter().any(|s| start.starts_with(s)) {
        let said = solution.unwrap_or_default().trim_start().to_lowercase();
        let truth = match said.split(|c: char| !c.is_alphabetic()).next() {
            Some("vrai" | "vraie" | "true") => Some(true),
            Some("faux" | "fausse" | "false") => Some(false),
            _ => None,
        };
        return Check::TrueFalse { truth };
    }
    if let Some(options) = options(statement) {
        // "(a) Calculate… (b) Show that…" are several questions. Only a solution that
        // names one letter, alone or with the words of that choice, makes them choices.
        let correct = solution.and_then(|s| {
            let (i, rest) = letter(s.trim())?;
            let option = options.get(i)?;
            let same = rest.is_empty() || (!option.is_empty() && plain(rest).starts_with(&plain(option)));
            same.then_some(i)
        });
        let short = options
            .iter()
            .all(|o| !o.is_empty() && o.chars().count() <= LONGEST_OPTION);
        return match correct.filter(|_| short) {
            Some(correct) => Check::Choice { options, correct },
            None => Check::Compare,
        };
    }
    if doubtful {
        return Check::Compare;
    }
    // Several questions have several results: none of them alone is the answer.
    let several = statement.matches('?').count() > 1
        || solution.is_some_and(|s| ["b)", "2)", "2. ", "≈", " et ", " and "].iter().any(|m| s.contains(m)));
    match solution
        .filter(|s| !several && s.chars().count() <= LONGEST_CALCULATION)
        .and_then(result)
    {
        Some(expected) => Check::Number { expected },
        None => Check::Compare,
    }
}

const LONGEST_OPTION: usize = 120;
/// Beyond, a solution is an argument, and the number that ends it is not "the" result.
const LONGEST_CALCULATION: usize = 160;

/// Letters and figures only, in lower case.
fn plain(text: &str) -> String {
    let kept = text.chars().filter(|c| c.is_alphanumeric());
    kept.flat_map(char::to_lowercase).collect()
}

/// "(b)", "b)", "B." at the start: position of the letter, and what follows.
fn letter(text: &str) -> Option<(usize, &str)> {
    let inside = text.strip_prefix('(').unwrap_or(text);
    let mut chars = inside.chars();
    let c = chars.next()?.to_ascii_lowercase();
    let closed = chars.next().is_none_or(|n| ").:".contains(n));
    let rest = chars.as_str().trim();
    (c.is_ascii_lowercase() && closed).then(|| (usize::from(c as u8 - b'a'), rest))
}

/// Choices introduced by (a), (b), (c)… or a), b), c)…, at least two, in order.
fn options(statement: &str) -> Option<Vec<String>> {
    let mut places: Vec<(usize, usize)> = Vec::new();
    for (i, c) in statement.char_indices() {
        let wanted = (b'a' + places.len() as u8) as char;
        let before = statement[..i].chars().next_back();
        let opened = before == Some('(');
        let free = before.is_none_or(char::is_whitespace);
        if c.to_ascii_lowercase() == wanted && (opened || free) && statement[i + 1..].starts_with(')') {
            places.push((i - usize::from(opened), i + 2));
        }
    }
    (places.len() >= 2).then(|| {
        let ends = places.iter().skip(1).map(|p| p.0).chain([statement.len()]);
        places
            .iter()
            .zip(ends)
            .map(|(p, end)| statement[p.1..end].split_whitespace().collect::<Vec<_>>().join(" "))
            .collect()
    })
}

/// The number after the last "=", when the solution has one result only.
fn result(solution: &str) -> Option<String> {
    let (_, last) = solution.rsplit_once('=')?;
    let text = last.trim_start();
    let end = text
        .char_indices()
        .take_while(|(i, c)| {
            c.is_ascii_digit()
                || (*i == 0 && "-−".contains(*c))
                || (" \u{a0}\u{202f},./".contains(*c)
                    && text[i + c.len_utf8()..].starts_with(|n: char| n.is_ascii_digit()))
        })
        .last()
        .map(|(i, c)| i + c.len_utf8())?;
    value(&text[..end]).map(|_| text[..end].to_owned())
}

/// Exact value of a written number, as a fraction.
fn value(text: &str) -> Option<(i128, i128)> {
    let plain: String = text
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '\u{a0}' && *c != '\u{202f}')
        .map(|c| match c {
            '−' => '-',
            ',' => '.',
            c => c,
        })
        .collect();
    let decimal = |t: &str| -> Option<(i128, i128)> {
        let (sign, t) = t.strip_prefix('-').map_or((1, t), |t| (-1, t));
        let (whole, part) = t.split_once('.').unwrap_or((t, ""));
        if whole.is_empty()
            || whole.len() + part.len() > 18
            || !(whole.to_owned() + part).bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        Some((
            sign * (whole.to_owned() + part).parse::<i128>().ok()?,
            10i128.pow(part.len() as u32),
        ))
    };
    match plain.split_once('/') {
        None => decimal(&plain),
        Some((a, b)) => {
            let ((a, p), (b, q)) = (decimal(a)?, decimal(b)?);
            (b != 0).then_some((a * q, p * b))
        }
    }
}

/// Compares a written answer with the expected number.
pub fn compare(expected: &str, given: &str) -> Outcome {
    // The unit may follow the number.
    let number: String = given
        .trim()
        .chars()
        .take_while(|c| c.is_ascii_digit() || " \u{a0}\u{202f},./-−".contains(*c))
        .collect();
    match (value(expected), value(number.trim().trim_end_matches(['.', ',']))) {
        (Some((a, b)), Some((c, d))) if a * d == c * b => Outcome::Same,
        _ => Outcome::Unsure,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_is_compared_by_its_value() {
        for (expected, given, same) in [
            ("60 000", "60000", true),
            ("60 000", "60 000 ariary", true),
            ("8", "8,0 m/s", true),
            ("5/6", "10/12", true),
            ("-3", "−3", true),
            ("0,75", "3/4", true),
            ("8", "9", false),
            ("8", "huit", false),
            ("8", "", false),
            ("8", "1/0", false),
        ] {
            assert_eq!(compare(expected, given) == Outcome::Same, same, "{expected} / {given}");
        }
    }

    #[test]
    fn what_can_be_marked_is_found() {
        let number = |s: &str| Check::Number { expected: s.into() };
        assert_eq!(
            of("Calcule.", Some("630 000 − 570 000 = 60 000 ariary."), false),
            number("60 000")
        );
        assert_eq!(
            of("Calcule.", Some("v = d / t = 400 / 50 = 8 m/s."), false),
            number("8")
        );
        assert_eq!(
            of("Calcule.", Some("2/6 + 3/6 = 5/6. Ils ont mangé 5/6."), false),
            number("5/6")
        );
        assert_eq!(
            of("Calcule.", Some("v = 8 m/s"), true),
            Check::Compare,
            "a doubtful formula marks nothing"
        );
        assert_eq!(of("Cite.", Some("Le cœur."), false), Check::Compare);
        assert_eq!(of("Calcule.", None, false), Check::Compare);
        for two in [
            "a) 2 × 3 = 6 b) 2 × 4 = 8",
            "P = 12 cm et A = 9 cm²",
            "P = 140π ≈ 440 m",
        ] {
            assert_eq!(of("Calcule.", Some(two), false), Check::Compare, "{two}");
        }
        let Check::Choice { options, correct } =
            of("Which one? (a) glass (b) copper (c) wood", Some("(b) copper."), false)
        else {
            panic!("a choice");
        };
        assert_eq!(
            (options, correct),
            (vec!["glass".into(), "copper".into(), "wood".into()], 1)
        );
        let parts = "Soit f. (a) Calculer f(1). (b) Montrer que f croît.";
        assert_eq!(of(parts, Some("(a) On a f(1) = 2."), false), Check::Compare);
        assert_eq!(of(parts, None, false), Check::Compare);
        assert_eq!(
            of("True or false: it is.", Some("True. One path."), false),
            Check::TrueFalse { truth: Some(true) }
        );
        assert_eq!(of("Vrai ou faux : oui.", None, false), Check::TrueFalse { truth: None });
    }
}
