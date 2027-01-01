//! One stroke of the Pencil makes one segment (`docs/commands/draw.md`): an arc through the farthest place of the stroke where it stays on one side of its
//! chord, stands at least 0.11 of it from it and follows the circle, else the straight line between its ends; a stroke that ends where it began makes no shape. Lengths are
//! paper inches.

use serde_json::{Value as Json, json};

use crate::draw::pen::draw_tools::{kinds, near_p, on_page};
use crate::draw::pen::vertices::{segment_distance, undo_label};
use crate::draw::shapes::edit::{doc, id_of};
use crate::{blank_session, run, snapshot};

/// A half circle of radius 1 from (3, 2) over to (1, 2), at `n` places.
fn half_circle(n: usize) -> Vec<[f64; 2]> {
    (0..=n).map(|i| std::f64::consts::PI * i as f64 / n as f64).map(|a| [2.0 + a.cos(), 2.0 + a.sin()]).collect()
}

/// A bow over a level chord of `chord` inches that stands `height` from it, from (1, 2).
fn bow(chord: f64, height: f64) -> Vec<[f64; 2]> {
    (0..=20).map(|i| f64::from(i) / 20.0).map(|u| [1.0 + chord * u, 2.0 + 4.0 * height * u * (1.0 - u)]).collect()
}

fn pencil(points: &[[f64; 2]]) -> (diacraft_engine::Session, u32) {
    let mut s = blank_session();
    let id = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "pencil", "points": points})));
    (s, id)
}

#[test]
fn a_half_circle_drawn_slowly_or_fast_is_one_arc() {
    for n in [4, 40, 400] {
        let (s, id) = pencil(&half_circle(n));
        assert_eq!(kinds(doc(&s), id), ["MoveTo", "EllipticalArcTo"], "{n} places");
        let path = on_page(doc(&s), id);
        assert!(path.iter().all(|p| ((p.0 - 2.0).hypot(p.1 - 2.0) - 1.0).abs() < 1.0e-2), "{n}: the circle it was drawn on");
    }
}

#[test]
fn a_slight_bow_is_a_straight_line_and_a_deeper_one_an_arc_through_its_farthest_place() {
    let (s, id) = pencil(&bow(2.0, 0.1));
    assert_eq!(kinds(doc(&s), id), ["MoveTo", "LineTo"], "a slight bow over 2 in");
    let (s, id) = pencil(&bow(1.3, 0.15));
    assert_eq!(kinds(doc(&s), id), ["MoveTo", "EllipticalArcTo"], "a bow of 0.15 in over 1.3 in");
    let path = on_page(doc(&s), id);
    let top = path.windows(2).map(|w| segment_distance((1.65, 2.15), w[0], w[1])).fold(f64::INFINITY, f64::min);
    assert!(top < 1.0e-3, "through the farthest place of the stroke: {top}");
}

#[test]
fn a_zigzag_and_a_stroke_on_both_sides_of_its_chord_are_the_line_from_begin_to_end() {
    let zigzag: Vec<[f64; 2]> = vec![[1.0, 1.0], [1.5, 2.0], [2.0, 1.0], [2.5, 2.0], [3.0, 1.0], [3.5, 1.2]];
    let wave: Vec<[f64; 2]> = vec![[1.0, 2.0], [2.0, 2.6], [3.0, 2.0], [4.0, 1.4], [5.0, 2.0]];
    for points in [zigzag, wave] {
        let (s, id) = pencil(&points);
        assert_eq!(kinds(doc(&s), id), ["MoveTo", "LineTo"], "{points:?}");
        let ends = (points[0], points[points.len() - 1]);
        let path = on_page(doc(&s), id);
        assert!(near_p(path[0], (ends.0[0], ends.0[1])), "{path:?}");
        assert!(near_p(path[path.len() - 1], (ends.1[0], ends.1[1])), "{path:?}");
    }
}

#[test]
fn a_tremble_on_the_other_side_does_not_break_the_arc() {
    let mut points = bow(2.0, 0.5);
    // One place a hundredth below the chord near its start, within the tolerance of three screen points.
    points.insert(1, [1.02, 1.99]);
    let (s, id) = pencil(&points);
    assert_eq!(kinds(doc(&s), id), ["MoveTo", "EllipticalArcTo"]);
}

#[test]
fn a_stroke_that_ends_where_it_began_makes_no_shape_no_step_and_says_why() {
    let ring: Vec<[f64; 2]> = (0..=36).map(|i| (f64::from(i) * 10.0).to_radians()).map(|a| [3.0 + a.cos(), 3.0 + a.sin()]).collect();
    let there_and_back = vec![[1.0, 1.0], [2.0, 1.0], [3.0, 1.0], [2.0, 1.0], [1.0, 1.0]];
    for (points, close) in [(ring.clone(), true), (ring, false), (there_and_back, false)] {
        let mut s = blank_session();
        let before = snapshot(&s);
        let mut params = json!({"page": 1, "tool": "pencil", "points": points});
        if close {
            params["close"] = json!(true);
        }
        let e = s.execute("shape.draw", &params).unwrap_err();
        assert!(e.to_string().contains("makes no shape"), "{e}");
        assert_eq!(snapshot(&s), before, "nothing is made and no step is taken");
    }
}

/// A stroke of `reach` inches from (1, 5) in a bow of `height`, and back over itself until `short` of it is left.
fn out_and_back(reach: f64, height: f64, short: f64) -> Vec<[f64; 2]> {
    let at = |u: f64| [1.0 + reach * u, 5.0 + height * u.powf(1.5)];
    let out = (0..=25).map(|i| f64::from(i) / 25.0);
    let back = (0..=25).map(|i| 1.0 - (1.0 - short) * f64::from(i) / 25.0);
    out.chain(back).map(at).collect()
}

/// The circle through the ends and the farthest place of such a stroke is near all of it, and nearly all of that circle is where the stroke never was.
#[test]
fn a_stroke_out_and_back_is_a_line_and_no_great_circle() {
    let three = vec![[1.0, 5.0], [11.0, 5.1], [1.1, 5.0]];
    for points in [out_and_back(3.0, 0.5, 0.2), out_and_back(3.0, 0.2, 0.1), out_and_back(3.0, 1.0, 0.3), three] {
        let (s, id) = pencil(&points);
        assert_eq!(kinds(doc(&s), id), ["MoveTo", "LineTo"], "{:?}", points.last());
        let path = on_page(doc(&s), id);
        assert!(path.iter().all(|p| (0.9..11.1).contains(&p.0) && (4.9..6.1).contains(&p.1)), "it stays where the stroke was: {path:?}");
    }
}

/// An arc that is most of a circle, drawn all round, stands as far from its chord as the stroke does.
#[test]
fn most_of_a_circle_drawn_all_round_is_one_arc() {
    for degrees in [270.0_f64, 330.0] {
        let points: Vec<[f64; 2]> = (0..=40).map(|i| (degrees * f64::from(i) / 40.0).to_radians()).map(|a| [3.0 + a.cos(), 3.0 + a.sin()]).collect();
        let (s, id) = pencil(&points);
        assert_eq!(kinds(doc(&s), id), ["MoveTo", "EllipticalArcTo"], "{degrees} degrees");
        let path = on_page(doc(&s), id);
        assert!(path.iter().all(|p| ((p.0 - 3.0).hypot(p.1 - 3.0) - 1.0).abs() < 1.0e-2), "{degrees} degrees: the circle it was drawn on");
    }
}

#[test]
fn a_sharp_corner_is_the_straight_line_from_begin_to_end() {
    let mut corner: Vec<[f64; 2]> = (0..=20).map(|i| [1.0 + 0.1 * f64::from(i), 1.0]).collect();
    corner.extend((1..=15).map(|i| [3.0, 1.0 + 0.1 * f64::from(i)]));
    let (s, id) = pencil(&corner);
    assert_eq!(kinds(doc(&s), id), ["MoveTo", "LineTo"]);
    let path = on_page(doc(&s), id);
    assert!(near_p(path[0], (1.0, 1.0)) && near_p(path[path.len() - 1], (3.0, 2.5)), "{path:?}");
}

/// `points` shaken by two screen pixels at 100 percent (a ninety-sixth of an inch each) to one side and the other, the ends kept.
fn trembling(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let shake = 2.0 / 96.0;
    let last = points.len() - 1;
    let shaken = |(i, p): (usize, &[f64; 2])| {
        if i == 0 || i == last {
            *p
        } else {
            let side = if i % 2 == 0 { shake } else { -shake };
            [p[0] + side, p[1] - side]
        }
    };
    points.iter().enumerate().map(shaken).collect()
}

#[test]
fn a_trembling_hand_still_draws_a_half_and_a_quarter_circle_and_still_a_line_round_a_corner() {
    let quarter: Vec<[f64; 2]> = (0..=30).map(|i| (f64::from(i) * 3.0).to_radians()).map(|a| [2.0 + 2.0 * a.cos(), 2.0 + 2.0 * a.sin()]).collect();
    for stroke in [half_circle(40), quarter] {
        let (s, id) = pencil(&trembling(&stroke));
        assert_eq!(kinds(doc(&s), id), ["MoveTo", "EllipticalArcTo"], "{:?}", &stroke[..3]);
    }
    let mut corner: Vec<[f64; 2]> = (0..=20).map(|i| [1.0 + 0.1 * f64::from(i), 1.0]).collect();
    corner.extend((1..=15).map(|i| [3.0, 1.0 + 0.1 * f64::from(i)]));
    let (s, id) = pencil(&trembling(&corner));
    assert_eq!(kinds(doc(&s), id), ["MoveTo", "LineTo"]);
}

#[test]
fn shift_holds_the_pencil_to_a_straight_line_at_a_step_of_45_degrees() {
    let mut s = blank_session();
    let stroke = [[1.0, 1.0], [1.8, 1.9], [3.0, 2.9]];
    let answer: Json = run(&mut s, "shape.draw", json!({"page": 1, "tool": "pencil", "points": stroke, "shift": true}));
    let id = id_of(&answer);
    assert_eq!(kinds(doc(&s), id), ["MoveTo", "LineTo"]);
    let path = on_page(doc(&s), id);
    let (a, b) = (path[0], path[path.len() - 1]);
    assert!((((b.1 - a.1) / (b.0 - a.0)) - 1.0).abs() < 1.0e-9, "45 degrees: {a:?} {b:?}");
}

#[test]
fn each_stroke_goes_on_by_one_segment() {
    let mut s = blank_session();
    let id = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "pencil", "points": bow(2.0, 0.5)})));
    let next: Vec<[f64; 2]> = vec![[3.0, 2.0], [3.6, 3.2], [3.2, 4.0], [4.2, 4.4]];
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "pencil", "points": next, "continue": id}));
    assert_eq!(kinds(doc(&s), id), ["MoveTo", "EllipticalArcTo", "LineTo"]);
    assert_eq!(undo_label(&s).as_deref(), Some("Add Segment"));
}
