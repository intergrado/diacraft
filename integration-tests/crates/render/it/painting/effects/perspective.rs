//! A 3-D turn seen in perspective, text on a turned face and the lift from the ground (`shape-effects.md` the perspective half).
//!
//! The eye is on the view axis through the shape's pin, 6.25 in of paper over the tangent of half the field of view in front of it, for a
//! shape of any size; a positive turn about the vertical axis brings the right side toward it. A point of the solid is turned about the pin
//! and seen at `eye / (eye - z)` times its turned x and y. The tests write that rule out from first principles for the points they name.
//! Every picture is drawn with no paper, at 200 to the inch unless a test says otherwise.

use std::f64::consts::FRAC_1_SQRT_2;

use diacraft_doc::{Cell, CellAddr, ForeignData, RowKey, Value};
use diacraft_render::{Renderer, SkipKind};
use diacraft_testkit::build::{PageBuilder, ShapeBuilder};
use kurbo::Rect;

use crate::output::export::export::{Op, Recorder};
use crate::painting::effects::effects::{bare, in_points, near, one, pt, rows, same_pixels};
use crate::painting::effects::three_d::{PX, boxed, centred, deep, degrees, drawn, ink, turned};
use crate::painting::picture::pictures::{foreign, picture, png_of};
use crate::support::*;

/// A field of view of `fov` degrees on a shape whose `RotationType` is 2.
fn seen_in(sb: ShapeBuilder, fov: f64) -> ShapeBuilder {
    sb.cell("Perspective", &degrees(fov))
}

/// A black square of 1 inch with its pin in the middle, at (2, 2) on the page of 4 by 4 inches.
fn square_at_pin() -> ShapeBuilder {
    centred(2.0, 2.0, 1.0, 1.0)
}

/// How far in front of the pin the eye stands, in paper inches, in a field of view of `fov` degrees.
fn eye(fov: f64) -> f64 {
    6.25 / (fov.to_radians() / 2.0).tan()
}

/// Where the point `(u, v, z)` of a shape, in inches from its pin with z toward the viewer, is seen, from the pin, when the shape is turned `turn`
/// degrees about the vertical axis and seen in a field of view of `fov` degrees.
fn pinhole(turn: f64, fov: f64, (u, v, z): (f64, f64, f64)) -> (f64, f64) {
    let eye = eye(fov);
    let (s, c) = turn.to_radians().sin_cos();
    let (x, z) = (c * u - s * z, s * u + c * z);
    let scale = eye / (eye - z);
    (x * scale, v * scale)
}

/// The height, in inches, of what is more than half there in the column of pixels at `x`.
fn column(pic: &Pic, x: f64) -> f64 {
    let (w, h) = (pic.r.width as usize, pic.r.height as usize);
    let px = ((x * pic.ppi).floor() as usize).min(w - 1);
    (0..h).filter(|y| pic.r.rgba_premul[(y * w + px) * 4 + 3] > 127).count() as f64 / pic.ppi
}

/// The heights in inches of the left and the right edge of `shape`, a black rectangle with no line, turned 40 degrees about the vertical axis on
/// `page` and seen in a field of view of `fov` degrees: the heights of two columns inside it, taken on to where the ink ends.
fn edge_heights(shape: ShapeBuilder, page: PageBuilder, fov: f64) -> (f64, f64) {
    let pic = bare(&base().page(1, page.shape(seen_in(turned(shape, "2", 40.0, 0.0, 0.0), fov))).build(), 200.0);
    assert_eq!(rows(&pic), [], "what is drawn is not reported");
    let ink = ink(&pic);
    let (a, b) = (ink.x0 + 0.1, ink.x1 - 0.1);
    let (at_a, at_b) = (column(&pic, a), column(&pic, b));
    let slope = (at_b - at_a) / (b - a);
    (at_a - slope * (a - ink.x0), at_b + slope * (ink.x1 - b))
}

/// The width, in inches, of what is more than half there in the row of pixels at `y`.
fn row_width(pic: &Pic, y: f64) -> f64 {
    let (w, h) = (pic.r.width as usize, pic.r.height as usize);
    let py = (((pic.page_h - y) * pic.ppi).floor() as usize).min(h - 1);
    (0..w).filter(|x| pic.r.rgba_premul[(py * w + x) * 4 + 3] > 127).count() as f64 / pic.ppi
}

/// The edges of a rectangle `w` by `h` inches about the middle of a page of 8 by 8 inches, against `want`, each to 0.02 in.
#[track_caller]
fn edges_are(w: f64, h: f64, fov: f64, want: (f64, f64)) {
    let (left, right) = edge_heights(centred(4.0, 4.0, w, h), page(8.0, 8.0), fov);
    near(left, want.0, 0.02, &format!("{w} by {h} at {fov}: the left edge"));
    near(right, want.1, 0.02, &format!("{w} by {h} at {fov}: the right edge"));
}

#[test]
fn a_2_by_1_inch_rectangle_has_the_edges_of_the_eye() {
    // X 40 degrees. The right side is the near one.
    edges_are(2.0, 1.0, 60.0, (0.94, 1.07));
    edges_are(2.0, 1.0, 120.0, (0.84, 1.23));
}

#[test]
fn the_eye_stands_at_the_same_distance_from_a_shape_of_any_size() {
    // An eye that goes with the shape's width gives 1.89 and 2.12 in for the 4 by 2 in shape at 60 degrees.
    for (w, h, fov, want) in [
        (4.0, 2.0, 60.0, (1.79, 2.27)),
        (4.0, 2.0, 120.0, (1.47, 3.11)),
        (2.0, 2.0, 60.0, (1.89, 2.13)),
        (2.0, 2.0, 120.0, (1.70, 2.43)),
        (1.0, 0.5, 60.0, (0.49, 0.52)),
        (1.0, 0.5, 120.0, (0.46, 0.55)),
    ] {
        edges_are(w, h, fov, want);
    }
}

#[test]
fn the_eye_is_a_length_on_paper_on_a_page_with_a_drawing_scale() {
    // Ten inches of the drawing are one of paper: a shape of 20 by 10 in is 2 by 1 in on the paper, seen as is.
    let (left, right) = edge_heights(centred(20.0, 20.0, 20.0, 10.0), page(40.0, 40.0).cell("DrawingScale", "10"), 60.0);
    near(left, 0.94, 0.02, "the left edge");
    near(right, 1.07, 0.02, "the right edge");
}

#[test]
fn a_positive_x_rotation_brings_the_right_side_near_in_a_parallel_view_and_in_perspective() {
    // A parallel view of a 1 in square with a depth of 40 pt shows the right side wall, and no left one.
    let pic = drawn(turned(deep(square_at_pin(), 40.0), "1", 40.0, 0.0, 0.0));
    let half = 0.5 * 40.0_f64.to_radians().cos();
    assert!(green_at(&pic, 2.0 + half + 0.1, 2.0), "the right wall");
    assert!(empty_at(&pic, 2.0 - half - 0.03, 2.0), "and no left one");
    let (left, right) = edge_heights(centred(4.0, 4.0, 2.0, 1.0), page(8.0, 8.0), 60.0);
    assert!(right > left * 1.05, "in perspective the right edge is the longer: {left} {right}");
}

#[test]
fn a_positive_y_rotation_brings_the_top_near_in_a_parallel_view_and_in_perspective() {
    let pic = drawn(turned(deep(square_at_pin(), 40.0), "1", 0.0, 40.0, 0.0));
    let half = 0.5 * 40.0_f64.to_radians().cos();
    assert!(green_at(&pic, 2.0, 2.0 + half + 0.1), "the top wall");
    assert!(empty_at(&pic, 2.0, 2.0 - half - 0.03), "and no bottom one");
    // A 2 by 1 in rectangle at 60 degrees: the top edge is 989 pixels long at 480 to the inch, and the bottom one 933.
    let sb = seen_in(turned(centred(4.0, 4.0, 2.0, 1.0), "2", 0.0, 40.0, 0.0), 60.0);
    let pic = bare(&base().page(1, page(8.0, 8.0).shape(sb)).build(), 200.0);
    let ink = ink(&pic);
    let (low, high) = (ink.y0 + 0.1, ink.y1 - 0.1);
    let slope = (row_width(&pic, high) - row_width(&pic, low)) / (high - low);
    let (bottom, top) = (row_width(&pic, low) - slope * (low - ink.y0), row_width(&pic, high) + slope * (ink.y1 - high));
    near(top, 989.0 / 480.0, 0.01, "the top edge");
    near(bottom, 933.0 / 480.0, 0.01, "the bottom edge");
}

#[test]
fn a_positive_z_rotation_turns_counterclockwise_in_a_parallel_view_and_in_perspective() {
    // A bar of 2 by 0.5 in turned 40 degrees: its long edge rises to the right.
    for kind in ["1", "2"] {
        let pic = drawn(seen_in(turned(centred(2.0, 2.0, 2.0, 0.5), kind, 0.0, 0.0, 40.0), 60.0));
        let (s, c) = 40.0_f64.to_radians().sin_cos();
        assert!(black_at(&pic, 2.0 + 0.8 * c, 2.0 + 0.8 * s), "type {kind}: the right end is up");
        assert!(empty_at(&pic, 2.0 + 0.8 * c, 2.0 - 0.8 * s), "type {kind}: and not down");
    }
}

#[test]
fn a_square_turned_30_degrees_has_its_near_edge_on_the_right() {
    // The perspective half: a 1 in square, 60 degrees of view, X 30. The right edge is seen 0.443 in right of the pin and the left one
    // 0.423 in left of it, where the straight map of the face's middle puts them at 0.433 in.
    let pic = drawn(seen_in(turned(square_at_pin(), "2", 30.0, 0.0, 0.0), 60.0));
    let box_of = ink(&pic);
    near(box_of.x1, 2.443, PX, "the near edge");
    near(box_of.x0, 1.577, PX, "the far edge");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_shape_is_flat_only_where_it_comes_near_the_eye() {
    // At 120 degrees the eye is 3.61 in from the pin, and a tenth of that from the eye is 3.25 in from the pin toward the viewer. A shape of 12 by
    // 1 in turned 40 degrees puts its right edge 3.86 in toward the viewer, and one 9 in wide 2.89 in. A shape of 0.5 by 12 in reaches 6 in from
    // its pin, but puts nothing more than 0.16 in toward the viewer.
    let at = |w: f64, h: f64, turn: f64| {
        let sb = seen_in(turned(centred(12.0, 8.0, w, h), "2", turn, 0.0, 0.0), 120.0);
        bare(&base().page(1, page(24.0, 16.0).shape(sb)).build(), 50.0)
    };
    let flat = at(12.0, 1.0, 0.0);
    let wide = at(12.0, 1.0, 40.0);
    same_pixels(&wide, &flat, "drawn flat");
    assert_eq!(rows(&wide), [(SkipKind::Rotation3d, 1)]);
    assert_eq!(rows(&at(9.0, 1.0, 40.0)), [], "one that comes no nearer is turned");
    let (_, near_edge) = edge_heights(centred(2.0, 8.0, 0.5, 12.0), page(4.0, 16.0), 120.0);
    near(near_edge, 12.0 * eye(120.0) / (eye(120.0) - 0.25 * 40.0_f64.to_radians().sin()), 0.05, "one that reaches far up and down is turned");
}

#[test]
fn a_shape_off_the_view_that_perspective_brings_into_it_is_drawn() {
    // A square of 0.5 in whose pin is 38 in left of the page, its frame 4.5 in right of the pin, lifted 9.5 in: the eye, 10.8 in off, sees it
    // 8.2 times as far out as it is, which is on the page.
    let sb = geometry_of(shape_at(1, -38.0, 2.0, 0.5, 0.5), rect_rows(0.5, 0.5))
        .cell("LocPinX", "-4.5")
        .cell("LocPinY", "0.25")
        .cell("FillForegnd", "#000000")
        .cell("LinePattern", "0");
    let pic = drawn(seen_in(turned(sb, "2", 0.0, 0.0, 0.0), 60.0).cell("DistanceFromGround", &in_points(684.0)));
    assert!(black_at(&pic, 1.0, 2.0), "seen on the page");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_field_of_view_of_nothing_is_the_parallel_drawing() {
    // RotationType 2 and Perspective 0 give the parallel drawing, with or without a depth, and say nothing of it.
    for depth in [0.0, 20.0] {
        let at = |kind: &str| drawn(turned(deep(centred(2.0, 2.0, 2.0, 1.0), depth), kind, 60.0, 0.0, 0.0));
        let (perspective, parallel) = (at("2"), at("1"));
        same_pixels(&perspective, &parallel, &format!("depth {depth}"));
        assert_eq!(rows(&perspective), [], "depth {depth}");
    }
    let flat = drawn(turned(centred(2.0, 2.0, 2.0, 1.0), "2", 60.0, 0.0, 0.0));
    boxed(ink(&flat), Rect::new(1.5, 1.5, 2.5, 2.5), PX, "1 in by 1 in about its pin");
}

#[test]
fn a_perspective_value_beside_another_type_is_not_a_perspective() {
    // A non-zero value with a type that is not 2 is kept and drawn as 0.
    let at = |kind: &str| drawn(seen_in(turned(centred(2.0, 2.0, 2.0, 1.0), kind, 60.0, 0.0, 0.0), 60.0));
    let parallel = drawn(turned(centred(2.0, 2.0, 2.0, 1.0), "1", 60.0, 0.0, 0.0));
    same_pixels(&at("1"), &parallel, "type 1 with a field of view");
    assert_eq!(rows(&at("1")), []);
}

#[test]
fn the_near_side_of_a_turned_shape_is_larger_in_perspective() {
    // A 1 in square turned 30 degrees about the vertical axis, in a field of view of 60 degrees: its right edge comes toward the eye.
    let pic = drawn(seen_in(turned(square_at_pin(), "2", 30.0, 0.0, 0.0), 60.0));
    let seen = |u: f64, v: f64| {
        let (x, y) = pinhole(30.0, 60.0, (u, v, 0.0));
        (2.0 + x, 2.0 + y)
    };
    let (left_top, right_top) = (seen(-0.5, 0.5), seen(0.5, 0.5));
    let (left_bottom, right_bottom) = (seen(-0.5, -0.5), seen(0.5, -0.5));
    let want = Rect::new(left_top.0, right_bottom.1, right_top.0, right_top.1);
    boxed(ink(&pic), want, PX, "the square in perspective");
    assert!(left_top.0 < left_bottom.0 + 1.0e-9 && (right_top.1 - 2.0) > (left_top.1 - 2.0) * 1.04, "the right edge is the taller");
    // Its top and bottom edges are straight lines to the right edge: the height at a column is the line's.
    for fraction in [0.1, 0.5, 0.9] {
        let x = left_top.0 + (right_top.0 - left_top.0) * fraction;
        let height = 2.0 * (left_top.1 + (right_top.1 - left_top.1) * fraction - 2.0);
        near(column(&pic, x), height, 0.012, &format!("height {fraction} of the way across"));
    }
    assert_eq!(rows(&pic), [], "what is drawn is not reported");
}

#[test]
fn a_wider_field_of_view_is_stronger() {
    let near_height = |fov: f64| {
        let pic = drawn(seen_in(turned(square_at_pin(), "2", 30.0, 0.0, 0.0), fov));
        column(&pic, ink(&pic).x1 - 0.02)
    };
    let (narrow, middle, wide) = (near_height(20.0), near_height(60.0), near_height(100.0));
    assert!(narrow < middle && middle < wide, "{narrow} {middle} {wide}");
    assert!(narrow > 0.98 && narrow < 1.2, "a narrow field is nearly parallel: {narrow}");
}

#[test]
fn a_perspective_with_nothing_turned_nothing_deep_and_nothing_lifted_is_the_flat_drawing() {
    let flat = one(square_at_pin_page());
    let pic = one(seen_in(turned(square_at_pin_page(), "2", 0.0, 0.0, 0.0), 60.0));
    same_pixels(&pic, &flat, "nothing to see");
    assert_eq!(rows(&pic), []);
}

/// The square at the middle of the page of 2 by 2 inches, for the tests that draw with `one`.
fn square_at_pin_page() -> ShapeBuilder {
    crate::painting::effects::three_d::mid_square()
}

/// A black square of 1 inch whose left edge is 1 inch to the right of its pin, which is at (1, 2) on the page of 4 by 4 inches, with a green
/// extrusion `depth` points deep.
fn beside(depth: f64) -> ShapeBuilder {
    let sb = geometry_of(shape_at(1, 1.0, 2.0, 1.0, 1.0), rect_rows(1.0, 1.0))
        .cell("LocPinX", "-1")
        .cell("LocPinY", "0.5")
        .cell("FillForegnd", "#000000")
        .cell("LinePattern", "0");
    deep(sb, depth)
}

/// Whether the pixel at `(x, y)` is a face of the green depth colour, lit by where it faces.
fn green_at(pic: &Pic, x: f64, y: f64) -> bool {
    let p = pic.at(x, y);
    p[3] > 250 && p[1] > 80 && p[0] < 6 && p[2] < 6
}

fn black_at(pic: &Pic, x: f64, y: f64) -> bool {
    let p = pic.at(x, y);
    p[3] > 250 && p[0] < 6 && p[1] < 6 && p[2] < 6
}

fn empty_at(pic: &Pic, x: f64, y: f64) -> bool {
    pic.at(x, y)[3] < 6
}

#[test]
fn a_deep_shape_beside_the_eyes_axis_shows_the_wall_that_faces_it() {
    // Face on, in a field of view of 45 degrees. The eye is over the pin, 1 inch to the left of the shape, so it sees the shape's left wall; the
    // back is farther away and so smaller: its left edge is at eye / (eye + depth) of the face's.
    let depth = pt(20.0);
    let eye = eye(45.0);
    let back_left = 1.0 + eye / (eye + depth);
    let pic = drawn(seen_in(turned(beside(20.0), "2", 0.0, 0.0, 0.0), 45.0));
    assert!(green_at(&pic, (back_left + 2.0) / 2.0, 2.0), "the middle of the left wall");
    assert!(green_at(&pic, back_left + 0.01, 2.0) && green_at(&pic, 2.0 - 0.01, 2.0), "from the back's edge to the face's");
    assert!(empty_at(&pic, back_left - 0.03, 2.0), "nothing beyond the back's edge");
    assert!(black_at(&pic, 2.5, 2.0), "the face is the shape's own fill");
    // The top is at the eye's height or above it: no top wall.
    assert!(empty_at(&pic, 2.5, 2.52), "no wall above");
    assert_eq!(rows(&pic), []);
    // With no depth there is no wall.
    let flat = drawn(seen_in(turned(beside(0.0), "2", 0.0, 0.0, 0.0), 45.0));
    assert!(!green_at(&flat, (back_left + 2.0) / 2.0, 2.0));
}

#[test]
fn the_lift_from_the_ground_moves_the_turned_face() {
    // The face stands 12 pt above the ground plane that the pin is on, and the turn about the pin takes it
    // sin 30 x 12 pt = 6 pt to the left.
    let at = |sb: ShapeBuilder| turned(sb, "1", 30.0, 0.0, 0.0);
    let plain = ink(&drawn(at(square_at_pin())));
    let lifted = drawn(at(square_at_pin()).cell("DistanceFromGround", &in_points(12.0)));
    let moved = ink(&lifted);
    near(moved.x0 - plain.x0, -pt(6.0), 0.004, "the left edge moved");
    near(moved.x1 - plain.x1, -pt(6.0), 0.004, "the right edge moved");
    near(moved.y0 - plain.y0, 0.0, 0.004, "and no higher");
    assert_eq!(rows(&lifted), [], "the lift is drawn");
    // Face on, a parallel view shows nothing of it.
    let face_on = drawn(turned(square_at_pin(), "1", 0.0, 0.0, 0.0).cell("DistanceFromGround", &in_points(12.0)));
    same_pixels(&face_on, &drawn(square_at_pin()), "face on");
    assert_eq!(rows(&face_on), []);
    // An oblique view toward the top right (RotationType 4) shows a lifted face moved away from that corner, by half the lift along the diagonal.
    let oblique = drawn(turned(square_at_pin(), "4", 0.0, 0.0, 0.0).cell("DistanceFromGround", &in_points(12.0)));
    let by = pt(12.0) * FRAC_1_SQRT_2 / 2.0;
    let plain = ink(&drawn(square_at_pin()));
    near(ink(&oblique).x0 - plain.x0, -by, 0.004, "oblique, left edge");
    near(ink(&oblique).y1 - plain.y1, -by, 0.004, "oblique, top edge");
    assert_eq!(rows(&oblique), []);
}

#[test]
fn a_lift_brings_a_shape_nearer_the_eye_in_perspective() {
    // No turn: the face at height h is seen at eye / (eye - h) times its size.
    let eye = eye(45.0);
    let scale = eye / (eye - pt(20.0));
    let pic = drawn(seen_in(turned(square_at_pin(), "2", 0.0, 0.0, 0.0), 45.0).cell("DistanceFromGround", &in_points(20.0)));
    boxed(ink(&pic), Rect::new(2.0 - 0.5 * scale, 2.0 - 0.5 * scale, 2.0 + 0.5 * scale, 2.0 + 0.5 * scale), PX, "larger, about the pin");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_lift_past_the_eye_is_drawn_flat_and_said() {
    // The eye is 10.8 inches from the pin at 60 degrees: a lift of 720 pt (10 inches) puts the face almost in it. The eye does not move with
    // the lift, and at 120 degrees, 3.61 inches off, a tenth of its distance short of it is 233.8 pt.
    let flat = drawn(square_at_pin());
    let lifted =
        |fov: f64, points: f64| drawn(seen_in(turned(square_at_pin(), "2", 0.0, 0.0, 0.0), fov).cell("DistanceFromGround", &in_points(points)));
    let pic = lifted(60.0, 720.0);
    same_pixels(&pic, &flat, "drawn flat");
    assert_eq!(rows(&pic), [(SkipKind::Rotation3d, 1)]);
    assert_eq!(rows(&lifted(120.0, 230.0)), [], "short of a tenth of the eye's distance");
    let past = lifted(120.0, 240.0);
    same_pixels(&past, &flat, "and past it");
    assert_eq!(rows(&past), [(SkipKind::Rotation3d, 1)]);
}

#[test]
fn a_field_of_view_past_120_degrees_is_drawn_as_120_and_said() {
    let at = |fov: f64| drawn(seen_in(turned(square_at_pin(), "2", 30.0, 0.0, 0.0), fov));
    let (wide, widest) = (at(120.0), at(150.0));
    same_pixels(&widest, &wide, "150 as 120");
    assert_eq!(rows(&wide), []);
    assert_eq!(rows(&widest), [(SkipKind::Rotation3d, 1)]);
}

/// A 2 by 1 inch box with no fill and no line, its pin in the middle at (2, 2), showing two wide letters in black.
fn words() -> ShapeBuilder {
    centred(2.0, 2.0, 2.0, 1.0).cell("FillPattern", "0").text("WW").row_cell("Character", None, RowKey::Ix(0), "Size", "0.5").row_cell(
        "Character",
        None,
        RowKey::Ix(0),
        "Color",
        "#000000",
    )
}

/// The same, with its text block on the right half of the box: one inch square, its middle half an inch to the right of the pin.
fn words_on_the_right() -> ShapeBuilder {
    words()
        .cell("TxtPinX", "1.5")
        .cell("TxtPinY", "0.5")
        .cell("TxtLocPinX", "0.5")
        .cell("TxtLocPinY", "0.5")
        .cell("TxtWidth", "1")
        .cell("TxtHeight", "1")
}

#[test]
fn text_is_turned_with_its_face_unless_it_is_kept_flat() {
    // KeepTextFlat true and RotationXAngle 60 degrees: the text at its unturned size; false: narrowed to half its width.
    let flat = ink(&drawn(words()));
    assert!(flat.width() > 0.5, "the letters are drawn: {flat:?}");
    let at = |keep: &str| drawn(turned(words(), "1", 60.0, 0.0, 0.0).cell("KeepTextFlat", keep));
    let (follows, kept) = (at("0"), at("1"));
    let (follows_ink, kept_ink) = (ink(&follows), ink(&kept));
    near(follows_ink.width(), flat.width() / 2.0, 0.012, "narrowed to half its width");
    near(follows_ink.height(), flat.height(), 0.012, "as high as before");
    near(kept_ink.width(), flat.width(), 0.012, "kept at its size");
    near(kept_ink.height(), flat.height(), 0.012, "kept as high");
    near(kept_ink.center().x, flat.center().x, 0.012, "kept in its place: the block's middle is on the pin");
    assert_eq!(rows(&follows), [], "no row for the text");
    assert_eq!(rows(&kept), []);
}

#[test]
fn text_kept_flat_goes_to_where_the_middle_of_its_block_is_seen() {
    // The block's middle is half an inch right of the pin: turned 60 degrees about the vertical axis that place is a quarter of an inch.
    let flat = ink(&drawn(words_on_the_right()));
    let at = |keep: &str| ink(&drawn(turned(words_on_the_right(), "1", 60.0, 0.0, 0.0).cell("KeepTextFlat", keep)));
    let (follows, kept) = (at("0"), at("1"));
    near(follows.width(), flat.width() / 2.0, 0.012, "narrowed");
    near(follows.center().x, 2.0 + (flat.center().x - 2.0) / 2.0, 0.012, "turned about the pin");
    near(kept.width(), flat.width(), 0.012, "not narrowed");
    near(kept.center().x, flat.center().x - 0.25, 0.012, "moved by what the middle of its block moves");
}

#[test]
fn text_in_perspective_follows_the_face_or_stays_flat() {
    let flat = ink(&drawn(words()));
    // The box is 2 by 1 inches about the pin, seen in a field of view of 120 degrees.
    let on_the_face = |x: f64| 2.0 + pinhole(30.0, 120.0, (x - 2.0, 0.0, 0.0)).0;
    let at = |keep: &str| ink(&drawn(seen_in(turned(words(), "2", 30.0, 0.0, 0.0), 120.0).cell("KeepTextFlat", keep)));
    let follows = at("0");
    near(follows.x0, on_the_face(flat.x0), 0.012, "the left of the letters on the face");
    near(follows.x1, on_the_face(flat.x1), 0.012, "the right of the letters on the face");
    assert!(follows.height() > flat.height(), "the letters on the near side are larger: {follows:?} {flat:?}");
    let kept = at("1");
    near(kept.x0, flat.x0, 0.012, "flat, left");
    near(kept.x1, flat.x1, 0.012, "flat, right");
    near(kept.height(), flat.height(), 0.012, "flat, height");
}

#[test]
fn the_fill_and_the_line_follow_the_projected_face_and_not_a_straight_map_of_it() {
    // A black square with a 4 pt red line, 30 degrees about the vertical axis in a field of view of 120 degrees. The straight map that fits the face
    // best at its middle puts the right edge at 0.433 inches from the pin; the face puts it at 0.465.
    let right = pinhole(30.0, 120.0, (0.5, 0.0, 0.0)).0;
    assert!((right - 0.465).abs() < 0.001, "{right}");
    let sb = seen_in(turned(square_at_pin(), "2", 30.0, 0.0, 0.0), 120.0)
        .cell("LinePattern", "1")
        .cell("LineWeight", &in_points(4.0))
        .cell("LineColor", "#FF0000");
    let pic = drawn(sb);
    let red = |x: f64| {
        let p = pic.at(2.0 + x, 2.0);
        p[3] > 250 && p[0] > 250 && p[1] < 6 && p[2] < 6
    };
    assert!(red(right - 0.015), "the line on the right edge of the face");
    assert!(black_at(&pic, 2.0 + right - 0.07, 2.0), "the fill reaches the line");
    assert!(empty_at(&pic, 2.0 + right + 0.045, 2.0), "nothing outside the line");
    // The left edge is the far one: 0.405 from the pin, where the straight map has the line out to 0.461.
    let left = pinhole(30.0, 120.0, (-0.5, 0.0, 0.0)).0;
    assert!((left + 0.405).abs() < 0.001, "{left}");
    assert!(empty_at(&pic, 2.0 + left - 0.045, 2.0), "nothing past the far edge, where the straight map's line is");
}

#[test]
fn the_reflection_copies_the_turned_text() {
    let pic = drawn(turned(words(), "1", 60.0, 0.0, 0.0).cell("ReflectionSize", "0.5").cell("ReflectionTrans", "0"));
    let flat = ink(&drawn(words()));
    // Below the box, which ends at y = 1.5, is the copy, faded out by y = 1. Its letters are as narrow as the turned text: half the flat width.
    let dark_between =
        |x0: f64, x1: f64| (0..100).any(|i| (0..200).any(|j| pic.at(x0 + (x1 - x0) * f64::from(i) / 99.0, 1.5 - 0.0025 * f64::from(j))[3] > 20));
    assert!(dark_between(1.9, 2.1), "a copy under the box, in the middle");
    let (inner, outer) = (flat.width() / 4.0 + 0.08, flat.width() / 2.0 - 0.05);
    assert!(!dark_between(2.0 + inner, 2.0 + outer) && !dark_between(2.0 - outer, 2.0 - inner), "no wider than the turned letters");
    assert_eq!(rows(&pic), []);
}

/// A picture of 1 inch, its pin in the middle at (2, 2), turned `turn` degrees about the vertical axis in a field of view of `fov` degrees.
fn seen_picture(png: Vec<u8>, turn: f64, fov: f64) -> ShapeBuilder {
    let shape = picture(1.5, 1.5, 1.0, 1.0, foreign("Image", "image/png", png)).cell("LocPinX", "0.5").cell("LocPinY", "0.5");
    seen_in(turned(shape.cell("PinX", "2").cell("PinY", "2"), "2", turn, 0.0, 0.0), fov)
}

/// The corners of that picture's face from the pin, as they are seen: the lower left, the lower right, the upper left and the upper right.
fn seen_corners(turn: f64, fov: f64) -> [(f64, f64); 4] {
    [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)].map(|(u, v)| pinhole(turn, fov, (u, v, 0.0)))
}

/// A picture of one colour.
fn plain_png(rgba: [u8; 4]) -> Vec<u8> {
    png_of(16, 16, move |_, _| rgba)
}

/// Whether the pixel `p` is `want` to a level or two of each channel: the pixel two cells share is covered by both to within that.
fn close_to(p: [u8; 4], want: [u8; 4]) -> bool {
    p.iter().zip(want).all(|(a, b)| a.abs_diff(b) <= 2)
}

/// The pixels of the face of [`seen_picture`] that are more than 2 pixels inside its edges.
fn inside_face(pic: &Pic, turn: f64, fov: f64) -> Vec<[u8; 4]> {
    let [low_left, low_right, up_left, up_right] = seen_corners(turn, fov);
    let margin = 2.5 / pic.ppi;
    let mut found = Vec::new();
    let columns = ((low_right.0 - low_left.0 - 2.0 * margin) * pic.ppi) as usize;
    for i in 0..columns {
        let x = low_left.0 + margin + i as f64 / pic.ppi;
        let share = (x - low_left.0) / (low_right.0 - low_left.0);
        let (low, high) = (low_left.1 + (low_right.1 - low_left.1) * share + margin, up_left.1 + (up_right.1 - up_left.1) * share - margin);
        found.extend((0..((high - low) * pic.ppi) as usize).map(|j| pic.at(2.0 + x, 2.0 + low + j as f64 / pic.ppi)));
    }
    assert!(found.len() > 5_000, "the face is seen: {} pixels", found.len());
    found
}

#[test]
fn a_picture_whose_pixels_are_half_clear_has_one_colour_inside_its_face_in_perspective() {
    // The cells overlap by half a pixel: a half-clear picture is drawn twice there and shows a net unless its alpha is one mask.
    let half = plain_png([0, 0, 255, 128]);
    let pic = drawn(seen_picture(half, 45.0, 120.0).cell("BevelLightingType", "12"));
    let apart: Vec<_> = inside_face(&pic, 45.0, 120.0).into_iter().filter(|p| !close_to(*p, [0, 0, 128, 128])).collect();
    assert!(apart.is_empty(), "{} pixels of the face differ from the one colour: {:?}", apart.len(), apart.first());
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_clipped_half_clear_picture_in_perspective_draws_nothing_outside_its_path() {
    let mut sb = seen_picture(plain_png([0, 0, 255, 128]), 45.0, 120.0).cell("BevelLightingType", "12");
    for (i, (kind, x, y)) in [("MoveTo", 0.0, 0.0), ("LineTo", 1.0, 0.0), ("LineTo", 0.0, 1.0), ("LineTo", 0.0, 0.0)].iter().enumerate() {
        let key = RowKey::Ix(u32::try_from(i).unwrap());
        sb = sb.row_type("Geometry", Some(1), key.clone(), kind).row_cell("Geometry", Some(1), key.clone(), "X", &x.to_string()).row_cell(
            "Geometry",
            Some(1),
            key,
            "Y",
            &y.to_string(),
        );
    }
    let sb =
        sb.set(CellAddr::in_section("Geometry", Some(1), "NoShow"), Cell::constant(Value::from_text("1"))).cell("ClippingPath", "Geometry2.Path");
    let pic = drawn(sb);
    let (inside, outside) = (pinhole(45.0, 120.0, (-0.3, -0.3, 0.0)), pinhole(45.0, 120.0, (0.3, 0.3, 0.0)));
    let at = |(x, y): (f64, f64)| pic.at(2.0 + x, 2.0 + y);
    assert_eq!(at(inside), [0, 0, 128, 128], "inside the path");
    assert_eq!(at(outside), [0, 0, 0, 0], "outside the path");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_picture_on_a_face_seen_in_perspective_is_placed_by_a_straight_map_and_said() {
    // A picture of pixels follows the face; a metafile is drawn once, by the straight map of the face's middle, and that is said.
    let png = png_of(8, 8, |x, y| if (x + y) % 2 == 0 { [255, 0, 0, 255] } else { [0, 0, 255, 255] });
    let red = [meta_build::brush_no_pen(1, meta_build::rgb(255, 0, 0)), vec![meta_build::rect_record(0, 0, 80, 40)]].concat();
    let sb = |kind: &str, data: ForeignData| {
        let shape = picture(1.5, 1.5, 1.0, 1.0, data).cell("LocPinX", "0.5").cell("LocPinY", "0.5");
        let shape = turned(shape.cell("PinX", "2").cell("PinY", "2"), kind, 30.0, 0.0, 0.0);
        if kind == "2" { seen_in(shape, 60.0) } else { shape }
    };
    for data in [foreign("Image", "image/png", png.clone()), foreign("EnhMetaFile", "image/x-emf", meta_build::emf(&red))] {
        assert_eq!(rows(&drawn(sb("1", data))), [], "a parallel view puts it where the face is");
    }
    let perspective = drawn(sb("2", foreign("EnhMetaFile", "image/x-emf", meta_build::emf(&red))));
    assert_eq!(rows(&perspective), [(SkipKind::Rotation3d, 1)], "the straight map of the face's middle places it");
    assert!(ink(&perspective).width() > 0.5, "and it is drawn");
    // So is a picture on a target that would write it out again for each cell.
    let page = page(4.0, 4.0).shape(sb("2", foreign("Image", "image/png", png)));
    let mut target = Recorder::new(4.0, 4.0, None);
    let skipped = Renderer::new().draw_onto(&base().page(1, page).build(), 1, &mut target);
    assert_eq!(skipped.iter().map(|s| (s.kind, s.count)).collect::<Vec<_>>(), [(SkipKind::Rotation3d, 1)]);
    assert_eq!(target.ops.iter().filter(|op| matches!(op, Op::Image)).count(), 1, "drawn once");
}

#[test]
fn a_picture_meets_the_corners_of_its_face_in_perspective() {
    let (red, green, blue, yellow) = ([255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255], [255, 255, 0, 255]);
    let quarters = png_of(64, 64, |x, y| match (x < 32, y < 32) {
        (true, true) => red,
        (false, true) => green,
        (true, false) => blue,
        (false, false) => yellow,
    });
    // Flat light, so that each quarter shows its own colour.
    let pic = drawn(seen_picture(quarters, 45.0, 60.0).cell("BevelLightingType", "12"));
    assert_eq!(rows(&pic), [], "nothing of it is left out");
    for ((x, y), colour) in seen_corners(45.0, 60.0).into_iter().zip([blue, yellow, red, green]) {
        assert_eq!(pic.at(2.0 + x * 0.96, 2.0 + y * 0.96), colour, "just inside the corner at ({x:.3}, {y:.3})");
        assert_eq!(pic.at(2.0 + x * 1.06, 2.0 + y * 1.06)[3], 0, "just outside the corner at ({x:.3}, {y:.3})");
    }
}

#[test]
fn no_seam_shows_between_the_cells_of_a_picture_in_perspective() {
    // A field of view of 120 degrees, so that the picture takes many cells.
    let whole = drawn(seen_picture(plain_png([0, 0, 255, 255]), 45.0, 120.0).cell("BevelLightingType", "12"));
    let apart: Vec<_> = inside_face(&whole, 45.0, 120.0).into_iter().filter(|p| !close_to(*p, [0, 0, 255, 255])).collect();
    assert!(apart.is_empty(), "{} pixels let the page through: {:?}", apart.len(), apart.first());
    // One that its `Transparency` lets the page through is as clear everywhere: no cell lies over the edge of the next.
    let half = drawn(seen_picture(plain_png([0, 0, 255, 255]), 45.0, 120.0).cell("BevelLightingType", "12").cell("Transparency", "0.5"));
    let apart: Vec<_> = inside_face(&half, 45.0, 120.0).into_iter().filter(|p| !close_to(*p, [0, 0, 128, 128])).collect();
    assert!(apart.is_empty(), "{} pixels are not half clear: {:?}", apart.len(), apart.first());
    assert_eq!(rows(&half), []);
}

#[test]
fn the_light_over_a_picture_follows_the_face_in_perspective() {
    // A face turned 45 degrees from the key takes 0.35 + 0.75 (cos 45 cos 45 - sin 45 / 2) of its colour, to its very edges. It turns away with
    // its left side toward the viewer.
    let lit = 255.0 * (0.35 + 0.75 * (0.5 - FRAC_1_SQRT_2 / 2.0));
    let pic = drawn(seen_picture(plain_png([255, 255, 255, 255]), -45.0, 60.0));
    for p in inside_face(&pic, -45.0, 60.0) {
        assert!(p[3] >= 253 && (f64::from(p[0]) - lit).abs() <= 2.0, "{p:?}, wanted {lit:.1}");
    }
}

#[test]
fn a_picture_wider_than_its_frame_shows_the_part_in_it_in_perspective() {
    // The frame is the lower left quarter of the picture's box, which is blue.
    let quarters = png_of(64, 64, |x, y| if x < 32 && y >= 32 { [0, 0, 255, 255] } else { [255, 0, 0, 255] });
    let sb = seen_picture(quarters, 45.0, 60.0).cell("ImgWidth", "2.1").cell("ImgHeight", "2.1").cell("BevelLightingType", "12");
    let pic = drawn(sb);
    assert!(inside_face(&pic, 45.0, 60.0).into_iter().all(|p| close_to(p, [0, 0, 255, 255])), "the part in the frame");
    assert_eq!(rows(&pic), []);
}

#[test]
fn an_outline_the_projection_does_not_carry_is_drawn_straight_and_said_once() {
    // The second section is a hairline that runs out to 120,000 inches and back along itself. It paints nothing and adds nothing to the solid's outline, and the projection carries no path that
    // goes past 100,000 inches, as it carries none of too many points. It runs to the left, away from the eye.
    let far = [("MoveTo", 0.1), ("LineTo", -120_000.0), ("LineTo", 0.1)];
    let mut sb = square_at_pin().cell("LinePattern", "1").cell("LineWeight", &in_points(4.0)).cell("LineColor", "#FF0000");
    for (i, (kind, x)) in (0..).zip(far) {
        let key = RowKey::Ix(i);
        sb = sb.row_type("Geometry", Some(1), key.clone(), kind);
        sb = sb.row_cell("Geometry", Some(1), key.clone(), "X", &x.to_string()).row_cell("Geometry", Some(1), key, "Y", "0.25");
    }
    let sb = sb.set(CellAddr::in_section("Geometry", Some(1), "NoLine"), Cell::constant(Value::from_text("1")));
    let document = base().page(1, page(4.0, 4.0).shape(seen_in(turned(sb, "2", 30.0, 0.0, 0.0), 120.0))).build();
    // Coarse enough that the hairline's end is a place the target takes.
    let pic = bare(&document, 72.0);
    assert_eq!(rows(&pic), [(SkipKind::Rotation3d, 1)], "once, though the fill and the line both go by the straight map");
    let said = &pic.r.skipped[0].first;
    let want = "a face seen in perspective, drawn by the straight map of its middle: its outline has too many points";
    assert!(said.contains(want), "{said}");
    // The straight map puts the right edge 0.433 inches from the pin, and the projection 0.465.
    let right = pic.at(2.0 + 0.433, 2.0);
    assert!(right[0] > 250 && right[1] < 6 && right[3] > 250, "the line on the edge of the fill: {right:?}");
    assert!(black_at(&pic, 2.0, 2.0) && empty_at(&pic, 2.0 + 0.49, 2.0), "the fill, and nothing where the projection has the edge");
}

#[test]
fn hostile_perspective_cells_do_not_stop_the_frame() {
    for value in ["1.#INF", "-1", "1e300", "-1e300", "NaN", "not a number", "1e-300", "0", "1e-9", "3.14159", "6.28"] {
        for depth in ["0", "0.5", "1e9"] {
            let sb = square_at_pin()
                .cell("RotationType", "2")
                .cell("Perspective", value)
                .cell("RotationXAngle", value)
                .cell("RotationYAngle", value)
                .cell("RotationZAngle", value)
                .cell("BevelDepthSize", depth)
                .cell("DistanceFromGround", value)
                .cell("KeepTextFlat", value)
                .text("A");
            let pic = drawn(sb);
            assert!(!pic.r.rgba_premul.is_empty(), "{value} {depth}");
        }
    }
    // A turn that puts a part of the solid at the eye.
    let sb = deep(turned(square_at_pin(), "2", 80.0, 80.0, 80.0), 400.0);
    assert!(!drawn(seen_in(sb, 120.0)).r.rgba_premul.is_empty());
}
