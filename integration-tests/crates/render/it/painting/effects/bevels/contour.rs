//! The contour of a bevelled shape: the band of its colour round the outline, face on, turned and seen from behind, and its width beside a line.

use super::*;

#[test]
fn the_contour_is_a_band_of_its_colour_round_the_bevelled_shape() {
    // Red, 3 pt, with a bevel: a band 3 pt wide outside the 72 pt square.
    let contoured =
        |kind: &str| bevelled(5, 6.0).cell("BevelTopType", kind).cell("BevelContourSize", &in_points(3.0)).cell("BevelContourColor", "#FF0000");
    let pic = one(contoured("5"));
    let p = pic.at(0.5 - pt(1.5), 1.0);
    assert!(p[3] > 250 && p[0] > 250 && p[1] < 6 && p[2] < 6, "the band is red: {p:?}");
    assert!(alpha_at(&pic, 0.5 - pt(3.6), 1.0) < 0.02, "it is 3 pt wide");
    assert!(pic.at(0.5 + pt(2.0), 1.0)[1] > 50, "the bevel's band is not red");
    // With both types 0 there is no contour, and nothing to say.
    let none = one(contoured("0"));
    assert!(alpha_at(&none, 0.5 - pt(1.5), 1.0) < 0.02, "a contour counts with a bevel");
    same_pixels(&none, &one(square().cell("FillForegnd", "#808080")), "nothing at all");
    assert_eq!(rows(&none), []);
    assert_eq!(rows(&pic), []);
}

#[test]
fn the_contour_follows_the_outline_of_a_turned_solid() {
    // A flat square turned 60 degrees about the vertical axis is 36 pt wide; a 2 pt contour makes it 40 and leaves it 72 high plus 4.
    let sb = square()
        .cell("PinX", "1")
        .cell("PinY", "1")
        .cell("LocPinX", "0.5")
        .cell("LocPinY", "0.5")
        .cell("RotationType", "1")
        .cell("RotationXAngle", &60.0_f64.to_radians().to_string())
        .cell("BevelContourSize", &in_points(2.0))
        .cell("BevelContourColor", "#00FF00");
    let pic = one(sb);
    assert!(pic.is(1.0 + pt(19.0), 1.0, (0, 255, 0), 3), "the band beside the narrow face");
    assert!(pic.is(1.0, 1.0 + pt(37.0), (0, 255, 0), 3), "and above it");
    assert!(alpha_at(&pic, 1.0 + pt(21.0), 1.0) < 0.02 && alpha_at(&pic, 1.0, 1.0 + pt(39.0)) < 0.02);
    assert!(pic.is(1.0, 1.0, (0, 0, 0), 3), "the face is the shape's own black");
    assert_eq!(rows(&pic), []);
}

/// The longest run of the red contour, in points, along the straight segment from `from` to `to`.
fn contour_band(pic: &Pic, from: (f64, f64), to: (f64, f64)) -> f64 {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let steps = ((dx.abs().max(dy.abs())) * pic.ppi).round() as usize;
    let red = |p: [u8; 4]| p[3] > 127 && u16::from(p[0]) > u16::from(p[1]) + 32 && u16::from(p[0]) > u16::from(p[2]) + 32;
    let (mut best, mut run) = (0usize, 0usize);
    for i in 0..=steps {
        let t = i as f64 / steps as f64;
        let p = pic.at(from.0 + dx * t, from.1 + dy * t);
        run = if red(p) { run + 1 } else { 0 };
        best = best.max(run);
    }
    best as f64 / pic.ppi * 72.0
}

/// A centred square with a Round bevel, a black line of 12 pt and a red contour of 6 pt.
fn rounded_bevel_with_line_and_contour() -> ShapeBuilder {
    bevelled(1, 12.0)
        .cell("PinX", "1")
        .cell("PinY", "1")
        .cell("LocPinX", "0.5")
        .cell("LocPinY", "0.5")
        .cell("LinePattern", "1")
        .cell("LineWeight", &in_points(12.0))
        .cell("LineColor", "#000000")
        .cell("BevelContourSize", &in_points(6.0))
        .cell("BevelContourColor", "#FF0000")
}

/// The contour band on each side of a 72 pt shape about the middle of the page is 6 pt wide, within a pixel.
fn contour_bands_are_six_points(pic: &Pic, what: &str) {
    let slack = 72.0 / pic.ppi;
    for (side, from, to) in [
        ("top", (1.0, 1.0), (1.0, 1.0 + pt(60.0))),
        ("bottom", (1.0, 1.0), (1.0, 1.0 - pt(60.0))),
        ("left", (1.0, 1.0), (1.0 - pt(60.0), 1.0)),
        ("right", (1.0, 1.0), (1.0 + pt(60.0), 1.0)),
    ] {
        near(contour_band(pic, from, to), 6.0, slack, &format!("{what}: the contour band on the {side}"));
    }
}

#[test]
fn a_turned_bevel_contour_beside_its_line_is_six_points_wide() {
    // A round bevel, a black line of 12 pt and a red contour of 6 pt. Turned 60 degrees about the upright axis the face is half as wide, but the
    // line is still drawn at its full weight on paper, so the contour band beside it stays 6 pt wide on every side, the top included.
    let pic = one(three_d::turned(rounded_bevel_with_line_and_contour(), "1", 60.0, 0.0, 0.0));
    contour_bands_are_six_points(&pic, "turned 60 degrees");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_bevel_seen_from_behind_has_its_contour_round_the_faces_alone() {
    // Turned 180 degrees the front face is behind, so its line is not drawn: the contour goes round the 72 pt face itself, 6 pt wide on all sides.
    let pic = one(three_d::turned(rounded_bevel_with_line_and_contour(), "1", 180.0, 0.0, 0.0));
    contour_bands_are_six_points(&pic, "turned 180 degrees");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_face_on_bevel_keeps_its_contour_six_points_wide_beside_the_line() {
    let pic = one(rounded_bevel_with_line_and_contour());
    contour_bands_are_six_points(&pic, "face on");
    assert_eq!(rows(&pic), []);
}
