//! What can be practised, and what must be known first.

use crate::say;
use text_engine::Language;

/// Family of skills.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[allow(missing_docs)]
pub enum Domain {
    Order,
    Fractions,
    Percentages,
    Units,
    Equations,
    Problems,
}

macro_rules! skills {
    ($($name:ident $id:literal $domain:ident [$($need:ident)*] $fr:literal $en:literal;)*) => {
        /// One thing to know how to do.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[allow(missing_docs)]
        pub enum Skill { $($name),* }

        impl Skill {
            /// Every skill, in the order to learn them.
            pub const ALL: &'static [Self] = &[$(Self::$name),*];

            /// Stable name, kept in the history of the learner.
            pub fn id(self) -> &'static str {
                match self { $(Self::$name => $id),* }
            }

            /// Family.
            pub fn domain(self) -> Domain {
                match self { $(Self::$name => Domain::$domain),* }
            }

            /// Skills it relies on.
            pub fn needs(self) -> &'static [Self] {
                match self { $(Self::$name => &[$(Self::$need),*]),* }
            }

            /// Name for the learner.
            pub fn name(self, language: Language) -> &'static str {
                match (self, language) { $((Self::$name, Language::French) => $fr, (Self::$name, Language::English) => $en),* }
            }
        }
    };
}

skills! {
    Priorities "order.operations" Order [] "Priorités opératoires" "Order of operations";
    Brackets "order.brackets" Order [Priorities] "Parenthèses" "Brackets";
    Powers "order.powers" Order [Priorities] "Carrés et cubes" "Squares and cubes";
    Signed "order.signed" Order [Priorities] "Nombres négatifs" "Negative numbers";
    Simplify "fraction.simplify" Fractions [] "Simplifier une fraction" "Simplify a fraction";
    AddFractions "fraction.add" Fractions [Simplify] "Additionner et soustraire des fractions" "Add and subtract fractions";
    MultiplyFractions "fraction.multiply" Fractions [Simplify] "Multiplier des fractions" "Multiply fractions";
    DivideFractions "fraction.divide" Fractions [MultiplyFractions] "Diviser des fractions" "Divide fractions";
    Proportion "percent.proportion" Percentages [] "Proportionnalité" "Proportion";
    PercentOf "percent.of" Percentages [] "Pourcentage d'une quantité" "Percentage of an amount";
    PercentRate "percent.rate" Percentages [PercentOf] "Trouver un pourcentage" "Find a percentage";
    PercentChange "percent.change" Percentages [PercentOf] "Augmentation et réduction" "Increase and decrease";
    PercentReverse "percent.reverse" Percentages [PercentChange] "Retrouver la valeur de départ" "Find the original value";
    Convert "unit.convert" Units [] "Longueurs, masses, contenances" "Lengths, masses, capacities";
    ConvertArea "unit.area" Units [Convert] "Aires et volumes" "Areas and volumes";
    ConvertTime "unit.time" Units [] "Durées" "Durations";
    UnitSum "unit.sum" Units [Convert] "Calculer avec des unités" "Calculate with units";
    Speed "unit.speed" Units [ConvertTime] "Vitesses" "Speeds";
    OneStep "equation.one_step" Equations [] "Équations en une étape" "One-step equations";
    TwoSteps "equation.two_steps" Equations [OneStep] "Équations en deux étapes" "Two-step equations";
    BothSides "equation.both_sides" Equations [TwoSteps] "Inconnue des deux côtés" "Unknown on both sides";
    EquationBrackets "equation.brackets" Equations [TwoSteps] "Équations avec parenthèses" "Equations with brackets";
    EquationFractions "equation.fractions" Equations [TwoSteps] "Équations avec fractions" "Equations with fractions";
    Shopping "problem.shopping" Problems [PercentOf] "Problèmes d'achats" "Shopping problems";
    Recipe "problem.recipe" Problems [Proportion] "Problèmes de quantités" "Quantity problems";
    Sharing "problem.sharing" Problems [MultiplyFractions] "Problèmes de partage" "Sharing problems";
    Trip "problem.trip" Problems [Speed] "Problèmes de trajets" "Journey problems";
    Unknown "problem.unknown" Problems [TwoSteps] "Trouver une grandeur inconnue" "Find an unknown quantity";
}

impl Skill {
    /// Skill with this stable name.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|s| s.id() == id)
    }
}

impl Domain {
    /// Every family, in the order to show them.
    pub const ALL: [Self; 6] = [
        Self::Order,
        Self::Fractions,
        Self::Percentages,
        Self::Units,
        Self::Equations,
        Self::Problems,
    ];

    /// Name for the learner.
    pub fn name(self, language: Language) -> String {
        match self {
            Self::Order => say!(language, "Expressions et priorités", "Expressions and order"),
            Self::Fractions => say!(language, "Fractions", "Fractions"),
            Self::Percentages => say!(language, "Pourcentages et proportions", "Percentages and proportions"),
            Self::Units => say!(language, "Unités et conversions", "Units and conversions"),
            Self::Equations => say!(language, "Équations du premier degré", "Linear equations"),
            Self::Problems => say!(language, "Problèmes par étapes", "Step-by-step problems"),
        }
    }
}
