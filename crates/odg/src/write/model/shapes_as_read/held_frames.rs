//! The frame a held `Frame2d` value gives, and whether writing another one would drop the shear its outline stands on.

use std::borrow::Cow;

use diacraft_doc::Sheet;

use super::{AsRead, inches, text_of};
use crate::read::{FrameRead, frame_read, outline_frame_read, transform_shears};
use crate::write::elements::own::Pose;
use crate::write::elements::shapes::Kind;
use crate::write::markup::lengths::same;

/// The frame a held `Frame2d` value gives, as the reader reads it.
pub(super) fn held_frame(read: &AsRead) -> Option<FrameRead> {
    let held = read.frame2d.as_deref()?;
    let get = |name: &str| inches(held, name).unwrap_or(0.0);
    let frame = if is_outline_element(read) { outline_frame_read } else { frame_read };
    frame(get("svg:x"), get("svg:y"), get("svg:width"), get("svg:height"), text_of(held, "draw:transform"))
}

/// Whether the element is one whose outline takes the shear of its transform: a path, a polygon or a polyline.
fn is_outline_element(read: &AsRead) -> bool {
    matches!(read.element.as_str(), "path" | "polygon" | "polyline")
}

/// Whether the held `draw:transform` of `read` shears the outline of its element.
fn held_transform_shears(read: &AsRead) -> bool {
    is_outline_element(read) && read.frame2d.as_deref().and_then(|held| text_of(held, "draw:transform")).is_some_and(transform_shears)
}

/// Whether a shape written as `kind` keeps the held frame it was read with: a shape written as a custom shape takes no shear from the element it was read from.
pub(super) fn keeps_held_frame(read: &AsRead, kind: Kind) -> bool {
    kind == Kind::Plain || !held_transform_shears(read)
}

/// Whether writing the frame of `pose` at `angle` would drop a shear that the outline of the element stands on: its `draw:transform` shears it and the size or the turn is another than it was read with.
pub(super) fn shear_is_dropped(read: &AsRead, (pose, angle): (&Pose, f64)) -> bool {
    held_transform_shears(read)
        && held_frame(read)
            .is_some_and(|held| !(same(held.size.0, pose.size.0) && same(held.size.1, pose.size.1) && (held.angle - angle).abs() <= 1e-9))
}

/// The sheet that the points of a sheared polygon or polyline are written from: the rows hold the sheared outline, and an element that keeps its `draw:transform` keeps its
/// points. The sheet as it is where the transform shears nothing.
pub(super) fn before_shear<'a>(read: &AsRead, sheet: &'a Sheet) -> Cow<'a, Sheet> {
    held_frame(read).and_then(|frame| frame.outline_shear).map_or(Cow::Borrowed(sheet), |shear| Cow::Owned(shear.unapply(sheet)))
}
