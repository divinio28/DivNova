//! What an exercise about class diagrams practises, and the explanation of each point.

use crate::compare::Difference;
use crate::model::RelationKind;
use text_engine::Language;

/// Family of skills.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Family {
    /// What a class holds, and how many instances are linked.
    Classes,
    /// Links between instances.
    Links,
    /// Links between the classes themselves.
    Structure,
}

/// One thing to know about class diagrams.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[allow(missing_docs)]
pub enum Skill {
    Members,
    Association,
    Multiplicity,
    Aggregation,
    Composition,
    Inheritance,
    Realization,
    Dependency,
}

impl Skill {
    /// Every skill, in the order to learn them.
    pub const ALL: [Self; 8] = [
        Self::Members,
        Self::Association,
        Self::Multiplicity,
        Self::Aggregation,
        Self::Composition,
        Self::Inheritance,
        Self::Realization,
        Self::Dependency,
    ];

    /// Stable name, kept in the history of the learner.
    pub fn id(self) -> &'static str {
        match self {
            Self::Members => "uml.members",
            Self::Association => "uml.association",
            Self::Multiplicity => "uml.multiplicity",
            Self::Aggregation => "uml.aggregation",
            Self::Composition => "uml.composition",
            Self::Inheritance => "uml.inheritance",
            Self::Realization => "uml.realization",
            Self::Dependency => "uml.dependency",
        }
    }

    /// Skill with this stable name.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.id() == id)
    }

    /// Family.
    pub fn family(self) -> Family {
        match self {
            Self::Members | Self::Multiplicity => Family::Classes,
            Self::Association | Self::Aggregation | Self::Composition => Family::Links,
            Self::Inheritance | Self::Realization | Self::Dependency => Family::Structure,
        }
    }

    /// Skills it relies on.
    pub fn needs(self) -> &'static [Self] {
        match self {
            Self::Members | Self::Association | Self::Inheritance => &[],
            Self::Multiplicity | Self::Aggregation | Self::Dependency => &[Self::Association],
            Self::Composition => &[Self::Aggregation],
            Self::Realization => &[Self::Inheritance],
        }
    }

    /// Difficulty of its hardest exercise. A missing attribute only has to be noticed.
    pub fn hardest(self) -> u8 {
        if self == Self::Members {
            1
        } else {
            4
        }
    }

    /// Name for the learner.
    pub fn name(self, language: Language) -> &'static str {
        let (french, english) = match self {
            Self::Members => ("Attributs et opérations", "Attributes and operations"),
            Self::Association => ("Association", "Association"),
            Self::Multiplicity => ("Multiplicités", "Multiplicities"),
            Self::Aggregation => ("Agrégation", "Aggregation"),
            Self::Composition => ("Composition", "Composition"),
            Self::Inheritance => ("Héritage", "Inheritance"),
            Self::Realization => ("Réalisation d'une interface", "Realization of an interface"),
            Self::Dependency => ("Dépendance", "Dependency"),
        };
        pick(language, french, english)
    }

    /// Short lesson: what it means, how it is drawn, how not to confuse it. Written for
    /// DivNova, with an example that belongs to no subject of the exercises.
    pub fn lesson(self, language: Language) -> [&'static str; 3] {
        let lines: [(&str, &str); 3] = match self {
            Self::Members => [
                (
                    "Un attribut est une information que chaque objet garde ; une opération est une action qu'il sait faire.",
                    "An attribute is something each object remembers; an operation is something it can do.",
                ),
                (
                    "Dans le rectangle de la classe, le nom est en haut, puis viennent les attributs, puis les opérations suivies de parenthèses.",
                    "In the box of the class, the name is at the top, then come the attributes, then the operations followed by brackets.",
                ),
                (
                    "Exemple : un Vélo a une « couleur » (attribut) et peut « freiner() » (opération).",
                    "Example: a Bicycle has a “colour” (attribute) and can “brake()” (operation).",
                ),
            ],
            Self::Association => [
                (
                    "Deux classes sont associées quand leurs objets se connaissent de façon durable, sans que l'un fasse partie de l'autre.",
                    "Two classes are associated when their objects know each other lastingly, without one being part of the other.",
                ),
                (
                    "Elle se dessine par un trait simple. Un verbe peut dire le sens du lien.",
                    "It is drawn as a plain line. A verb can say what the link means.",
                ),
                (
                    "Exemple : un Joueur participe à un Tournoi. Aucun des deux n'est un morceau de l'autre.",
                    "Example: a Player enters a Tournament. Neither is a piece of the other.",
                ),
            ],
            Self::Multiplicity => [
                (
                    "Une multiplicité répond à la question : pour UN objet d'un côté, combien y en a-t-il de l'autre ?",
                    "A multiplicity answers this question: for ONE object on this side, how many are there on the other?",
                ),
                (
                    "1 : exactement un. 0..1 : au plus un. * : autant qu'on veut, même aucun. 1..* : au moins un.",
                    "1: exactly one. 0..1: at most one. *: any number, even none. 1..*: at least one.",
                ),
                (
                    "Le nombre s'écrit près de la classe que l'on compte. Exemple : un Pays a une seule capitale, donc « 1 » est du côté de Capitale.",
                    "The number is written near the class being counted. Example: a Country has a single capital, so “1” is on the Capital side.",
                ),
            ],
            Self::Aggregation => [
                (
                    "Une agrégation relie un tout à des éléments qu'il regroupe, mais qui existent aussi sans lui.",
                    "An aggregation links a whole to things it groups together, but which also exist without it.",
                ),
                (
                    "Elle se dessine avec un losange vide du côté du tout.",
                    "It is drawn with an empty diamond on the side of the whole.",
                ),
                (
                    "Question à se poser : si le tout disparaît, que deviennent les éléments ? Une Équipe dissoute laisse ses Joueurs bien vivants : c'est une agrégation.",
                    "Ask yourself: if the whole disappears, what happens to the things in it? When a Team is dissolved, its Players live on: this is an aggregation.",
                ),
            ],
            Self::Composition => [
                (
                    "Une composition relie un tout à ses parties, quand une partie n'a pas de vie sans ce tout et n'appartient qu'à lui.",
                    "A composition links a whole to its parts, when a part has no life without that whole and belongs to it alone.",
                ),
                (
                    "Elle se dessine avec un losange plein du côté du tout. De ce côté, la multiplicité vaut donc 1, ou 0..1.",
                    "It is drawn with a filled diamond on the side of the whole. On that side, the multiplicity is therefore 1, or 0..1.",
                ),
                (
                    "Question à se poser : si le tout disparaît, la partie aussi ? Un Poème effacé emporte ses Strophes : c'est une composition.",
                    "Ask yourself: if the whole disappears, does the part go too? An erased Poem takes its Stanzas with it: this is a composition.",
                ),
            ],
            Self::Inheritance => [
                (
                    "Une classe hérite d'une autre quand elle en est une sorte : elle reçoit ses attributs et ses opérations, et ajoute les siens.",
                    "A class inherits from another when it is a kind of it: it receives its attributes and operations, and adds its own.",
                ),
                (
                    "La flèche au triangle vide part de la classe particulière et pointe vers la classe générale.",
                    "The arrow with an empty triangle starts from the particular class and points to the general one.",
                ),
                (
                    "Vérifiez avec « est une sorte de » : un Violon est une sorte d'Instrument, mais un Instrument n'est pas une sorte de Violon.",
                    "Check with “is a kind of”: a Violin is a kind of Instrument, but an Instrument is not a kind of Violin.",
                ),
            ],
            Self::Realization => [
                (
                    "Une interface est une liste de promesses : des opérations à fournir, sans dire comment. Une classe la réalise quand elle tient ces promesses.",
                    "An interface is a list of promises: operations to provide, without saying how. A class realizes it when it keeps those promises.",
                ),
                (
                    "La flèche a un triangle vide, comme l'héritage, mais son trait est en pointillés. Elle pointe vers l'interface.",
                    "The arrow has an empty triangle, as for inheritance, but its line is dashed. It points to the interface.",
                ),
                (
                    "On hérite d'une classe, on réalise une interface. Exemple : Document et Photo réalisent tous deux « Imprimable ».",
                    "You inherit from a class, you realize an interface. Example: Document and Photo both realize “Printable”.",
                ),
            ],
            Self::Dependency => [
                (
                    "Une classe dépend d'une autre quand elle s'en sert un moment, sans la garder : c'est le lien le plus faible.",
                    "A class depends on another when it uses it for a moment, without keeping it: this is the weakest link.",
                ),
                (
                    "Elle se dessine en pointillés, avec une flèche ouverte vers la classe utilisée.",
                    "It is drawn as a dashed line, with an open arrow towards the class being used.",
                ),
                (
                    "Si l'objet se souvient de l'autre, c'est une association. S'il l'oublie après usage, c'est une dépendance : une Calculatrice se sert d'un Arrondi, puis n'y pense plus.",
                    "If the object remembers the other, it is an association. If it forgets it after use, it is a dependency: a Calculator uses a Rounding, then thinks no more of it.",
                ),
            ],
        };
        lines.map(|(french, english)| pick(language, french, english))
    }
}

impl Family {
    /// Name for the learner.
    pub fn name(self, language: Language) -> &'static str {
        let (french, english) = match self {
            Self::Classes => ("Lire les classes", "Reading classes"),
            Self::Links => ("Relier des objets", "Linking objects"),
            Self::Structure => ("Organiser les classes", "Organising classes"),
        };
        pick(language, french, english)
    }
}

fn pick(language: Language, french: &'static str, english: &'static str) -> &'static str {
    match language {
        Language::French => french,
        Language::English => english,
    }
}

impl From<RelationKind> for Skill {
    fn from(kind: RelationKind) -> Self {
        match kind {
            RelationKind::Association => Self::Association,
            RelationKind::Aggregation => Self::Aggregation,
            RelationKind::Composition => Self::Composition,
            RelationKind::Inheritance => Self::Inheritance,
            RelationKind::Realization => Self::Realization,
            RelationKind::Dependency => Self::Dependency,
        }
    }
}

impl From<&Difference> for Skill {
    /// The point to work on after a mistake.
    fn from(mistake: &Difference) -> Self {
        match mistake {
            Difference::MissingClass(_)
            | Difference::ExtraClass(_)
            | Difference::WrongClassKind { .. }
            | Difference::MissingMember { .. }
            | Difference::ExtraMember { .. } => Self::Members,
            Difference::MissingRelation(r) | Difference::ExtraRelation(r) | Difference::ReversedRelation(r) => {
                r.kind.into()
            }
            Difference::WrongRelationKind { expected, .. } => expected.kind.into(),
            Difference::WrongMultiplicity { .. } => Self::Multiplicity,
        }
    }
}
