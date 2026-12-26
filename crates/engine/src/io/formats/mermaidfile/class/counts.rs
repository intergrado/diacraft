//! The multiplicities of the relations: a text shape of its own beside each end of a line that has one, its place worked out on the route and tied to it by the formula of
//! its pin, as a label of a draw.io connector is.

use std::sync::Arc;

use diacraft_doc::{Cell, Document, Owner, Section, Shape, ShapeRef, ShapeType, Text, TextPart, Value};
use diacraft_mermaid::{ClassDiagram, End};
use kurbo::PathEl;

use super::lines::{Planned, reach};
use crate::draw::{Reader, path_on_page};
use crate::graphpage::cells::{points, put};
use crate::graphpage::instances::Instances;
use crate::graphpage::lettering::{Letters, Ruler, paragraphs};
use crate::graphpage::node;
use crate::graphpage::{Meter, NoMemory};
use crate::stencil::{length, length_formula, plain, text_row};

/// The most texts of a page that follow their lines.
const MOST_TIED: usize = 2_000;

/// The space a text leaves to its line and to the mark, in inches, and the room its box has past the width of its words, so that they are never broken.
const CLEAR: f64 = 0.05;
const SLACK: f64 = 0.02;

/// The size of its letters, in points.
const POINTS: f64 = 8.0;

/// What the model holds for one such text.
const COUNT_BYTES: usize = 32_768;

/// `ObjType` of a shape that is neither placeable nor routable: no route goes round it.
const NEITHER: f64 = 4.0;

/// Segments of one straight run are no shorter than this, and lie in one direction when their cross product is no more.
const SAME: f64 = 1.0e-9;

/// The text shapes of the multiplicities of a page.
#[derive(Default)]
pub(super) struct Counts {
    /// Each with the place of its relation among the planned ones.
    pub(super) made: Vec<(usize, Shape)>,
    /// How many of them do not follow their lines.
    pub(super) untied: u64,
}

/// Where a text stands beside a route: at what share of the way, how far left of it, and on the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Spot {
    pub(super) share: f64,
    pub(super) left: f64,
    pub(super) at: (f64, f64),
}

/// A straight run of a route.
#[derive(Clone, Copy, Debug)]
struct Leg {
    from: (f64, f64),
    /// The way it goes, one long.
    way: (f64, f64),
    length: f64,
}

/// What the texts are made with.
struct Maker<'a> {
    given: &'a mut Instances,
    ruler: &'a mut Ruler,
    meter: &'a mut Meter,
    counts: Counts,
}

impl Maker<'_> {
    /// The text of the multiplicity of `end`, at the end of the way `way` when `at_end`, else at its begin.
    fn count(&mut self, nth: usize, connector: u32, way: &[(f64, f64)], (end, at_end): (&End, bool)) -> Result<(), NoMemory> {
        if end.count.is_empty() {
            return Ok(());
        }
        self.meter.charge(COUNT_BYTES)?;
        let measured = self.ruler.size(&paragraphs(&end.count), &Letters { size: POINTS, ..Letters::USUAL });
        let size = (measured.0 + SLACK, measured.1);
        let Some(found) = spot(way, at_end, reach(end.mark), size) else { return Ok(()) };
        let tied = self.counts.made.len() < MOST_TIED;
        let pin = if tied {
            tied_pin(connector, found)
        } else {
            self.counts.untied = self.counts.untied.saturating_add(1);
            (length(found.at.0), length(found.at.1))
        };
        let shape = text_shape(self.given.next_id()?, &end.count, size, pin);
        self.counts.made.push((nth, shape));
        Ok(())
    }
}

/// Makes the multiplicities of the relations `planned`, whose connectors stand on the page in that order from the place `first`, routed.
pub(super) fn make(
    doc: &Document,
    page: u32,
    diagram: &ClassDiagram,
    (planned, first): (&[Planned], usize),
    given: &mut Instances,
    ruler: &mut Ruler,
    meter: &mut Meter,
) -> Result<Counts, NoMemory> {
    let mut maker = Maker { given, ruler, meter, counts: Counts::default() };
    let reader = Reader::new(doc);
    for (nth, (place, link)) in (first..).zip(planned).enumerate() {
        let Some(relation) = diagram.relations.get(link.relation) else { continue };
        if relation.left.count.is_empty() && relation.right.count.is_empty() {
            continue;
        }
        let at = u32::try_from(place).map_err(|_| NoMemory)?;
        let way = way_of(&path_on_page(&reader, &ShapeRef::top(Owner::Page(page), at)));
        for (end, is_left) in [(&relation.left, true), (&relation.right, false)] {
            // The left class is at the end of the line that is turned.
            maker.count(nth, link.id, &way, (end, is_left == link.line.is_turned))?;
        }
    }
    Ok(maker.counts)
}

/// `PinX` and `PinY` that follow the point of the path of the connector `connector` at `found`.
fn tied_pin(connector: u32, found: Spot) -> (Cell, Cell) {
    let arg = |n: f64| Value::number9(n).text().to_owned();
    let call = format!("POINTALONGPATH(Sheet.{connector}!Geometry1.Path,{},{})", arg(found.share), arg(found.left));
    (length_formula(&format!("PNTX(PAR({call}))"), found.at.0), length_formula(&format!("PNTY(PAR({call}))"), found.at.1))
}

/// A shape of the words `words` alone, of `size`, with no line, no fill and no margins.
fn text_shape(id: u32, words: &str, size: (f64, f64), (x, y): (Cell, Cell)) -> Shape {
    let mut sheet = node::sheet(size);
    for (name, value) in [("ObjType", NEITHER), ("LinePattern", 0.0), ("FillPattern", 0.0)] {
        put(&mut sheet, name, plain(value));
    }
    for margin in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
        put(&mut sheet, margin, length(0.0));
    }
    put(&mut sheet, "PinX", x);
    put(&mut sheet, "PinY", y);
    let mut characters = Section::new("Character", None);
    characters.rows.push(text_row("Character", 0, vec![("Size", points(POINTS))]));
    sheet.push_section(Arc::new(characters));
    let mut shape = Shape { kind: ShapeType::Shape, ..Shape::new(id) };
    shape.sheet = Arc::new(sheet);
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(words))], ..Text::default() }));
    shape
}

/// The points of a drawn path, one for the end of each of its steps.
fn way_of(path: &[PathEl]) -> Vec<(f64, f64)> {
    let point = |step: &PathEl| match *step {
        PathEl::MoveTo(p) | PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => Some((p.x, p.y)),
        PathEl::ClosePath => None,
    };
    path.iter().filter_map(point).collect()
}

/// Where a text of `size` stands beside the way through `way`: on the left of the way from its first point to its last, as far in from the end `at_end` says as the mark
/// reaches and a little more, or at the middle of the leg there when that leg is too short. `None` for a way of no length.
pub(super) fn spot(way: &[(f64, f64)], at_end: bool, mark: f64, size: (f64, f64)) -> Option<Spot> {
    let legs = legs(way);
    let total: f64 = legs.iter().map(|leg| leg.length).sum();
    let leg = if at_end { legs.last() } else { legs.first() }?;
    let is_upright = leg.way.1.abs() > leg.way.0.abs();
    let (half_along, half_across) = if is_upright { (size.1 / 2.0, size.0 / 2.0) } else { (size.0 / 2.0, size.1 / 2.0) };
    let wanted = mark + CLEAR + half_along;
    let along = if wanted > leg.length { leg.length / 2.0 } else { wanted };
    let left = CLEAR + half_across;
    let (share, on_leg) = if at_end { ((total - along) / total, leg.length - along) } else { (along / total, along) };
    let on = (leg.from.0 + leg.way.0 * on_leg, leg.from.1 + leg.way.1 * on_leg);
    Some(Spot { share, left, at: (on.0 - leg.way.1 * left, on.1 + leg.way.0 * left) })
}

/// The straight runs of the way through `points`.
fn legs(points: &[(f64, f64)]) -> Vec<Leg> {
    let mut legs: Vec<Leg> = Vec::new();
    for (from, to) in points.iter().zip(points.iter().skip(1)) {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let length = dx.hypot(dy);
        if !length.is_finite() || length <= SAME {
            continue;
        }
        let way = (dx / length, dy / length);
        match legs.last_mut() {
            Some(last) if (last.way.0 * way.1 - last.way.1 * way.0).abs() <= SAME && last.way.0 * way.0 + last.way.1 * way.1 > 0.0 => {
                last.length += length;
            }
            _ => legs.push(Leg { from: *from, way, length }),
        }
    }
    legs
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/mermaidfile/class/counts/tests.rs"]
mod tests;
