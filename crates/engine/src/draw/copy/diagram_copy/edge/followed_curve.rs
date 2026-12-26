//! Whether draw.io draws a curved connector again as it is when a save writes it with `orthogonalEdgeStyle` and both ends floating, so that the curve follows its shapes there
//! (S-R58).

use diacraft_doc::Connect;
use diacraft_mxfile::geom::{Pt as At, Rect};
use diacraft_mxfile::write::Point as Pt;
use diacraft_mxfile::{EndBox, library, orthogonal_route};

use super::super::PX;
use super::super::shape::{Mapper, Node, Place, user_text};
use super::phases::{centre_of, legs_level_or_upright};
use super::{draws_right_angles, of_begin};
use crate::draw::hand::HAND_EDITED;

/// How far, in px, an end or a bend that draw.io draws may be from the connector's own.
const SAME_PLACE: f64 = 1.1;

/// Whether draw.io draws the route `points` (px less `place.origin`) of the curved connector of `place` again from its bends alone. The connector has a right-angle route that no
/// person set (`ConFixedCode` is not 3), and its ends are glued to the whole of two shapes that the file holds.
///
/// draw.io's ends are taken on the boxes of the shapes. The connector's own are on the outlines, and what the file has for a shape is its outline or its box: an end on both is where
/// draw.io has it, whichever of the two that is.
pub(super) fn is_drawn_again(mapper: &mut Mapper<'_, '_>, place: &Place<'_, '_>, points: &[Pt], glue: &[Connect]) -> bool {
    let [first, second] = glue else { return false };
    let (begin, end) = if of_begin(first) { (first, second) } else { (second, first) };
    let both_ends = of_begin(begin) && !of_begin(end) && begin.to_sheet != end.to_sheet;
    let whole = [begin, end].iter().all(|connect| connect.to_part == Some(3) && mapper.ids.contains_key(&connect.to_sheet));
    let by_hand = (mapper.n(&place.sheet, "ConFixedCode") - HAND_EDITED).abs() < 0.5;
    if !both_ends || !whole || by_hand {
        return false;
    }
    let right_angles = mapper.reader.is_routed(&place.sheet) && draws_right_angles(mapper, place.node, &place.sheet);
    if !right_angles || !legs_level_or_upright(points) {
        return false;
    }
    let Some(source) = end_box(mapper, begin.to_sheet, place.origin) else { return false };
    let Some(target) = end_box(mapper, end.to_sheet, place.origin) else { return false };
    let waypoints: Vec<At> = points.iter().skip(1).take(points.len().saturating_sub(2)).map(|&(x, y)| At { x, y }).collect();
    let Some(route) = orthogonal_route(source, target, &waypoints) else { return false };
    route.len() == points.len() && route.iter().zip(points).all(|(drawn, own)| (drawn.x - own.0).hypot(drawn.y - own.1) <= SAME_PLACE)
}

/// The box of the cell of the two-dimensional shape `id`, in px less `origin`: `None` for a shape whose cell is not its own frame, and for a library shape whose frame a
/// `direction` turns.
fn end_box(mapper: &mut Mapper<'_, '_>, id: u32, origin: (f64, f64)) -> Option<EndBox> {
    let (x, y) = centre_of(mapper, id, origin)?;
    let node = Node::of(mapper.refs.get(&id)?.clone());
    let sheet = node.sheet();
    if user_text(mapper.reader, &sheet, library::TURNED_ROW).is_some() {
        return None;
    }
    let (width, height) = (mapper.n(&sheet, "Width").abs() * PX, mapper.n(&sheet, "Height").abs() * PX);
    let rect = Rect { x: x - width / 2.0, y: y - height / 2.0, width, height };
    Some(EndBox { rect, rotation: (-node.turn(mapper.reader)).to_degrees().rem_euclid(360.0) })
}
