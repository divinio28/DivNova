//! Places classes in rows, parents above children and wholes above parts, then routes the
//! relations through the space between rows so that no line crosses a class.

use crate::model::{ClassDiagram, ClassKind, RelationKind};
use crate::scene::{Anchor, Label, Mark, Place, Point, Rect, Scene, Shape, TextStyle, Wire};
use crate::validate::{validate, Problem};

const MARGIN: f32 = 24.0;
const PAD: f32 = 12.0;
const LINE: f32 = 20.0;
const COLUMN_GAP: f32 = 44.0;
/// Space between two relations that leave the same side of a class.
const PORT: f32 = 46.0;
/// Straight part at both ends of a relation, for its symbol and its multiplicity.
const STUB: f32 = 30.0;
const LOOP: f32 = 34.0;
/// Beyond this, a phone screen cannot show the diagram in a readable way.
pub const MAX_CLASSES: usize = 30;

/// Why a diagram is not drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayoutError {
    /// Broken UML rules: a wrong diagram is never shown as a right one.
    Invalid(Vec<Problem>),
    /// More than [`MAX_CLASSES`] classes.
    TooLarge,
    /// Some texts would overlap.
    Crowded,
}

/// Width of a text, slightly overestimated because the font of the device is unknown.
fn measure(text: &str, style: TextStyle) -> f32 {
    let em: f32 = text
        .chars()
        .map(|c| match c {
            'i' | 'l' | 'j' | 'I' | '.' | ',' | ':' | ';' | '\'' | '|' | ' ' | '(' | ')' => 0.36,
            'm' | 'w' | 'M' | 'W' | '@' => 0.98,
            c if c.is_uppercase() => 0.76,
            _ => 0.64,
        })
        .sum();
    let bold = if matches!(style, TextStyle::Name | TextStyle::AbstractName) {
        1.08
    } else {
        1.0
    };
    em * style.size() * bold
}

struct Node {
    /// Class, or `None` where a long relation goes through a row.
    class: Option<usize>,
    rank: usize,
    width: f32,
    height: f32,
    x: f32,
}

/// Draws a valid diagram.
pub fn layout(diagram: &ClassDiagram) -> Result<Scene, LayoutError> {
    let problems = validate(diagram);
    if !problems.is_empty() {
        return Err(LayoutError::Invalid(problems));
    }
    if diagram.classes.len() > MAX_CLASSES {
        return Err(LayoutError::TooLarge);
    }
    (0..6)
        .find_map(|i| draw(diagram, 118.0 + 40.0 * i as f32))
        .ok_or(LayoutError::Crowded)
}

fn draw(diagram: &ClassDiagram, gap: f32) -> Option<Scene> {
    let count = diagram.classes.len();
    let position = |name: &str| diagram.index(name).expect("validated");
    // (relation, upper class, lower class)
    let mut edges: Vec<(usize, usize, usize)> = Vec::new();
    let mut loops: Vec<(usize, usize)> = Vec::new();
    for (i, r) in diagram.relations.iter().enumerate() {
        let (from, to) = (position(&r.from), position(&r.to));
        let parent_below = matches!(r.kind, RelationKind::Inheritance | RelationKind::Realization);
        match (from == to, parent_below) {
            (true, _) => loops.push((i, from)),
            (_, true) => edges.push((i, to, from)),
            _ => edges.push((i, from, to)),
        }
    }
    let ranks = rank(count, &mut edges);

    let mut nodes: Vec<Node> = (0..count)
        .map(|c| {
            let (width, height) = size(diagram, c);
            let ports = |upper: bool| edges.iter().filter(|e| if upper { e.1 == c } else { e.2 == c }).count();
            let turns = loops.iter().filter(|l| l.1 == c).count() as f32;
            Node {
                class: Some(c),
                rank: ranks[c],
                width: width.max(ports(true).max(ports(false)) as f32 * PORT)
                    + if turns > 0.0 { 2.0 * (LOOP * turns + 50.0) } else { 0.0 },
                height,
                x: 0.0,
            }
        })
        .collect();
    let box_width = |n: &Node| {
        let turns = loops.iter().filter(|l| Some(l.1) == n.class).count() as f32;
        n.width - if turns > 0.0 { 2.0 * (LOOP * turns + 50.0) } else { 0.0 }
    };
    // Each relation becomes a chain with one node per row.
    let chains: Vec<Vec<usize>> = edges
        .iter()
        .map(|&(_, up, down)| {
            let mut chain = vec![up];
            for rank in ranks[up] + 1..ranks[down] {
                nodes.push(Node {
                    class: None,
                    rank,
                    width: 40.0,
                    height: 0.0,
                    x: 0.0,
                });
                chain.push(nodes.len() - 1);
            }
            chain.push(down);
            chain
        })
        .collect();

    let rows = order(&nodes, &chains);
    place(&mut nodes, &rows, &chains);

    let mut top = MARGIN;
    let mut tops = Vec::new();
    let mut bottoms = Vec::new();
    for row in &rows {
        let height = row.iter().map(|&n| nodes[n].height).fold(0.0, f32::max);
        tops.push(top);
        bottoms.push(top + height);
        top += height + gap;
    }

    let mut scene = Scene::default();
    for (c, node) in nodes.iter().enumerate().take(count) {
        let width = box_width(node);
        let rect = Rect {
            x: node.x - width / 2.0,
            y: tops[node.rank],
            width,
            height: node.height,
        };
        class_shape(diagram, c, rect, &mut scene);
    }
    // Where each relation leaves and enters its classes, sorted to avoid needless crossings.
    let port = |node: usize, upper: bool, edge: usize| -> f32 {
        let mut here: Vec<(f32, usize)> = chains
            .iter()
            .enumerate()
            .filter_map(|(e, chain)| {
                let next = if upper {
                    (chain[0] == node).then(|| chain[1])
                } else {
                    (chain[chain.len() - 1] == node).then(|| chain[chain.len() - 2])
                };
                next.map(|n| (nodes[n].x, e))
            })
            .collect();
        here.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let place = here.iter().position(|h| h.1 == edge).expect("this edge is here") as f32;
        nodes[node].x + (place - (here.len() as f32 - 1.0) / 2.0) * PORT
    };
    for (e, (&(relation, up, down), chain)) in edges.iter().zip(&chains).enumerate() {
        let mut points = Vec::new();
        let x = port(up, true, e);
        points.push(Point {
            x,
            y: tops[ranks[up]] + nodes[up].height,
        });
        for (k, pair) in chain.windows(2).enumerate() {
            let leave = if k == 0 { x } else { nodes[pair[0]].x };
            let enter = if pair[1] == down {
                port(down, false, e)
            } else {
                nodes[pair[1]].x
            };
            let rank = nodes[pair[0]].rank;
            points.push(Point {
                x: leave,
                y: bottoms[rank] + STUB,
            });
            points.push(Point {
                x: enter,
                y: tops[rank + 1] - STUB,
            });
        }
        points.push(Point {
            x: port(down, false, e),
            y: tops[ranks[down]],
        });
        if position(&diagram.relations[relation].from) == down {
            points.reverse();
        }
        wire(diagram, relation, points, &mut scene);
    }
    for (k, &(relation, class)) in loops.iter().enumerate() {
        let same = loops[..k].iter().filter(|l| l.1 == class).count() as f32;
        let r = scene.shapes[class].rect;
        let (right, out) = (r.x + r.width, r.x + r.width + LOOP * (same + 1.0));
        let (a, b) = (r.y + 12.0 + 8.0 * same, r.y + r.height - 12.0 - 8.0 * same);
        let corners = [(right, a), (out, a), (out, b), (right, b)];
        wire(
            diagram,
            relation,
            corners.map(|(x, y)| Point { x, y }).to_vec(),
            &mut scene,
        );
    }
    if !annotate(diagram, &mut scene) {
        return None;
    }
    frame(&mut scene);
    Some(scene)
}

/// Rows from top to bottom. Turns round the relations that would make a cycle.
fn rank(count: usize, edges: &mut [(usize, usize, usize)]) -> Vec<usize> {
    // An edge joins the graph only if its lower end does not already lead to its upper end.
    let mut kept: Vec<(usize, usize)> = Vec::new();
    for e in edges.iter_mut() {
        let mut reach = vec![e.2];
        let mut i = 0;
        while i < reach.len() {
            let more: Vec<usize> = kept.iter().filter(|k| k.0 == reach[i]).map(|k| k.1).collect();
            reach.extend(more.into_iter().filter(|m| !reach.contains(m)).collect::<Vec<_>>());
            i += 1;
        }
        if reach.contains(&e.1) {
            std::mem::swap(&mut e.1, &mut e.2);
        }
        kept.push((e.1, e.2));
    }
    let mut ranks = vec![0usize; count];
    for _ in 0..count {
        for &(a, b) in &kept {
            ranks[b] = ranks[b].max(ranks[a] + 1);
        }
    }
    // A class without anything above comes down next to what it is linked to.
    for c in 0..count {
        if !kept.iter().any(|k| k.1 == c) {
            if let Some(low) = kept.iter().filter(|k| k.0 == c).map(|k| ranks[k.1]).min() {
                ranks[c] = low - 1;
            }
        }
    }
    let linked = |c: usize| kept.iter().any(|k| k.0 == c || k.1 == c);
    let mut row = (0..count)
        .filter(|&c| linked(c))
        .map(|c| ranks[c] + 1)
        .max()
        .unwrap_or(0);
    let mut in_row = 0;
    for c in (0..count).filter(|&c| !linked(c)) {
        if in_row == 3 {
            (row, in_row) = (row + 1, 0);
        }
        ranks[c] = row;
        in_row += 1;
    }
    ranks
}

fn neighbours(chains: &[Vec<usize>], count: usize) -> (Vec<Vec<usize>>, Vec<Vec<usize>>) {
    let (mut above, mut below) = (vec![Vec::new(); count], vec![Vec::new(); count]);
    for pair in chains.iter().flat_map(|c| c.windows(2)) {
        below[pair[0]].push(pair[1]);
        above[pair[1]].push(pair[0]);
    }
    (above, below)
}

/// Order inside each row, improved by averaging the neighbours' positions.
fn order(nodes: &[Node], chains: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let height = nodes.iter().map(|n| n.rank + 1).max().unwrap_or(0);
    let mut rows = vec![Vec::new(); height];
    for (i, n) in nodes.iter().enumerate() {
        rows[n.rank].push(i);
    }
    let (above, below) = neighbours(chains, nodes.len());
    let spots = |rows: &[Vec<usize>]| {
        let mut at = vec![0usize; nodes.len()];
        for row in rows {
            for (i, &n) in row.iter().enumerate() {
                at[n] = i;
            }
        }
        at
    };
    let crossings = |rows: &[Vec<usize>]| {
        let at = spots(rows);
        let links: Vec<(usize, usize, usize)> = chains
            .iter()
            .flat_map(|c| c.windows(2))
            .map(|p| (nodes[p[0]].rank, at[p[0]], at[p[1]]))
            .collect();
        let crossed = |a: &(usize, usize, usize), b: &(usize, usize, usize)| {
            a.0 == b.0 && ((a.1 < b.1 && a.2 > b.2) || (a.1 > b.1 && a.2 < b.2))
        };
        (0..links.len())
            .map(|i| links[i + 1..].iter().filter(|b| crossed(&links[i], b)).count())
            .sum::<usize>()
    };
    let (mut best, mut score) = (rows.clone(), crossings(&rows));
    for turn in 0..16 {
        let down = turn % 2 == 0;
        let sequence: Vec<usize> = if down {
            (0..height).collect()
        } else {
            (0..height).rev().collect()
        };
        for r in sequence {
            let at = spots(&rows);
            let side = if down { &above } else { &below };
            let mean = |n: usize| match side[n].len() {
                0 => at[n] as f32,
                k => side[n].iter().map(|&m| at[m] as f32).sum::<f32>() / k as f32,
            };
            rows[r].sort_by(|&a, &b| mean(a).total_cmp(&mean(b)).then(at[a].cmp(&at[b])));
        }
        let now = crossings(&rows);
        if now < score {
            (best, score) = (rows.clone(), now);
        }
    }
    best
}

/// Horizontal positions: close to the neighbours, without overlap.
fn place(nodes: &mut [Node], rows: &[Vec<usize>], chains: &[Vec<usize>]) {
    let (above, below) = neighbours(chains, nodes.len());
    for turn in 0..24 {
        let down = turn % 2 == 0;
        let sequence: Vec<usize> = if down {
            (0..rows.len()).collect()
        } else {
            (0..rows.len()).rev().collect()
        };
        for r in sequence {
            let side = if down { &above } else { &below };
            let wanted: Vec<f32> = rows[r]
                .iter()
                .map(|&n| match side[n].len() {
                    0 => nodes[n].x,
                    k => side[n].iter().map(|&m| nodes[m].x).sum::<f32>() / k as f32,
                })
                .collect();
            // Isotonic regression: the smallest total move that keeps the order and the spacing.
            let mut offset = vec![0.0f32; wanted.len()];
            for i in 1..wanted.len() {
                let (a, b) = (&nodes[rows[r][i - 1]], &nodes[rows[r][i]]);
                offset[i] = offset[i - 1] + (a.width + b.width) / 2.0 + COLUMN_GAP;
            }
            let mut groups: Vec<(f32, usize)> = Vec::new();
            for i in 0..wanted.len() {
                let mut group = (wanted[i] - offset[i], 1);
                while let Some(&(sum, size)) = groups.last() {
                    if sum / size as f32 <= group.0 / group.1 as f32 {
                        break;
                    }
                    group = (group.0 + sum, group.1 + size);
                    groups.pop();
                }
                groups.push(group);
            }
            let mut i = 0;
            for (sum, size) in groups {
                for _ in 0..size {
                    nodes[rows[r][i]].x = sum / size as f32 + offset[i];
                    i += 1;
                }
            }
        }
    }
}

fn heading(kind: ClassKind) -> Option<&'static str> {
    match kind {
        ClassKind::Class => None,
        ClassKind::Abstract => Some("{abstract}"),
        ClassKind::Interface => Some("«interface»"),
    }
}

fn members(diagram: &ClassDiagram, c: usize) -> (Vec<String>, Vec<String>) {
    let class = &diagram.classes[c];
    (
        class.attributes.iter().map(|a| a.signature()).collect(),
        class.operations.iter().map(|o| o.signature()).collect(),
    )
}

fn name_style(kind: ClassKind) -> TextStyle {
    if kind == ClassKind::Class {
        TextStyle::Name
    } else {
        TextStyle::AbstractName
    }
}

fn name_height(kind: ClassKind) -> f32 {
    LINE * if heading(kind).is_some() { 2.0 } else { 1.0 } + 12.0
}

fn compartment(lines: usize) -> f32 {
    if lines == 0 {
        12.0
    } else {
        lines as f32 * LINE + 10.0
    }
}

fn size(diagram: &ClassDiagram, c: usize) -> (f32, f32) {
    let class = &diagram.classes[c];
    let (attributes, operations) = members(diagram, c);
    let lines = attributes
        .iter()
        .chain(&operations)
        .map(|m| measure(m, TextStyle::Member));
    let title = [
        measure(&class.name, name_style(class.kind)),
        heading(class.kind).map_or(0.0, |h| measure(h, TextStyle::Small)),
    ];
    let width = lines.chain(title).fold(90.0, f32::max) + 2.0 * PAD;
    (
        width,
        name_height(class.kind) + compartment(attributes.len()) + compartment(operations.len()),
    )
}

fn label(at: Point, anchor: Anchor, style: TextStyle, text: &str, relation: Option<usize>) -> Label {
    let width = measure(text, style);
    let x = match anchor {
        Anchor::Start => at.x,
        Anchor::Middle => at.x - width / 2.0,
        Anchor::End => at.x - width,
    };
    let rect = Rect {
        x,
        y: at.y - style.size() * 0.85,
        width,
        height: style.size() * 1.15,
    };
    Label {
        at,
        anchor,
        style,
        text: text.to_owned(),
        relation,
        place: Place::Inside,
        rect,
    }
}

fn class_shape(diagram: &ClassDiagram, c: usize, rect: Rect, scene: &mut Scene) {
    let class = &diagram.classes[c];
    let middle = rect.x + rect.width / 2.0;
    let mut y = rect.y + 6.0;
    if let Some(text) = heading(class.kind) {
        scene.labels.push(label(
            Point { x: middle, y: y + 14.0 },
            Anchor::Middle,
            TextStyle::Small,
            text,
            None,
        ));
        y += LINE;
    }
    scene.labels.push(label(
        Point { x: middle, y: y + 15.0 },
        Anchor::Middle,
        name_style(class.kind),
        &class.name,
        None,
    ));
    let mut separators = Vec::new();
    y = rect.y + name_height(class.kind);
    let (attributes, operations) = members(diagram, c);
    for lines in [attributes, operations] {
        separators.push(y);
        for (i, line) in lines.iter().enumerate() {
            let at = Point {
                x: rect.x + PAD,
                y: y + 5.0 + 14.5 + i as f32 * LINE,
            };
            scene
                .labels
                .push(label(at, Anchor::Start, TextStyle::Member, line, None));
        }
        y += compartment(lines.len());
    }
    scene.shapes.push(Shape {
        class: c,
        rect,
        separators,
    });
}

/// Adds the line of a relation, from its first class to the second, and its symbol.
fn wire(diagram: &ClassDiagram, relation: usize, mut points: Vec<Point>, scene: &mut Scene) {
    points.dedup();
    let kind = diagram.relations[relation].kind;
    let last = points.len() - 1;
    // `along` steps back from the class, `aside` steps to the side.
    let outline = |tip: Point, next: Point, steps: &[(f32, f32)]| -> Vec<Point> {
        let length = ((next.x - tip.x).powi(2) + (next.y - tip.y).powi(2)).sqrt().max(1e-3);
        let (dx, dy) = ((next.x - tip.x) / length, (next.y - tip.y) / length);
        let step = |&(along, aside): &(f32, f32)| Point {
            x: tip.x + dx * along - dy * aside,
            y: tip.y + dy * along + dx * aside,
        };
        steps.iter().map(step).collect()
    };
    let (start, end) = ((points[0], points[1]), (points[last], points[last - 1]));
    let mark = match kind {
        RelationKind::Association => None,
        RelationKind::Aggregation | RelationKind::Composition => {
            let diamond = outline(start.0, start.1, &[(0.0, 0.0), (9.0, 6.0), (18.0, 0.0), (9.0, -6.0)]);
            Some((diamond, true, kind == RelationKind::Composition))
        }
        RelationKind::Inheritance | RelationKind::Realization => Some((
            outline(end.0, end.1, &[(0.0, 0.0), (15.0, 8.0), (15.0, -8.0)]),
            true,
            false,
        )),
        RelationKind::Dependency => Some((
            outline(end.0, end.1, &[(12.0, 7.0), (0.0, 0.0), (12.0, -7.0)]),
            false,
            false,
        )),
    };
    if let Some((points, closed, filled)) = mark {
        scene.marks.push(Mark {
            relation,
            points,
            closed,
            filled,
        });
    }
    let dashed = matches!(kind, RelationKind::Realization | RelationKind::Dependency);
    scene.wires.push(Wire {
        relation,
        points,
        dashed,
    });
}

/// Writes multiplicities and names of relations. `false` when a text cannot avoid another one.
fn annotate(diagram: &ClassDiagram, scene: &mut Scene) -> bool {
    let wires = scene.wires.clone();
    let mut clear = true;
    let mut put = |options: Vec<Label>| {
        let cost = |l: &Label| {
            let covered = scene.shapes.iter().any(|b| b.rect.overlaps(&l.rect))
                || scene.labels.iter().any(|o| o.rect.overlaps(&l.rect))
                || scene.marks.iter().flat_map(|m| m.points.iter()).any(|p| {
                    let dot = Rect {
                        x: p.x - 0.5,
                        y: p.y - 0.5,
                        width: 1.0,
                        height: 1.0,
                    };
                    dot.overlaps(&l.rect)
                });
            let lines = wires
                .iter()
                .flat_map(|w| w.points.windows(2))
                .filter(|s| l.rect.crossed_by(s[0], s[1]))
                .count();
            lines + if covered { 1000 } else { 0 }
        };
        let best = options
            .into_iter()
            .map(|l| (cost(&l), l))
            .min_by_key(|x| x.0)
            .expect("some options");
        // A line through a number would make it unreadable too.
        clear &= best.0 == 0;
        scene.labels.push(best.1);
    };
    for w in &wires {
        let r = &diagram.relations[w.relation];
        let last = w.points.len() - 1;
        for (place, m, tip, next) in [
            (Place::From, r.from_multiplicity, w.points[0], w.points[1]),
            (Place::To, r.to_multiplicity, w.points[last], w.points[last - 1]),
        ] {
            let Some(m) = m else { continue };
            let text = m.to_string();
            let options = if (next.y - tip.y).abs() < 1.0 {
                [-6.0, 15.0]
                    .map(|dy| {
                        label(
                            Point {
                                x: tip.x + 20.0,
                                y: tip.y + dy,
                            },
                            Anchor::Start,
                            TextStyle::Small,
                            &text,
                            Some(w.relation),
                        )
                    })
                    .to_vec()
            } else {
                let down = next.y > tip.y;
                let heights = if down { [16.0, 26.0] } else { [-8.0, -18.0] };
                let near = |dy: f32, side: Anchor| {
                    let dx = if side == Anchor::Start { 9.0 } else { -9.0 };
                    label(
                        Point {
                            x: tip.x + dx,
                            y: tip.y + dy,
                        },
                        side,
                        TextStyle::Small,
                        &text,
                        Some(w.relation),
                    )
                };
                heights
                    .iter()
                    .flat_map(|&dy| [near(dy, Anchor::Start), near(dy, Anchor::End)])
                    .collect()
            };
            put(options.into_iter().map(|l| Label { place, ..l }).collect());
        }
    }
    for w in &wires {
        let text = &diagram.relations[w.relation].label;
        if text.is_empty() {
            continue;
        }
        let mut options = Vec::new();
        for s in w.points.windows(2) {
            for t in [0.5, 0.35, 0.65, 0.2, 0.8] {
                let (x, y) = (s[0].x + (s[1].x - s[0].x) * t, s[0].y + (s[1].y - s[0].y) * t);
                for (dx, side) in [(8.0, Anchor::Start), (-8.0, Anchor::End)] {
                    for dy in [4.0, -5.0, 14.0] {
                        options.push(label(
                            Point { x: x + dx, y: y + dy },
                            side,
                            TextStyle::Small,
                            text,
                            Some(w.relation),
                        ));
                    }
                }
            }
        }
        put(options
            .into_iter()
            .map(|l| Label {
                place: Place::Name,
                ..l
            })
            .collect());
    }
    clear
}

/// Moves everything inside the margins and measures the drawing.
fn frame(scene: &mut Scene) {
    let mut low = Point {
        x: f32::MAX,
        y: f32::MAX,
    };
    let mut high = Point {
        x: f32::MIN,
        y: f32::MIN,
    };
    let rects = scene
        .shapes
        .iter()
        .map(|s| s.rect)
        .chain(scene.labels.iter().map(|l| l.rect));
    let ends = rects.flat_map(|r| [(r.x, r.y), (r.x + r.width, r.y + r.height)]);
    let corners = scene
        .wires
        .iter()
        .flat_map(|w| w.points.iter())
        .chain(scene.marks.iter().flat_map(|m| m.points.iter()));
    for (x, y) in ends.chain(corners.map(|p| (p.x, p.y))) {
        low = Point {
            x: low.x.min(x),
            y: low.y.min(y),
        };
        high = Point {
            x: high.x.max(x),
            y: high.y.max(y),
        };
    }
    let (dx, dy) = (MARGIN - low.x, MARGIN - low.y);
    let shift = |p: &mut Point| {
        p.x += dx;
        p.y += dy;
    };
    let slide = |r: &mut Rect| {
        r.x += dx;
        r.y += dy;
    };
    for s in &mut scene.shapes {
        slide(&mut s.rect);
        s.separators.iter_mut().for_each(|y| *y += dy);
    }
    for l in &mut scene.labels {
        slide(&mut l.rect);
        shift(&mut l.at);
    }
    scene.wires.iter_mut().flat_map(|w| w.points.iter_mut()).for_each(shift);
    scene.marks.iter_mut().flat_map(|m| m.points.iter_mut()).for_each(shift);
    (scene.width, scene.height) = (high.x + dx + MARGIN, high.y + dy + MARGIN);
}
