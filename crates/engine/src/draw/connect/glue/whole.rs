//! Where the two ends of a connector glued to the whole of two shapes go, by its routing style (`docs/commands/connectors.md`, "The sides by routing style").

use std::collections::BTreeMap;

use diacraft_doc::{ShapeRef, SheetRef};

use super::{Unplaced, WHOLE_SHAPE, from_odg};
use crate::draw::connectors::Which;
use crate::draw::end_style::{end_style, free_end_style, placed_as_ours};
use crate::draw::read::{GluedPoints, Reader};
use crate::draw::route::P;
use crate::draw::scan::Located;
use crate::draw::slant_glue::{
    Habit, Outlines, PageLengths, Whole, are_side_by_side, into_the_joint, share_place, slant_place, slant_sides, square_box, style_place,
    toward_place,
};
use crate::draw::style::RouteStyle;

/// The glue of the begin (0) and the end (1) of a connector: the shape and the `ToPart` of each that is glued.
type EndGlue = BTreeMap<u8, (u32, u32)>;

/// The places of the two ends `ends` of connector `at` of page `page`, whose lengths are `lengths`, on the page, both glued to the whole of a shape, when the two boxes stand square to the page and are apart on at
/// least one axis. `None` where the rule does not hold, and the ends are then placed by the other rules: one end to place, both ends on one shape, a connector of an `.odg` file or of a
/// drawing that came from one, a dimension that is not drawn with right angles, a box turned by other than a quarter turn, boxes that overlap or touch at a corner, and shapes
/// on which no place is found. The points come from `cache` and the outlines from `outlines`, each read once for the call.
pub(super) fn places(
    reader: &Reader<'_>,
    (page, lengths): (u32, &PageLengths),
    paths: &Located,
    (cache, outlines): (&mut GluedPoints, &mut Outlines),
    at: &ShapeRef,
    ends: &[Unplaced],
) -> Option<Vec<(Which, P)>> {
    let [first, second] = ends else { return None };
    let (begin, end) = match (first.which, second.which) {
        (Which::Begin, Which::End) => (first, second),
        (Which::End, Which::Begin) => (second, first),
        _ => return None,
    };
    if begin.part != WHOLE_SHAPE || end.part != WHOLE_SHAPE || begin.target == end.target || from_odg(reader, at) {
        return None;
    }
    let style = end_style(reader, page, at)?;
    // A dimension's ends and those of a figure that nobody routes stay on the sides that face each other, however near the shapes are.
    let lengths = if free_end_style(reader, page, at).is_some() { *lengths } else { lengths.through_every_gap() };
    let whole = |end: &Unplaced| {
        let at = paths.get(&end.target)?;
        Some(Whole { id: end.target, at, in_box: square_box(reader.corners(at))? })
    };
    let shapes = [whole(begin)?, whole(end)?];
    let routed = placed_as_ours(reader, at);
    let (begin, end) = if Habit::of(style) == Habit::ByPlace {
        place_by_place(reader, (cache, outlines), shapes, (style, lengths), routed)?
    } else {
        style_place(reader, (cache, outlines), shapes, (style, lengths), routed)?
    };
    let mut joined = |whole: Whole<'_>, at: P| into_the_joint(reader, &whole, cache.for_whole(reader, whole.id, whole.at), at);
    Some(vec![(Which::Begin, joined(shapes[0], begin)), (Which::End, joined(shapes[1], end))])
}

/// The place, on the page, of the end in `ends` of connector `at` of page `page` where it is the only one glued and is glued to the whole of a shape: on the side that the routing
/// style takes toward the free end. `glue` is the glue of each end of the connector. `None` where the rule does not hold, as [`places`] has it, and for a line that is not routed at right
/// angles.
pub(super) fn beside_free(
    reader: &Reader<'_>,
    page: u32,
    paths: &Located,
    (cache, outlines): (&mut GluedPoints, &mut Outlines),
    at: &ShapeRef,
    (ends, glue): (&[Unplaced], Option<&EndGlue>),
) -> Option<Vec<(Which, P)>> {
    let [end] = ends else { return None };
    let is_begin = end.which == Which::Begin;
    if end.part != WHOLE_SHAPE || glue.is_none_or(|glue| glue.contains_key(&u8::from(is_begin))) || from_odg(reader, at) {
        return None;
    }
    let habit = Habit::of(free_end_style(reader, page, at)?);
    let target = paths.get(&end.target)?;
    let whole = Whole { id: end.target, at: target, in_box: square_box(reader.corners(target))? };
    let (sheet, free) = (SheetRef::Shape(at.clone()), if is_begin { Which::End } else { Which::Begin });
    let place = reader.parent_to_page(at, (reader.number(&sheet, free.x_cell()), reader.number(&sheet, free.y_cell())));
    let asked = (habit, is_begin, reader.units_per_inch(page));
    let spot = toward_place(reader, (cache, outlines), whole, place, asked, placed_as_ours(reader, at))?;
    Some(vec![(end.which, into_the_joint(reader, &whole, cache.for_whole(reader, whole.id, whole.at), spot))])
}

/// `slant_glue.rs`: the places of the ends of a right-angle connector on `shapes`, the begin's and the end's. Of two boxes on a slant a shape
/// that has connection points but none on the side the rule names gives `None`; side by side, [`share_place`] says.
fn place_by_place(
    reader: &Reader<'_>,
    (cache, outlines): (&mut GluedPoints, &mut Outlines),
    shapes: [Whole<'_>; 2],
    (style, page): (RouteStyle, PageLengths),
    routed: bool,
) -> Option<(P, P)> {
    let [a, b] = shapes;
    // Two boxes that share a stretch of one axis: the sides and the line go by what points the shapes have, the ends on the outlines of the shapes.
    if are_side_by_side(a.in_box, b.in_box, &page) {
        return share_place(reader, (cache, outlines), shapes, (style, page, routed));
    }
    slant_place(reader, cache, shapes, &slant_sides(a.in_box, b.in_box, &page)?)
}
