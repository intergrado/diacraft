//! The connection points that a file gave a group or a line, in a save into a file that lacks the shape: one that an undo brought back after a save took it out, or a copy.
//!
//! Each is a `draw:glue-point` element, by whose number a connector names it. LibreOffice measures those of a group on the box of its members, and those of a `draw:line` on the box of its two ends:
//! an element that still says the place of its row is written as the file had it, and one that does not is written anew. The shape's data has the rows, whatever the elements say. The shapes of other
//! kinds have their points otherwise: a custom shape lists them in its geometry, and a picture has an element of the save's own for each.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Owner, Page, RawElement, RawNode, Shape};

use super::group_points::share_of;
use crate::read::{Boxed, Place};
use crate::write::WriteWork;
use crate::write::changes::compare::PageDiff;
use crate::write::elements::geometry::{GlueFrame, GlueRow, LineBox, glue_rows_of, line_rows_of, point_of};
use crate::write::elements::groups::{self, Span};
use crate::write::elements::own;
use crate::write::elements::shapes::{Editor, GroupPoint, KeptMarkup, Kind, LineGlue, NewShape, WriteError, local_of};
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::{self, ScanPage};
use crate::write::splice::shapes::glue::again::{Again, Rows};

/// The points of a shape that a file gave it, in the box LibreOffice measures its elements in.
#[derive(Clone, Debug)]
pub(crate) struct FilePoints {
    points: Vec<GlueRow>,
    frame: GlueFrame,
    /// Whether the elements of the file say the places of the rows they made, whatever the box is: a group that stands as the reader makes one of its members.
    stands: bool,
}

impl FilePoints {
    /// Whether the save writes an element with the number of the row `row`.
    pub(super) fn has(&self, row: u32) -> bool {
        usize::try_from(row).is_ok_and(|row| point_of(&self.points, row).is_some())
    }
}

/// The `draw:glue-point` elements that the shape keeps of its file.
fn elements_of(shape: &Shape) -> impl Iterator<Item = &RawElement> {
    shape.ext.get().into_iter().flat_map(|data| data.odf.kept.kept.iter()).filter_map(|placed| match &placed.node {
        RawNode::Element(el) if local_of(&el.name) == "glue-point" => Some(el),
        _ => None,
    })
}

/// Whether the shape keeps a `draw:glue-point` element of the file it was read from.
pub(in crate::write) fn has_elements(shape: &Shape) -> bool {
    elements_of(shape).next().is_some()
}

/// Finds the points of the new groups of the page `of` that keep elements of a file, `diff` its change.
pub(super) fn find_of_groups(of: &Page, diff: &PageDiff, work: &mut WriteWork) -> Result<(), WriteError> {
    work.charge_steps(diff.new.len())?;
    let keeps = |n: &NewShape| own::is_drawn_group(&n.shape) && has_elements(&n.shape);
    if !diff.new.iter().any(keeps) {
        return Ok(());
    }
    let boxes = super::group_points::boxes(of, diff, work)?;
    let inside = groups::spans_inside(&diff.new, &mut work.group_boxes)?;
    for ((n, members), inside) in diff.new.iter().zip(boxes).zip(inside).filter(|((n, _), _)| keeps(n)) {
        let Span::Box(members) = members else { continue };
        let is_upright = n.outer_turn.then(&n.shape.sheet).is_some_and(own::PageTurn::is_upright);
        let stands = is_upright && groups::check_frame(n, inside).is_ok_and(|is_box| is_box);
        work.charge_steps(n.shape.sheet.sections.iter().map(|section| section.rows.len()).sum())?;
        if let Some(points) = of_group(n, members) {
            work.group_points.of_file.insert((of.id, n.shape.id), FilePoints { stands, ..points });
        }
    }
    Ok(())
}

/// The points of the new group `n` that it has elements of a file for, in the box `members` that its members take up on the page.
fn of_group(n: &NewShape, members: (f64, f64, f64, f64)) -> Option<FilePoints> {
    let sheet = &*n.shape.sheet;
    let map = own::compose(&n.outer, &own::local_to_parent(sheet)?);
    let (w, h) = (own::cell_number(sheet, "Width")?, own::cell_number(sheet, "Height")?);
    let numbers: HashSet<usize> =
        elements_of(&n.shape).filter_map(|el| el.attrs.iter().find(|(name, _)| local_of(name) == "id")?.1.trim().parse().ok()).collect();
    let on_page = |(x, y): (f64, f64)| map.apply(x, y);
    let zero = on_page((0.0, 0.0));
    let points = glue_rows_of(sheet)?.into_iter().filter(|row| row.row >= 4 && numbers.contains(&row.row)).filter_map(|GlueRow { row, point }| {
        let place = on_page((point.x * w, point.y * h));
        let way = point.way.map(on_page).map(|tip| (tip.0 - zero.0, tip.1 - zero.1));
        let shared = share_of(&GroupPoint { row: u32::try_from(row).ok()?, place, way }, members);
        Some(GlueRow { row, point: shared })
    });
    let place = Place { angle: 0.0, flip: (false, false), boxed: Boxed::Frame };
    let frame = GlueFrame { place, size: (members.2 - members.0, members.3 - members.1) };
    Some(FilePoints { points: points.collect(), frame, stands: false })
}

/// The points of the line `n` that is a line of another program, whose rows past the four standard ones have elements of their own numbers.
fn of_line(n: &NewShape, steps: &mut u64) -> Option<FilePoints> {
    if !matches!(LineGlue::of(n, Kind::Line, steps)?, LineGlue::Standard) {
        return None;
    }
    let (points, frame) = line_rows_of(&n.shape.sheet, &n.outer, LineBox::Ends, steps)?;
    // (The frame is the box itself, upright on the page, and not the frame of a line, which runs along its width.)
    let frame = GlueFrame { place: Place { boxed: Boxed::Frame, ..frame.place }, ..frame };
    Some(FilePoints { points, frame, stands: false })
}

/// Puts the elements that the group or the line `n` keeps of its file into `out`, before its members or its text. One whose place no element can say is left for the note.
pub(in crate::write::elements::shapes) fn put(
    ed: &mut Editor<'_, '_>,
    (n, kind): (&NewShape, Kind),
    (page, pfx): (&ScanPage, &Pfx),
    out: &mut KeptMarkup,
) -> Result<(), WriteError> {
    if !matches!(kind, Kind::Group | Kind::Line) || !has_elements(&n.shape) {
        return Ok(());
    }
    let mut steps = 0;
    let found = match (kind, n.at.owner) {
        (Kind::Group, Owner::Page(page)) => ed.work.group_points.of_file.get(&(page, n.shape.id)).cloned(),
        (Kind::Line, _) => of_line(n, &mut steps),
        _ => None,
    };
    let section = n.shape.sheet.sections.iter().find(|section| section.name.as_str() == "Connection");
    let (Some(found), Some(section)) = (found, section) else { return Ok(()) };
    ed.work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX).saturating_add(section.rows.len()))?;
    let rows: HashMap<usize, _> =
        section.rows.iter().filter(|row| !row.del).filter_map(|row| Some((usize::try_from(row.ix?).ok()?, &**row))).collect();
    let rows = Rows { rows, points: &found.points, frame: &found.frame, stands: found.stands, is_line: kind == Kind::Line };
    for el in elements_of(&n.shape) {
        ed.work.charge_attribute(ed.limits)?;
        if ed.name_uri(el, page, pfx).is_some_and(|uri| uri != scan::DRAW_URI) {
            continue;
        }
        let text = match rows.again(&el.attrs, pfx) {
            Again::AsItWas => ed.kept_element(el, page, pfx)?.map(|(text, _)| text),
            Again::Anew(text) => Some(text),
            Again::Gone => Some(String::new()),
            Again::Unsaid => None,
        };
        let Some(text) = text else { continue };
        ed.work.charge_copy(text.len(), ed.limits)?;
        out.before.push_str(&text);
        out.put_back = out.put_back.saturating_add(1);
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/elements/shapes/connection_points/file_points/tests.rs"]
mod tests;
