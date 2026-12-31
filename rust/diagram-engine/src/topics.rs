use crate::model::{Attribute, Class, ClassDiagram, ClassKind, Operation, Relation, RelationKind, Visibility};
use text_engine::Language;

/// A ready-made subject. It is not taken from the learner's course, and the app says so.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Topic {
    /// Name, in the chosen language.
    pub name: String,
    /// Diagram, in the chosen language.
    pub diagram: ClassDiagram,
}

/// Every built-in subject. `None` would mean that `topics.txt` is damaged; a test forbids it.
pub fn topics(language: Language) -> Option<Vec<Topic>> {
    // "Livre|Book", or one word for both languages.
    let pick = |text: &str| -> String {
        let (french, english) = text.split_once('|').unwrap_or((text, text));
        match language {
            Language::French => french,
            Language::English => english,
        }
        .trim()
        .to_owned()
    };
    let mut out: Vec<Topic> = Vec::new();
    let mut keys: Vec<(String, String)> = Vec::new();
    for line in include_str!("topics.txt").lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (word, rest) = line.split_once(' ')?;
        if word == "topic" {
            keys.clear();
            out.push(Topic {
                name: pick(rest),
                diagram: ClassDiagram::default(),
            });
            continue;
        }
        let diagram = &mut out.last_mut()?.diagram;
        if word == "class" {
            let (head, members) = rest.split_once(" :")?;
            let (name, kind) = head.split_once(' ').unwrap_or((head, ""));
            let (attributes, operations) = members.split_once(';').unwrap_or((members, ""));
            let items = |text: &str| -> Vec<String> {
                text.split(',')
                    .map(str::trim)
                    .filter(|t| !t.is_empty())
                    .map(str::to_owned)
                    .collect()
            };
            keys.push((name.split('|').next()?.to_owned(), pick(name)));
            diagram.classes.push(Class {
                name: pick(name),
                kind: match kind {
                    "" => ClassKind::Class,
                    "abstract" => ClassKind::Abstract,
                    "interface" => ClassKind::Interface,
                    _ => return None,
                },
                attributes: items(attributes)
                    .iter()
                    .map(|a| {
                        let (name, kind) = a.split_once('=')?;
                        Some(Attribute {
                            visibility: Visibility::Private,
                            name: pick(name),
                            kind: pick(kind),
                        })
                    })
                    .collect::<Option<_>>()?,
                operations: items(operations)
                    .iter()
                    .map(|o| Operation {
                        visibility: Visibility::Public,
                        name: pick(o),
                        parameters: Vec::new(),
                        returns: String::new(),
                    })
                    .collect(),
            });
            continue;
        }
        let words: Vec<&str> = rest.splitn(6, ' ').collect();
        let class = |key: &str| keys.iter().find(|k| k.0 == key).map(|k| k.1.clone());
        let number = |i: usize| match words.get(i) {
            None => Some(None),
            Some(text) => text.parse().ok().map(Some),
        };
        diagram.relations.push(Relation {
            kind: match *words.first()? {
                "association" => RelationKind::Association,
                "aggregation" => RelationKind::Aggregation,
                "composition" => RelationKind::Composition,
                "inheritance" => RelationKind::Inheritance,
                "realization" => RelationKind::Realization,
                "dependency" => RelationKind::Dependency,
                _ => return None,
            },
            from: class(words.get(1)?)?,
            to: class(words.get(2)?)?,
            from_multiplicity: number(3)?,
            to_multiplicity: number(4)?,
            label: words.get(5).map(|l| pick(l)).unwrap_or_default(),
        });
    }
    Some(out)
}
