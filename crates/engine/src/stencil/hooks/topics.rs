//! The topic commands of the brainstorming topics: what Add Subtopic, Add Peer Topic and Change Topic Shape... do
//! when a person chooses them on a main topic or a topic.
//!
//! Each runs in one undo step on a copy of the drawing, and an error leaves the drawing as it was. The rules are the spec's
//! a topic with no parent is refused in words. Add Multiple Subtopics... and Move Topic to
//! New Page... are not built, and their rows stay greyed (`docs/gaps.md`).

use diacraft_doc::{CellAddr, Document, RowKey};

use crate::draw::actions::Handler;
use crate::draw::sheet::{Write, apply};
use crate::draw::{Problem, add_connector, drop_shape, facing_ends, move_shapes, shape_corners, shape_frame, units_per_inch};
use crate::sheetview::Target;
use crate::stencil::{builtin_of_shape, find_master};

pub(in crate::stencil) const ADD_SUBTOPIC: Handler = Handler { key: "add_subtopic", word: "add_subtopic", run: add_subtopic };
pub(in crate::stencil) const ADD_PEER: Handler = Handler { key: "add_peer_topic", word: "add_peer_topic", run: add_peer };
pub(in crate::stencil) const NEXT_OUTLINE: Handler = Handler { key: "change_topic_shape", word: "change_topic_shape", run: next_outline };

/// The outlines of a main topic, by their number in its list.
pub(in crate::stencil) const MAIN_LOOKS: [u8; 4] = [1, 2, 3, 4];
/// The outlines of a topic, by their number in its list.
pub(in crate::stencil) const TOPIC_LOOKS: [u8; 6] = [1, 2, 3, 5, 6, 7];

/// The master a subtopic and a peer topic are drops of.
const TOPIC: &str = "brainstorming.topic";
/// The room between a topic and the next one, in inches on paper.
const GAP: f64 = 0.25;
/// The most subtopics a topic is given room for in one row: past it the next one stands on the last place.
const MAX_ROW: usize = 64;

/// The box of a shape on the page: left, bottom, right and top.
fn bounds(doc: &Document, page: u32, id: u32) -> Result<(f64, f64, f64, f64), Problem> {
    let corners = shape_corners(doc, page, id).ok_or_else(|| Problem::bad(format!("shape {id} is not on page {page}")))?;
    let mut out = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for p in &corners {
        out = (out.0.min(p.0), out.1.min(p.1), out.2.max(p.0), out.3.max(p.1));
    }
    Ok(out)
}

/// The shapes the connectors that begin on `id` end on: its subtopics.
fn children(doc: &Document, page: u32, id: u32) -> Vec<u32> {
    let Some(sheet) = doc.page(page) else { return Vec::new() };
    let ends = |cell: &str, to: u32| -> Vec<u32> {
        sheet.connects.iter().filter(|c| c.to_sheet == to && c.from_cell.as_deref() == Some(cell)).map(|c| c.from_sheet).collect()
    };
    let lines = ends("BeginX", id);
    sheet
        .connects
        .iter()
        .filter(|c| lines.contains(&c.from_sheet) && c.from_cell.as_deref() == Some("EndX") && c.to_sheet != id)
        .map(|c| c.to_sheet)
        .collect()
}

/// The parent of `id`: the shape the begin of a connector that ends on it is glued to.
fn parent(doc: &Document, page: u32, id: u32) -> Option<u32> {
    let sheet = doc.page(page)?;
    let line = sheet.connects.iter().find(|c| c.to_sheet == id && c.from_cell.as_deref() == Some("EndX"))?.from_sheet;
    sheet.connects.iter().find(|c| c.from_sheet == line && c.from_cell.as_deref() == Some("BeginX")).map(|c| c.to_sheet)
}

/// Drops a Topic and joins it to `parent`, its centre where `place` puts it for the width and the height that the Topic has on this page (the drop gives a topic its size): → the
/// new topic's `ID`. `near` is where it is dropped before it is moved there.
fn topic_under(doc: &mut Document, page: u32, parent: u32, near: (f64, f64), place: impl FnOnce(f64, f64) -> (f64, f64)) -> Result<u32, Problem> {
    let spec = find_master(TOPIC).ok_or_else(|| Problem::failed("the Topic master is not built in"))?;
    let made = drop_shape(doc, page, spec, near.0, near.1)?;
    let frame = shape_frame(doc, page, made.id).ok_or_else(|| Problem::failed("the new topic went away"))?;
    let (x, y) = place(frame.width, frame.height);
    move_shapes(doc, page, &[made.id], x - frame.pin_x, y - frame.pin_y)?;
    // The line of a topic stands at the points that face each other, which it names.
    let (from, to) = facing_ends(doc, page, parent, made.id)?;
    add_connector(doc, page, &from, &to)?;
    Ok(made.id)
}

/// The room between topics in drawing units.
fn gap(doc: &Document, page: u32) -> f64 {
    GAP * units_per_inch(doc, page)
}

fn add_subtopic(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let (left, bottom, right, _) = bounds(doc, page, id)?;
    let gap = gap(doc, page);
    let middle = (left + right) / 2.0;
    // As far right as the subtopics already there reach.
    let reached: Vec<f64> =
        children(doc, page, id).into_iter().take(MAX_ROW).filter_map(|child| bounds(doc, page, child).ok()).map(|(_, _, right, _)| right).collect();
    topic_under(doc, page, id, (middle, bottom), |wide, high| {
        let x = reached.iter().fold(middle, |x, right| x.max(right + gap + wide / 2.0));
        (x, bottom - gap * 2.0 - high / 2.0)
    })
    .map(|_| ())
}

fn add_peer(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let up = parent(doc, page, id)
        .ok_or_else(|| Problem::bad(format!("topic {id} has no parent topic to add a peer under: add a subtopic to its parent instead")))?;
    let (_, bottom, right, top) = bounds(doc, page, id)?;
    let gap = gap(doc, page);
    let middle = (bottom + top) / 2.0;
    topic_under(doc, page, up, (right, middle), |wide, _| (right + gap + wide / 2.0, middle)).map(|_| ())
}

fn next_outline(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let looks: &[u8] = match builtin_of_shape(doc, page, id).map(|spec| spec.id) {
        Some("brainstorming.main-topic") => &MAIN_LOOKS,
        Some("brainstorming.topic") => &TOPIC_LOOKS,
        _ => return Err(Problem::bad(format!("shape {id} is not a brainstorming topic"))),
    };
    let now = super::shape_number(doc, page, id, &CellAddr::in_row("User", None, RowKey::name("shapelook"), "Value")).unwrap_or(0.0);
    let at = looks.iter().position(|look| f64::from(*look) == now);
    let next = at.map_or(looks.first(), |at| looks.get(at + 1).or(looks.first())).copied().unwrap_or(1);
    let write = |section: &str, text: String| Write {
        target: Target::Shape { id, page: Some(page), master: None },
        addr: CellAddr::in_row(section, None, RowKey::name("shapelook"), "Value"),
        text,
        force: false,
    };
    apply(doc, &[write("User", next.to_string()), write("Property", format!("\"{next}\""))], true).map(|_| ())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/hooks/topics/tests.rs"]
pub(super) mod tests;
