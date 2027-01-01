//! The connection points of a new picture as the `draw:glue-point` elements of its frame.
//!
//! A frame has the four points ODF gives every shape, at the middles of its sides, which the reader gives back as the rows 0 to 3. A picture whose rows are others (a picture of a VSDX file has its points
//! where its author put them) says each of them with an element, as a drawn line does, and its style says that they are its own (`diacraft:glue="own"`): a connector glued to one ends
//! there in other programs too, whatever its number.

use diacraft_doc::Sheet;

use super::model_points::as_it_stood;
use crate::read::{Boxed, Place};
use crate::write::elements::geometry::{GlueFrame, GluePoint, glue_point_attributes, glue_points_of};
use crate::write::elements::shapes::picture_text::linked::shows_picture;
use crate::write::elements::shapes::{AsRead, Editor, KeptMarkup, Kind, NewShape, WriteError, rebuilt_connection, standard_connection};
use crate::write::markup::emit::Pfx;
use crate::write::splice::shapes::glue::way_as_said;

/// The points the picture `n` writes, one for each row of its `Connection` section, row r with the id r + 4, and the frame LibreOffice measures them in. `None` for any other shape, for a picture whose rows
/// its markup gives back as they are ([`rebuilt_connection`]), and for one whose rows no element can say.
pub(in crate::write::elements::shapes) fn of(n: &NewShape, model_path: bool) -> Option<(Vec<GluePoint>, GlueFrame)> {
    let sheet = &*n.shape.sheet;
    if !shows_picture(&n.shape) || standard_connection(sheet) || rebuilt_connection(sheet, model_path) {
        return None;
    }
    let frame = GlueFrame::on_page(sheet, n.outer_turn.then(sheet)?, Boxed::Frame)?;
    let points = glue_points_of(sheet)?;
    let said = points.iter().enumerate().all(|(row, point)| glue_point_attributes(row.saturating_add(4), point, &frame).is_some());
    said.then_some((points, frame))
}

/// Puts the elements of the points of `n` ([`of`]) in `out`, after the frame's content and what the frame keeps of its file: LibreOffice reads none that stands before the picture. Nothing for another shape.
/// `read` is what the picture was read with, for one of a file.
pub(in crate::write::elements::shapes) fn put(
    ed: &mut Editor<'_, '_>,
    out: &mut KeptMarkup,
    (n, read): (&NewShape, Option<&AsRead>),
    pfx: &Pfx,
) -> Result<(), WriteError> {
    if let Some((mut points, frame)) = of(n, ed.work.model_path) {
        ed.work.charge_steps(points.len())?;
        if let Some(read) = read {
            let mut steps = 0;
            let was = as_it_stood(&n.shape.sheet, (read, Kind::Picture), out.read_mirrors, frame.size, &mut steps);
            ed.work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX))?;
            leave_as_said(&mut points, &n.shape.sheet, &was.place);
        }
        out.after.push_str(&ed.glue_elements_of(points.iter().enumerate(), &frame, pfx)?);
    }
    Ok(())
}

/// Turns the way out of each of `points`, the rows of `sheet` in order, round where the element its file had says the other way along the same line, through the picture: the cells of a point and its place
/// read as the way out of the shape. `was` is how the picture stood on the page when the file was read.
fn leave_as_said(points: &mut [GluePoint], sheet: &Sheet, was: &Place) {
    let rows = sheet.sections.iter().filter(|s| s.name.as_str() == "Connection").flat_map(|s| s.rows.iter()).filter(|row| !row.del);
    for ((ix, point), row) in points.iter_mut().enumerate().zip(rows) {
        let (Some(way), Some(word)) = (point.way, way_as_said(row, ix.saturating_add(4))) else { continue };
        let own = was.local_direction(word);
        if own.0 * way.0 + own.1 * way.1 < 0.0 {
            point.way = Some((0.0 - way.0, 0.0 - way.1));
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/elements/shapes/connection_points/picture_glue/tests.rs"]
mod tests;
