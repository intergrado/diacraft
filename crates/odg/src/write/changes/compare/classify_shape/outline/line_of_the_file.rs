//! What the element of a line of the file can say: the line between its two ends, and nothing else.

use std::sync::Arc;

use diacraft_doc::{Cell, Cells, Row, Sheet};

use super::super::super::{Node, Pair};
use super::element_of;
use crate::write::elements::groups::FRAME_TOLERANCE;
use crate::write::elements::own;
use crate::write::splice::shapes::poly;
use crate::write::splice::shapes::route::{Seg, without_hops};
use crate::write::{WriteError, WriteWork};

/// The words of the refusal of a line of the file that its element says no more.
const WORDS_A_FIGURE_NOW: &str = "a change of the outline of a line of the file, whose element is drawn from its two ends to the other";

/// **Refuses a shape of the file that its element would draw as something else**, once no other element was found for it ([`super::super::super::replaced`]):
///
/// * One that has no two ends any more, and is no group: a line to which a second segment was drawn, or that is a box now. Its element is written from the ends, which are gone.
/// * A line that is drawn as more, less or something else than the way from one end to the other, where the file has it as that way. A line that DiaCraft wrote for a figure that no outline says was
///   never that way, so its edits are saved as before, and so is one that this save makes a connector of, which has a path. A line jump is no other way ([`is_its_line_with_jumps`]).
pub(in crate::write::changes::compare::classify_shape) fn check_its_element_draws_it(
    pair: &Pair<'_>,
    work: &mut WriteWork,
) -> Result<(), WriteError> {
    if !own::is_segment(pair.base.shape) || own::is_drawn_group(pair.doc.shape) {
        return Ok(());
    }
    let is_a_line = || element_of(pair).as_deref() == Some("line") && !pair.becomes_connector();
    let lost_its_ends = !own::is_segment(pair.doc.shape);
    // The element is asked first: the rows of a connector, which has a path, are not walked.
    if lost_its_ends || (is_a_line() && is_drawn_otherwise(pair.base, pair.doc, &mut work.cells_compared)) {
        return Err(WriteError::Unsupported(WORDS_A_FIGURE_NOW));
    }
    Ok(())
}

/// Whether `was` is drawn as the way between its two ends and `now` is not, by an edit of its rows. (A width that was typed over moves the rows by their formulas and leaves them as they were.)
pub(in crate::write::changes::compare) fn is_drawn_otherwise(was: &Node<'_>, now: &Node<'_>, steps: &mut u64) -> bool {
    has_other_rows(&was.shape.sheet, &now.shape.sheet, steps)
        && is_its_line(was, steps)
        && !is_its_line(now, steps)
        && !is_its_line_with_jumps(now, steps)
}

/// Whether the outlines of the two sheets are others: a section, a row, a formula, or a number that no formula gives. Each row is a step of `steps`.
fn has_other_rows(was: &Arc<Sheet>, now: &Arc<Sheet>, steps: &mut u64) -> bool {
    if Arc::ptr_eq(was, now) {
        return false;
    }
    let outlines =
        |sheet: &Sheet| sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry" && !section.del).cloned().collect::<Vec<_>>();
    let same_cells = |a: &Cells, b: &Cells| {
        let said = |cell: &Cell| (cell.formula.text().map(str::to_owned), cell.formula.text().is_none().then(|| cell.value.clone()));
        a.len() == b.len() && a.iter().all(|(name, cell)| b.get(name).is_some_and(|other| said(cell) == said(other)))
    };
    let (was, now) = (outlines(was), outlines(now));
    was.len() != now.len()
        || was.iter().zip(&now).any(|(a, b)| {
            *steps = steps.saturating_add(a.rows.len() as u64);
            let same_row = |(a, b): (&Arc<Row>, &Arc<Row>)| a.row_type == b.row_type && a.del == b.del && same_cells(&a.cells, &b.cells);
            a.rows.len() != b.rows.len() || !same_cells(&a.cells, &b.cells) || !a.rows.iter().zip(&b.rows).all(same_row)
        })
}

/// Whether the shape is drawn as the straight way from one of its ends to the other: one outline that is shown, of lines alone, whose points are all on that way and reach both ends.
fn is_its_line(node: &Node<'_>, steps: &mut u64) -> bool {
    let sheet = &node.shape.sheet;
    let (Some([begin, end]), Some(way)) = (own::ends(sheet, &node.outer), poly::way_of(sheet, &node.outer, steps)) else { return false };
    let points: Option<Vec<(f64, f64)>> = way.iter().map(|seg| if let Seg::Move(p) | Seg::Line(p) = seg { Some(*p) } else { None }).collect();
    let near = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).hypot(a.1 - b.1) <= FRAME_TOLERANCE;
    let along = (end.0 - begin.0, end.1 - begin.1);
    let length = along.0.hypot(along.1);
    let on_it = |p: &(f64, f64)| {
        let from = (p.0 - begin.0, p.1 - begin.1);
        let (on, off) = (from.0 * along.0 + from.1 * along.1, from.0 * along.1 - from.1 * along.0);
        near(*p, begin) || near(*p, end) || (off.abs() <= FRAME_TOLERANCE * length && (0.0..=length * length).contains(&on))
    };
    points.is_some_and(|points| {
        let ends = points.first().zip(points.last());
        points.iter().all(on_it) && ends.is_some_and(|(a, b)| (near(*a, begin) && near(*b, end)) || (near(*a, end) && near(*b, begin)))
    })
}

/// Whether the shape is a connector of a master that runs straight from one of its ends to the other, with line jumps on the way. The file may have such a member of a group as a line, since its route cells are the
/// master's. **A jump rides in DiaCraft's data**, as one of a connector with a path does: it comes and goes with the line that it jumps. A shape of no master has none, so an arc on it is a figure.
fn is_its_line_with_jumps(node: &Node<'_>, steps: &mut u64) -> bool {
    let sheet = &node.shape.sheet;
    if node.shape.master.is_none() && node.shape.master_shape.is_none() {
        return false;
    }
    let (Some([begin, end]), Some(way)) = (own::ends(sheet, &node.outer), without_hops(sheet, &node.outer, steps)) else { return false };
    let near = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).hypot(a.1 - b.1) <= FRAME_TOLERANCE;
    matches!(way.as_slice(), [Seg::Move(a), Seg::Line(b)] if (near(*a, begin) && near(*b, end)) || (near(*a, end) && near(*b, begin)))
}

#[cfg(test)]
#[path = "../../../../../../../../unit-tests/crates/odg/src/write/changes/compare/classify_shape/outline/line_of_the_file/tests.rs"]
mod tests;
