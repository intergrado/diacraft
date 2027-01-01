//! A member of a turned or flipped group turns and is sized as a shape of the page with the same look does, and flips along the axes
//! of its own group, through
//! `Session::execute` as the control channel calls it. Every test reads the corners of the member on the page before and after, so that it does not
//! depend on the formulas of the code. Lengths are paper inches, angles degrees in the parameters.

use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use serde_json::{Value, json};

use crate::draw::group::group::{at, end_on_page, group, parent_to_page, pose};
use crate::draw::shapes::edit::{doc, id_of};
use crate::{blank_session, check_session, run, snapshot};

const TOL: f64 = 1.0e-6;

const CASES: [Case; 8] = [
    Case { name: "turned 30", inner: &[("turn", 30.0)], outer: &[], mirrors: false },
    Case { name: "turned 90", inner: &[("turn", 90.0)], outer: &[], mirrors: false },
    Case { name: "flipped left to right", inner: &[("flipx", 0.0)], outer: &[], mirrors: true },
    Case { name: "flipped top to bottom", inner: &[("flipy", 0.0)], outer: &[], mirrors: true },
    Case { name: "flipped both ways", inner: &[("flipx", 0.0), ("flipy", 0.0)], outer: &[], mirrors: false },
    Case { name: "turned and flipped", inner: &[("turn", 30.0), ("flipx", 0.0)], outer: &[], mirrors: true },
    Case { name: "two turned groups", inner: &[("turn", 30.0)], outer: &[("turn", 45.0)], mirrors: false },
    Case { name: "turned groups, the outer flipped", inner: &[("turn", 30.0)], outer: &[("turn", 45.0), ("flipx", 0.0)], mirrors: true },
];

/// A way the groups round a member stand: the commands run on the inner group, then on an outer one round it, and whether all of them together mirror.
struct Case {
    name: &'static str,
    inner: &'static [(&'static str, f64)],
    outer: &'static [(&'static str, f64)],
    mirrors: bool,
}

/// A drawn rectangle 6 by 4 and the member, 2 by 1 and turned by 20 degrees, grouped, and the groups given the frames of `case`; with an `outer`
/// list, the group is put in another one with a third rectangle. A rectangle of the page is beside them.
struct Scene {
    s: Session,
    member: u32,
    page_shape: u32,
    groups: Vec<u32>,
}

type P = (f64, f64);

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < TOL
}

fn near_p(a: P, b: P) -> bool {
    near(a.0, b.0) && near(a.1, b.1)
}

fn drawn(s: &mut Session, tool: &str, from: P, to: P) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": [[from.0, from.1], [to.0, to.1]]})))
}

fn corners(s: &Session, id: u32) -> [P; 4] {
    shape_corners(doc(s), 1, id).unwrap_or_else(|| panic!("no shape {id}"))
}

fn middle(c: [P; 4]) -> P {
    ((c[0].0 + c[2].0) / 2.0, (c[0].1 + c[2].1) / 2.0)
}

/// `p` turned counterclockwise about `c` by `degrees`.
fn rot(c: P, degrees: f64, p: P) -> P {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (x, y) = (p.0 - c.0, p.1 - c.1);
    (c.0 + x * cos - y * sin, c.1 + x * sin + y * cos)
}

/// The box that holds some corners: (left, bottom, right, top).
fn bounds(all: &[[P; 4]]) -> (f64, f64, f64, f64) {
    let points: Vec<P> = all.iter().flat_map(|c| c.iter().copied()).collect();
    (
        points.iter().map(|p| p.0).fold(f64::INFINITY, f64::min),
        points.iter().map(|p| p.1).fold(f64::INFINITY, f64::min),
        points.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max),
        points.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max),
    )
}

fn assert_corners(what: &str, got: [P; 4], want: [P; 4]) {
    assert!(got.iter().zip(&want).all(|(g, w)| near_p(*g, *w)), "{what}: corners {got:?}, want {want:?}");
}

/// The member's own `Angle` in degrees.
fn own_angle(s: &Session, id: u32) -> f64 {
    pose(doc(s), &at(doc(s), id)).angle.to_degrees()
}

fn same_degrees(a: f64, b: f64) -> bool {
    let d = (a - b).rem_euclid(360.0);
    d < 1.0e-6 || 360.0 - d < 1.0e-6
}

fn frames_of(s: &Session, groups: &[u32]) -> Vec<(f64, bool, bool)> {
    groups.iter().map(|g| pose(doc(s), &at(doc(s), *g))).map(|p| (p.angle, p.flip_x, p.flip_y)).collect()
}

fn apply(s: &mut Session, id: u32, ops: &[(&str, f64)]) {
    for (op, by) in ops {
        match *op {
            "turn" => run(s, "shape.rotate", json!({"ids": [id], "by": by})),
            "flipx" => run(s, "shape.flip", json!({"ids": [id], "axis": "horizontal"})),
            _ => run(s, "shape.flip", json!({"ids": [id], "axis": "vertical"})),
        };
    }
}

fn scene(case: &Case) -> Scene {
    let mut s = blank_session();
    let back = drawn(&mut s, "rectangle", (2.0, 3.0), (8.0, 7.0));
    let member = drawn(&mut s, "rectangle", (5.0, 5.0), (7.0, 6.0));
    run(&mut s, "shape.rotate", json!({"ids": [member], "angle": 20}));
    let inner = group(&mut s, &[back, member]);
    apply(&mut s, inner, case.inner);
    let mut groups = vec![inner];
    if !case.outer.is_empty() {
        let third = drawn(&mut s, "rectangle", (8.5, 1.0), (9.5, 2.0));
        let outer = group(&mut s, &[inner, third]);
        apply(&mut s, outer, case.outer);
        groups.push(outer);
    }
    let page_shape = drawn(&mut s, "rectangle", (9.0, 8.0), (11.0, 9.0));
    Scene { s, member, page_shape, groups }
}

fn sign(case: &Case) -> f64 {
    if case.mirrors { -1.0 } else { 1.0 }
}

fn undo_gives_back(s: &mut Session, before: &crate::Snapshot, what: &str) {
    run(s, "edit.undo", json!({}));
    assert_eq!(snapshot(s).document, before.document, "{what}: one undo step gives the drawing back");
}

#[test]
fn a_member_is_turned_by_an_angle_as_it_is_seen_on_the_page_and_the_groups_keep_theirs() {
    for case in &CASES {
        for by in [25.0, 90.0, -90.0] {
            let what = format!("{}, by {by}", case.name);
            let Scene { mut s, member, groups, .. } = scene(case);
            let (c, angle) = (corners(&s, member), own_angle(&s, member));
            let (frames, before) = (frames_of(&s, &groups), snapshot(&s));
            run(&mut s, "shape.rotate", json!({"ids": [member], "by": by}));
            assert_corners(&what, corners(&s, member), c.map(|p| rot(middle(c), by, p)));
            assert!(same_degrees(own_angle(&s, member), angle + sign(case) * by), "{what}: Angle {}", own_angle(&s, member));
            assert_eq!(frames_of(&s, &groups), frames, "{what}: the groups' turn and flips");
            assert_eq!(check_session(&s), Ok(()), "{what}");
            undo_gives_back(&mut s, &before, &what);
        }
    }
}

#[test]
fn an_angle_that_is_set_is_the_members_own_angle() {
    for case in &CASES {
        let Scene { mut s, member, .. } = scene(case);
        let c = corners(&s, member);
        run(&mut s, "shape.rotate", json!({"ids": [member], "angle": 40}));
        assert!(same_degrees(own_angle(&s, member), 40.0), "{}: Angle {}", case.name, own_angle(&s, member));
        assert_corners(case.name, corners(&s, member), c.map(|p| rot(middle(c), sign(case) * 20.0, p)));
        let read = run(&mut s, "shape.placement", json!({"ids": [member]}));
        let angle = read["shapes"][0]["angle"].as_f64().expect("an angle");
        assert!(same_degrees(angle, 40.0), "{}: placement says {angle}", case.name);
    }
}

/// `point` of the page mirrored as a flip mirrors the shape `id`: in the frame of the shape's parent, along the parent's x (`horizontal`) or y axis,
/// through the point of that frame that stands at `centre` on the page. A shape of the page has the page's own axes.
fn mirrored_in_parent(s: &Session, id: u32, horizontal: bool, centre: P, point: P) -> P {
    let d = doc(s);
    let origin = parent_to_page(d, id, (0.0, 0.0));
    let axis = |unit: P| {
        let end = parent_to_page(d, id, unit);
        (end.0 - origin.0, end.1 - origin.1)
    };
    let (x, y) = (axis((1.0, 0.0)), axis((0.0, 1.0)));
    let inward = |q: P| {
        let q = (q.0 - origin.0, q.1 - origin.1);
        (q.0 * x.0 + q.1 * x.1, q.0 * y.0 + q.1 * y.1)
    };
    let (c, p) = (inward(centre), inward(point));
    parent_to_page(d, id, if horizontal { (2.0 * c.0 - p.0, p.1) } else { (p.0, 2.0 * c.1 - p.1) })
}

#[test]
fn a_flip_of_a_member_mirrors_it_along_the_axes_of_its_group_and_a_second_one_gives_it_back() {
    for case in &CASES {
        for (axis, horizontal) in [("horizontal", true), ("vertical", false)] {
            let what = format!("{}, {axis}", case.name);
            let Scene { mut s, member, groups, .. } = scene(case);
            let (c, angle) = (corners(&s, member), own_angle(&s, member));
            let flags = pose(doc(&s), &at(doc(&s), member));
            let (frames, before) = (frames_of(&s, &groups), snapshot(&s));
            let want = c.map(|p| mirrored_in_parent(&s, member, horizontal, middle(c), p));
            run(&mut s, "shape.flip", json!({"ids": [member], "axis": axis}));
            assert_corners(&what, corners(&s, member), want);
            assert!(same_degrees(own_angle(&s, member), -angle), "{what}: Angle {}", own_angle(&s, member));
            let now = pose(doc(&s), &at(doc(&s), member));
            assert_eq!((now.flip_x, now.flip_y), (flags.flip_x ^ horizontal, flags.flip_y ^ !horizontal), "{what}: the flips");
            assert!(near_p(now.pin, flags.pin), "{what}: the pin stays, {:?}", now.pin);
            assert_eq!(frames_of(&s, &groups), frames, "{what}: the groups' turn and flips");
            assert_eq!(check_session(&s), Ok(()), "{what}");
            run(&mut s, "shape.flip", json!({"ids": [member], "axis": axis}));
            assert_corners(&format!("{what}, twice"), corners(&s, member), c);
            run(&mut s, "edit.undo", json!({}));
            undo_gives_back(&mut s, &before, &what);
        }
    }
}

#[test]
fn several_shapes_flip_each_along_the_axes_of_its_group_about_the_middle_of_their_joint_box() {
    for case in &CASES {
        for (axis, horizontal) in [("horizontal", true), ("vertical", false)] {
            let what = format!("{}, {axis}", case.name);
            let Scene { mut s, member, page_shape, .. } = scene(case);
            let old = [corners(&s, member), corners(&s, page_shape)];
            let (x0, y0, x1, y1) = bounds(&old);
            let centre = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
            let want =
                [member, page_shape].map(|id| if id == member { old[0] } else { old[1] }.map(|p| mirrored_in_parent(&s, id, horizontal, centre, p)));
            run(&mut s, "shape.flip", json!({"ids": [member, page_shape], "axis": axis}));
            for (id, want) in [member, page_shape].into_iter().zip(want) {
                assert_corners(&format!("{what}, shape {id}"), corners(&s, id), want);
            }
            assert_eq!(check_session(&s), Ok(()), "{what}");
        }
    }
}

#[test]
fn a_member_is_sized_along_its_own_sides_by_the_box_that_a_turned_shape_of_the_page_takes() {
    for case in &CASES {
        let Scene { mut s, member, groups, .. } = scene(case);
        let c = corners(&s, member);
        let angle = own_angle(&s, member);
        let (frames, before) = (frames_of(&s, &groups), snapshot(&s));
        let (w, h) = (length(c[0], c[1]), length(c[0], c[3]));
        let corner = (c[0].0 + 0.3, c[0].1 - 0.2);
        run(&mut s, "shape.resize", json!({"id": member, "x": corner.0, "y": corner.1, "width": 2.0 * w, "height": 1.5 * h}));
        let got = corners(&s, member);
        let along = |from: P, to: P, by: f64| (corner.0 + (to.0 - from.0) * by, corner.1 + (to.1 - from.1) * by);
        assert!(near_p(got[0], corner), "{}: the corner {:?}, want {corner:?}", case.name, got[0]);
        assert!(near_p(got[1], along(c[0], c[1], 2.0)), "{}: the width {got:?} from {c:?}", case.name);
        assert!(near_p(got[3], along(c[0], c[3], 1.5)), "{}: the height {got:?} from {c:?}", case.name);
        assert!(same_degrees(own_angle(&s, member), angle), "{}: the angle stays", case.name);
        assert_eq!(frames_of(&s, &groups), frames, "{}: the groups' turn and flips", case.name);
        assert_eq!(check_session(&s), Ok(()), "{}", case.name);
        undo_gives_back(&mut s, &before, case.name);
    }
}

fn length(a: P, b: P) -> f64 {
    (b.0 - a.0).hypot(b.1 - a.1)
}

#[test]
fn a_member_is_stretched_with_a_shape_of_the_page_by_its_angle_on_the_page() {
    for case in &CASES {
        let Scene { mut s, member, page_shape, .. } = scene(case);
        let old = [corners(&s, member), corners(&s, page_shape)];
        let (x0, y0, x1, y1) = bounds(&old);
        let (width, height) = (2.0 * (x1 - x0), y1 - y0);
        run(&mut s, "shape.resize", json!({"ids": [member, page_shape], "x": x0, "y": y0, "width": width, "height": height}));
        for (id, was) in [(member, old[0]), (page_shape, old[1])] {
            let now = corners(&s, id);
            let what = format!("{}, shape {id}", case.name);
            let m = middle(was);
            assert!(near_p(middle(now), (x0 + (m.0 - x0) * 2.0, m.1)), "{what}: the middle {:?}", middle(now));
            // The stretch of the shape's own axes: 2 along the page's x, 1 along its y.
            let (sin, cos) = (was[1].1 - was[0].1).atan2(was[1].0 - was[0].0).sin_cos();
            let (fx, fy) = ((2.0 * cos).hypot(sin), (2.0 * sin).hypot(cos));
            assert!(near(length(now[0], now[1]), length(was[0], was[1]) * fx), "{what}: width {now:?}");
            assert!(near(length(now[0], now[3]), length(was[0], was[3]) * fy), "{what}: height {now:?}");
        }
        assert_eq!(check_session(&s), Ok(()), "{}", case.name);
    }
}

#[test]
fn a_member_and_a_shape_of_the_page_turn_as_one_about_the_middle_of_their_joint_box() {
    for case in &CASES {
        let Scene { mut s, member, page_shape, .. } = scene(case);
        let old = [corners(&s, member), corners(&s, page_shape)];
        let (x0, y0, x1, y1) = bounds(&old);
        let about = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        run(&mut s, "shape.rotate", json!({"ids": [member, page_shape], "by": 35}));
        for (id, was) in [(member, old[0]), (page_shape, old[1])] {
            assert_corners(&format!("{}, shape {id}", case.name), corners(&s, id), was.map(|p| rot(about, 35.0, p)));
        }
    }
}

/// The group of vector V90: 6 by 4 with its pin at (5, 5), one member filling it, and M, 2 by 1 with its pin at (4, 2.5) in the group; then `ops`
/// on the group. M's middle is then at (5.6160254, 5.9330127) on the page where the group is turned by 30 degrees.
fn vector_group(ops: &[(&str, f64)]) -> (Session, u32, u32) {
    let mut s = blank_session();
    let back = drawn(&mut s, "rectangle", (2.0, 3.0), (8.0, 7.0));
    let m = drawn(&mut s, "rectangle", (5.0, 5.0), (7.0, 6.0));
    let g = group(&mut s, &[back, m]);
    apply(&mut s, g, ops);
    (s, g, m)
}

/// The cells of shape `id` that a flip or a turn writes: `Angle` in degrees, the flips and the pin in its parent's frame.
fn cells(s: &Session, id: u32) -> (f64, bool, bool, P) {
    let p = pose(doc(s), &at(doc(s), id));
    (p.angle.to_degrees(), p.flip_x, p.flip_y, p.pin)
}

fn assert_cells(what: &str, s: &Session, id: u32, (angle, flip_x, flip_y, pin): (f64, bool, bool, P)) {
    let got = cells(s, id);
    assert!(same_degrees(got.0, angle) && (got.1, got.2) == (flip_x, flip_y) && near_p(got.3, pin), "{what}: {got:?}");
}

/// The corner at (0, 0) of the shape's own frame, on the page, to seven places.
fn corner_at(what: &str, s: &Session, id: u32, want: P) {
    let got = corners(s, id)[0];
    assert!((got.0 - want.0).abs() < 1.0e-6 && (got.1 - want.1).abs() < 1.0e-6, "{what}: the corner is at {got:?}, want {want:?}");
}

#[test]
fn the_member_of_the_vector_turns_and_flips_as_the_vector_says() {
    let (mut s, _, m) = vector_group(&[("turn", 30.0)]);
    let first = cells(&s, m);
    let (cos, sin) = (30.0_f64.to_radians().cos(), 30.0_f64.to_radians().sin());
    let c = corners(&s, m);
    assert!((middle(c).0 - 5.616_025_4).abs() < 1.0e-6 && (middle(c).1 - 5.933_012_7).abs() < 1.0e-6, "the fixture: {c:?}");
    assert!(near_p(c[0], (5.0, 5.0)), "the fixture: {c:?}");
    assert!(near_p(c[1], (5.0 + 2.0 * cos, 5.0 + 2.0 * sin)), "the fixture: {c:?}");
    run(&mut s, "shape.rotate", json!({"ids": [m], "by": 90}));
    assert_cells("turned by 90", &s, m, (90.0, false, false, (4.0, 2.5)));
    corner_at("turned by 90", &s, m, (6.549_038_1, 5.316_987_3));
    run(&mut s, "edit.undo", json!({}));
    for (axis, flips, corner) in [("horizontal", (true, false), (6.732_050_8, 6.0)), ("vertical", (false, true), (4.5, 5.866_025_4))] {
        run(&mut s, "shape.flip", json!({"ids": [m], "axis": axis}));
        assert_cells(axis, &s, m, (0.0, flips.0, flips.1, (4.0, 2.5)));
        corner_at(axis, &s, m, corner);
        run(&mut s, "shape.flip", json!({"ids": [m], "axis": axis}));
        assert_cells(&format!("{axis} twice"), &s, m, first);
        run(&mut s, "edit.undo", json!({}));
        run(&mut s, "edit.undo", json!({}));
    }
    run(&mut s, "shape.rotate", json!({"ids": [m], "angle": 120}));
    run(&mut s, "shape.flip", json!({"ids": [m], "axis": "horizontal"}));
    assert_cells("at 120 degrees", &s, m, (-120.0, true, false, (4.0, 2.5)));
}

#[test]
fn a_pin_off_the_middle_goes_to_its_place_on_the_other_side_and_the_box_stays() {
    let (mut s, _, m) = vector_group(&[("turn", 30.0)]);
    let before = corners(&s, m);
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": m, "cell": "LocPinX", "formula": "0 in"}));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": m, "cell": "PinX", "formula": "3 in"}));
    assert_corners("the same picture", corners(&s, m), before);
    run(&mut s, "shape.flip", json!({"ids": [m], "axis": "horizontal"}));
    assert_cells("pin off the middle", &s, m, (0.0, true, false, (5.0, 2.5)));
    assert_corners("the box stays", corners(&s, m), [before[1], before[0], before[3], before[2]]);
}

#[test]
fn members_of_one_group_flip_about_the_middle_of_their_box_in_its_frame_and_back() {
    let mut s = blank_session();
    let back = drawn(&mut s, "rectangle", (2.0, 3.0), (8.0, 7.0));
    let m = drawn(&mut s, "rectangle", (5.0, 5.0), (7.0, 6.0));
    let n = drawn(&mut s, "rectangle", (3.0, 3.5), (4.0, 4.5));
    let g = group(&mut s, &[back, m, n]);
    run(&mut s, "shape.rotate", json!({"ids": [g], "angle": 30}));
    let before = [cells(&s, m), cells(&s, n)];
    run(&mut s, "shape.flip", json!({"ids": [m, n], "axis": "horizontal"}));
    assert_cells("M", &s, m, (0.0, true, false, (2.0, 2.5)));
    assert_cells("N", &s, n, (0.0, true, false, (4.5, 1.0)));
    run(&mut s, "shape.flip", json!({"ids": [m, n], "axis": "horizontal"}));
    assert_cells("M again", &s, m, before[0]);
    assert_cells("N again", &s, n, before[1]);
}

#[test]
fn a_corner_handle_sizes_the_member_of_the_vector_along_its_own_sides() {
    let (mut s, _, m) = vector_group(&[("turn", 30.0)]);
    run(&mut s, "shape.resize", json!({"id": m, "x": 5.0, "y": 5.0, "width": 3.0, "height": 1.0}));
    assert_cells("sized", &s, m, (0.0, false, false, (4.5, 2.5)));
    assert!((corners(&s, m)[1].0 - (5.0 + 3.0 * 30.0_f64.to_radians().cos())).abs() < 1.0e-6);
    let mid = middle(corners(&s, m));
    assert!((mid.0 - 6.049_038_1).abs() < 1.0e-6 && (mid.1 - 6.183_012_7).abs() < 1.0e-6, "the middle {mid:?}");
}

#[test]
fn a_member_of_a_flipped_group_turns_the_other_way_and_flips_along_its_group() {
    let (mut s, _, m) = vector_group(&[("flipx", 0.0)]);
    run(&mut s, "shape.rotate", json!({"ids": [m], "by": 30}));
    assert!(same_degrees(own_angle(&s, m), -30.0), "Angle {}", own_angle(&s, m));
    run(&mut s, "shape.flip", json!({"ids": [m], "axis": "horizontal"}));
    assert_cells("flipped group", &s, m, (30.0, true, false, (4.0, 2.5)));
}

#[test]
fn a_flip_in_a_group_turned_and_flipped_moves_the_corner_as_the_vector_says() {
    // Turned by -30 degrees and then flipped, the group holds `Angle` 30 and `FlipX` 1.
    let (mut s, g, m) = vector_group(&[("turn", -30.0), ("flipx", 0.0)]);
    assert_cells("the fixture", &s, g, (30.0, true, false, (5.0, 5.0)));
    corner_at("the fixture", &s, m, (5.0, 5.0));
    run(&mut s, "shape.flip", json!({"ids": [m], "axis": "horizontal"}));
    assert_cells("turned and flipped group", &s, m, (0.0, true, false, (4.0, 2.5)));
    corner_at("turned and flipped group", &s, m, (3.267_949_2, 4.0));
}

/// The ends of line `id` on the page.
fn ends(s: &Session, id: u32) -> (P, P) {
    (end_on_page(doc(s), id, "Begin"), end_on_page(doc(s), id, "End"))
}

#[test]
fn a_line_among_the_members_is_turned_and_flipped_by_its_ends_on_the_page() {
    for case in &CASES {
        let mut s = blank_session();
        let back = drawn(&mut s, "rectangle", (2.0, 3.0), (8.0, 7.0));
        let line = drawn(&mut s, "line", (3.0, 4.0), (6.0, 5.0));
        let g = group(&mut s, &[back, line]);
        apply(&mut s, g, case.inner);
        if !case.outer.is_empty() {
            let third = drawn(&mut s, "rectangle", (8.5, 1.0), (9.5, 2.0));
            let outer = group(&mut s, &[g, third]);
            apply(&mut s, outer, case.outer);
        }
        let (b, e) = ends(&s, line);
        let mid = ((b.0 + e.0) / 2.0, (b.1 + e.1) / 2.0);
        run(&mut s, "shape.rotate", json!({"ids": [line], "by": 90}));
        let (b2, e2) = ends(&s, line);
        assert!(near_p(b2, rot(mid, 90.0, b)) && near_p(e2, rot(mid, 90.0, e)), "{}: {b2:?} {e2:?}", case.name);
        run(&mut s, "edit.undo", json!({}));
        let want = [b, e].map(|p| mirrored_in_parent(&s, line, true, mid, p));
        run(&mut s, "shape.flip", json!({"ids": [line], "axis": "horizontal"}));
        let (b3, e3) = ends(&s, line);
        assert!(near_p(b3, want[0]) && near_p(e3, want[1]), "{}: {b3:?} {e3:?}, want {want:?}", case.name);
        run(&mut s, "edit.undo", json!({}));
        run(&mut s, "shape.rotate", json!({"ids": [line], "angle": 10}));
        let (b4, e4) = ends(&s, line);
        let angle = (e4.1 - b4.1).atan2(e4.0 - b4.0).to_degrees();
        let want = own_angle_on_page(case, 10.0);
        assert!(same_degrees(angle, want), "{}: the line points at {angle}, want {want}", case.name);
        assert_eq!(check_session(&s), Ok(()), "{}", case.name);
    }
}

/// Where the direction `own` of a member's parent frame points on the page: the groups' turn plus `own`, taken away where they mirror. For a
/// flip of the groups along x the direction is mirrored too (180 - own).
fn own_angle_on_page(case: &Case, own: f64) -> f64 {
    let mut angle = own;
    for (op, by) in case.inner.iter().chain(case.outer) {
        angle = match *op {
            "turn" => angle + by,
            "flipx" => 180.0 - angle,
            _ => -angle,
        };
    }
    angle
}

#[test]
fn the_handles_angle_snaps_to_the_angle_of_a_shape_on_the_page() {
    let mut s = blank_session();
    let back = drawn(&mut s, "rectangle", (2.0, 3.0), (8.0, 7.0));
    let m = drawn(&mut s, "rectangle", (5.0, 5.0), (7.0, 6.0));
    let g = group(&mut s, &[back, m]);
    run(&mut s, "shape.rotate", json!({"ids": [g], "angle": 30}));
    let other = drawn(&mut s, "rectangle", (9.0, 8.0), (11.0, 9.0));
    run(&mut s, "shape.rotate", json!({"ids": [other], "angle": 50}));
    // The member stands at 49 degrees on the page (30 + 19), one degree from the other shape: it comes to 50, and its own angle to 20.
    let out = run(&mut s, "shape.rotate", json!({"ids": [m], "angle": 19.5, "snap": {"zoom": 96, "radius": 5}}));
    assert!(same_degrees(own_angle(&s, m), 20.0), "Angle {}", own_angle(&s, m));
    assert!(same_degrees(out["snap"]["angle"].as_f64().expect("an angle"), 20.0), "{out}");
}

#[test]
fn a_member_is_sized_with_snap_along_its_own_sides() {
    let Scene { mut s, member, .. } = scene(&CASES[0]);
    assert!(diacraft_engine::snap::snaps_in_its_own_axes(doc(&s), 1, member), "a member of a turned group is snapped along its own sides");
    let c = corners(&s, member);
    let params: Value = json!({"id": member, "x": c[0].0, "y": c[0].1, "width": 3.0, "height": 1.0, "snap": {"zoom": 96}});
    run(&mut s, "shape.resize", params);
    assert_eq!(check_session(&s), Ok(()));
}
