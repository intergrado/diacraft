//! Whether a shape of the file is as the file has it.

use super::{ShapeParts, line_place_edited, outline, words_in_data_only, words_moved};
use crate::write::WriteWork;
use crate::write::changes::compare::{FrameChange, Pair};

/// Whether nothing changed that the save writes.
pub(in crate::write::changes::compare) fn unchanged(pair: &Pair<'_>, parts: &ShapeParts, work: &mut WriteWork) -> bool {
    !pair.becomes_connector()
        && matches!(parts.frame, FrameChange::None)
        && parts.route.is_none()
        && parts.style.is_none()
        && parts.text.is_none()
        && parts.geo.is_none()
        && parts.delta.is_none()
        && parts.alt.is_none()
        && parts.group_name.is_none()
        && parts.glue_rows.is_none()
        && !parts.fixed_unglued
        && parts.onto.is_empty()
        && !parts.block.edited
        // (A place that took the formula of an end is no other place: the formula is taken out of what the style carries.)
        && !(pair.in_file && !parts.rebuilt.is_empty())
        && !pair.stamp
        && !line_place_edited(pair)
        && !words_moved(pair)
        // (A text that only DiaCraft's data holds changes there, with nothing to write in the markup.)
        && !(words_in_data_only(pair) && pair.base.shape.text != pair.doc.shape.text)
        && parts.extrusion.is_none()
        && !outline::is_said_anew(pair, work)
}
