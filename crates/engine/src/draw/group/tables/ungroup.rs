//! What Ungroup does to a table before its members leave it (`docs/commands/shapes.md`, "A table of an OpenDocument drawing"): each cell whose four sides one solid, opaque look covers takes that look as
//! its own line, so a cell moved afterwards keeps its frame, and the lines of that look lose what only such cells draw.
//!
//! **Nothing is drawn twice where it shows.** A dashed or see-through line is never given to a cell. A stretch beside a cell that did not take the look stays in the lines, which are drawn over the cells,
//! where a second solid line on the same place cannot be seen.

mod cover;
mod strokes;

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, MemberMark, Shape, ShapeList, ShapeRef, TableMark};
use diacraft_odg::table::MAX_TABLE_CELLS;

use self::cover::{Piece, Plan, plan};
use self::strokes::Frame;
use crate::draw::{Problem, shape_mut};

/// The cells of a line that a cell takes from the lines of its look.
const PEN_CELLS: [&str; 4] = ["LinePattern", "LineColor", "LineWeight", "LineColorTrans"];

/// The most strokes of a table's lines that are looked at: a table of the most cells has four lines beside each.
const MOST_STROKES: usize = 4 * MAX_TABLE_CELLS;

/// The thinnest line drawn, in inches (0.26 mm): a run ends half of the crossing line past its corner, and no crossing line counts thinner than this.
const HAIRLINE: f64 = 0.26 / 25.4;

/// A cell of the table: its place among the members and its four sides.
struct CellSides {
    member: usize,
    sides: [Piece; 4],
}

/// The lines of one look that a cell may take: their place among the members and their strokes.
struct Pen {
    member: usize,
    strokes: Vec<Piece>,
}

/// What a table holds that the cells' lines are worked out from, and the widest of all its lines, in inches.
struct Parts {
    boxes: Vec<CellSides>,
    pens: Vec<Pen>,
    widest: f64,
}

/// The members of one table after its cells took their lines, and the `ID`s of the lines that were left with nothing.
struct Framed {
    members: ShapeList,
    gone: Vec<u32>,
}

/// Gives each cell of a table among `groups` the line of its look, when one look covers all its sides, and takes from the lines what those cells draw. → the `ID`s of the lines that are left with
/// nothing, which are no longer members of their tables.
pub(crate) fn take_lines(doc: &mut Document, page: u32, groups: &[(u32, ShapeRef)]) -> Result<Vec<u32>, Problem> {
    let mut gone = Vec::new();
    for (_, at) in groups {
        let Some(framed) = doc.shape(at).and_then(|group| lined(group)) else { continue };
        let group = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the table went away"))?;
        group.children = framed.members;
        gone.extend(framed.gone);
    }
    Ok(gone)
}

/// The members of the table `group` after its cells took their lines; `None` for a group that is no table, and for one whose cells take nothing.
fn lined(group: &Shape) -> Option<Framed> {
    group.ext.get().and_then(|data| TableMark::of(&data.odf))?;
    let frame = Frame::of(group)?;
    let Parts { boxes, pens, widest } = parts_of(group, &frame)?;
    let least = frame.least(widest);
    let sides: Vec<[Piece; 4]> = boxes.iter().map(|cell| cell.sides).collect();
    let strokes: Vec<&[Piece]> = pens.iter().map(|pen| pen.strokes.as_slice()).collect();
    let plan = plan(&sides, &strokes, least);
    plan.taken.iter().any(Option::is_some).then(|| applied(group, &frame, &boxes, &pens, &plan)).flatten()
}

/// The cells of the table and the lines a cell may take; `None` for a table larger than one that is drawn from its cells, which is left as it is.
fn parts_of(group: &Shape, frame: &Frame) -> Option<Parts> {
    let mut parts = Parts { boxes: Vec::new(), pens: Vec::new(), widest: HAIRLINE };
    let mut strokes = 0_usize;
    for (member, shape) in group.children.iter().enumerate() {
        match shape.ext.get().and_then(|data| MemberMark::of(&data.odf)) {
            Some(MemberMark::Cell(_)) => parts.boxes.extend(frame.sides(shape).map(|sides| CellSides { member, sides })),
            Some(MemberMark::Lines) => {
                // A stroke reaches past its end by half of the line that crosses it, of whatever look.
                let width = number(shape, "LineWeight").unwrap_or(0.0).max(0.0);
                parts.widest = parts.widest.max(width);
                let Some(read) = is_solid(shape).then(|| frame.strokes(shape)).flatten() else { continue };
                strokes = strokes.saturating_add(read.len());
                parts.pens.push(Pen { member, strokes: read });
            }
            None => {}
        }
    }
    (parts.boxes.len() <= MAX_TABLE_CELLS && strokes <= MOST_STROKES).then_some(parts)
}

/// Whether the lines of `member` are solid and hide what is under them.
fn is_solid(member: &Shape) -> bool {
    number(member, "LinePattern") == Some(1.0) && number(member, "LineColorTrans").is_none_or(|clear| clear == 0.0)
}

/// The number of the cell `name` of `shape`.
fn number(shape: &Shape, name: &str) -> Option<f64> {
    shape.sheet.cell(name)?.value.as_ref()?.number().filter(|n| n.is_finite())
}

/// The members of `group` with each taken line on its cell, each pen's lines cut down and lines with nothing left out; `None` when a cell refuses its line, and then the table is left as it is.
fn applied(group: &Shape, frame: &Frame, boxes: &[CellSides], pens: &[Pen], plan: &Plan) -> Option<Framed> {
    let mut members: Vec<Option<Arc<Shape>>> = group.children.iter().map(|member| Some(Arc::clone(member))).collect();
    let mut gone = Vec::new();
    for (cell, taken) in boxes.iter().zip(&plan.taken) {
        let Some(pen) = taken.and_then(|pen| pens.get(pen)).and_then(|pen| group.children.get(pen.member)) else { continue };
        if let Some(member) = members.get_mut(cell.member).and_then(Option::as_mut) {
            give_line(Arc::make_mut(member), pen)?;
        }
    }
    for (pen, left) in pens.iter().zip(&plan.left) {
        let (Some(left), Some(slot)) = (left, members.get_mut(pen.member)) else { continue };
        if left.is_empty() {
            gone.extend(slot.take().map(|member| member.id));
        } else if let Some(member) = slot.as_mut() {
            frame.write_strokes(Arc::make_mut(member), left);
        }
    }
    Some(Framed { members: ShapeList::from_vec(members.into_iter().flatten().collect()), gone })
}

/// Puts on `cell` the line that the lines `pen` draw, all of its cells; `None` when the sheet refuses one, as one that holds its most cells does.
fn give_line(cell: &mut Shape, pen: &Shape) -> Option<()> {
    // The counted sheet moves what the shape holds among its cells, and DiaCraft does not read, with the cells.
    let mut sheet = cell.counted_sheet();
    for name in PEN_CELLS {
        let addr = CellAddr::direct(name);
        match pen.sheet.cell(name) {
            Some(value) => {
                sheet.set_cell(&addr, value.clone()).ok()?;
            }
            None => {
                sheet.remove_cell(&addr);
            }
        }
    }
    Some(())
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/group/tables/ungroup/tests.rs"]
mod tests;
