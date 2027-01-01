//! The keys of an edge that draw.io draws as a wide arrow or a pair of lines: its name, its measures, its heads and its fill.

use diacraft_doc::Origin;
use diacraft_mxfile::block::{Block, Kind};
use diacraft_mxfile::write::number;

use super::super::shape::{Mapper, Place, paint, user_text};
use crate::draw::connectors::block::arrows_of;

/// The keys that make draw.io draw `block`: the measures are those that the connector has now, and the name is the one that the file gave it where that name has such measures. Returns
/// whether the route's points are kept: not for a straight arrow written as a wide arrow, whose outline follows them.
pub(super) fn keys(mapper: &mut Mapper<'_, '_>, place: &Place<'_, '_>, block: &Block, style: &mut Vec<(&'static str, String)>) -> bool {
    let sheet = &place.sheet;
    let arrows = arrows_of(mapper.reader, sheet);
    let named = user_text(mapper.reader, sheet, "drawio_shape").unwrap_or_default();
    let (name, measures) = block.written(&named, arrows);
    let keep_points = !block.follows_points(&named, arrows);
    style.push(("shape", name.to_owned()));
    style.push(("rounded", if block.rounded { "1" } else { "0" }.to_owned()));
    for (cell, mark, fill) in [("BeginArrow", "startArrow", "startFill"), ("EndArrow", "endArrow", "endFill")] {
        let end = mapper.n(sheet, cell);
        let (shape, filled) = super::super::arrow(end);
        style.push((mark, shape.to_owned()));
        if !filled {
            style.push((fill, "0".to_owned()));
        }
    }
    style.extend(measures.into_iter().map(|(key, px)| (key, number(px))));
    if block.kind == Kind::Link {
        // Nothing of a pair of lines is filled, and the colour that the file gave it is kept.
        let own = place.shape.sheet.cells.get("FillForegnd").is_some_and(|cell| cell.origin() == Origin::Local);
        style.extend(own.then(|| paint(mapper.reader, sheet, "FillForegnd")).flatten().map(|colour| ("fillColor", colour)));
    } else if mapper.n(sheet, "FillPattern") != 0.0 {
        mapper.fill(sheet, place.shape, &[], style);
    }
    keep_points
}
