//! A right-angle connector glued to the whole of two boxes that share a stretch of one axis, as the reference was read:
//! Give the boxes and the routes, and those of an Inheritance.
//!
//! Two boxes drawn with the Rectangle tool have no connection point and are joined by one straight leg through the middle of the stretch. Where either has
//! points, the line goes from the middle of a side to the middle of a side: by one bend, by a Z whose middle leg is half the page's space between shapes out
//! of the begin, or straight where the middles line up. Each vector is run from either box and with the boxes made in either order. Where the bend begins and which corner it goes round is
//! in `whole_glue/corners.rs`.

use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, shape_corners};
use serde_json::json;

use crate::draw::connect::connectors::connect_style::{distance_to, drawn};
use crate::draw::connect::connectors::connect_whole::glue_rows;
use crate::draw::shapes::edit::{doc, drop_shape, id_of, num, route};
use crate::{check_session, run};

/// Half the 0.375 in a new page holds between shapes: how far out of the begin a Z turns.
const TURN: f64 = 0.1875;

/// The shapes L and U.
const L: Boxed = Boxed { at: (3.9, 3.0), size: (2.25, 1.5), points: true };
const U: Boxed = Boxed { at: (5.85, 6.5), size: (2.25, 1.5), points: true };

/// A box to put on the page: where its middle is, its size, and whether it is the stencil's Rectangle, with a point at the middle of each side and one inside, or one
/// drawn with the Rectangle tool, with none.
#[derive(Clone, Copy, Debug)]
struct Boxed {
    at: P,
    size: P,
    points: bool,
}

type P = (f64, f64);

impl Boxed {
    /// The boxes P and Q: 2 by 1 in.
    const fn wide(at: P, points: bool) -> Boxed {
        Boxed { at, size: (2.0, 1.0), points }
    }

    const fn moved_to(self, at: P) -> Boxed {
        Boxed { at, ..self }
    }

    /// The box with x and y changed over.
    const fn turned(self) -> Boxed {
        Boxed { at: (self.at.1, self.at.0), size: (self.size.1, self.size.0), points: self.points }
    }

    fn put(self, s: &mut Session) -> u32 {
        let ((x, y), (w, h)) = (self.at, self.size);
        let (low, high) = ((x - w / 2.0, y - h / 2.0), (x + w / 2.0, y + h / 2.0));
        let id = if self.points {
            let id = drop_shape(s, "rectangle", x, y);
            run(s, "shape.resize", json!({"id": id, "x": low.0, "y": low.1, "width": w, "height": h}));
            id
        } else {
            id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[low.0, low.1], [high.0, high.1]]})))
        };
        assert_eq!(connection_points(doc(s), 1, id).is_empty(), !self.points, "{self:?}");
        id
    }
}

fn drawing() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    s
}

/// Boxes `from` and `to` on the drawing `s`, `to` made first with `to_first`, and a connector from the whole of the one to the whole of the other → the shapes and the connector.
fn joined(s: &mut Session, from: Boxed, to: Boxed, to_first: bool) -> [u32; 3] {
    let (a, b) = if to_first {
        let b = to.put(s);
        (from.put(s), b)
    } else {
        (from.put(s), to.put(s))
    };
    let c = id_of(&run(s, "connector.add", json!({"page": 1, "from": {"id": a}, "to": {"id": b}})));
    assert!(glue_rows(doc(s), c).iter().map(|row| (row.2, row.3)).eq([(a, 3), (b, 3)]), "both ends are glued to the whole of their shapes");
    [a, b, c]
}

fn same(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
}

/// Asserts that connector `c` runs along `want`, corner by corner, and has its ends on the first and the last of them.
#[track_caller]
fn assert_runs(what: &str, s: &Session, c: u32, want: &[P]) {
    let (d, got) = (doc(s), route(doc(s), c));
    assert!(got.len() == want.len() && got.iter().zip(want).all(|(a, b)| same(*a, *b)), "{what}: the route is {got:?}, the vector gives {want:?}");
    let ends = [(num(d, c, "BeginX"), num(d, c, "BeginY")), (num(d, c, "EndX"), num(d, c, "EndY"))];
    assert!(same(ends[0], want[0]) && same(ends[1], want[want.len() - 1]), "{what}: the ends are at {ends:?}");
    assert_eq!(check_session(s), Ok(()), "{what}");
}

/// Asserts that the connector from `from` to `to` runs along `want` and the one from `to` to `from` along `back`, whichever box is made first, on a page whose routing cells are
/// first set by `cells` (`page.set_routing`).
#[track_caller]
fn assert_joined_on(cells: &serde_json::Value, from: Boxed, to: Boxed, want: &[P], back: &[P]) {
    for to_first in [false, true] {
        for (from, to, want) in [(from, to, want), (to, from, back)] {
            let mut s = drawing();
            if !cells.is_null() {
                run(&mut s, "page.set_routing", cells.clone());
            }
            let [_, _, c] = joined(&mut s, from, to, to_first);
            assert_runs(&format!("{from:?} to {to:?}, the second made first: {to_first}, {cells}"), &s, c, want);
        }
    }
}

/// The line between boxes `from` and `to`, which stands to the right and above, that turns once: out of the right side of `from` into the bottom of `to`, and out of the left side of `to` into the top
/// of `from`.
fn round_the_corners(from: Boxed, to: Boxed) -> ([P; 3], [P; 3]) {
    let ((a, (w, h)), (b, (v, k))) = ((from.at, from.size), (to.at, to.size));
    ([(a.0 + w / 2.0, a.1), (b.0, a.1), (b.0, b.1 - k / 2.0)], [(b.0 - v / 2.0, b.1), (a.0, b.1), (a.0, a.1 + h / 2.0)])
}

/// [`assert_joined_on`] a new page, for a line that is the same from either end.
#[track_caller]
fn assert_joined(from: Boxed, to: Boxed, want: &[P]) {
    let back: Vec<P> = want.iter().rev().copied().collect();
    assert_joined_on(&json!(null), from, to, want, &back);
}

#[test]
fn boxes_with_points_that_share_a_little_are_joined_by_one_bend_out_of_the_begins_side() {
    // And down and to the left the other way round.
    let (there, back) = round_the_corners(L, U);
    assert_eq!(there, [(5.025, 3.0), (5.85, 3.0), (5.85, 5.75)]);
    assert_joined_on(&json!(null), L, U, &there, &back);
    // The lower box moved until the two are on a slant, and back.
    let mut s = drawing();
    let [l, _, c] = joined(&mut s, L, U, false);
    run(&mut s, "shape.move", json!({"page": 1, "ids": [l], "dx": -0.8, "dy": 0.0}));
    assert_runs("on a slant", &s, c, &[(3.1, 3.75), (3.1, 6.5), (4.725, 6.5)]);
    run(&mut s, "shape.move", json!({"page": 1, "ids": [l], "dx": 0.8, "dy": 0.0}));
    assert_runs("moved back", &s, c, &[(5.025, 3.0), (5.85, 3.0), (5.85, 5.75)]);
}

#[test]
fn the_bend_stays_at_every_shared_stretch_whatever_the_page_holds_between_shapes_or_to_connectors() {
    // Sharing 0.375 to 0.75 in.
    for x in [5.775, 5.75, 5.7, 5.675, 5.65, 5.625, 5.6, 5.4] {
        let (there, back) = round_the_corners(L, U.moved_to((x, 6.5)));
        assert_joined_on(&json!(null), L, U.moved_to((x, 6.5)), &there, &back);
    }
    for (cells, x) in [
        (json!({"between_shapes": {"x": 0.25, "y": 0.25}}), 5.775),
        (json!({"between_shapes": {"x": 0.25, "y": 0.25}}), 5.85),
        (json!({"connector_to_shape": {"x": 0.25, "y": 0.25}}), 5.675),
    ] {
        let (there, back) = round_the_corners(L, U.moved_to((x, 6.5)));
        assert_joined_on(&cells, L, U.moved_to((x, 6.5)), &there, &back);
    }
}

#[test]
fn two_boxes_with_points_bend_at_any_gap_and_from_either_box() {
    // The box on the left is the upper one, 2 and 5 in above the other.
    let q = |x| Boxed::wide((x, 3.0), true);
    assert_joined(q(3.5), Boxed::wide((2.0, 6.0), true), &[(3.5, 3.5), (3.5, 6.0), (3.0, 6.0)]);
    assert_joined(q(3.55), Boxed::wide((2.0, 9.0), true), &[(3.55, 3.5), (3.55, 9.0), (3.0, 9.0)]);
    assert_joined(q(3.5), Boxed::wide((2.0, 9.0), true), &[(3.5, 3.5), (3.5, 9.0), (3.0, 9.0)]);
}

#[test]
fn two_drawn_boxes_with_no_point_keep_the_straight_leg_through_the_middle_of_the_stretch() {
    // The pair with no points, one above the other and side by side.
    for (from, to, want) in [
        ((3.5, 3.0), (2.0, 9.0), [(2.75, 3.5), (2.75, 8.5)]),
        ((3.5, 3.0), (2.0, 6.0), [(2.75, 3.5), (2.75, 5.5)]),
        ((3.7, 3.0), (2.0, 6.0), [(2.85, 3.5), (2.85, 5.5)]),
        ((5.5, 5.5), (2.0, 6.0), [(4.5, 5.75), (3.0, 5.75)]),
    ] {
        assert_joined(Boxed::wide(from, false), Boxed::wide(to, false), &want);
    }
    // To the last digit, where the places are numbers a cell holds exactly.
    let mut s = drawing();
    let [_, _, c] = joined(&mut s, Boxed::wide((3.5, 3.0), false), Boxed::wide((2.0, 6.0), false), false);
    let d = doc(&s);
    assert_eq!(["BeginX", "BeginY", "EndX", "EndY"].map(|cell| num(d, c, cell).to_bits()), [2.75_f64, 3.5, 2.75, 5.5].map(f64::to_bits));
}

#[test]
fn one_box_with_points_is_enough_for_the_bend() {
    // The end on the drawn box is at the middle of its side.
    assert_joined(Boxed::wide((3.5, 3.0), true), Boxed::wide((2.0, 6.0), false), &[(3.5, 3.5), (3.5, 6.0), (3.0, 6.0)]);
    // On the side that faces the other box it is in the middle of the part that this one does not cover, x 3 to 4.5.
    assert_joined(Boxed::wide((3.5, 3.0), false), Boxed::wide((2.0, 6.0), true), &[(3.75, 3.5), (3.75, 6.0), (3.0, 6.0)]);
}

#[test]
fn boxes_whose_middles_stand_over_each_other_are_joined_by_a_z_that_turns_out_of_the_begin() {
    // From the lower box and from the upper one.
    let (q, p) = (Boxed::wide((2.9, 3.0), true), Boxed::wide((2.0, 6.0), true));
    let up = [(2.9, 3.5), (2.9, 3.5 + TURN), (2.0, 3.5 + TURN), (2.0, 5.5)];
    let down = [(2.0, 5.5), (2.0, 5.5 - TURN), (2.9, 5.5 - TURN), (2.9, 3.5)];
    assert_joined_on(&json!(null), q, p, &up, &down);
    // The page's space between shapes, 1 in, turns it half an inch out; the space across the middle leg plays no part.
    let up = [(2.9, 3.5), (2.9, 4.0), (2.0, 4.0), (2.0, 5.5)];
    let down = [(2.0, 5.5), (2.0, 5.0), (2.9, 5.0), (2.9, 3.5)];
    assert_joined_on(&json!({"between_shapes": {"y": 1.0}}), q, p, &up, &down);
}

#[test]
fn boxes_side_by_side_are_joined_by_a_z_or_by_one_bend_out_of_the_begins_side() {
    // Each middle level with a side of the other box, a Z with an upright middle leg.
    let (q, p) = (Boxed::wide((5.5, 5.5), true), Boxed::wide((2.0, 6.0), true));
    let left = [(4.5, 5.5), (4.5 - TURN, 5.5), (4.5 - TURN, 6.0), (3.0, 6.0)];
    let right = [(3.0, 6.0), (3.0 + TURN, 6.0), (3.0 + TURN, 5.5), (4.5, 5.5)];
    assert_joined_on(&json!(null), q, p, &left, &right);
    // The equal boxes and the unequal ones with x and y changed over: the same sides, and out of the bottom of the small one, whose middle is level with
    // the long one.
    let (there, back) = round_the_corners(L.turned(), U.turned());
    assert_joined_on(&json!(null), L.turned(), U.turned(), &there, &back);
    let (small, long) = (Boxed { at: (3.2, 3.0), size: (1.0, 1.0), points: true }, Boxed { at: (2.0, 6.0), size: (3.0, 1.0), points: true });
    assert_joined(small.turned(), long.turned(), &[(3.0, 2.7), (3.0, 2.0), (5.5, 2.0)]);
}

#[test]
fn a_narrow_box_over_a_wide_one_whose_middle_it_misses_is_left_by_its_left_side() {
    // The unequal widths.
    let (small, long) = (Boxed { at: (3.2, 3.0), size: (1.0, 1.0), points: true }, Boxed { at: (2.0, 6.0), size: (3.0, 1.0), points: true });
    assert_joined(small, long, &[(2.7, 3.0), (2.0, 3.0), (2.0, 5.5)]);
}

#[test]
fn boxes_whose_middles_line_up_are_joined_by_one_straight_leg_a_rounding_apart_too() {
    let above = Boxed::wide((2.0, 6.0), true);
    assert_joined(Boxed::wide((2.0, 3.0), true), above, &[(2.0, 3.5), (2.0, 5.5)]);
    let mut s = drawing();
    let [low, _, c] = joined(&mut s, Boxed::wide((2.0, 3.0), true), above, false);
    run(&mut s, "sheet.set_cell", json!({"id": low, "cell": "PinX", "formula": "2.000000000001 in"}));
    assert_ne!(num(doc(&s), low, "PinX").to_bits(), 2.0_f64.to_bits());
    assert_runs("a millionth of a millionth of an inch apart", &s, c, &[(2.0, 3.5), (2.0, 5.5)]);
}

/// The box of shape `id` on the page: left, bottom, right, top.
fn box_of(s: &Session, id: u32) -> [f64; 4] {
    shape_corners(doc(s), 1, id)
        .unwrap()
        .iter()
        .fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)])
}

/// Asserts that the route of connector `c` has at most three legs, each level or upright, each with a length, and none inside the box of a shape it is glued to → the number of legs.
#[track_caller]
fn assert_clean(what: &str, s: &Session, c: u32, glued: [u32; 2]) -> usize {
    let line = route(doc(s), c);
    let boxes = glued.map(|id| box_of(s, id));
    for leg in line.windows(2) {
        let (p, q) = (leg[0], leg[1]);
        let (dx, dy) = ((q.0 - p.0).abs(), (q.1 - p.1).abs());
        assert!(dx.min(dy) < 1.0e-6 && dx.max(dy) > 1.0e-3, "{what}: a leg of {line:?} has no length or is not square to the page");
        for b in boxes {
            let inside = p.0.max(q.0) > b[0] + 1.0e-6 && p.0.min(q.0) < b[2] - 1.0e-6 && p.1.max(q.1) > b[1] + 1.0e-6 && p.1.min(q.1) < b[3] - 1.0e-6;
            assert!(!inside, "{what}: {line:?} goes through {b:?}");
        }
    }
    assert!((2..=4).contains(&line.len()), "{what}: {line:?}");
    line.len() - 1
}

#[test]
fn a_box_dragged_past_the_other_has_a_clean_line_at_every_place() {
    // A wide box and a narrow one, dragged from the right of it to the left in sixteenths of an inch, then the same with x and y changed over, from either box.
    let wide = Boxed { at: (3.0, 6.0), size: (3.0, 1.0), points: true };
    let narrow = Boxed { at: (4.9375, 3.0), size: (1.0, 1.0), points: true };
    for turned in [false, true] {
        for from_narrow in [false, true] {
            let (first, second) = if turned { (wide.turned(), narrow.turned()) } else { (wide, narrow) };
            let mut s = drawing();
            let (from, to) = if from_narrow { (second, first) } else { (first, second) };
            let [a, b, c] = joined(&mut s, from, to, false);
            let dragged = if from_narrow { a } else { b };
            let (dx, dy) = if turned { (0.0, -0.0625) } else { (-0.0625, 0.0) };
            let mut legs = Vec::new();
            for step in 0..=62 {
                let what = format!("step {step}, turned {turned}, from the narrow box {from_narrow}");
                let count = assert_clean(&what, &s, c, [a, b]);
                if legs.last() != Some(&count) {
                    legs.push(count);
                }
                run(&mut s, "shape.move", json!({"page": 1, "ids": [dragged], "dx": dx, "dy": dy}));
            }
            // One bend at each side, a Z near the middle and one straight leg where the middles line up.
            assert_eq!(legs, [2, 3, 1, 3, 2], "turned {turned}, from the narrow box {from_narrow}");
            assert_eq!(check_session(&s), Ok(()));
        }
    }
}

#[test]
fn a_drawn_triangle_beside_a_box_with_points_keeps_the_straight_leg_to_the_line_it_draws() {
    // A shape with no point that draws nothing at the middles of its box's left and right sides: the leg through the shared stretch ends on its slope.
    let mut s = drawing();
    let a = Boxed::wide((3.0, 6.0), true).put(&mut s);
    let triangle = drop_shape(&mut s, "triangle", 6.0, 6.2);
    run(&mut s, "shape.resize", json!({"id": triangle, "x": 5.0, "y": 5.7, "width": 2.0, "height": 1.0}));
    run(&mut s, "sheet.delete_section", json!({"id": triangle, "section": "Connections"}));
    let c = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": a}, "to": {"id": triangle}})));
    // The leg runs level from the point of the box, at y 6: there the slope is 0.3 in inside the triangle's box.
    assert_runs("a triangle", &s, c, &[(4.0, 6.0), (5.3, 6.0)]);
}

#[test]
fn a_curved_connector_and_one_with_an_end_on_a_point_turn_near_the_begin() {
    let (q, p) = (Boxed::wide((2.9, 3.0), true), Boxed::wide((2.0, 6.0), true));
    // A curve is drawn through the corners of the right-angle line: (2.9, 3.6875) and (2, 3.6875).
    let mut s = drawing();
    let [_, _, c] = joined(&mut s, q, p, false);
    run(&mut s, "connector.style", json!({"ids": [c], "style": "curved"}));
    let curve = drawn(doc(&s), c);
    assert!(same(curve[0], (2.9, 3.5)) && same(curve[curve.len() - 1], (2.0, 5.5)), "{:?} .. {:?}", curve[0], curve[curve.len() - 1]);
    assert!(distance_to(&curve, (2.171, 4.3628)) < 0.01, "{curve:?}");
    // Its begin glued to the lower box's top point: the same line.
    let mut s = drawing();
    let [low, _, c] = joined(&mut s, q, p, false);
    let top = connection_points(doc(&s), 1, low).into_iter().find(|at| same((at.x, at.y), (2.9, 3.5))).unwrap().index;
    run(&mut s, "connector.reconnect", json!({"page": 1, "id": c, "end": "begin", "target": {"id": low, "point": top}}));
    assert_runs("one end on a point", &s, c, &[(2.9, 3.5), (2.9, 3.6875), (2.0, 3.6875), (2.0, 5.5)]);
}

#[test]
fn an_inheritance_between_the_wholes_of_two_classes_takes_one_bend_between_the_middles_of_their_sides() {
    // The Classes stand by their lower left corners, on a page with 1 in between shapes.
    for (k, p, want) in [
        ((6.5, 4.0), (4.0, 8.0), [(7.75, 5.03125), (7.75, 8.515625), (6.5, 8.515625)]),
        ((4.0, 8.0), (6.5, 4.0), [(5.25, 8.0), (5.25, 4.515625), (6.5, 4.515625)]),
    ] {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({"template": "uml_class", "units": "us"}));
        let class = |s: &mut Session, corner: P| drop_shape(s, "uml-class.class", corner.0 + 1.25, corner.1 + 0.515625);
        let (parent, child) = (class(&mut s, p), class(&mut s, k));
        for (id, corner) in [(parent, p), (child, k)] {
            let b = box_of(&s, id);
            assert!(same((b[0], b[1]), corner) && same((b[2], b[3]), (corner.0 + 2.5, corner.1 + 1.03125)), "the Classes of the vector: {b:?}");
        }
        let line = drop_shape(&mut s, "uml-class.generalization", 1.0, 1.0);
        for (end, id) in [("begin", child), ("end", parent)] {
            run(&mut s, "connector.reconnect", json!({"page": 1, "id": line, "end": end, "target": {"id": id}}));
        }
        assert!(glue_rows(doc(&s), line).iter().all(|row| row.3 == 3), "glued to the whole of both Classes");
        assert_runs("an Inheritance", &s, line, &want);
    }
}
