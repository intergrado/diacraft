//! A click on a shape of arcs, ellipses and rounded corners is measured against the curve the page draws, at any zoom, and not against straight pieces of it.

use std::f64::consts::{FRAC_PI_2, TAU};

use diacraft_doc::splitmix64;
use diacraft_testkit::package::{cell, shape};

use crate::edit::scene::curved_shapes::{BACK, MOVE, Row, TOL, assert_meets, path, scene_of};
use crate::edit::text::editing::{click_at, edit_window_on};
use crate::files::fixture::{group, page_with, placed, posed, write};
use crate::support::TempDir;

/// How far from a line a click still meets it at the top zoom of the window, 500,000%: its 5 points are a hundred-thousandth of an inch.
const TOP: f64 = 1.04e-5;

/// An arc of a circle from (0, 0) to (2, 0) of the shape's frame that stands 1.5 above its chord: more than half a circle, whose centre is (1, 5/12).
const DEEP: Row<'static> = ("ArcTo", &[("X", "2"), ("Y", "0"), ("A", "-1.5")]);
const DEEP_CENTRE: (f64, f64) = (1.0, 0.416_666_666_666_666_7);
const DEEP_RADIUS: f64 = 1.083_333_333_333_333_3;

/// The point of the circle of [`DEEP`] at `angle`, for a shape whose frame begins at (3, 3).
fn on_deep(angle: f64, out: f64) -> (f64, f64) {
    let radius = DEEP_RADIUS + out;
    (3.0 + DEEP_CENTRE.0 + radius * angle.cos(), 3.0 + DEEP_CENTRE.1 + radius * angle.sin())
}

/// The deep arc alone, not filled: a click on it takes it wherever on the curve it is, and one inside it, or on the straight line between its ends, does not.
#[test]
fn a_click_on_a_deep_arc_takes_the_shape_and_one_on_its_chord_does_not() {
    let scene = scene_of(&shape(1, &[placed(3.0, 3.0, 2.0, 1.5), path(false, &[MOVE, DEEP])].concat()));
    let angles = [FRAC_PI_2, FRAC_PI_2 / 2.0, FRAC_PI_2 * 1.5, 0.0, std::f64::consts::PI];
    let on: Vec<(f64, f64)> = angles.iter().map(|angle| on_deep(*angle, 0.0)).collect();
    assert_meets(&scene, 1, &on, &[(4.0, 3.0), (4.0, 3.7), on_deep(FRAC_PI_2, 0.05)]);
}

/// A half disc made of one arc and filled: it is met inside, between the arc and the straight line from its end to its start, and not beyond the arc.
#[test]
fn a_click_inside_a_filled_arc_that_no_row_closes_takes_it() {
    let scene = scene_of(&shape(1, &[placed(3.0, 3.0, 2.0, 1.5), path(true, &[MOVE, DEEP])].concat()));
    assert_meets(&scene, 1, &[(4.0, 3.7), (4.0, 4.45)], &[on_deep(FRAC_PI_2, 0.05), (4.0, 2.9)]);
}

/// A turned arc of an ellipse whose axis of ratio 2 is the upright one: the half ellipse over (0, 0) to (2, 0) with its top at (1, 2) is met where it is drawn.
#[test]
fn a_click_on_a_turned_arc_of_an_ellipse_takes_the_shape() {
    let quarter = FRAC_PI_2.to_string();
    let cells = [("X", "2"), ("Y", "0"), ("A", "1"), ("B", "2"), ("C", quarter.as_str()), ("D", "2")];
    let turned: Row<'_> = ("EllipticalArcTo", &cells);
    let scene = scene_of(&shape(1, &[placed(3.0, 2.0, 2.0, 2.0), path(false, &[MOVE, turned])].concat()));
    let at = |t: f64, out: f64| (4.0 + (1.0 + out) * t.cos(), 2.0 + (2.0 + out) * t.sin());
    let on: Vec<(f64, f64)> = [0.3, 1.0, FRAC_PI_2, 2.2].iter().map(|t| at(*t, 0.0)).collect();
    assert_meets(&scene, 1, &on, &[(4.0, 2.0), (4.0, 3.0), at(FRAC_PI_2, 0.05)]);
}

/// An ellipse met at the top zoom: on the curve between the places where straight pieces of it would meet it, a hundred-thousandth of an inch is enough, and four of them off it is not.
#[test]
fn an_ellipse_is_met_at_the_top_zoom_wherever_the_curve_goes() {
    let ellipse: Row<'_> = ("Ellipse", &[("X", "1"), ("Y", "0.5"), ("A", "2"), ("B", "0.5"), ("C", "1"), ("D", "1")]);
    let scene = scene_of(&shape(1, &[placed(3.0, 3.0, 2.0, 1.0), path(false, &[ellipse])].concat()));
    let middle = (4.0, 3.5);
    for k in [1_u32, 7, 13, 25, 37] {
        let t = TAU * (f64::from(k) + 0.5) / 48.0;
        let on = (middle.0 + t.cos(), middle.1 + 0.5 * t.sin());
        let normal = (t.cos() / 1.0, t.sin() / 0.5);
        let length = normal.0.hypot(normal.1);
        let off = (on.0 + 4.0 * TOP * normal.0 / length, on.1 + 4.0 * TOP * normal.1 / length);
        assert_eq!(scene.hit(on, TOP).map(|item| item.id), Some(1), "on the ellipse at {t}: {on:?}");
        assert_eq!(scene.hit(off, TOP).map(|item| item.id), None, "off the ellipse at {t}: {off:?}");
    }
}

/// A rectangle with no fill and its corners rounded with a radius of a quarter inch: the rounded corner is met where it is drawn, and the sharp corner it has no longer is not.
#[test]
fn a_click_follows_a_rounded_corner() {
    let line: Vec<Row<'_>> =
        vec![MOVE, ("LineTo", &[("X", "2"), ("Y", "0")]), ("LineTo", &[("X", "2"), ("Y", "1")]), ("LineTo", &[("X", "0"), ("Y", "1")]), BACK];
    let scene = scene_of(&shape(1, &[placed(3.0, 3.0, 2.0, 1.0), cell("Rounding", "0.25"), path(false, &line)].concat()));
    let on_corner = 0.25 - 0.25 * std::f64::consts::FRAC_1_SQRT_2;
    assert_meets(&scene, 1, &[(3.0 + on_corner, 3.0 + on_corner), (3.0, 3.5), (4.0, 4.0)], &[(3.0, 3.0), (5.0, 4.0)]);
}

/// A curved connector is met along its arc, and not along the straight line between its ends.
#[test]
fn a_click_on_the_bulge_of_a_curved_connector_takes_it() {
    let ends = [cell("ObjType", "2"), cell("BeginX", "3"), cell("BeginY", "3"), cell("EndX", "5"), cell("EndY", "3")].concat();
    let scene = scene_of(&shape(1, &[placed(3.0, 3.0, 2.0, 0.0), ends, path(false, &[MOVE, DEEP])].concat()));
    assert_meets(&scene, 1, &[on_deep(FRAC_PI_2, 0.0), on_deep(FRAC_PI_2 * 1.4, 0.0)], &[(4.0, 3.0), (4.0, 3.7)]);
}

/// An arc in a member of a group that is turned a quarter and mirrored: the group and the member are met on the curve where the page draws it.
#[test]
fn a_click_on_an_arc_in_a_turned_and_flipped_group_takes_the_group_and_the_member() {
    let member = shape(2, &[posed(1.0, 0.75, 2.0, 1.5, (1.0, 0.75), 0.0), path(false, &[MOVE, DEEP])].concat());
    let turned = [posed(5.0, 5.0, 2.0, 1.5, (1.0, 0.75), FRAC_PI_2), cell("FlipY", "1")].concat();
    let scene = scene_of(&group(1, &turned, "", &member));
    // The apex, at (1, 1.5) of the member, is (1, 1.5) of the group, mirrored in the group's middle line y = 0.75 to (1, 0), and turned about the middle (1, 0.75): 0.75 to the right of it.
    let apex = (5.75, 5.0);
    assert_meets(&scene, 1, &[apex], &[(4.25, 5.0)]);
    assert_eq!(scene.hit_child(1, apex, TOL).map(|item| item.id), Some(2));
}

/// Random arcs of circles, each on its own place of a page: a click on the circle takes each, and one a few hundred-thousandths of an inch off it does not. The circle is worked out here from the
/// row's chord and bow, apart from the program.
#[test]
fn arcs_of_every_kind_are_met_within_the_reach_of_the_top_zoom() {
    let mut seed = 7_u64;
    let mut next = move || {
        seed = splitmix64(seed);
        (seed >> 11) as f64 / (1_u64 << 53) as f64
    };
    let mut shapes = String::new();
    let mut checks = Vec::new();
    for at in 0..24_u32 {
        let (chord, bow) = (0.4 + 0.4 * next(), (0.05 + 0.5 * next()) * if next() < 0.5 { -1.0 } else { 1.0 });
        let origin = (0.7 + 1.7 * f64::from(at % 6), 1.0 + 1.7 * f64::from(at / 6));
        let (x, a) = (chord.to_string(), bow.to_string());
        let cells = [("X", x.as_str()), ("Y", "0"), ("A", a.as_str())];
        let arc: Row<'_> = ("ArcTo", &cells);
        shapes.push_str(&shape(at + 1, &[placed(origin.0, origin.1, chord, chord / 2.0), path(false, &[MOVE, arc])].concat()));
        let half = chord / 2.0;
        let radius = (half * half + bow * bow) / (2.0 * bow.abs());
        // The unit normal to the right of the way from the start to the end, which is east: south.
        let centre = (half, -(bow * bow - half * half) / (2.0 * bow));
        let start = (-centre.1).atan2(-centre.0);
        let sweep = 4.0 * (2.0 * bow / chord).atan();
        for step in 0..=6 {
            let angle = start + sweep * (0.05 + 0.9 * f64::from(step) / 6.0);
            let point = |radius: f64| (origin.0 + centre.0 + radius * angle.cos(), origin.1 + centre.1 + radius * angle.sin());
            checks.push((at + 1, point(radius), point(radius + 4.0 * TOP), point(radius - 4.0 * TOP)));
        }
    }
    let scene = scene_of(&shapes);
    for (id, on, out, inside) in checks {
        assert_eq!(scene.hit(on, TOP).map(|item| item.id), Some(id), "on arc {id} at {on:?}");
        assert_eq!(scene.hit(out, TOP).map(|item| item.id), None, "outside arc {id} at {out:?}");
        assert_eq!(scene.hit(inside, TOP).map(|item| item.id), None, "inside arc {id} at {inside:?}");
    }
}

/// Random cubic curves against a fine straight-piece walk of the same curve: a click is taken where the walk is within the reach, and not where it is farther than the reach.
#[test]
fn cubic_curves_are_met_as_a_fine_walk_of_them_says() {
    let mut seed = 11_u64;
    let mut next = move || {
        seed = splitmix64(seed);
        (seed >> 11) as f64 / (1_u64 << 53) as f64
    };
    let tol = 1.0e-3;
    let mut shapes = String::new();
    let mut curves = Vec::new();
    for at in 0..12_u32 {
        let origin = (0.5 + 2.6 * f64::from(at % 4), 0.5 + 2.6 * f64::from(at / 4));
        let p: [(f64, f64); 4] = [(0.0, 0.0), (1.5 * next(), 1.5 * next()), (1.5 * next(), 1.5 * next()), (1.0 + 0.5 * next(), 0.0)];
        let numbers: Vec<String> = [p[3].0, p[3].1, p[1].0, p[1].1, p[2].0, p[2].1].iter().map(f64::to_string).collect();
        let cells = [
            ("X", numbers[0].as_str()),
            ("Y", numbers[1].as_str()),
            ("A", numbers[2].as_str()),
            ("B", numbers[3].as_str()),
            ("C", numbers[4].as_str()),
            ("D", numbers[5].as_str()),
        ];
        // The shares of a shape of one inch each way are inches.
        let cubic: Row<'_> = ("RelCubBezTo", &cells);
        shapes.push_str(&shape(at + 1, &[placed(origin.0, origin.1, 1.0, 1.0), path(false, &[MOVE, cubic])].concat()));
        let walk: Vec<(f64, f64)> = (0..=20_000_u32)
            .map(|step| {
                let t = f64::from(step) / 20_000.0;
                let u = 1.0 - t;
                let blend = |a: f64, b: f64, c: f64, d: f64| u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d;
                (origin.0 + blend(p[0].0, p[1].0, p[2].0, p[3].0), origin.1 + blend(p[0].1, p[1].1, p[2].1, p[3].1))
            })
            .collect();
        curves.push((at + 1, walk));
    }
    let scene = scene_of(&shapes);
    let distance = |walk: &[(f64, f64)], q: (f64, f64)| walk.iter().map(|w| (w.0 - q.0).hypot(w.1 - q.1)).fold(f64::INFINITY, f64::min);
    for (id, walk) in curves {
        for step in 0..40_usize {
            let on = walk[step * 500 + 13];
            let angle = TAU * next();
            let off = 3.0 * tol * next();
            let q = (on.0 + off * angle.cos(), on.1 + off * angle.sin());
            let far = distance(&walk, q);
            // The walk has a point every ten-thousandth of an inch of curve at most, so it may lie this far from the curve.
            let slack = 2.0e-4;
            let taken = scene.hit(q, tol).map(|item| item.id);
            if far <= tol - slack {
                assert_eq!(taken, Some(id), "curve {id}: {q:?} is {far} from the walk");
            } else if far >= tol + slack {
                assert_eq!(taken, None, "curve {id}: {q:?} is {far} from the walk");
            }
        }
    }
}

/// A click in the window on the top of a deep arc selects the shape.
#[test]
fn a_click_in_the_window_on_the_top_of_a_deep_arc_selects_it() {
    let dir = TempDir::new("arc-window");
    let shapes = shape(1, &[placed(3.0, 3.0, 2.0, 1.5), path(false, &[MOVE, DEEP])].concat());
    let file = write(dir.path(), "arc.vsdx", &page_with(&shapes));
    let mut session = diacraft_engine::Session::new();
    session.execute("file.open", &serde_json::json!({"path": file.to_str().unwrap()})).unwrap();
    let mut w = edit_window_on(session, [1280.0, 900.0]);
    let apex = on_deep(FRAC_PI_2, 0.0);
    click_at(&mut w, apex.0, apex.1);
    assert_eq!(w.state().selection(), [1]);
    assert_eq!(w.state().ui_panics(), 0);
}
