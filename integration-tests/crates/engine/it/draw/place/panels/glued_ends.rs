//! Where the glued ends of a page may stand, which the random walk of the Size & Position commands asks after each command, and the place of such an end that is no connection point.

use diacraft_doc::Document;
use diacraft_engine::draw::{ConnectionPoint, connection_points, shape_corners};
use serde_json::json;

use super::P;
use crate::draw::connect::connectors::connect_whole::{distance, on_box};
use crate::draw::route::route_around::{box_of, enters};
use crate::draw::shapes::edit::{doc, drop_shape, id_of, num, route};
use crate::{blank_session, check_session, run};

/// How near an end is to its place: a millionth of an inch.
const AT: f64 = 1.0e-6;

/// The middles of the four sides of a shape's box.
fn side_middles(corners: [P; 4]) -> [P; 4] {
    std::array::from_fn(|i| {
        let (a, b) = (corners[i], corners[(i + 1) % 4]);
        ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)
    })
}

/// Every glued end of the page is at a place of its glue: at its connection point, or, glued to the whole of a shape, at one of the shape's points or at the middle of a side
/// of its box, where a route that goes round another shape may put it (item 5). Glued to the whole of a shape with no point, it is on the shape's box.
pub(super) fn glued_ends_are_at_their_places(d: &Document) -> Result<(), String> {
    for c in &d.page(1).ok_or("no page")?.connects {
        let part = c.to_part.ok_or("a Connect row with no ToPart")?;
        let (x_cell, y_cell) = if c.from_cell.as_deref() == Some("BeginX") { ("BeginX", "BeginY") } else { ("EndX", "EndY") };
        let end = (num(d, c.from_sheet, x_cell), num(d, c.from_sheet, y_cell));
        let points = connection_points(d, 1, c.to_sheet);
        let at = |p: &ConnectionPoint| distance(end, (p.x, p.y)) < AT;
        let there = match part.checked_sub(100) {
            Some(index) => at(points.iter().find(|p| p.index == index).ok_or("a Connect row names a point that is not there")?),
            None if part != 3 => return Err("a Connect row with no ToPart".to_owned()),
            None => {
                let corners = shape_corners(d, 1, c.to_sheet).ok_or("a whole-shape glue to a shape with no box")?;
                if points.is_empty() {
                    on_box(corners, end)
                } else {
                    points.iter().any(at) || side_middles(corners).into_iter().any(|middle| distance(end, middle) < AT)
                }
            }
        };
        if !there {
            return Err(format!("{x_cell} of {} is {end:?}, no place of its glue to shape {} (part {part}): {points:?}", c.from_sheet, c.to_sheet));
        }
    }
    Ok(())
}

/// The top of a hexagon has two connection points and none at its middle. A connector to the whole of the hexagon that has to go round a wall comes to that middle, for the way there is the
/// cheapest from a side of the box (item 5), and the way to the hexagon's near point has a bend more. With the wall gone the end is on that point.
#[test]
fn an_end_on_the_whole_of_a_hexagon_goes_round_a_wall_to_the_middle_of_a_side_where_no_point_stands() {
    let mut s = blank_session();
    let hexagon = drop_shape(&mut s, "hexagon", 6.0, 4.0);
    let wall = drop_shape(&mut s, "legacy.rectangle", 3.5, 4.0);
    run(&mut s, "shape.size", json!({"ids": [wall], "height": 3.0}));
    run(&mut s, "shape.set_behavior", json!({"ids": [wall], "placement": "route_around"}));
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"x": 1.0, "y": 4.0}, "to": {"id": hexagon}})));
    let d = doc(&s);
    let end = (num(d, c, "EndX"), num(d, c, "EndY"));
    let [_, _, _, top] = box_of(d, hexagon);
    assert!(distance(end, (6.0, top)) < AT, "the end is at the middle of the top side: {end:?}");
    assert!(connection_points(d, 1, hexagon).iter().all(|p| distance(end, (p.x, p.y)) > 0.1), "no point stands there");
    let way = route(d, c);
    assert!(enters(&way, box_of(d, wall)).is_none() && enters(&way, box_of(d, hexagon)).is_none(), "{way:?}");
    assert_eq!(glued_ends_are_at_their_places(d), Ok(()));
    run(&mut s, "shape.move", json!({"ids": [wall], "dx": 0.0, "dy": 5.0}));
    let d = doc(&s);
    let end = (num(d, c, "EndX"), num(d, c, "EndY"));
    assert!(connection_points(d, 1, hexagon).iter().any(|p| distance(end, (p.x, p.y)) < AT), "the end is on a point again: {end:?}");
    assert_eq!(check_session(&s), Ok(()));
}
