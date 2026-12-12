//! Coordinates and route geometry: one y-axis flip from GraphML source units to paper inches.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Shape, Sheet, Value};
use diacraft_graphml::{Edge, Glyph, Graph, Node, Point};
use diacraft_layout::{Direction, Graph as LayoutGraph, Node as LayoutNode, Settings, Style};

use super::{Reply, cell, length_cell, put, share};
use crate::stencil::number_text;

pub(super) const PER_INCH: f64 = 72.0;
const MARGIN: f64 = 0.6;
const MAX_PAGE: f64 = 10_000.0;

#[derive(Clone, Copy, Debug)]
pub(super) struct Frame {
    pub(super) pin: Point,
    pub(super) size: Point,
}

impl Frame {
    pub(super) fn origin(self) -> Point {
        (self.pin.0 - self.size.0 * 0.5, self.pin.1 - self.size.1 * 0.5)
    }

    fn max(self) -> Point {
        (self.pin.0 + self.size.0 * 0.5, self.pin.1 + self.size.1 * 0.5)
    }

    fn union(self, other: Self) -> Self {
        let (a, b) = (self.origin(), other.origin());
        let (c, d) = (self.max(), other.max());
        let min = (a.0.min(b.0), a.1.min(b.1));
        let max = (c.0.max(d.0), c.1.max(d.1));
        Self { pin: ((min.0 + max.0) * 0.5, (min.1 + max.1) * 0.5), size: (max.0 - min.0, max.1 - min.1) }
    }
}

fn metrics(node: &Node) -> Frame {
    if let Some(at) = node.appearance.geometry {
        return Frame {
            pin: ((at.x + at.width * 0.5) / PER_INCH, -(at.y + at.height * 0.5) / PER_INCH),
            size: (at.width / PER_INCH, at.height / PER_INCH),
        };
    }
    let chars = node.appearance.label.as_ref().map_or_else(|| node.id.chars().count(), |label| label.text.chars().count());
    Frame { pin: (0.0, 0.0), size: ((0.55 + chars.min(48) as f64 * 0.07).clamp(1.0, 4.0), 0.58) }
}

pub(super) fn plus(a: Point, b: Point) -> Point {
    (a.0 + b.0, a.1 + b.1)
}

pub(super) fn minus(a: Point, b: Point) -> Point {
    (a.0 - b.0, a.1 - b.1)
}

fn source_point((x, y): Point) -> Point {
    (x / PER_INCH, -y / PER_INCH)
}

pub(super) fn node_glyph(node: &Node) -> Glyph {
    if node.group { Glyph::Rectangle } else { node.appearance.glyph }
}

/// Layout only the nodes that have no authored places, with the same bounded kernel as page.relayout.
pub(super) fn frames(graph: &Graph) -> Reply<Vec<Frame>> {
    let mut frames: Vec<_> = graph.nodes.iter().map(metrics).collect();
    if graph.nodes.iter().any(|node| node.appearance.geometry.is_none()) {
        let to_u32 = |index| u32::try_from(index).map_err(|_| "a GraphML connector index is too large".to_owned());
        let edges = graph.edges.iter().map(|edge| Ok((to_u32(edge.source)?, to_u32(edge.target)?))).collect::<Reply<_>>()?;
        let layout = LayoutGraph {
            nodes: frames.iter().map(|frame| LayoutNode { width: frame.size.0, height: frame.size.1, x: frame.pin.0, y: frame.pin.1 }).collect(),
            edges,
        };
        let settings = Settings { style: Style::Flowchart(Direction::TopToBottom), gap_x: 0.45, gap_y: 0.55 };
        let placed = diacraft_layout::layout(&layout, &settings).map_err(|why| why.to_string())?;
        let shifts = graph.nodes.iter().zip(&frames).filter(|(node, _)| node.appearance.geometry.is_some());
        // A mixed graph holds its authored places. Set the unplaced portion beside it rather than laying old places over them.
        let authored_right = shifts.map(|(_, frame)| frame.max().0).reduce(f64::max);
        let fresh_left = graph
            .nodes
            .iter()
            .zip(&frames)
            .zip(&placed)
            .filter(|((node, _), _)| node.appearance.geometry.is_none())
            .map(|((_, frame), pin)| pin.0 - frame.size.0 * 0.5)
            .reduce(f64::min);
        let shift = authored_right.zip(fresh_left).map_or(0.0, |(right, left)| right - left + 0.6);
        for ((frame, node), point) in frames.iter_mut().zip(&graph.nodes).zip(placed) {
            if node.appearance.geometry.is_none() {
                frame.pin = plus(point, (shift, 0.0));
            }
        }
    }

    // Children precede their parent's final bounds in this reverse pass. Only a group without an authored frame follows its children.
    let mut contents = vec![None; frames.len()];
    for (index, node) in graph.nodes.iter().enumerate().rev() {
        let content = contents.get(index).copied().flatten();
        let frame = frames.get_mut(index).ok_or("a GraphML node has no position")?;
        if node.appearance.geometry.is_none()
            && let Some(bounds) = content
        {
            let bounds: Frame = bounds;
            *frame = Frame { pin: bounds.pin, size: plus(bounds.size, (0.4, 0.4)) };
        }
        if let Some(parent) = node.parent {
            let bounds = contents.get_mut(parent).ok_or("a GraphML group has no position")?;
            *bounds = Some(bounds.map_or(*frame, |current| current.union(*frame)));
        }
    }
    Ok(frames)
}

pub(super) fn page_frame(frames: &[Frame], routes: &[Vec<Point>]) -> Reply<(Point, Point)> {
    let mut x = None;
    let mut y = None;
    let mut include = |(a, b): Point| {
        let grow = |range: Option<(f64, f64)>, value: f64| range.map_or((value, value), |(lo, hi)| (lo.min(value), hi.max(value)));
        x = Some(grow(x, a));
        y = Some(grow(y, b));
    };
    for frame in frames {
        include(frame.origin());
        include(frame.max());
    }
    for point in routes.iter().flatten() {
        include(*point);
    }
    let Some(((left, right), (bottom, top))) = x.zip(y) else { return Ok(((0.0, 0.0), (8.5, 11.0))) };
    let size = (right - left + MARGIN * 2.0, top - bottom + MARGIN * 2.0);
    if ![size.0, size.1].into_iter().all(|length| length.is_finite() && length <= MAX_PAGE) {
        return Err("the GraphML drawing is too large to fit on a page".to_owned());
    }
    Ok(((MARGIN - left, MARGIN - bottom), size))
}

fn clip(frame: Frame, glyph: Glyph, origin: Point, toward: Point) -> Point {
    let half = (frame.size.0 * 0.5, frame.size.1 * 0.5);
    let rel = minus(origin, frame.pin);
    let d = minus(toward, origin);
    let p = (rel.0 / half.0, rel.1 / half.1);
    let v = (d.0 / half.0, d.1 / half.1);
    if !(v.0.is_finite() && v.1.is_finite()) || (v.0.abs() < 1e-12 && v.1.abs() < 1e-12) {
        return origin;
    }
    if glyph == Glyph::RoundRectangle {
        return clip_round_rectangle(half, rel, d).map_or(origin, |fraction| plus(origin, (d.0 * fraction, d.1 * fraction)));
    }
    let boundary = match glyph {
        Glyph::Ellipse => {
            let a = v.0 * v.0 + v.1 * v.1;
            let b = p.0 * v.0 + p.1 * v.1;
            let c = p.0 * p.0 + p.1 * p.1 - 1.0;
            if c > 0.0 {
                return origin;
            }
            (-b + (b * b - a * c).max(0.0).sqrt()) / a
        }
        _ => {
            let vertices = outline_vertices(glyph);
            let point = ((p.0 + 1.0) * 0.5, (p.1 + 1.0) * 0.5);
            let velocity = (v.0 * 0.5, v.1 * 0.5);
            let cross = |(x, y): Point, (u, w): Point| x * w - y * u;
            let mut first = f64::INFINITY;
            for (a, b) in vertices.iter().zip(vertices.iter().skip(1).chain(vertices.first())) {
                let edge = minus(*b, *a);
                let height = cross(edge, minus(point, *a));
                if height < -1e-10 {
                    return origin;
                }
                let outward = cross(edge, velocity);
                if outward < 0.0 {
                    first = first.min(height.max(0.0) / -outward);
                }
            }
            first
        }
    };
    if boundary.is_finite() && (0.0..=1.0).contains(&boundary) { plus(origin, (d.0 * boundary, d.1 * boundary)) } else { origin }
}

/// Intersect the ray with the same rounded outline used for the native geometry.
fn clip_round_rectangle(half: Point, origin: Point, direction: Point) -> Option<f64> {
    let radius = half.0.min(half.1) * 0.30;
    let inner = (half.0 - radius, half.1 - radius);
    let outside = |fraction| {
        let x: f64 = origin.0 + direction.0 * fraction;
        let y: f64 = origin.1 + direction.1 * fraction;
        (x.abs() - inner.0).max(0.0).hypot((y.abs() - inner.1).max(0.0)) > radius
    };
    if outside(0.0) || !outside(1.0) {
        return None;
    }
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..32 {
        let middle = (lo + hi) * 0.5;
        if outside(middle) {
            hi = middle;
        } else {
            lo = middle;
        }
    }
    Some((lo + hi) * 0.5)
}

pub(super) fn route(edge: &Edge, graph: &Graph, frames: &[Frame]) -> Reply<Vec<Point>> {
    let from = *frames.get(edge.source).ok_or("a GraphML connector has no source frame")?;
    let to = *frames.get(edge.target).ok_or("a GraphML connector has no target frame")?;
    let a = node_glyph(graph.nodes.get(edge.source).ok_or("a GraphML connector has no source")?);
    let b = node_glyph(graph.nodes.get(edge.target).ok_or("a GraphML connector has no target")?);
    let (begin, end, mut bends) = if let Some(path) = &edge.appearance.path {
        (
            plus(from.pin, source_point(path.source)),
            plus(to.pin, source_point(path.target)),
            path.bends.iter().copied().map(source_point).collect::<Vec<_>>(),
        )
    } else {
        (from.pin, to.pin, Vec::new())
    };
    if edge.source == edge.target && bends.is_empty() {
        let right = from.max().0 + 0.36;
        let above = from.max().1 + 0.36;
        bends.extend([(right, from.pin.1), (right, above), (from.pin.0, above)]);
    }
    let first = bends.first().copied().unwrap_or(end);
    let last = bends.last().copied().unwrap_or(begin);
    let mut route = Vec::with_capacity(bends.len() + 2);
    route.push(clip(from, a, begin, first));
    route.extend(bends);
    route.push(clip(to, b, end, last));
    Ok(route)
}

/// Build native local Geometry rather than borrowing a master's cached poses and paths. These
/// formulas make the outline follow the imported box and keep it resizable through a normal edit.
pub(super) fn write_node(sheet: &mut Sheet, glyph: Glyph, (width, height): Point) -> Reply<()> {
    let mut section = Section::new("Geometry", Some(0));
    if glyph == Glyph::Ellipse {
        let mut row = Row { ix: Some(1), row_type: Some(Arc::from("Ellipse")), ..Row::default() };
        for (name, axis, fraction, size) in [
            ("X", "Width", 0.5, width),
            ("Y", "Height", 0.5, height),
            ("A", "Width", 1.0, width),
            ("B", "Height", 0.5, height),
            ("C", "Width", 0.5, width),
            ("D", "Height", 1.0, height),
        ] {
            row.cells.insert(CellName::new(name), share(axis, fraction, size));
        }
        section.rows.push(Arc::new(row));
    } else {
        let outline = outline_vertices(glyph);
        for (index, (x, y)) in outline.iter().chain(outline.first()).copied().enumerate() {
            let kind = if index == 0 { "MoveTo" } else { "LineTo" };
            let ix = u32::try_from(index + 1).map_err(|_| "a GraphML shape's outline has too many points")?;
            let mut row = Row { ix: Some(ix), row_type: Some(Arc::from(kind)), ..Row::default() };
            row.cells.insert(CellName::new("X"), share("Width", x, width));
            row.cells.insert(CellName::new("Y"), share("Height", y, height));
            section.rows.push(Arc::new(row));
        }
        if glyph == Glyph::RoundRectangle {
            let amount = 0.15 * width.min(height);
            put(sheet, "Rounding", Cell::with_formula("MIN(Width,Height)*0.15", Some(Value::from_text(&number_text(amount)))).with_unit("IN"));
        }
    }
    sheet.sections.push(Arc::new(section));
    Ok(())
}

fn outline_vertices(glyph: Glyph) -> &'static [(f64, f64)] {
    match glyph {
        Glyph::Diamond => &[(0.0, 0.5), (0.5, 0.0), (1.0, 0.5), (0.5, 1.0)],
        Glyph::Hexagon => &[(0.0, 0.5), (0.25, 0.0), (0.75, 0.0), (1.0, 0.5), (0.75, 1.0), (0.25, 1.0)],
        Glyph::Parallelogram => &[(0.0, 0.0), (0.8, 0.0), (1.0, 1.0), (0.2, 1.0)],
        Glyph::Triangle => &[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0)],
        Glyph::Octagon => &[(0.0, 0.29), (0.29, 0.0), (0.71, 0.0), (1.0, 0.29), (1.0, 0.71), (0.71, 1.0), (0.29, 1.0), (0.0, 0.71)],
        Glyph::Trapezoid => &[(0.0, 0.0), (1.0, 0.0), (0.8, 1.0), (0.2, 1.0)],
        _ => &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
    }
}

pub(super) fn write_route(edge: &mut Shape, route: &[Point], fixed: bool) -> Reply<()> {
    let (Some((ax, ay)), Some((bx, by))) = (route.first().copied(), route.last().copied()) else {
        return Err("a GraphML connector has no path".to_owned());
    };
    let (dy, dx) = (by - ay, bx - ax);
    let (sin, cos) = dy.atan2(dx).sin_cos();
    let sheet = Arc::make_mut(&mut edge.sheet);
    if fixed {
        cell(sheet, "ConFixedCode", "2");
    }
    let section =
        sheet.sections.iter_mut().find(|section| section.name.as_str() == "Geometry").ok_or("a GraphML connector has no geometry section")?;
    let rows = &mut Arc::make_mut(section).rows;
    rows.clear();
    for (index, (x, y)) in route.iter().copied().enumerate() {
        let (x, y) = (x - ax, y - ay);
        let kind = if index == 0 { "MoveTo" } else { "LineTo" };
        let mut row = Row {
            ix: Some(u32::try_from(index).map_err(|_| "a GraphML path has too many points")?),
            row_type: Some(Arc::from(kind)),
            ..Row::default()
        };
        // A glued end may move even if the authored middle bends are held. Keep the final point on its native frame's end.
        let (x, y) = if index + 1 == route.len() {
            (share("Width", 1.0, dx.hypot(dy)), length_cell(0.0))
        } else {
            (length_cell(cos * x + sin * y), length_cell(-sin * x + cos * y))
        };
        row.cells.insert(CellName::new("X"), x);
        row.cells.insert(CellName::new("Y"), y);
        rows.push(Arc::new(row));
    }
    Ok(())
}
