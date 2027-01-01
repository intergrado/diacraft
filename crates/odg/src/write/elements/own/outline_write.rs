//! What a save writes of a shape's outline.

use crate::write::elements::own::GeoEdit;

/// The attributes that say the outline of a shape. The second path is taken out with the first one written anew. The formulas of the equations, the text area and the places of the handles are written
/// only where a resize gives the view box a size (`splice::shapes::outline::frame_box`). The stretch points are taken out, never written, where a person changed the outline
/// (`splice::shapes::outline::unstretch`).
pub(crate) const OUTLINE_ATTRIBUTES: [&str; 24] = [
    "draw:points",
    "draw:enhanced-path",
    "drawooo:enhanced-path",
    "draw:modifiers",
    "draw:glue-points",
    "draw:glue-point-leaving-directions",
    "draw:formula",
    "draw:text-areas",
    "draw:handle-polar",
    "draw:handle-polar-angle",
    "draw:handle-polar-pole-x",
    "draw:handle-polar-pole-y",
    "draw:handle-polar-radius",
    "draw:handle-position",
    "draw:handle-position-x",
    "draw:handle-position-y",
    "draw:handle-radius-range-maximum",
    "draw:handle-radius-range-minimum",
    "draw:handle-range-x-maximum",
    "draw:handle-range-x-minimum",
    "draw:handle-range-y-maximum",
    "draw:handle-range-y-minimum",
    "draw:path-stretchpoint-x",
    "draw:path-stretchpoint-y",
];

/// What a save writes of a shape's outline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OutlineWrite {
    /// Nothing of it.
    No,
    /// The path of a custom shape (`draw:enhanced-path`) and no modifier, not written yet: nothing is known of its text.
    Path,
    /// The path of a custom shape as the plan wrote it, in the element's own view box, by its fingerprint.
    Written(crate::ext::fingerprint::Fp),
    /// Anything else of it: a polygon's points, a path's `svg:d`, the modifiers.
    Other,
    /// The whole outline of a polyline or a path, written from the model (a segment the file holds as one), with the fingerprint of what was written.
    Whole(crate::ext::fingerprint::Fp),
    /// The path of a connector (`svg:d`), with the stamp the rows carried beside it get (`ext::tier3::route_fp`): `None` where the part has no place for a path (ODF 1.0 and
    /// 1.1), which takes the stamp out. No other item of DiaCraft's data rests on a connector's path.
    Route(Option<crate::ext::fingerprint::Fp>),
}

impl OutlineWrite {
    /// What the outline edit `geo` writes.
    pub(crate) fn of(geo: Option<&GeoEdit>) -> OutlineWrite {
        match geo {
            None => OutlineWrite::No,
            Some(g) if g.outline && g.modifiers.is_empty() => OutlineWrite::Path,
            Some(_) => OutlineWrite::Other,
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/own/outline_write/tests.rs"]
mod tests;
