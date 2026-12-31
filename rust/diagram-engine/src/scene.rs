use crate::compare::Difference;
use crate::model::{ClassDiagram, Relation};
use std::collections::BTreeSet;
use std::fmt::Write;

/// A position, in points. The origin is at the top left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    /// To the right.
    pub x: f32,
    /// Downwards.
    pub y: f32,
}

/// An upright rectangle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    /// Left.
    pub x: f32,
    /// Top.
    pub y: f32,
    /// Width.
    pub width: f32,
    /// Height.
    pub height: f32,
}

impl Rect {
    /// Whether the two surfaces share more than an edge.
    pub fn overlaps(&self, other: &Self) -> bool {
        self.x < other.x + other.width
            && other.x < self.x + self.width
            && self.y < other.y + other.height
            && other.y < self.y + self.height
    }

    /// Whether the segment goes through the inside.
    pub fn crossed_by(&self, a: Point, b: Point) -> bool {
        // Liang–Barsky, with the border left out.
        let (mut from, mut to) = (0.0f32, 1.0f32);
        let (left, top) = (self.x + 0.5, self.y + 0.5);
        let (right, bottom) = (self.x + self.width - 0.5, self.y + self.height - 0.5);
        for (start, delta, low, high) in [(a.x, b.x - a.x, left, right), (a.y, b.y - a.y, top, bottom)] {
            if delta.abs() < 1e-6 {
                if start <= low || start >= high {
                    return false;
                }
                continue;
            }
            let (t1, t2) = ((low - start) / delta, (high - start) / delta);
            from = from.max(t1.min(t2));
            to = to.min(t1.max(t2));
        }
        from < to
    }
}

/// Side of the text on which its position lies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anchor {
    /// The text starts there.
    Start,
    /// The text is centred there.
    Middle,
    /// The text ends there.
    End,
}

/// Look of a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextStyle {
    /// Class name.
    Name,
    /// Name of an abstract class or of an interface.
    AbstractName,
    /// Attribute or operation.
    Member,
    /// «interface», multiplicity or name of a relation.
    Small,
}

impl TextStyle {
    /// Font size, in points.
    pub fn size(self) -> f32 {
        match self {
            Self::Name | Self::AbstractName => 15.0,
            Self::Member => 13.0,
            Self::Small => 12.0,
        }
    }
}

/// A class drawn as a box.
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    /// Position of the class in the diagram.
    pub class: usize,
    /// Outline.
    pub rect: Rect,
    /// Heights of the lines between compartments.
    pub separators: Vec<f32>,
}

/// Role of a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// Inside a class.
    Inside,
    /// Name of a relation.
    Name,
    /// Number near the first class of a relation.
    From,
    /// Number near the second one.
    To,
}

/// A text and the space it takes.
#[derive(Debug, Clone, PartialEq)]
pub struct Label {
    /// Start, middle or end of the baseline.
    pub at: Point,
    /// Meaning of `at`.
    pub anchor: Anchor,
    /// Look.
    pub style: TextStyle,
    /// Text.
    pub text: String,
    /// Relation it belongs to; `None` inside a class.
    pub relation: Option<usize>,
    /// Role.
    pub place: Place,
    /// Space taken.
    pub rect: Rect,
}

/// A relation drawn as a line.
#[derive(Debug, Clone, PartialEq)]
pub struct Wire {
    /// Position of the relation in the diagram.
    pub relation: usize,
    /// Corners, from the first class to the second.
    pub points: Vec<Point>,
    /// Dashed line.
    pub dashed: bool,
}

/// Triangle, diamond or arrow at the end of a relation.
#[derive(Debug, Clone, PartialEq)]
pub struct Mark {
    /// Position of the relation in the diagram.
    pub relation: usize,
    /// Corners.
    pub points: Vec<Point>,
    /// Closed outline; an open one is an arrow.
    pub closed: bool,
    /// Filled with the line colour.
    pub filled: bool,
}

/// A drawing made of simple shapes, the same for the app and for the SVG file.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Scene {
    /// Width.
    pub width: f32,
    /// Height.
    pub height: f32,
    /// Classes.
    pub shapes: Vec<Shape>,
    /// Relations.
    pub wires: Vec<Wire>,
    /// Ends of relations.
    pub marks: Vec<Mark>,
    /// Texts.
    pub labels: Vec<Label>,
}

/// What a correction shows in red on a diagram.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Highlights {
    /// Positions of classes.
    pub classes: BTreeSet<usize>,
    /// Positions of relations.
    pub relations: BTreeSet<usize>,
}

impl Highlights {
    /// Places the mistakes on the diagram being shown. What it lacks cannot be shown on it.
    pub fn new(shown: &ClassDiagram, mistakes: &[Difference]) -> Self {
        let mut out = Self::default();
        for mistake in mistakes {
            match mistake {
                Difference::ExtraClass(class)
                | Difference::WrongClassKind { class, .. }
                | Difference::MissingMember { class, .. }
                | Difference::ExtraMember { class, .. } => out.classes.extend(shown.index(class)),
                Difference::MissingClass(_) | Difference::MissingRelation(_) => {}
                Difference::ExtraRelation(r) | Difference::WrongRelationKind { found: r, .. } => {
                    out.relations.extend(shown.relations.iter().position(|x| x == r));
                }
                Difference::ReversedRelation(r) | Difference::WrongMultiplicity { expected: r, .. } => {
                    let same = |x: &Relation| {
                        x.kind == r.kind && ((x.from == r.from && x.to == r.to) || (x.from == r.to && x.to == r.from))
                    };
                    out.relations.extend(shown.relations.iter().position(same));
                }
            }
        }
        out
    }
}

impl Scene {
    /// The drawing as an SVG file. A highlighted element is red and thicker, so that colour is not the only sign.
    pub fn to_svg(&self, highlights: &Highlights) -> String {
        let (ink, red) = ("#1f2937", "#b91c1c");
        let mut s = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {0:.0} {1:.0}" width="{0:.0}" height="{1:.0}" font-family="Roboto, 'DejaVu Sans', sans-serif">"#,
            self.width, self.height
        );
        let _ = write!(s, r##"<rect width="100%" height="100%" fill="#ffffff"/>"##);
        let look = |on: bool| if on { (red, 3.0) } else { (ink, 1.4) };
        let path = |points: &[Point]| -> String { points.iter().map(|p| format!("{:.1},{:.1} ", p.x, p.y)).collect() };
        for w in &self.wires {
            let (color, width) = look(highlights.relations.contains(&w.relation));
            let dash = if w.dashed { r#" stroke-dasharray="6 4""# } else { "" };
            let points = path(&w.points);
            let _ = write!(
                s,
                r#"<polyline points="{points}" fill="none" stroke="{color}" stroke-width="{width}"{dash}/>"#
            );
        }
        for m in &self.marks {
            let (color, width) = look(highlights.relations.contains(&m.relation));
            let (tag, fill) = match (m.closed, m.filled) {
                (true, true) => ("polygon", color),
                (true, false) => ("polygon", "#ffffff"),
                _ => ("polyline", "none"),
            };
            let points = path(&m.points);
            let _ = write!(
                s,
                r#"<{tag} points="{points}" fill="{fill}" stroke="{color}" stroke-width="{width}"/>"#
            );
        }
        for b in &self.shapes {
            let (color, width) = look(highlights.classes.contains(&b.class));
            let r = b.rect;
            let _ = write!(
                s,
                r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="#f8fafc" stroke="{color}" stroke-width="{width}"/>"##,
                r.x, r.y, r.width, r.height
            );
            for y in &b.separators {
                let _ = write!(
                    s,
                    r#"<line x1="{:.1}" y1="{y:.1}" x2="{:.1}" y2="{y:.1}" stroke="{color}" stroke-width="1"/>"#,
                    r.x,
                    r.x + r.width
                );
            }
        }
        for l in &self.labels {
            let on = l.relation.is_some_and(|r| highlights.relations.contains(&r));
            let anchor = match l.anchor {
                Anchor::Start => "start",
                Anchor::Middle => "middle",
                Anchor::End => "end",
            };
            let style = match l.style {
                TextStyle::Name => r#" font-weight="bold""#,
                TextStyle::AbstractName => r#" font-weight="bold" font-style="italic""#,
                _ => "",
            };
            let text = l.text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
            let _ = write!(
                s,
                r#"<text x="{:.1}" y="{:.1}" font-size="{}" text-anchor="{anchor}" fill="{}"{style}>{text}</text>"#,
                l.at.x,
                l.at.y,
                l.style.size(),
                look(on).0
            );
        }
        s.push_str("</svg>");
        s
    }
}
