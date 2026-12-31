use std::fmt;
use std::str::FromStr;

/// Who can see a member.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Visibility {
    /// `+`
    Public,
    /// `-`
    #[default]
    Private,
    /// `#`
    Protected,
    /// `~`
    Package,
}

impl Visibility {
    /// UML notation.
    pub fn symbol(self) -> char {
        match self {
            Self::Public => '+',
            Self::Private => '-',
            Self::Protected => '#',
            Self::Package => '~',
        }
    }
}

/// `- name : Type`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribute {
    /// Visibility.
    pub visibility: Visibility,
    /// Name.
    pub name: String,
    /// Type, empty when the exercise does not give one.
    pub kind: String,
}

/// `name : Type` between the parentheses of an operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parameter {
    /// Name.
    pub name: String,
    /// Type.
    pub kind: String,
}

/// `+ name(parameters) : Type`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Operation {
    /// Visibility.
    pub visibility: Visibility,
    /// Name.
    pub name: String,
    /// Parameters, in order.
    pub parameters: Vec<Parameter>,
    /// Returned type, empty for none.
    pub returns: String,
}

/// Nature of a classifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ClassKind {
    /// Ordinary class.
    #[default]
    Class,
    /// Class without direct instances.
    Abstract,
    /// Interface.
    Interface,
}

/// A class, an abstract class or an interface.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Class {
    /// Unique name.
    pub name: String,
    /// Nature.
    pub kind: ClassKind,
    /// Attributes.
    pub attributes: Vec<Attribute>,
    /// Operations.
    pub operations: Vec<Operation>,
}

/// How many instances take part: `1`, `0..1`, `1..*`, `*`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Multiplicity {
    /// Lower bound.
    pub min: u32,
    /// Upper bound, `None` for `*`.
    pub max: Option<u32>,
}

impl fmt::Display for Multiplicity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.min, self.max) {
            (0, None) => write!(f, "*"),
            (min, None) => write!(f, "{min}..*"),
            (min, Some(max)) if min == max => write!(f, "{min}"),
            (min, Some(max)) => write!(f, "{min}..{max}"),
        }
    }
}

impl FromStr for Multiplicity {
    type Err = ();

    fn from_str(text: &str) -> Result<Self, ()> {
        let number = |t: &str| t.trim().parse::<u32>().map_err(|_| ());
        let (min, max) = match text.trim().split_once("..") {
            None if text.trim() == "*" => (0, None),
            None => (number(text)?, Some(number(text)?)),
            Some((min, max)) if max.trim() == "*" => (number(min)?, None),
            Some((min, max)) => (number(min)?, Some(number(max)?)),
        };
        Ok(Self { min, max })
    }
}

/// Nature of a relation. `from` and `to` always read in the order given here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelationKind {
    /// Two linked classes. The order has no meaning.
    Association,
    /// Whole → part that can exist alone.
    Aggregation,
    /// Whole → part that belongs to it.
    Composition,
    /// Child → parent.
    Inheritance,
    /// Class → interface it fulfils.
    Realization,
    /// Client → supplier.
    Dependency,
}

impl RelationKind {
    /// Whether instances are linked, so that multiplicities have a meaning.
    pub fn links_instances(self) -> bool {
        matches!(self, Self::Association | Self::Aggregation | Self::Composition)
    }
}

/// A relation between two classes, designated by name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relation {
    /// Nature.
    pub kind: RelationKind,
    /// First class, see [`RelationKind`].
    pub from: String,
    /// Second class.
    pub to: String,
    /// Multiplicity written near `from`.
    pub from_multiplicity: Option<Multiplicity>,
    /// Multiplicity written near `to`.
    pub to_multiplicity: Option<Multiplicity>,
    /// Name of the relation, possibly empty.
    pub label: String,
}

/// A class diagram.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ClassDiagram {
    /// Classes.
    pub classes: Vec<Class>,
    /// Relations.
    pub relations: Vec<Relation>,
}

impl ClassDiagram {
    /// Position of a class.
    pub fn index(&self, name: &str) -> Option<usize> {
        self.classes.iter().position(|c| c.name == name)
    }
}

impl Attribute {
    /// Text drawn in the class.
    pub fn signature(&self) -> String {
        format!("{} {}{}", self.visibility.symbol(), self.name, typed(&self.kind))
    }
}

impl Operation {
    /// Text drawn in the class.
    pub fn signature(&self) -> String {
        let inside: Vec<String> = self
            .parameters
            .iter()
            .map(|p| format!("{}{}", p.name, typed(&p.kind)))
            .collect();
        format!(
            "{} {}({}){}",
            self.visibility.symbol(),
            self.name,
            inside.join(", "),
            typed(&self.returns)
        )
    }
}

fn typed(kind: &str) -> String {
    if kind.is_empty() {
        String::new()
    } else {
        format!(" : {kind}")
    }
}
