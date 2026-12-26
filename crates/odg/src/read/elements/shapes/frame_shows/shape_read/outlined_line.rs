//! A line in a group that the file has as the outline it draws: where another program moved it to, and what of it the group is measured by.

use diacraft_doc::Value;

use super::super::master_outline::{Unsettled, segment_sections};
use super::super::number_of;
use super::super::shape_state::ShapeRead;
use crate::error::OdgError;
use crate::ext::payload::Tier2;
use crate::ext::tier3::{FRAME_TOLERANCE, carries_segment, segment_sheet};
use crate::paper::of_paper;
use crate::read::elements::shapes::{Bounds, turned};
use crate::read::values::cells;
use crate::read::{Affine, Kindof, Reader};
use crate::write::elements::own;
use crate::write::splice::shapes::poly;

/// The cells of a line's places along the page and up it.
const PLACES: [[&str; 3]; 2] = [["PinX", "BeginX", "EndX"], ["PinY", "BeginY", "EndY"]];

/// **An outline that another program moved, with its group or alone, takes the line with it**: the outline has the size that the data draws it at, and stands elsewhere. The line between the ends of a figure, as
/// a group held it before, was moved so too. The places the data holds are moved by what lies between the box the writer gave the outline and the one it has, both on the file's grid; whether it is still the
/// same outline is judged after this (`ext::tier3`). Nothing for a shape of the page, whose moved outline is the shape that its markup says, and for one that stands where it was.
///
/// The data is first given the sections that are its master's (`unsettled`), which both this and the judgement draw the line by.
pub(super) fn follow_the_move(
    r: &mut Reader,
    state: &ShapeRead<'_, '_, '_, '_>,
    (unsettled, tier2): (&Unsettled, &mut Tier2),
) -> Result<(), OdgError> {
    segment_sections(r, unsettled, tier2)?;
    if state.sc.depth == 0 || !matches!(state.kind, Kindof::Polyline | Kindof::Path) || !carries_segment(tier2) {
        return Ok(());
    }
    let Some(carried) = segment_sheet(tier2) else { return Ok(()) };
    let (mut steps, page) = (0, state.pcx.height);
    let placed = poly::outline_of(&carried, &Affine::IDENTITY, &mut steps).and_then(|outline| poly::placed(&outline.segs, outline.filled, page));
    r.take_items(usize::try_from(steps).unwrap_or(usize::MAX))?;
    let markup = |name: &str| number_of(&state.sheet, name);
    let left = markup("PinX").zip(markup("LocPinX")).map(|(pin, place)| pin - place);
    let bottom = markup("PinY").zip(markup("LocPinY")).map(|(pin, place)| pin - place);
    let (Some(placed), Some(left), Some(bottom), Some(width), Some(height)) = (placed, left, bottom, markup("Width"), markup("Height")) else {
        return Ok(());
    };
    let [(_, was_left), (_, was_top), (_, was_width), (_, was_height)] = placed.frame();
    let near = |a: f64, b: f64| (a - b).abs() <= of_paper(FRAME_TOLERANCE);
    let by = [left - was_left, bottom - (page - was_top - was_height)];
    if !(near(width, was_width) && near(height, was_height)) || by.iter().all(|way| near(*way, 0.0)) {
        return Ok(());
    }
    for (names, way) in PLACES.iter().zip(by) {
        for name in names {
            if let Some(cell) = tier2.cells.get_mut(*name)
                && let Some(value) = cell.value.as_ref().and_then(Value::number)
            {
                cell.value = Some(cells::number(value + way));
            }
        }
    }
    Ok(())
}

/// **The line takes up its two ends in the group round it**, as a line between them does, and not the box of its outline: a group is measured by the ends of its lines in the drawing, and so its frame reads back
/// as it is. Gives whether the shape is such a line: DiaCraft's data stands, and gave it its ends.
pub(super) fn measure(state: &mut ShapeRead<'_, '_, '_, '_>) -> bool {
    if state.sc.depth == 0 || !state.sheet.cells.contains_key("BeginX") {
        return false;
    }
    let Some([b, e]) = own::ends(&state.sheet, &Affine::IDENTITY) else { return false };
    state.work.bounds = Bounds::of_ends(b, e);
    state.work.corners = turned::line_corners(b, e);
    true
}
