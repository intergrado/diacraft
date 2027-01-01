//! A small shape that stands whole beside a large one shares all it has with it, however small it is: the right-angle line between the two joins the sides that face each other, or turns once
//! where the leg at the corner has room. One of the two has connection points, or both; `short_stretch.rs` has two shapes with no point.

use diacraft_engine::Session;
use diacraft_engine::draw::connection_points;
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape, id_of, route};
use crate::{blank_session, check_session, run};

const NEAR: f64 = 1.0e-6;

/// The large shape, its middle at [`AT`], and the small one, a square, `GAP` from it.
const LARGE: P = (4.0, 3.5);
const SMALL: P = (0.375, 0.375);
const AT: P = (5.5, 4.25);
const GAP: f64 = 1.3125;

/// How far the middle of the small shape stands off the middle of the large one's side. At 1.6 in it sticks out past the corner of the large one, but on the side of 4 in.
const OFFSETS: [f64; 6] = [0.0, 0.1, 0.3, 0.5, 1.0, 1.6];

/// The points of the large shape and of the small one, and the legs of the line between them for each of [`OFFSETS`]. The leg at a corner is Connector to shape long, 0.125 in, from 0.3125 in on.
/// An end on a shape with no point at its sides slides to the height of a point that lies over it.
const LEGS: [([Points; 2], [usize; 6]); 5] = [
    ([Points::AtTheSides, Points::AtTheSides], [1, 3, 3, 2, 2, 2]),
    ([Points::AtTheSides, Points::None], [1, 1, 3, 2, 2, 2]),
    ([Points::AtTheSides, Points::InTheMiddle], [1, 1, 3, 2, 2, 2]),
    ([Points::None, Points::AtTheSides], [1, 1, 1, 1, 1, 1]),
    ([Points::InTheMiddle, Points::AtTheSides], [1, 1, 1, 1, 1, 1]),
];

/// The connection points of a box: at the middles of its sides, one alone in its middle, which is no place for an end, or none.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Points {
    AtTheSides,
    InTheMiddle,
    None,
}

type P = (f64, f64);

/// A box `size` wide and tall with its middle at `at`: a Rectangle of the stencil for one with points at its sides, and else one drawn with the tool.
fn put(s: &mut Session, at: P, size: P, points: Points) -> u32 {
    let (x, y) = (at.0 - size.0 / 2.0, at.1 - size.1 / 2.0);
    if points == Points::AtTheSides {
        let id = drop_shape(s, "rectangle", at.0, at.1);
        run(s, "shape.resize", json!({"id": id, "x": x, "y": y, "width": size.0, "height": size.1}));
        assert!(connection_points(doc(s), 1, id).len() >= 4);
        return id;
    }
    let id = id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[x, y], [x + size.0, y + size.1]]})));
    if points == Points::InTheMiddle {
        run(s, "sheet.add_section", json!({"page": 1, "id": id, "section": "Connections"}));
        for (cell, formula) in [("Connections.X1", "Width*0.5"), ("Connections.Y1", "Height*0.5")] {
            run(s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": cell, "formula": formula}));
        }
    }
    let places: Vec<P> = connection_points(doc(s), 1, id).iter().map(|p| (p.x, p.y)).collect();
    let is_in_the_middle = |p: &P| (p.0 - at.0).abs() < NEAR && (p.1 - at.1).abs() < NEAR;
    assert!(places.len() == usize::from(points == Points::InTheMiddle) && places.iter().all(is_in_the_middle), "{points:?}: {places:?}");
    id
}

/// Whether the leg from `p` to `q` runs through the inside of the box `size` wide and tall with its middle at `at`.
fn runs_through(p: P, q: P, at: P, size: P) -> bool {
    let is_over = |p: f64, q: f64, at: f64, half: f64| p.min(q) < at + half - NEAR && p.max(q) > at - half + NEAR;
    is_over(p.0, q.0, at.0, size.0 / 2.0) && is_over(p.1, q.1, at.1, size.1 / 2.0)
}

/// The lines both ways between the large shape and the small one that stands `off` the middle of its side that `way` goes to, both on page `s`. `points` are those of the two.
#[track_caller]
fn assert_lines(s: &mut Session, way: P, off: f64, points: [Points; 2], legs: usize) {
    let half = if way.1 == 0.0 { LARGE.0 / 2.0 } else { LARGE.1 / 2.0 };
    let out = half + GAP + SMALL.0 / 2.0;
    let at = (AT.0 + way.0 * out + way.1 * off, AT.1 + way.1 * out + way.0 * off);
    let (large, small) = (put(s, AT, LARGE, points[0]), put(s, at, SMALL, points[1]));
    for (from, to) in [(large, small), (small, large)] {
        let line = id_of(&run(s, "connector.add", json!({"page": 1, "from": {"id": from}, "to": {"id": to}})));
        let path = route(doc(s), line);
        let begun = if from == large { "large" } else { "small" };
        let what = format!("{points:?}, the small one to {way:?} and {off} in off, begun at the {begun} one: {path:?}");
        assert_eq!(path.len() - 1, legs, "{what}");
        for leg in path.windows(2) {
            assert!(!runs_through(leg[0], leg[1], AT, LARGE) && !runs_through(leg[0], leg[1], at, SMALL), "{what}");
        }
        let furthest = path.iter().map(|p| (p.0 - AT.0) * way.0 + (p.1 - AT.1) * way.1).fold(f64::MIN, f64::max);
        assert!(furthest < out + SMALL.0 / 2.0 + NEAR, "{what}: the line goes past the small shape");
        run(s, "shape.delete", json!({"page": 1, "ids": [line]}));
    }
    assert_eq!(check_session(s), Ok(()));
    run(s, "shape.delete", json!({"page": 1, "ids": [large, small]}));
}

#[test]
fn a_line_between_a_large_shape_and_a_small_one_beside_it_never_goes_round_the_small_one() {
    for style in [0, 1] {
        for (points, legs) in LEGS {
            let mut s = blank_session();
            run(&mut s, "sheet.set_cell", json!({"page": 1, "cell": "RouteStyle", "formula": style.to_string()}));
            for way in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                for (off, legs) in OFFSETS.into_iter().zip(legs) {
                    assert_lines(&mut s, way, off, points, legs);
                    assert_lines(&mut s, way, -off, points, legs);
                }
            }
        }
    }
}
