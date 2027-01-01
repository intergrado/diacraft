//! Where an event would be attached if it were put with its middle at a place: the answer a drag shows and a drop takes. Lengths are paper inches, as the window has them.

use diacraft_doc::{Document, Owner, ShapeRef, ShapeType, SheetRef};

use super::outline::{Outline, Spot};
use super::side::Side;
use crate::draw::container::{edge_holder_of, is_locked_holder};
use crate::draw::layers;
use crate::draw::obstacle::HiddenLayers;
use crate::draw::read::Reader;
use crate::solutions::process::graph::ElementKind;

/// An activity an event would be attached to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttachPlace {
    /// The `ID` of the task, the collapsed sub-process or the expanded sub-process.
    pub activity: u32,
    /// The side of the activity, in its own frame.
    pub edge: Side,
    /// How far along the side the middle is, from its left or its bottom end, in paper inches.
    pub along: f64,
    /// The middle of the event pulled onto the outline, on the page.
    pub at: (f64, f64),
    /// The two ends of the side on the page: what the highlight runs between.
    pub ends: [(f64, f64); 2],
}

/// Where the event whose middle is at `middle` would be attached on page `page`: to the front activity on whose outline the middle lies, within `reach` of it. `None` on no such outline, and for an
/// activity on a hidden or a locked layer or a locked sub-process. Both lengths are paper inches. Only the page's own shapes are asked, not the members of a group.
pub fn attach_place(doc: &Document, page: u32, middle: (f64, f64), reach: f64) -> Option<AttachPlace> {
    if !(middle.0.is_finite() && middle.1.is_finite() && reach.is_finite()) {
        return None;
    }
    let shapes = &doc.page(page)?.shapes;
    let reader = Reader::new(doc);
    let k = reader.units_per_inch(page);
    if !(k.is_finite() && k > 0.0) {
        return None;
    }
    let (middle, reach) = ((middle.0 * k, middle.1 * k), reach * k);
    let hidden = HiddenLayers::of(doc, Owner::Page(page));
    for (index, shape) in shapes.iter().enumerate().rev() {
        if shape.del || shape.kind == ShapeType::Guide {
            continue;
        }
        let Ok(index) = u32::try_from(index) else { continue };
        let at = ShapeRef::top(Owner::Page(page), index);
        let sheet = SheetRef::Shape(at.clone());
        let outline = Outline { width: reader.number(&sheet, "Width"), height: reader.number(&sheet, "Height") };
        let inner = reader.pose(&sheet).down(reader.point_from_page(&at, middle));
        if !(outline.width > 0.0 && outline.height > 0.0 && outline.distance(inner) <= reach) {
            continue;
        }
        let Some(kind) = ElementKind::of(&reader, &sheet).filter(|kind| kind.takes_events() || kind.is_expanded()) else { continue };
        if hidden.hides(&reader, &sheet, shape)
            || layers::first_locked(doc, page, &[shape.id]).ok().flatten().is_some()
            || (kind.is_expanded() && is_locked_holder(doc, page, shape.id))
        {
            continue;
        }
        return Some(place_on(&reader, &at, outline, inner, shape.id, k));
    }
    None
}

/// The expanded sub-process on whose edge the shape `event` of page `page` is, for an event that is attached that way (it has no record).
pub(super) fn on_edge_of(doc: &Document, page: u32, event: u32) -> Option<u32> {
    edge_holder_of(doc, page, event)
}

/// The place of the middle `inner`, in the frame of the activity at `at`, at the side nearest it.
fn place_on(reader: &Reader<'_>, at: &ShapeRef, outline: Outline, inner: (f64, f64), activity: u32, k: f64) -> AttachPlace {
    let near = outline.nearest(inner, None);
    let on_page = |along: f64| {
        let p = reader.to_page(at, outline.place(Spot { side: near.side, along, off: 0.0 }));
        (p.0 / k, p.1 / k)
    };
    // As `Outline::place` holds it: a place past an end of the side is at that end.
    let length = if matches!(near.side, Side::Left | Side::Right) { outline.height } else { outline.width };
    let along = near.along.min(length).max(0.0);
    AttachPlace { activity, edge: near.side, along: along / k, at: on_page(along), ends: [on_page(0.0), on_page(length)] }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/attached/place/tests.rs"]
mod tests;
