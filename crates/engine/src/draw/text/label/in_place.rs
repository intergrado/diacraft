//! The place that a file gave a connector's label, while the label is still there.

use diacraft_doc::{ShapeRef, SheetRef};

use super::own_rows::measured_route;
use super::{Anchored, anchor_in_parent};
use crate::draw::read::Reader;

/// How far along each axis a label may be from its anchor and stand there, in inches: a hundredth of draw.io's px.
const STANDS: f64 = 1.0e-4;

/// The shares by which a place along the route is looked for beside the anchor's: the place is a whole px of the way, and one half way between two goes to either by the last digit.
const EITHER_PX: [f64; 3] = [0.0, -1.0e-7, 1.0e-7];

/// The anchor of the connector at `at` whose text block is centred where it says on the route the connector has: what a save gives back, in place of a measure of the text. `None` for a
/// connector with no anchor, for a text that was moved and kept no anchor there, and for a route that is not read as corners.
pub(in crate::draw) fn anchor_in_place(reader: &Reader<'_>, at: &ShapeRef, sheet: &SheetRef) -> Option<Anchored> {
    let anchor = Anchored::from_sheet(&reader.doc().shape(at)?.sheet)?;
    let pose = reader.pose(sheet);
    let route = measured_route(reader, sheet, &pose)?;
    let centre = pose.up((reader.number(sheet, "TxtPinX"), reader.number(sheet, "TxtPinY")));
    let stands = |by: f64| {
        let place = anchor_in_parent(reader, at, &route, &Anchored { t: anchor.t + by, ..anchor.clone() });
        place.is_some_and(|place| (place.0 - centre.0).abs() <= STANDS && (place.1 - centre.1).abs() <= STANDS)
    };
    EITHER_PX.into_iter().any(stands).then_some(anchor)
}
