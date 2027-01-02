//! The same exercise with other numbers.
//!
//! The solution of the document says how the answer is calculated. When every step of
//! it can be read, checked and traced back to the numbers of the statement, the same
//! steps are done again with other numbers. Nothing else is accepted: an exercise that
//! cannot be worked out again exactly has no variant.
//!
//! Every variant is then read again from its text alone, and worked out by another
//! evaluator ([`audit`]). One difference, and it is thrown away.

use crate::number::{read, write, Written};
use crate::Found;
use math_engine::Ratio;

/// An exercise of the document with other numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variant {
    /// Name of the original, then of the draw.
    pub id: String,
    /// Exercise it comes from: same skill, same page.
    pub original: String,
    /// Situation.
    pub context: String,
    /// What is asked.
    pub statement: String,
    /// The steps of the document, done again.
    pub solution: String,
    /// The result, as written in the solution.
    pub answer: String,
    /// Results of the usual mistakes, and why each one is wrong.
    pub mistakes: Vec<(String, String)>,
}

const TRIES: u64 = 400;
/// Years are facts: another one would make the text false.
const YEARS: std::ops::RangeInclusive<i128> = 1000..=2100;

/// Part of a calculation.
#[derive(Debug, Clone, PartialEq)]
enum Token {
    /// Position in the numbers of the solution.
    Number(usize),
    Sign(char),
}

/// "a op b = c", every number being one of the solution.
struct Step {
    work: Vec<Token>,
    result: usize,
}

/// Where a number of the solution comes from.
#[derive(Clone, Copy, PartialEq)]
enum Origin {
    /// Number of the statement or of its situation.
    Given(usize),
    /// Result of a step.
    Found(usize),
}

/// Calculations of a solution, cut at the equal signs: "v = d / t = 400 / 50 = 8 m/s".
fn steps(text: &str, numbers: &[Written]) -> Option<Vec<Step>> {
    let mut steps = Vec::new();
    // Sentences are apart; an equality never goes over the end of one.
    let mut sides: Vec<(Option<Vec<Token>>, usize)> = Vec::new();
    let mut at = 0;
    let mut side: Option<Vec<Token>> = Some(Vec::new());
    let mut read = 0;
    let close = |sides: &mut Vec<(Option<Vec<Token>>, usize)>, steps: &mut Vec<Step>| {
        for pair in sides.windows(2) {
            if let [(Some(work), _), (Some(result), _)] = pair {
                if let ([Token::Number(r)], true) = (&result[..], work.len() > 1) {
                    steps.push(Step {
                        work: work.clone(),
                        result: *r,
                    });
                } else if work.len() > 1 && result.len() > 1 {
                    // "2 × 3 + 1 = 6 + 1": an intermediate line, not handled yet.
                    return None;
                }
            }
        }
        sides.clear();
        Some(())
    };
    while at < text.len() {
        if let Some(n) = numbers.get(read).filter(|n| n.start == at) {
            if let Some(s) = &mut side {
                s.push(Token::Number(read));
            }
            at = n.end;
            read += 1;
            continue;
        }
        let c = text[at..].chars().next()?;
        let rest = &text[at + c.len_utf8()..];
        match c {
            '=' => sides.push((side.replace(Vec::new()), at)),
            '+' | '-' | '−' | '–' | '×' | '*' | '÷' | '/' | ':' | '(' | ')' | '·' => {
                // ": " after a word introduces something; it divides only between numbers.
                let sign = match c {
                    '−' | '–' => '-',
                    '*' | '·' => '×',
                    '÷' | ':' => '/',
                    c => c,
                };
                if let Some(s) = side.as_mut().filter(|s| !(c == ':' && s.is_empty())) {
                    s.push(Token::Sign(sign));
                }
            }
            '≈' | '<' | '>' | '≤' | '≥' | '√' | '²' | '³' | '^' | '%' => return None,
            c if c.is_whitespace() && c != '\n' => {}
            _ => {
                // A word ends a calculation: what was read before it is complete.
                let ended = ".;,\n".contains(c);
                let complete = side.as_ref().is_some_and(|s| matches!(s[..], [Token::Number(_)])) && !sides.is_empty();
                if complete || (ended && !sides.is_empty()) {
                    sides.push((side.take(), at));
                    close(&mut sides, &mut steps)?;
                }
                sides.clear();
                side = if c == '\n' || (c == '.' && !rest.starts_with(|n: char| n.is_ascii_digit())) {
                    Some(Vec::new())
                } else if c.is_alphabetic() {
                    // The side holds letters: "v", "d / t".
                    let word = text[at..]
                        .chars()
                        .take_while(|c| c.is_alphanumeric() || "'’".contains(*c))
                        .map(char::len_utf8)
                        .sum::<usize>();
                    while numbers.get(read).is_some_and(|n| n.start < at + word) {
                        read += 1;
                    }
                    at += word;
                    Some(Vec::new())
                } else {
                    Some(Vec::new())
                };
                if c.is_alphabetic() {
                    continue;
                }
            }
        }
        at += c.len_utf8();
    }
    sides.push((side, text.len()));
    close(&mut sides, &mut steps)?;
    (!steps.is_empty()).then_some(steps)
}

/// Value of a calculation, by precedence climbing.
fn work_out(tokens: &[Token], value: &dyn Fn(usize) -> Option<Ratio>) -> Option<Ratio> {
    fn level(tokens: &[Token], at: &mut usize, least: u8, value: &dyn Fn(usize) -> Option<Ratio>) -> Option<Ratio> {
        let mut left = match tokens.get(*at)? {
            Token::Number(i) => {
                *at += 1;
                value(*i)?
            }
            Token::Sign('(') => {
                *at += 1;
                let inside = level(tokens, at, 0, value)?;
                if tokens.get(*at) != Some(&Token::Sign(')')) {
                    return None;
                }
                *at += 1;
                inside
            }
            Token::Sign(_) => return None,
        };
        while let Some(Token::Sign(sign)) = tokens.get(*at) {
            let rank = match sign {
                '+' | '-' => 1,
                '×' | '/' => 2,
                _ => break,
            };
            if rank < least.max(1) {
                break;
            }
            *at += 1;
            let right = level(tokens, at, rank + 1, value)?;
            left = match sign {
                '+' => left + right,
                '-' => left - right,
                '×' => left * right,
                _ => left.over(right)?,
            };
        }
        Some(left)
    }
    let mut at = 0;
    let all = level(tokens, &mut at, 0, value)?;
    (at == tokens.len()).then_some(all)
}

/// The same value by another way: signs are put after their numbers, then a stack.
fn work_out_again(tokens: &[Token], value: &dyn Fn(usize) -> Option<Ratio>) -> Option<Ratio> {
    let rank = |c: char| if "+-".contains(c) { 1 } else { 2 };
    let mut waiting: Vec<char> = Vec::new();
    let mut stack: Vec<Ratio> = Vec::new();
    let apply = |stack: &mut Vec<Ratio>, sign: char| -> Option<()> {
        let (b, a) = (stack.pop()?, stack.pop()?);
        stack.push(match sign {
            '+' => b + a,
            '-' => a + (Ratio::ZERO - b),
            '×' => b * a,
            '/' => a * b.inverse()?,
            _ => return None,
        });
        Some(())
    };
    for t in tokens {
        match t {
            Token::Number(i) => stack.push(value(*i)?),
            Token::Sign('(') => waiting.push('('),
            Token::Sign(')') => loop {
                match waiting.pop()? {
                    '(' => break,
                    sign => apply(&mut stack, sign)?,
                }
            },
            Token::Sign(sign) => {
                while waiting.last().is_some_and(|w| *w != '(' && rank(*w) >= rank(*sign)) {
                    apply(&mut stack, waiting.pop()?)?;
                }
                waiting.push(*sign);
            }
        }
    }
    while let Some(sign) = waiting.pop() {
        apply(&mut stack, sign)?;
    }
    (stack.len() == 1).then(|| stack[0])
}

/// What must be known to do an exercise again with other numbers.
struct Plan {
    /// Situation, a line break, then the question: numbers are read in both at once.
    asked: String,
    cut: usize,
    given: Vec<Written>,
    solution: String,
    found: Vec<Written>,
    steps: Vec<Step>,
    /// One for each number of the solution.
    origins: Vec<Origin>,
    /// Numbers of the statement the solution uses.
    used: Vec<usize>,
}

/// "12 sacs" twice in a text is one quantity, which changes everywhere at once.
fn same_thing(a: &Written, b: &Written) -> bool {
    a.value == b.value && a.unit == b.unit && !a.unit.is_empty()
}

/// Reads the exercise, checks the document's own calculation, and traces every number.
fn plan(context: &str, statement: &str, solution: &str) -> Option<Plan> {
    let asked = format!("{context}\n{statement}");
    let (given, found) = (read(&asked)?, read(solution)?);
    let steps = steps(solution, &found)?;
    let value = |i: usize| found.get(i).map(|n| n.value);
    // A wrong solution must not be imitated.
    if !steps.iter().all(|s| work_out(&s.work, &value) == value(s.result)) {
        return None;
    }
    let mut origins = Vec::new();
    for (i, n) in found.iter().enumerate() {
        // Result of this step, or of a step before it.
        let own = steps.iter().position(|s| s.result == i);
        let earlier = || {
            let before = |s: &&Step| s.result < i && found[s.result].value == n.value;
            steps.iter().filter(before).count().eq(&1).then(|| {
                steps
                    .iter()
                    .position(|s| s.result < i && found[s.result].value == n.value)
            })?
        };
        let same: Vec<usize> = (0..given.len())
            .filter(|g| given[*g].value == n.value && given[*g].style.over == n.style.over)
            .collect();
        origins.push(match (own, earlier(), &same[..]) {
            (Some(s), _, _) => Origin::Found(s),
            // The same value for two things, or also as a result: nobody can say which.
            (None, None, [one, rest @ ..]) if rest.iter().all(|o| same_thing(&given[*o], &given[*one])) => {
                Origin::Given(*one)
            }
            (None, Some(s), []) => Origin::Found(s),
            _ => return None,
        });
    }
    let mut used: Vec<usize> = origins
        .iter()
        .filter_map(|o| match o {
            Origin::Given(g) => Some(*g),
            Origin::Found(_) => None,
        })
        .collect();
    used.sort_unstable();
    used.dedup();
    let year = |g: &usize| {
        given[*g].unit.is_empty() && YEARS.contains(&given[*g].value.numerator()) && given[*g].style.thousands.is_none()
    };
    if used.is_empty() || used.iter().any(year) || used.iter().any(|g| given[*g].value.is_zero()) {
        return None;
    }
    Some(Plan {
        cut: context.len(),
        asked,
        given,
        solution: solution.to_owned(),
        found,
        steps,
        origins,
        used,
    })
}

pub(crate) struct Draw(pub u64);

impl Draw {
    pub(crate) fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31)) % n.max(1)
    }
}

/// A number of the same size and the same roundness: 45 000 gives 38 000, never 45 001.
pub(crate) fn close_to(n: &Written, draw: &mut Draw) -> Option<Ratio> {
    if let Some(over) = n.style.over {
        // Another numerator, on the same side of 1.
        let top = (n.value * Ratio::new(over, 1)?).numerator();
        let (low, high) = if top < over { (1, over - 1) } else { (over, 2 * over) };
        return Ratio::new(low + draw.below((high - low + 1).max(1) as u64) as i128, over);
    }
    let scale = 10i128.pow(n.style.decimals as u32);
    let whole = (n.value * Ratio::new(scale, 1)?).numerator();
    let mut round = 1;
    while whole % (round * 10) == 0 && whole / (round * 10) >= 1 {
        round *= 10;
    }
    let mut figures = whole / round;
    // One figure alone leaves too little choice: 400 may become 350.
    if figures < 10 && round >= 10 {
        round /= 10;
        figures *= 10;
    }
    let low = (figures * 3 / 5)
        .max(if whole / scale >= 2 { 2 * scale / round } else { 1 })
        .max(1);
    let high = (figures * 8 / 5).max(low + 3);
    Ratio::new((low + draw.below((high - low + 1) as u64) as i128) * round, scale)
}

/// Another draw of an exercise, or `None` when nothing can be worked out and checked.
///
/// The steps of the document come first. Otherwise, an exercise that only asks to
/// calculate is worked out by DivNova. A formula that may be misread only matters in the
/// first case: in the second one, everything shown is calculated again.
pub fn variant(exercise: &Found, seed: u64) -> Option<Variant> {
    let sure = Some(exercise).filter(|e| !e.doubtful);
    sure.and_then(|e| traced(e, seed))
        .or_else(|| crate::calculation::variant(exercise, seed))
}

/// The steps of the document's solution, done again.
fn traced(exercise: &Found, seed: u64) -> Option<Variant> {
    let solution = &exercise.solution.as_ref()?.text;
    let plan = plan(&exercise.context.text, &exercise.statement.text, solution)?;
    let mut draw = Draw(seed);
    for _ in 0..TRIES {
        let mut given: Vec<Ratio> = plan.given.iter().map(|n| n.value).collect();
        for g in &plan.used {
            let new = close_to(&plan.given[*g], &mut draw)?;
            for (i, n) in plan.given.iter().enumerate() {
                if i == *g || same_thing(n, &plan.given[*g]) {
                    given[i] = new;
                }
            }
        }
        if plan.used.iter().all(|g| given[*g] == plan.given[*g].value) {
            continue;
        }
        if let Some(v) = plan.write(&given, exercise, seed) {
            if audit(&v).is_ok() {
                return Some(v);
            }
        }
    }
    None
}

impl Plan {
    fn write(&self, given: &[Ratio], exercise: &Found, seed: u64) -> Option<Variant> {
        // Steps are done in the order of the solution.
        let mut results: Vec<Ratio> = Vec::new();
        for step in &self.steps {
            let value = |i: usize| match self.origins[i] {
                Origin::Given(g) => given.get(g).copied(),
                Origin::Found(s) => results.get(s).copied(),
            };
            results.push(work_out(&step.work, &value)?);
        }
        // What was larger stays larger: a discount below the price, a part below the whole.
        let old = |s: &Step| self.found[s.result].value;
        let unit = |s: &Step| self.found[s.result].unit.as_str();
        let pairs: Vec<(Ratio, Ratio, &str)> = self
            .given
            .iter()
            .zip(given)
            .map(|(o, n)| (o.value, *n, o.unit.as_str()))
            .chain(self.steps.iter().zip(&results).map(|(s, r)| (old(s), *r, unit(s))))
            .collect();
        for (i, a) in pairs.iter().enumerate() {
            for b in &pairs[i + 1..] {
                let order = |x: Ratio, y: Ratio| (x - y).numerator().signum();
                if a.2 == b.2 && order(a.0, b.0) != order(a.1, b.1) {
                    return None;
                }
            }
        }
        // Distinct numbers stay distinct, so that the new solution can be traced too.
        for (i, g) in self.used.iter().enumerate() {
            if self.used[i + 1..].iter().any(|o| given[*o] == given[*g]) {
                return None;
            }
        }
        let asked = replace(&self.asked, &self.given, given)?;
        let values: Vec<Ratio> = self
            .origins
            .iter()
            .map(|o| match o {
                Origin::Given(g) => given[*g],
                Origin::Found(s) => results[*s],
            })
            .collect();
        let solution = replace(&self.solution, &self.found, &values)?;
        // The line break between the situation and the question did not move.
        let lines = self.asked[..self.cut].matches('\n').count();
        let (at, _) = asked.match_indices('\n').nth(lines)?;
        let last = self.steps.last()?;
        Some(Variant {
            id: format!("{}:{seed}", exercise.id),
            original: exercise.id.clone(),
            context: asked[..at].to_owned(),
            statement: asked[at + 1..].to_owned(),
            solution,
            answer: write(*results.last()?, self.found[last.result].style)?,
            mistakes: Vec::new(),
        })
    }
}

pub(crate) fn replace(text: &str, places: &[Written], values: &[Ratio]) -> Option<String> {
    let mut out = String::new();
    let mut at = 0;
    for (place, value) in places.iter().zip(values) {
        out.push_str(&text[at..place.start]);
        out.push_str(&write(*value, place.style)?);
        at = place.end;
    }
    out.push_str(&text[at..]);
    Some(out)
}

/// Reads a variant again from its text alone, and does every calculation by another way.
pub fn audit(v: &Variant) -> Result<(), &'static str> {
    if crate::calculation::audit(v).is_ok() {
        return Ok(());
    }
    let again = plan(&v.context, &v.statement, &v.solution).ok_or("its numbers cannot be traced")?;
    let value = |i: usize| again.found.get(i).map(|n| n.value);
    for s in &again.steps {
        let result = work_out_again(&s.work, &value).ok_or("a step cannot be worked out")?;
        if Some(result) != value(s.result) {
            return Err("a step is wrong");
        }
        if result.numerator() <= 0 {
            return Err("a result has no meaning");
        }
    }
    let last = again.steps.last().ok_or("no step")?;
    let end = &again.found[last.result];
    (v.solution[end.start..end.end] == v.answer)
        .then_some(())
        .ok_or("the answer is not the one of the solution")
}
