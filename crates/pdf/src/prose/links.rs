//! A link of a sheet as a link annotation over its words: to an address, or to the sheet and height of a heading.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use craft_pdf::write::backend as krilla;
use diacraft_report::Anchor;
use krilla::action::LinkAction;
use krilla::annotation::{Annotation, LinkAnnotation, Target};
use krilla::destination::XyzDestination;
use krilla::geom::{Point, Quadrilateral};
use krilla::page::Page;
use krilla::tagging::Identifier;
use kurbo::Rect;

use super::lay::Place;
use super::sheet::LinkTo;
use crate::POINTS_PER_INCH;

/// What a link annotation costs in the file besides its address, in bytes.
pub(super) const BYTES_PER_LINK: u64 = 256;

/// Adds the link over `rects` (inches from the top left of the sheet) to `page`, with `words` as what a screen reader says of it. `None`, and nothing added, for a place that the report
/// does not hold and for rectangles that cover nothing.
#[expect(clippy::cast_possible_truncation, reason = "an anchor's place is on a sheet of A4 or Letter, at most 842 points down")]
pub(super) fn add(page: &mut Page<'_>, rects: &[Rect], to: &LinkTo, places: &BTreeMap<Anchor, Place>, words: &str) -> Option<Identifier> {
    let target = match to {
        LinkTo::Address(address) => Target::Action(LinkAction::new(ascii(address)).into()),
        LinkTo::Anchor(anchor) => {
            let place = places.get(anchor)?;
            let at = Point::from_xy(0.0, (place.y * POINTS_PER_INCH) as f32);
            Target::Destination(XyzDestination::new(place.sheet.saturating_sub(1), at).into())
        }
    };
    let boxes: Vec<krilla::geom::Rect> = rects.iter().filter_map(boxed).collect();
    let annotation = match boxes.as_slice() {
        [] => return None,
        [only] => LinkAnnotation::new(*only, target),
        many => LinkAnnotation::new_with_quad_points(many.iter().map(|rect| Quadrilateral::from(*rect)).collect(), target),
    };
    Some(page.add_tagged_annotation(Annotation::new_link(annotation, Some(words.to_owned()))))
}

/// A rectangle in the points of the page, or `None` when it has no size or is not finite.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a report sheet is at most 842 points a side, and from_ltrb refuses any value that does not fit f32"
)]
fn boxed(rect: &Rect) -> Option<krilla::geom::Rect> {
    let at = |value: f64| (value * POINTS_PER_INCH) as f32;
    let found = krilla::geom::Rect::from_ltrb(at(rect.x0), at(rect.y0), at(rect.x1), at(rect.y1))?;
    (found.width() > 0.0 && found.height() > 0.0).then_some(found)
}

/// An address as a file holds it, in seven bits: every other byte is written as `%` and two hexadecimal digits.
fn ascii(address: &str) -> String {
    let mut out = String::with_capacity(address.len());
    for byte in address.bytes() {
        if byte.is_ascii_graphic() {
            out.push(char::from(byte));
        } else {
            // Writing to a String does not fail.
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/pdf/src/prose/links/tests.rs"]
mod tests;
