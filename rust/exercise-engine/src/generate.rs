//! Builds every exercise the document can support.

use crate::audit::Auditor;
use crate::distinct::Pairs;
use crate::{identifier, Body, Exercise, Masked, Random, Term};
use divcore::knowledge::concept::key_of;
use divcore::{Document, KnowledgeBase, SentenceKind, Span};
use text_engine::{fold, tokenize, TokenKind};

/// How far a wrong answer is looked for, in definitions.
const NEIGHBOURS: usize = 20;

const DETERMINERS: &[&str] = &["le", "la", "les", "l'", "un", "une", "des", "du", "the", "a", "an"];
// A sentence that opens like this leans on the one before it.
const LEANING: &[&str] = &[
    "il",
    "elle",
    "ils",
    "elles",
    "ce",
    "c'",
    "cet",
    "cette",
    "ces",
    "cela",
    "ceci",
    "celui",
    "celle",
    "ceux",
    "son",
    "sa",
    "ses",
    "leur",
    "leurs",
    "donc",
    "mais",
    "car",
    "ainsi",
    "ensuite",
    "puis",
    "alors",
    "cependant",
    "toutefois",
    "pourtant",
    "or",
    "et",
    "ou",
    "aussi",
    "enfin",
    "it",
    "they",
    "this",
    "these",
    "that",
    "those",
    "he",
    "she",
    "its",
    "their",
    "so",
    "but",
    "and",
    "then",
    "however",
    "therefore",
    "thus",
    "also",
    "finally",
];
const LEANING_PAIRS: &[&str] = &[
    "en effet",
    "en revanche",
    "en outre",
    "de plus",
    "par exemple",
    "par contre",
    "d' abord",
    "for example",
    "in addition",
];
// Refers to something outside the sentence, or says that something is wrong.
const UNSAFE: &[&str] = &[
    "ci-dessus",
    "ci-dessous",
    "ci-contre",
    "precedent",
    "precedente",
    "suivant",
    "suivante",
    "suivants",
    "suivantes",
    "figure",
    "schema",
    "tableau",
    "page",
    "exercice",
    "probleme",
    "question",
    "faux",
    "fausse",
    "erreur",
    "incorrect",
    "above",
    "below",
    "following",
    "previous",
    "table",
    "exercise",
    "problem",
    "false",
    "wrong",
    "mistake",
];

/// Whether a sentence can be understood alone, which a question requires.
pub fn is_self_contained(text: &str) -> bool {
    let tokens = tokenize(text);
    let words: Vec<&str> = tokens
        .iter()
        .filter(|t| t.kind == TokenKind::Word)
        .map(|t| t.folded.as_str())
        .collect();
    let Some(first) = words.first() else { return false };
    let opening = words.iter().take(2).copied().collect::<Vec<_>>().join(" ");
    let count = |c: char| text.matches(c).count();
    (5..=40).contains(&words.len())
        && text.starts_with(char::is_uppercase)
        && text.ends_with('.')
        && !text.contains(['?', '\t', '_', '…'])
        && count('(') == count(')')
        && count('«') == count('»')
        && !LEANING.contains(first)
        && !LEANING_PAIRS.contains(&opening.as_str())
        && !words.iter().any(|w| UNSAFE.contains(w))
}

/// Definition that can support a question.
struct Lead {
    concept: usize,
    term: Term,
    /// Definition without its term nor the determiner in front, which would give
    /// away the gender.
    clue: Masked,
    section: usize,
}

fn is_plural(label: &str) -> bool {
    fold(label).ends_with(['s', 'x']) && !fold(label).ends_with("ss") && !fold(label).ends_with("us")
}

/// Written form without the capital a word takes at the start of a sentence.
fn label(kb: &KnowledgeBase, concept: usize, written: &str) -> String {
    let usual = &kb.concepts()[concept].label;
    if fold(usual) == fold(written) {
        usual.clone()
    } else {
        written.to_string()
    }
}

fn cut(text: &str, hidden: Span, sentence: usize) -> Option<Masked> {
    Some(Masked {
        sentence,
        before: text.get(..hidden.start)?.to_string(),
        hidden: hidden.slice(text)?.to_string(),
        after: text.get(hidden.end..)?.to_string(),
    })
}

fn leads(kb: &KnowledgeBase) -> Vec<Lead> {
    let mut out: Vec<Lead> = Vec::new();
    for (concept, c) in kb.concepts().iter().enumerate() {
        for d in &c.definitions {
            let definition = &kb.definitions()[*d];
            let s = definition.sentence;
            let sentence = &kb.sentences()[s];
            let text = &sentence.text;
            // The classifier must agree: two independent signs are better than one.
            if sentence.kind != SentenceKind::Definition || sentence.doubtful || !is_self_contained(text) {
                continue;
            }
            let Some(start) = text.find(&definition.term) else {
                continue;
            };
            let term = Span::new(start, start + definition.term.len());
            // The term, or a word of it, must not appear again in its definition.
            let rest = format!("{} {}", &text[..term.start], &text[term.end..]);
            let stems = key_of(&rest, kb.language());
            if stems.len() < 3 || c.key.iter().any(|w| stems.contains(w)) || c.key.len() > 4 {
                continue;
            }
            let opening = tokenize(text)
                .into_iter()
                .take_while(|t| t.span.end <= term.start)
                .last();
            let from = opening
                .filter(|t| DETERMINERS.contains(&t.folded.as_str()))
                .map_or(term.start, |t| t.span.start);
            let Some(clue) = cut(text, Span::new(from, term.end), s) else {
                continue;
            };
            let term = Term {
                label: label(kb, concept, &definition.term),
                concept,
                definition: Some(s),
            };
            out.push(Lead {
                concept,
                term,
                clue,
                section: sentence.section,
            });
            break;
        }
    }
    out.sort_by_key(|l| l.clue.sentence);
    out
}

/// All the exercises the document supports, for a given seed. Every one of them
/// has passed [`audit`]. The second value counts those that did not.
pub fn pool(document: &Document, kb: &KnowledgeBase, seed: u64) -> (Vec<Exercise>, usize) {
    let pairs = Pairs::new(kb);
    let leads = leads(kb);
    let mut random = Random(seed);
    let mut out = Vec::new();

    // Wrong answers for each lead: the notions the document keeps clearly apart.
    let rivals: Vec<Vec<usize>> = leads
        .iter()
        .enumerate()
        .map(|(i, a)| {
            let apart = |b: &&Lead| {
                pairs.unrelated(a.concept, b.concept)
                    && !pairs.could_complete(a.clue.sentence, a.concept, b.concept)
                    && !pairs.could_complete(b.clue.sentence, b.concept, a.concept)
            };
            // Leads follow the document, so neighbours in the list are neighbours in the
            // course. Looking further away would cost time for easier wrong answers.
            let near = i.saturating_sub(NEIGHBOURS)..(i + NEIGHBOURS + 1).min(leads.len());
            let mut found: Vec<usize> = near.filter(|b| apart(&&leads[*b])).collect();
            // Notions of the same part of the course make the learner think more.
            random.shuffle(&mut found);
            found.sort_by_key(|b| leads[*b].section.abs_diff(a.section));
            found
        })
        .collect();

    for (i, lead) in leads.iter().enumerate() {
        out.extend(definition_choice(lead, &leads, &rivals[i], &mut random));
        out.extend(true_or_false(lead, &leads, &rivals[i], &mut random));
        // Without a list to choose from, a definition that also fits another notion
        // would refuse a right answer.
        let near = i.saturating_sub(NEIGHBOURS)..(i + NEIGHBOURS + 1).min(leads.len());
        if near
            .into_iter()
            .all(|b| b == i || !pairs.could_complete(lead.clue.sentence, lead.concept, leads[b].concept))
        {
            out.push(recall(lead));
        }
    }
    out.extend(matching(&leads, &rivals, &mut random));
    let blanks = blanks(kb);
    out.extend(sentence_choice(kb, &blanks, &pairs, &mut random));
    out.extend(fill_blanks(kb, &blanks, &pairs, &mut random));

    let before = out.len();
    let auditor = Auditor::new(kb, document);
    out.retain(|e| auditor.check(e).is_ok());
    let refused = before - out.len();
    (out, refused)
}

fn definition_choice(lead: &Lead, leads: &[Lead], rivals: &[usize], random: &mut Random) -> Option<Exercise> {
    // "____ sont…" would point at the only plural of the list.
    let alike = |r: &&usize| is_plural(&leads[**r].term.label) == is_plural(&lead.term.label);
    let rivals: Vec<usize> = rivals.iter().filter(alike).copied().collect();
    if rivals.len() < 2 {
        return None;
    }
    let near = rivals
        .iter()
        .take(3)
        .filter(|r| leads[**r].section == lead.section)
        .count();
    let options: Vec<Term> = rivals.iter().take(3).map(|r| leads[*r].term.clone()).collect();
    Some(choice(
        lead.clue.clone(),
        lead.term.clone(),
        options,
        if near >= 2 { 2 } else { 1 },
        random,
    ))
}

fn choice(clue: Masked, answer: Term, mut options: Vec<Term>, difficulty: u8, random: &mut Random) -> Exercise {
    let concepts = vec![answer.concept];
    let id = identifier(&["choice", &clue.before, &clue.hidden, &clue.after]);
    let correct = random.below(options.len() + 1);
    options.insert(correct, answer);
    Exercise {
        id,
        concepts,
        difficulty,
        body: Body::Choice { clue, options, correct },
    }
}

fn true_or_false(lead: &Lead, leads: &[Lead], rivals: &[usize], random: &mut Random) -> Option<Exercise> {
    let truth = random.below(2) == 0;
    // Without a clearly wrong term, only the true version can be asked, and a
    // question that is always true teaches nothing.
    let rival = rivals.first()?;
    let proposed = if truth {
        lead.term.clone()
    } else {
        leads[*rival].term.clone()
    };
    Some(Exercise {
        id: identifier(&["true-false", &lead.clue.after, &proposed.label]),
        concepts: vec![lead.concept],
        difficulty: 1,
        body: Body::TrueFalse {
            clue: lead.clue.clone(),
            proposed,
            answer: lead.term.clone(),
        },
    })
}

fn recall(lead: &Lead) -> Exercise {
    Exercise {
        id: identifier(&["recall", &lead.clue.before, &lead.clue.hidden, &lead.clue.after]),
        concepts: vec![lead.concept],
        difficulty: 4,
        body: Body::Recall {
            clue: lead.clue.clone(),
            answer: lead.term.clone(),
        },
    }
}

fn matching(leads: &[Lead], rivals: &[Vec<usize>], random: &mut Random) -> Vec<Exercise> {
    let mut out = Vec::new();
    let mut used = vec![false; leads.len()];
    for i in 0..leads.len() {
        if used[i] {
            continue;
        }
        let mut group = vec![i];
        for b in &rivals[i] {
            if group.len() < 4 && !used[*b] && group.iter().all(|g| rivals[*g].contains(b)) {
                group.push(*b);
            }
        }
        if group.len() < 3 {
            continue;
        }
        group.iter().for_each(|g| used[*g] = true);
        let mut order: Vec<usize> = (0..group.len()).collect();
        random.shuffle(&mut order);
        // Definitions that already stand in front of their term would give the answer away.
        if order.iter().enumerate().all(|(k, o)| k == *o) {
            order.rotate_left(1);
        }
        let clues: Vec<Masked> = order.iter().map(|k| leads[group[*k]].clue.clone()).collect();
        let answers = (0..group.len())
            .map(|t| order.iter().position(|o| *o == t).unwrap_or(0))
            .collect();
        let terms: Vec<Term> = group.iter().map(|g| leads[*g].term.clone()).collect();
        let labels: Vec<&str> = terms.iter().map(|t| t.label.as_str()).collect();
        out.push(Exercise {
            id: identifier(&[&["matching"], labels.as_slice()].concat()),
            concepts: group.iter().map(|g| leads[*g].concept).collect(),
            difficulty: 1,
            body: Body::Matching { terms, clues, answers },
        });
    }
    out
}

/// Defined notion hidden inside a sentence that is not its definition, or the
/// definition itself.
struct Blank {
    concept: usize,
    clue: Masked,
    section: usize,
    is_definition: bool,
}

fn blanks(kb: &KnowledgeBase) -> Vec<Blank> {
    let mut out: Vec<Blank> = Vec::new();
    for (concept, c) in kb
        .concepts()
        .iter()
        .enumerate()
        .filter(|(_, c)| !c.definitions.is_empty())
    {
        for (s, _) in &c.mentions {
            let sentence = &kb.sentences()[*s];
            let is_definition = c.definitions.iter().any(|d| kb.definitions()[*d].sentence == *s);
            // "The ____ of an object has a direction" fits several notions, and the
            // document cannot tell. Only two kinds of sentence say something that
            // belongs to one notion: a definition, and a relation found by DivCore.
            let related = kb
                .relations()
                .iter()
                .any(|r| r.sentence == *s && (r.from == concept || r.to == concept));
            let usable = sentence.kind == SentenceKind::Definition || related;
            if !usable || sentence.doubtful || !is_self_contained(&sentence.text) {
                continue;
            }
            let once = c.mentions.iter().filter(|m| m.0 == *s).count() == 1;
            let context = kb.stems(*s).iter().filter(|w| !c.key.contains(w)).count();
            let shown = kb.stems(*s).iter().filter(|w| c.key.contains(w)).count() > c.key.len();
            let Some(clue) = locate(kb, *s, concept).filter(|_| once && context >= 3 && !shown) else {
                continue;
            };
            out.push(Blank {
                concept,
                clue,
                section: sentence.section,
                is_definition,
            });
        }
    }
    out.sort_by_key(|b| b.clue.sentence);
    out
}

/// Range of the words of a concept in the readable sentence.
fn locate(kb: &KnowledgeBase, s: usize, concept: usize) -> Option<Masked> {
    let text = &kb.sentences()[s].text;
    let key = &kb.concepts()[concept].key;
    let tokens = tokenize(text);
    // Shortest run of tokens with exactly the stems of the concept.
    for from in 0..tokens.len() {
        for to in from..(from + 2 * key.len() + 1).min(tokens.len()) {
            let span = Span::new(tokens[from].span.start, tokens[to].span.end);
            let run = &text[span.start..span.end];
            // The gap starts and ends on a word of the notion: "altitude", not "avec l'altitude".
            let edge = |t: &text_engine::Token| !key_of(&t.folded, kb.language()).is_empty();
            if edge(&tokens[from]) && edge(&tokens[to]) && key_of(run, kb.language()) == *key {
                return cut(text, span, s);
            }
        }
    }
    None
}

fn term(kb: &KnowledgeBase, concept: usize, label: &str) -> Term {
    let c = &kb.concepts()[concept];
    Term {
        label: label.to_string(),
        concept,
        definition: c.definitions.first().map(|d| kb.definitions()[*d].sentence),
    }
}

/// Defined notions that can stand as wrong answers for a blank.
fn outsiders(kb: &KnowledgeBase, blank: &Blank, pairs: &Pairs) -> Vec<usize> {
    (0..kb.concepts().len())
        .filter(|c| !kb.concepts()[*c].definitions.is_empty())
        .filter(|c| pairs.unrelated(blank.concept, *c) && !pairs.could_complete(blank.clue.sentence, blank.concept, *c))
        .filter(|c| is_plural(&kb.concepts()[*c].label) == is_plural(&blank.clue.hidden))
        .collect()
}

fn sentence_choice(kb: &KnowledgeBase, blanks: &[Blank], pairs: &Pairs, random: &mut Random) -> Vec<Exercise> {
    let mut out = Vec::new();
    for blank in blanks.iter().filter(|b| !b.is_definition) {
        let others = outsiders(kb, blank, pairs);
        if others.len() < 3 {
            continue;
        }
        let shift = random.below(others.len() - 2);
        let options = others[shift..shift + 3]
            .iter()
            .map(|c| term(kb, *c, &kb.concepts()[*c].label))
            .collect();
        let answer = term(kb, blank.concept, &label(kb, blank.concept, &blank.clue.hidden));
        out.push(choice(blank.clue.clone(), answer, options, 2, random));
    }
    out
}

fn fill_blanks(kb: &KnowledgeBase, blanks: &[Blank], pairs: &Pairs, random: &mut Random) -> Vec<Exercise> {
    let clear = |a: &Blank, b: &Blank| {
        a.clue.sentence != b.clue.sentence
            && is_plural(&a.clue.hidden) == is_plural(&b.clue.hidden)
            && pairs.unrelated(a.concept, b.concept)
            && !pairs.could_complete(a.clue.sentence, a.concept, b.concept)
            && !pairs.could_complete(b.clue.sentence, b.concept, a.concept)
    };
    let mut out = Vec::new();
    let mut used = vec![false; blanks.len()];
    for i in 0..blanks.len() {
        if used[i] {
            continue;
        }
        let mut group = vec![i];
        for j in i + 1..blanks.len() {
            let near = blanks[j].section.abs_diff(blanks[i].section) <= 1;
            if group.len() < 4 && near && !used[j] && group.iter().all(|g| clear(&blanks[*g], &blanks[j])) {
                group.push(j);
            }
        }
        if group.len() < 3 {
            continue;
        }
        group.iter().for_each(|g| used[*g] = true);
        let extra: Vec<usize> = outsiders(kb, &blanks[i], pairs)
            .into_iter()
            .filter(|c| {
                group.iter().all(|g| {
                    let b = &blanks[*g];
                    pairs.unrelated(b.concept, *c) && !pairs.could_complete(b.clue.sentence, b.concept, *c)
                })
            })
            .take(2)
            .collect();
        let words: Vec<String> = group
            .iter()
            .map(|g| label(kb, blanks[*g].concept, &blanks[*g].clue.hidden))
            .chain(extra.iter().map(|c| kb.concepts()[*c].label.clone()))
            .collect();
        let mut order: Vec<usize> = (0..words.len()).collect();
        random.shuffle(&mut order);
        let clues: Vec<Masked> = group.iter().map(|g| blanks[*g].clue.clone()).collect();
        let parts: Vec<&str> = clues
            .iter()
            .flat_map(|c| [c.before.as_str(), c.after.as_str()])
            .collect();
        out.push(Exercise {
            id: identifier(&[&["blanks"], parts.as_slice()].concat()),
            concepts: group.iter().map(|g| blanks[*g].concept).collect(),
            difficulty: 3,
            body: Body::FillBlanks {
                answers: (0..group.len())
                    .map(|w| order.iter().position(|o| *o == w).unwrap_or(0))
                    .collect(),
                bank: order.iter().map(|w| words[*w].clone()).collect(),
                clues,
            },
        });
    }
    out
}
