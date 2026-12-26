//! The connectors of a class diagram's relations: each an instance of a master of the class stencil, chosen by its marks, glued to the two whole shapes and
//! routed at right angles round the classes. A connector keeps the look of its master; only a mark its master does not draw, and a dash it does not have, are cells of its own.

use std::sync::Arc;

use diacraft_doc::{Cell, Connect, Document, Shape, Text, TextPart, Value};
use diacraft_mermaid::{ClassDiagram, ClassMark, Relation};

use super::boxes::Boxes;
use crate::draw::{Beside, EndGlue, ImportedEnd, imported_connector};
use crate::graphpage::arrange::{Drawn, Named};
use crate::graphpage::cells::{PER_INCH, put};
use crate::graphpage::instances::{Instances, Unmade, dress};
use crate::graphpage::lettering::{Letters, Ruler, letters_height, paragraphs, set_edge_block};
use crate::graphpage::node::{self, Bundles, Place};
use crate::graphpage::path::{self, append, follow_width};
use crate::graphpage::{Meter, NoMemory};
use crate::stencil::{master_name, plain};

/// What the model holds for a relation beside its text, and how often it holds that.
const LINK_BYTES: usize = 40_960;
const TEXT_COPIES: usize = 3;

/// The size of a label's letters, in points: the master's.
const LABEL_POINTS: f64 = 8.0;

/// The width of a connector's line, in points, and the size class of its marks, as the masters have them.
const WIDTH_POINTS: f64 = 0.75;
const MARK_SIZE: i64 = 2;

/// `LinePattern` of a dashed line.
const DASHED: f64 = 2.0;

/// The number of the line end that the custom mark of the Composition holds.
const CUSTOM_END: &str = "254";
const DIAMOND: &str = "line-end.filled-diamond";

/// The table, in its order: the first row either end of a relation has names the master. A relation with no mark is an association from its left to its
/// right class.
const TABLE: [Row; 4] = [
    Row { mark: ClassMark::Triangle, solid: "uml-class.generalization", dotted: "uml-class.realization", is_mark_at_begin: false },
    Row { mark: ClassMark::FilledDiamond, solid: "uml-class.composition", dotted: "uml-class.composition", is_mark_at_begin: true },
    Row { mark: ClassMark::HollowDiamond, solid: "uml-class.aggregation", dotted: "uml-class.aggregation", is_mark_at_begin: true },
    Row { mark: ClassMark::Arrow, solid: "uml-class.directed-association", dotted: "uml-class.dependency", is_mark_at_begin: false },
];
const PLAIN: &str = "uml-class.association";

/// The masters that are dashed by themselves.
const DASHED_MASTERS: [&str; 2] = ["uml-class.realization", "uml-class.dependency"];

/// A relation as the connector it becomes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Line {
    pub(super) master: &'static str,
    /// The classes at the begin and at the end, by their places in the diagram.
    pub(super) begin: usize,
    pub(super) end: usize,
    /// Whether the begin is the class the text names second.
    pub(super) is_turned: bool,
    /// The marks at the begin and at the end that the master does not draw itself.
    pub(super) marks: [Option<ClassMark>; 2],
    /// Whether the line is dotted and the master solid.
    pub(super) is_dashed_cell: bool,
}

/// A relation before it is drawn.
pub(super) struct Planned {
    pub(super) id: u32,
    pub(super) line: Line,
    /// The place of the relation in the diagram.
    pub(super) relation: usize,
    /// The size of its label, `(0, 0)` with none.
    pub(super) label: (f64, f64),
}

/// A row of the table: the mark, the master of a solid line and of a dotted one, and whether the class at the mark is at the begin.
struct Row {
    mark: ClassMark,
    solid: &'static str,
    dotted: &'static str,
    is_mark_at_begin: bool,
}

/// The connector that `relation` becomes.
pub(super) fn line(relation: &Relation) -> Line {
    let (left, right) = (&relation.left, &relation.right);
    let row = TABLE.iter().find(|row| left.mark == Some(row.mark) || right.mark == Some(row.mark));
    let (master, at_mark, other, is_mark_at_begin, is_mark_left) = match row {
        None => (PLAIN, left, right, true, true),
        Some(row) => {
            // The class at the mark is M, the left one when both have it; the other is N.
            let is_mark_left = left.mark == Some(row.mark);
            let (m, n) = if is_mark_left { (left, right) } else { (right, left) };
            let master = if relation.is_dotted { row.dotted } else { row.solid };
            (master, m, n, row.is_mark_at_begin, is_mark_left)
        }
    };
    let (begin, end) = if is_mark_at_begin { (at_mark, other) } else { (other, at_mark) };
    let is_turned = is_mark_at_begin != is_mark_left;
    let extra = row.and(other.mark);
    let marks = if is_mark_at_begin { [None, extra] } else { [extra, None] };
    let is_dashed_cell = relation.is_dotted && !DASHED_MASTERS.contains(&master);
    Line { master, begin: begin.class, end: end.class, is_turned, marks, is_dashed_cell }
}

/// How far in from its end the mark reaches, in inches: 0 with none.
pub(super) fn reach(mark: Option<ClassMark>) -> f64 {
    mark.map_or(0.0, |mark| diacraft_render::line_end_reach(i64::from(end_number(mark)), MARK_SIZE, WIDTH_POINTS / PER_INCH))
}

/// The number of the line end that draws `mark`, or one of its size for the custom end.
fn end_number(mark: ClassMark) -> u8 {
    match mark {
        ClassMark::Triangle => 14,
        ClassMark::HollowDiamond | ClassMark::FilledDiamond => 22,
        ClassMark::Arrow => 12,
    }
}

/// Gives each relation of `diagram` its `ID` and measures its label: what the layout needs of the connectors before they are made.
pub(super) fn plan(
    diagram: &ClassDiagram,
    boxes: &Boxes,
    given: &mut Instances,
    ruler: &mut Ruler,
    meter: &mut Meter,
) -> Result<(Vec<Planned>, Drawn), NoMemory> {
    let mut planned = Vec::with_capacity(diagram.relations.len());
    let mut drawn = Drawn::default();
    let mut bundles = Bundles::new();
    for (at, relation) in diagram.relations.iter().enumerate() {
        meter.charge(relation.label.len().saturating_mul(TEXT_COPIES).saturating_add(LINK_BYTES))?;
        let line = line(relation);
        let (Some(begin), Some(end)) = (boxes.classes.get(line.begin), boxes.classes.get(line.end)) else { continue };
        let id = given.next_id()?;
        let mut label = (0.0, 0.0);
        if !relation.label.is_empty() {
            label = ruler.size(&paragraphs(&relation.label), &Letters { size: LABEL_POINTS, ..Letters::USUAL });
            if line.begin != line.end {
                let size = (label.0, letters_height(label.1, LABEL_POINTS));
                drawn.names.push(Named { id, size, reach: reach(relation.left.mark).max(reach(relation.right.mark)) });
            }
        }
        drawn.unrouted.push(id);
        let glued = |shape| ImportedEnd { glue: EndGlue::Whole { shape }, at: (0.0, 0.0) };
        bundles.entry(node::between([glued(begin.id), glued(end.id)])).or_default().push(Beside { id, label });
        planned.push(Planned { id, line, relation: at, label });
    }
    drawn.bundles = bundles.into_values().filter(|bundle| bundle.len() > 1).collect();
    Ok((planned, drawn))
}

/// The connectors of `planned` between the classes at `places`, and the rows that glue them, in the order of the relations.
pub(super) fn make(
    doc: &mut Document,
    diagram: &ClassDiagram,
    boxes: &Boxes,
    places: &[Place],
    planned: &[Planned],
    given: &mut Instances,
    meter: &mut Meter,
) -> Result<(Vec<Shape>, Vec<Connect>), Unmade> {
    let mut shapes = Vec::with_capacity(planned.len());
    let mut glue = Vec::with_capacity(planned.len().saturating_mul(2));
    for link in planned {
        let line = link.line;
        let (Some(begin), Some(end)) = (boxes.classes.get(line.begin), boxes.classes.get(line.end)) else { continue };
        let (Some(from), Some(to), Some(relation)) = (places.get(line.begin), places.get(line.end), diagram.relations.get(link.relation)) else {
            continue;
        };
        let (at_begin, at_end) = node::facing(from, to, line.begin == line.end);
        let [first, second] = [(begin.id, at_begin), (end.id, at_end)].map(|(shape, at)| ImportedEnd { glue: EndGlue::Whole { shape }, at });
        let (mut connector, rows) = imported_connector(link.id, first, second);
        given.become_one(doc, meter, &mut connector, line.master)?;
        dress(&mut connector);
        write_marks(doc, &mut connector, line, given)?;
        if !relation.label.is_empty() {
            connector.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(relation.label.as_str()))], ..Text::default() }));
            set_edge_block(&mut connector);
        }
        straight(&mut connector, (at_begin, at_end));
        glue.extend(rows);
        shapes.push(connector);
    }
    Ok((shapes, glue))
}

/// Writes the marks the master does not draw, and the dash it does not have.
fn write_marks(doc: &mut Document, connector: &mut Shape, line: Line, given: &Instances) -> Result<(), Unmade> {
    let [begin, end] = line.marks;
    if [begin, end].contains(&Some(ClassMark::FilledDiamond)) {
        // The custom end is a master of its own, which the drawing may not have: the Composition's brings it.
        let diamond = crate::stencil::find_any(DIAMOND).ok_or(NoMemory)?;
        crate::stencil::ensure_master_in(doc, diamond, given.units()).map_err(|error| Unmade::Master(error.into()))?;
    }
    let sheet = Arc::make_mut(&mut connector.sheet);
    for (cell, mark) in [("BeginArrow", begin), ("EndArrow", end)] {
        let Some(mark) = mark else { continue };
        let value = match mark {
            ClassMark::FilledDiamond => Cell::with_formula(&format!("USE(\"{}\")", master_name(DIAMOND)), Some(Value::from_text(CUSTOM_END))),
            _ => plain(f64::from(end_number(mark))),
        };
        put(sheet, cell, value);
    }
    if line.is_dashed_cell {
        put(sheet, "LinePattern", plain(DASHED));
    }
    Ok(())
}

/// Draws `connector` straight from one end to the other until it is routed.
fn straight(connector: &mut Shape, (from, to): ((f64, f64), (f64, f64))) {
    let width = (to.0 - from.0).hypot(to.1 - from.1);
    let Some(rows) = path::rows(connector) else { return };
    append(rows, "MoveTo", (0.0, 0.0));
    append(rows, "LineTo", (width, 0.0));
    follow_width(rows, width);
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/mermaidfile/class/lines/tests.rs"]
mod tests;
