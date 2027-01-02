//! Calculations of an exercise: the same shape with other numbers, and a solution
//! worked out by DivNova, whether the document gives one or not.

use crate::number::{read, Written};
use crate::variant::{close_to, replace, Draw, Variant};
use crate::Found;
use math_engine::{second_reading, show, Calculation, Ratio};
use text_engine::Language;

const TRIES: u32 = 5_000;
/// An instruction longer than that is a text, which may say something about the numbers.
const LONGEST_INSTRUCTION: usize = 400;

/// Language of an instruction that asks to calculate, and nothing else.
fn asks(instruction: &str) -> Option<Language> {
    let words: Vec<String> = instruction
        .split(|c: char| !c.is_alphabetic())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    let any = |list: &[&str]| words.iter().any(|w| list.contains(&w.as_str()));
    // The sign only, an estimate, a given method: another skill than the result.
    let other = [
        "sans",
        "signe",
        "without",
        "sign",
        "estimate",
        "estimer",
        "ordre",
        "astucieusement",
        "mentalement",
        "distributivité",
        "base",
        "binaire",
        "binary",
        "modulo",
        "compléter",
        "complète",
        "complete",
        "trouver",
        "comparer",
        "compare",
        "vrai",
        "matrice",
        "matrix",
        "inverse",
        "déterminant",
        "determinant",
        "moyenne",
        "mean",
        "average",
        "médiane",
        "median",
        "true",
    ];
    if any(&other) {
        return None;
    }
    if any(&["calcule", "calculer", "calculez", "effectue", "effectuer", "effectuez"]) {
        Some(Language::French)
    } else if any(&["calculate", "compute", "evaluate"]) || instruction.to_lowercase().contains("work out") {
        Some(Language::English)
    } else {
        None
    }
}

/// "a) ", "1. " or "A = " at the start of a text: how long it is.
fn label(text: &str, line_start: bool) -> usize {
    let mut at = text.len() - text.trim_start().len();
    let mut chars = text[at..].chars();
    let (first, second) = (chars.next(), chars.next());
    if let (Some(c), Some(')' | '.')) = (first, second) {
        if c.is_alphabetic() || (line_start && c.is_ascii_digit()) {
            at += c.len_utf8() + 1;
        }
    }
    // The name of the expression, often a slanted letter.
    let rest = text[at..].trim_start();
    let gap = text[at..].len() - rest.len();
    let mut chars = rest.chars();
    if let Some(c) = chars.next().filter(|c| c.is_alphabetic()) {
        let after = chars.as_str().trim_start();
        if after.starts_with('=') {
            return at + gap + (rest.len() - after.len()) + 1 - usize::from(c == '=');
        }
    }
    at
}

/// Whether nothing of the exercise follows a calculation: dots to fill, points, an end.
fn is_end(text: &str) -> bool {
    let text = text.trim_start();
    let text = text.strip_prefix('=').unwrap_or(text);
    let text = text.trim_start_matches(|c: char| c.is_whitespace() || ".…_;,?".contains(c));
    let word = text.trim_start_matches(|c: char| c.is_ascii_digit() || ",. ".contains(c));
    text.is_empty() || (word.len() < text.len() && ["pt", "point", "mark"].iter().any(|p| word.starts_with(p)))
}

/// Whether a line holds an operation between numbers.
fn is_work(line: &str) -> bool {
    let chars: Vec<char> = line.chars().filter(|c| !c.is_whitespace()).collect();
    let number = |c: char| c.is_ascii_digit() || "²³⁴⁵)".contains(c);
    chars
        .windows(3)
        .any(|w| number(w[0]) && "+×÷−*".contains(w[1]) && (w[2].is_ascii_digit() || "(−".contains(w[2])))
}

/// "0 −2 −9" is a row of numbers, not a calculation.
fn is_list(text: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    let row =
        |w: &[char]| w[0].is_ascii_digit() && w[1].is_whitespace() && "−-–".contains(w[2]) && w[3].is_ascii_digit();
    chars.windows(4).any(row)
}

/// Calculations asked for, as places in the statement, with the instruction before them.
fn items(statement: &str) -> Option<(Language, &str, Vec<&str>)> {
    let mut items = Vec::new();
    let mut before = None;
    let mut at = 0;
    for line in statement.split_inclusive('\n') {
        // A line may hold "a) …   c) …".
        let mut starts = vec![0];
        let chars: Vec<(usize, char)> = line.char_indices().collect();
        for w in chars.windows(3) {
            if w[0].1.is_whitespace() && w[1].1.is_alphabetic() && w[2].1 == ')' {
                starts.push(w[1].0);
            }
        }
        starts.push(line.len());
        for w in starts.windows(2) {
            let piece = &line[w[0]..w[1]];
            let skip = label(piece, w[0] == 0);
            let body = &piece[skip..];
            // "Calculer : 7 + 3 × 5" on a single line.
            let (skip, body) = match piece.find(" : ").filter(|i| skip == 0 && asks(&piece[..*i]).is_some()) {
                Some(i) => (i + 3, &piece[i + 3..]),
                None => (skip, body),
            };
            let lead = body.len() - body.trim_start().len();
            if let Some((_, end)) =
                Calculation::read(body).filter(|(_, end)| !is_list(&body[lead..*end]) && is_end(&body[*end..]))
            {
                items.push(&body[lead..end]);
                let named = at
                    + w[0]
                    + if skip > 3 && piece[..skip].contains(" : ") {
                        skip
                    } else {
                        0
                    };
                before.get_or_insert(named);
            }
        }
        at += line.len();
    }
    // Calculations that were not read stay out of the instruction.
    let length: usize = statement[..before?]
        .split_inclusive('\n')
        .take_while(|line| label(line, true) == 0 && !is_work(line))
        .map(str::len)
        .sum();
    let instruction = statement[..length].trim();
    // "Let A = 3": the calculation is only a part of what is asked.
    let alone = instruction.len() <= LONGEST_INSTRUCTION && !instruction.contains('=');
    let language = asks(instruction).filter(|_| alone)?;
    Some((language, instruction, items))
}

/// Calculations an exercise asks for, with their results, to compare with a solution
/// written by a teacher.
pub fn calculations(exercise: &Found) -> Vec<(String, String)> {
    let Some((language, _, items)) = items(&exercise.statement.text) else {
        return Vec::new();
    };
    let result = |t: &str| Some((t.to_owned(), show(Calculation::read(t)?.0.value()?, language)));
    items.into_iter().filter_map(result).collect()
}

/// What the results of a calculation look like: what was whole or positive stays so.
fn alike(old: &[Ratio], new: &[Ratio]) -> bool {
    let sign = |v: &Ratio| v.numerator().signum();
    let positive = old.iter().all(|v| sign(v) >= 0);
    let digits = |v: &Ratio| v.decimals();
    old.iter().zip(new).all(|(o, n)| {
        let fits = match (digits(o), digits(n)) {
            (Some(o), Some(n)) => n <= o.max(usize::from(o > 0)),
            (None, _) => true,
            (Some(_), None) => false,
        };
        fits && (!positive || sign(n) >= 0) && (o.is_zero() || !n.is_zero())
    })
}

/// One of the calculations of an exercise, with other numbers.
pub(crate) fn variant(exercise: &Found, seed: u64) -> Option<Variant> {
    let (language, instruction, items) = items(&exercise.statement.text)?;
    let mut draw = Draw(seed);
    let item = items[draw.below(items.len() as u64) as usize];
    let numbers = read(item)?;
    let old = Calculation::read(item)?.0.results()?;
    for _ in 0..TRIES {
        let new: Vec<Ratio> = numbers.iter().map(|n| vary(n, &mut draw)).collect::<Option<_>>()?;
        let text = replace(item, &numbers, &new)?;
        let (calculation, end) = Calculation::read(&text)?;
        let fits = end == text.len() && text != item && calculation.results().is_some_and(|new| alike(&old, &new));
        if !fits {
            continue;
        }
        let steps = calculation.steps(language);
        let answer = show(calculation.value()?, language);
        let v = Variant {
            id: format!("{}:{seed}", exercise.id),
            original: exercise.id.clone(),
            context: String::new(),
            statement: format!("{instruction}\n{text}"),
            solution: steps
                .iter()
                .map(|s| format!("{}\n{}", s.rule, s.work))
                .collect::<Vec<_>>()
                .join("\n"),
            mistakes: calculation
                .mistakes(language)
                .into_iter()
                .map(|m| (show(m.value, language), m.why))
                .collect(),
            answer,
        };
        if audit(&v).is_ok() {
            return Some(v);
        }
    }
    None
}

fn vary(n: &Written, draw: &mut Draw) -> Option<Ratio> {
    // 0 and 1 are often what the calculation is about.
    if n.value <= Ratio::ONE && n.value.is_whole() {
        return Some(n.value);
    }
    close_to(n, draw)
}

/// Reads the calculation and its solution again, from the text, with another evaluator.
pub(crate) fn audit(v: &Variant) -> Result<(), &'static str> {
    let asked = v
        .statement
        .lines()
        .last()
        .and_then(second_reading)
        .ok_or("the calculation cannot be read")?;
    let answer = second_reading(&v.answer).ok_or("the answer cannot be read")?;
    if asked != answer {
        return Err("the answer is wrong");
    }
    let mut lines = 0;
    for line in v.solution.lines().skip(1).step_by(2) {
        lines += 1;
        if !line.split(" = ").all(|side| second_reading(side) == Some(answer)) {
            return Err("a line of the solution is wrong");
        }
    }
    if v.mistakes.iter().any(|(m, _)| second_reading(m) == Some(answer)) {
        return Err("a mistake gives the right answer");
    }
    (lines > 0).then_some(()).ok_or("no solution")
}
