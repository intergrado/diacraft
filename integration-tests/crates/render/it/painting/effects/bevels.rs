//! The bevel: twelve profiles, the contour band and the light on a bevel's faces (`shape-effects.md`).
//!
//! The looks are DiaCraft's own project rules, so the tests compare colours at places named in points. A square of 72 pt, filled with a mid grey of 128, takes the Three Point rig
//! on Matte: a face turned square to the viewer shows 0.88 of the grey (113), a face tilted toward the upper left key more, one tilted away less. Every test draws with no paper
//! and at ten pixels to the point.

mod contour;

use std::f64::consts::SQRT_2;

use diacraft_doc::RowKey;
use diacraft_render::SkipKind;
use diacraft_testkit::build::ShapeBuilder;

use crate::support::*;
use crate::{
    painting::effects::effects::{alpha_at, bare, doc, in_points, near, one, pt, rows, same_pixels, square},
    painting::effects::three_d,
};

/// The grey a face square to the viewer shows under the Three Point rig on Matte: 128 by 0.35 + 0.75 cos 45.
const FACE: f64 = 128.0 * 0.8803;

/// The grey square with a top bevel of type `kind`, `size` points wide and high, lit with the Three Point rig at angle 0 on Matte.
fn bevelled(kind: u32, size: f64) -> ShapeBuilder {
    bevel_on(square(), kind, size)
}

/// `shape` filled with grey 128, with a top bevel of type `kind`, `size` points wide and high, lit with the Three Point rig at angle 0 on Matte.
fn bevel_on(shape: ShapeBuilder, kind: u32, size: f64) -> ShapeBuilder {
    shape
        .cell("FillForegnd", "#808080")
        .cell("BevelTopType", &kind.to_string())
        .cell("BevelTopWidth", &in_points(size))
        .cell("BevelTopHeight", &in_points(size))
        .cell("BevelLightingType", "1")
        .cell("BevelLightingAngle", "0")
        .cell("BevelMaterialType", "1")
}

/// The red of the pixel `x` and `y` points from the square's middle (the square's middle is at (1, 1) inches).
fn red_at(pic: &Pic, x: f64, y: f64) -> f64 {
    f64::from(pic.at(1.0 + pt(x), 1.0 + pt(y))[0])
}

/// The red `d` points inside the left edge, along the middle.
fn inside_left(pic: &Pic, d: f64) -> f64 {
    red_at(pic, -36.0 + d, 0.0)
}

#[test]
fn a_bevel_lights_its_face_flat_and_each_side_of_its_band_by_its_slope() {
    // The bevel half: a 72 pt square, BevelTopType 5 (one straight slope), width and height 6 pt, Three Point at angle 0, no turn.
    let pic = one(bevelled(5, 6.0));
    // More than 6 pt inside the edge the face is one flat colour: 0.88 of the fill, not the fill's own colour.
    for (x, y) in [(0.0, 0.0), (-28.0, 0.0), (28.0, 0.0), (0.0, 28.0), (0.0, -28.0), (-28.0, 28.0)] {
        near(red_at(&pic, x, y), FACE, 1.5, &format!("the face at ({x}, {y})"));
    }
    // The band is 6 pt wide, lighter along the top and the left, which face the light, than along the bottom and the right.
    let (left, top) = (red_at(&pic, -33.0, 0.0), red_at(&pic, 0.0, 33.0));
    let (right, bottom) = (red_at(&pic, 33.0, 0.0), red_at(&pic, 0.0, -33.0));
    near(left, 126.7, 2.0, "the left band");
    near(top, 126.7, 2.0, "the top band");
    near(right, 58.9, 3.0, "the right band");
    near(bottom, 58.9, 3.0, "the bottom band");
    assert!(left > FACE + 5.0 && top > FACE + 5.0 && right < FACE - 30.0 && bottom < FACE - 30.0);
    near(red_at(&pic, -30.5, 0.0), 126.7, 2.0, "still the band 5.5 pt in");
    near(red_at(&pic, -29.5, 0.0), FACE, 1.5, "the face 6.5 pt in");
    // The shape is as big as it was: a bevel is cut into the 72 pt, not added round it.
    assert!(alpha_at(&pic, 0.5 + pt(0.3), 1.0) > 0.99 && alpha_at(&pic, 1.5 - pt(0.3), 1.0) > 0.99, "the band reaches the edge");
    assert!(alpha_at(&pic, 0.5 - pt(0.5), 1.0) < 0.02 && alpha_at(&pic, 1.5 + pt(0.5), 1.0) < 0.02, "and no further");
    assert_eq!(rows(&pic), [], "lighting 1 and material 1 are what is drawn");
}

#[test]
fn leftover_light_and_material_with_both_types_0_draw_nothing_and_say_nothing() {
    // Both types 0, lighting 1 and material 2: no bevel.
    let plain = one(square().cell("FillForegnd", "#808080"));
    let leftovers = one(square()
        .cell("FillForegnd", "#808080")
        .cell("BevelTopType", "0")
        .cell("BevelBottomType", "0")
        .cell("BevelTopWidth", &in_points(6.0))
        .cell("BevelTopHeight", &in_points(6.0))
        .cell("BevelLightingType", "1")
        .cell("BevelMaterialType", "2"));
    same_pixels(&leftovers, &plain, "no bevel");
    assert_eq!(rows(&leftovers), []);
}

#[test]
fn light_and_material_of_0_draw_as_the_three_point_rig_and_matte() {
    // A bevel whose lighting and material are 0 looks as one whose are 1, and says nothing.
    let stand_in = one(bevelled(5, 6.0));
    let zero = one(bevelled(5, 6.0).cell("BevelLightingType", "0").cell("BevelMaterialType", "0"));
    same_pixels(&zero, &stand_in, "0 and 1");
    assert_eq!(rows(&zero), []);
}

#[test]
fn every_light_and_material_of_the_tables_is_drawn_and_says_nothing() {
    for lighting in 0..=15 {
        let pic = one(bevelled(5, 6.0).cell("BevelLightingType", &lighting.to_string()));
        assert_eq!(rows(&pic), [], "lighting {lighting}");
    }
    for material in 0..=11 {
        let pic = one(bevelled(5, 6.0).cell("BevelMaterialType", &material.to_string()));
        assert_eq!(rows(&pic), [], "material {material}");
    }
}

#[test]
fn a_light_or_a_material_of_a_number_there_is_none_of_is_said_once_and_drawn_as_0() {
    for (cell, value) in [("BevelLightingType", "16"), ("BevelMaterialType", "12"), ("BevelLightingType", "-1"), ("BevelMaterialType", "99")] {
        let pic = one(bevelled(5, 6.0).cell(cell, value));
        assert_eq!(rows(&pic), [(SkipKind::Bevel, 1)], "{cell} {value}");
        same_pixels(&pic, &one(bevelled(5, 6.0)), cell);
    }
}

#[test]
fn each_lighting_rig_lights_the_face_and_the_sides_of_a_band_by_its_own_shares() {
    // The Lights, on a grey of 128: the face, the left band (which faces an upper left key) and the right band of the straight 45 degree
    // slope. Neutral rigs 2 to 6 have one key each of their own, 12 is flat, 13 has a second key from the upper right, 14 glows, 15 is bright.
    for (lighting, face, left, right) in [
        (1, 112.7, 126.7, 58.9),
        (2, 111.9, 123.2, 68.9),
        (3, 115.7, 125.1, 79.8),
        (4, 100.7, 117.5, 36.1),
        (5, 110.8, 125.8, 53.4),
        (6, 102.5, 118.5, 41.5),
        (12, 128.0, 128.0, 128.0),
        (13, 128.9, 102.4, 102.4),
        (14, 129.6, 135.2, 108.0),
        (15, 125.8, 133.3, 97.1),
    ] {
        let pic = one(bevelled(5, 6.0).cell("BevelLightingType", &lighting.to_string()));
        near(red_at(&pic, 0.0, 0.0), face, 1.5, &format!("lighting {lighting}: the face"));
        near(red_at(&pic, -33.0, 0.0), left, 2.0, &format!("lighting {lighting}: the left band"));
        near(red_at(&pic, 33.0, 0.0), right, 2.0, &format!("lighting {lighting}: the right band"));
    }
    // The two keys of Two Point meet on the top, and neither reaches the bottom much.
    let two = one(bevelled(5, 6.0).cell("BevelLightingType", "13"));
    near(red_at(&two, 0.0, 33.0), 147.7, 2.0, "two point: the top band");
    near(red_at(&two, 0.0, -33.0), 57.1, 2.0, "two point: the bottom band");
}

#[test]
fn a_warm_or_a_cool_rig_tints_the_faces() {
    // Lighting 7 to 9 are warm and 10 and 11 cool, each with a key of 0.7 and an ambient share of 0.35: the face's share of grey 128 is 108.2 and
    // the tint takes from its green and blue (warm) or its red and green (cool).
    let colour = |lighting: &str| {
        let pic = one(bevelled(5, 6.0).cell("BevelLightingType", lighting));
        let p = pic.at(1.0, 1.0);
        [f64::from(p[0]), f64::from(p[1]), f64::from(p[2])]
    };
    for lighting in ["7", "8", "9"] {
        let [r, g, b] = colour(lighting);
        near(r, 108.2, 1.5, &format!("{lighting} red"));
        near(g, 101.7, 1.5, &format!("{lighting} green"));
        near(b, 90.8, 1.5, &format!("{lighting} blue"));
    }
    for lighting in ["10", "11"] {
        let [r, g, b] = colour(lighting);
        near(r, 93.0, 1.5, &format!("{lighting} red"));
        near(g, 100.6, 1.5, &format!("{lighting} green"));
        near(b, 108.2, 1.5, &format!("{lighting} blue"));
    }
}

#[test]
fn the_lighting_angle_turns_the_key_light_clockwise_about_the_view() {
    // At 90 degrees the upper left key comes from the upper right, and at 180 from the lower right. The face keeps its share.
    let bands = |pic: &Pic| (red_at(pic, -33.0, 0.0), red_at(pic, 0.0, 33.0), red_at(pic, 33.0, 0.0), red_at(pic, 0.0, -33.0));
    let (bright, dim) = (126.7, 58.9);
    for (angle, left, top, right, bottom) in
        [("0", bright, bright, dim, dim), ("90", dim, bright, bright, dim), ("180", dim, dim, bright, bright), ("270", bright, dim, dim, bright)]
    {
        let pic = one(bevelled(5, 6.0).cell("BevelLightingAngle", angle));
        let (l, t, r, b) = bands(&pic);
        for (got, want, side) in [(l, left, "left"), (t, top, "top"), (r, right, "right"), (b, bottom, "bottom")] {
            near(got, want, 3.0, &format!("{angle} degrees: the {side} band"));
        }
        near(red_at(&pic, 0.0, 0.0), FACE, 1.5, "the face");
        assert_eq!(rows(&pic), []);
    }
    // A cell whose unit is degrees holds radians.
    let radians = one(bevelled(5, 6.0).cell_u("BevelLightingAngle", &std::f64::consts::PI.to_string(), "DEG"));
    same_pixels(&radians, &one(bevelled(5, 6.0).cell("BevelLightingAngle", "180")), "pi radians are 180 degrees");
    // A whole turn and more is what is left of it.
    same_pixels(&one(bevelled(5, 6.0).cell("BevelLightingAngle", "450")), &one(bevelled(5, 6.0).cell("BevelLightingAngle", "90")), "450 and 90");
}

#[test]
fn a_lighting_angle_reads_radians_and_old_degrees_for_whole_numbers_or_above_a_turn() {
    let at = |angle: &str, unit: Option<&str>| {
        let shape = bevelled(5, 6.0);
        one(match unit {
            Some(unit) => shape.cell_u("BevelLightingAngle", angle, unit),
            None => shape.cell("BevelLightingAngle", angle),
        })
    };
    // 30 degrees in radians, with and without the unit, and in old degrees with no unit: one picture.
    let thirty = at(&30_f64.to_radians().to_string(), Some("DEG"));
    same_pixels(&at("0.5236", Some("DEG")), &thirty, "0.5236 with DEG");
    same_pixels(&at("0.5236", None), &thirty, "0.5236 with no unit");
    same_pixels(&at("30", None), &thirty, "30 with no unit");
    // A whole number with no unit is old degrees; another number below a whole turn is radians; 400 old degrees is 40.
    let six = at("6", Some("DEG"));
    same_pixels(&at("6", None), &at(&6_f64.to_radians().to_string(), Some("DEG")), "6 with no unit is 6 degrees");
    same_pixels(&at("343.774677", None), &six, "343.77 old degrees is 6 radians");
    same_pixels(&at("5", None), &at(&5_f64.to_radians().to_string(), Some("DEG")), "5 with no unit is 5 degrees");
    same_pixels(&at("5.5", None), &at("5.5", Some("DEG")), "5.5 with no unit is radians");
    same_pixels(&at("315.126760", None), &at("5.5", Some("DEG")), "315.13 old degrees is 5.5 radians");
    same_pixels(&at("400", None), &at(&40_f64.to_radians().to_string(), Some("DEG")), "400 with no unit is 40 degrees");
}

#[test]
fn each_material_answers_the_light_in_its_own_way() {
    // The Materials on grey 128 face on, Three Point: matte 128 x 0.880; plastic 0.9 diffuse and a white highlight; metal 0.7 diffuse and
    // a highlight in its own colour; powder 0.95 and a faint one; flat no shading at all.
    for (material, face) in [("1", 112.7), ("3", 121.6), ("4", 95.6), ("9", 122.2), ("7", 128.0)] {
        let pic = one(bevelled(5, 6.0).cell("BevelMaterialType", material));
        near(red_at(&pic, 0.0, 0.0), face, 1.5, &format!("material {material}: the face"));
    }
    // Flat shades nothing: the bands are the fill's own colour too, and the light is not seen.
    let flat = one(bevelled(5, 6.0).cell("BevelMaterialType", "7").cell("BevelLightingType", "4"));
    for (x, y) in [(0.0, 0.0), (-33.0, 0.0), (33.0, 0.0), (0.0, 33.0), (0.0, -33.0)] {
        near(red_at(&flat, x, y), 128.0, 1.0, &format!("flat at ({x}, {y})"));
    }
    // Warm matte is matte with a warm tint.
    let p = one(bevelled(5, 6.0).cell("BevelMaterialType", "2")).at(1.0, 1.0);
    near(f64::from(p[0]), 112.7, 1.5, "warm matte red");
    near(f64::from(p[1]), 105.9, 1.5, "warm matte green");
    near(f64::from(p[2]), 94.7, 1.5, "warm matte blue");
}

#[test]
fn a_translucent_powder_and_a_clear_material_let_the_page_through() {
    for (material, opacity) in [("10", 0.7), ("11", 0.4)] {
        let pic = one(bevelled(5, 6.0).cell("BevelMaterialType", material));
        near(alpha_at(&pic, 1.0, 1.0), opacity, 0.02, &format!("material {material}: the face"));
        near(alpha_at(&pic, 0.5 + pt(3.0), 1.0), opacity, 0.03, &format!("material {material}: the band"));
    }
}

#[test]
fn a_dark_edge_material_darkens_the_faces_turned_toward_the_outline() {
    // The face is as matte's; the 45 degree band is darker by half of what it is turned: 126.7 x (1 - 0.5 x (1 - 0.707)) on the left.
    let pic = one(bevelled(5, 6.0).cell("BevelMaterialType", "5"));
    near(red_at(&pic, 0.0, 0.0), FACE, 1.5, "the face");
    near(red_at(&pic, -33.0, 0.0), 108.2, 2.0, "the left band");
    near(red_at(&pic, 33.0, 0.0), 50.2, 2.0, "the right band");
}

#[test]
fn a_soft_edge_material_fades_the_walls_and_nothing_else() {
    // A top bevel and a depth of 20 pt, turned to show the right wall: the face is whole, the wall half there.
    let sb = three_d::turned(crate::painting::effects::three_d::deep(crate::painting::effects::three_d::mid_square(), 20.0), "1", 30.0, 0.0, 0.0)
        .cell("FillForegnd", "#808080")
        .cell("BevelTopType", "5")
        .cell("BevelTopWidth", &in_points(4.0))
        .cell("BevelTopHeight", &in_points(4.0))
        .cell("BevelMaterialType", "6");
    let pic = one(sb);
    near(alpha_at(&pic, 1.0, 1.0), 1.0, 0.01, "the face");
    near(alpha_at(&pic, 1.0 + pt(37.0), 1.0), 0.5, 0.03, "the wall");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_wireframe_material_strokes_the_edges_of_the_faces_and_fills_nothing() {
    let pic = one(bevelled(5, 12.0).cell("BevelMaterialType", "8"));
    // The middle of the face is empty, and so is the middle of a band.
    assert!(alpha_at(&pic, 1.0, 1.0) < 0.02, "no face: {}", alpha_at(&pic, 1.0, 1.0));
    assert!(alpha_at(&pic, 0.5 + pt(6.0), 1.0) < 0.02, "no band");
    // The edge of the face, 12 pt inside the outline, and the outline itself, are drawn in the shape's colour.
    for d in [12.0, 0.1] {
        let p = pic.at(0.5 + pt(d), 1.0);
        assert!(p[3] > 200 && f64::from(p[0]) > 90.0 && f64::from(p[0]) < 160.0, "the edge {d} pt in: {p:?}");
    }
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_gradient_on_a_lit_face_keeps_its_colours_in_the_light() {
    // The face is the shape's own paint, lit: a gradient from red to blue is dimmed as one, each stop by the same share.
    let sb = bevelled(5, 6.0)
        .cell("FillForegnd", "#FF0000")
        .cell("FillBkgnd", "#0000FF")
        .cell("FillPattern", "1")
        .cell("FillGradientEnabled", "1")
        .cell("FillGradientAngle", "0")
        .cell("FillGradientDir", "0");
    let pic = one(sb);
    let (left, right) = (pic.at(1.0 - pt(24.0), 1.0), pic.at(1.0 + pt(24.0), 1.0));
    assert!(left[0] > left[2] + 100 && right[2] > right[0] + 100, "red to blue: {left:?} {right:?}");
    // 255 x 0.88 = 224 is the most a channel shows.
    assert!(left[0] <= 226 && right[2] <= 226, "dimmed: {left:?} {right:?}");
}

#[test]
fn an_oblique_view_lights_its_front_face_as_it_is_seen() {
    // The front face of an oblique view is not turned: it is lit as one face on, not by the shear the view is built with.
    let pic = one(bevelled(5, 6.0)
        .cell("PinX", "1")
        .cell("PinY", "1")
        .cell("LocPinX", "0.5")
        .cell("LocPinY", "0.5")
        .cell("RotationType", "4")
        .cell("BevelDepthSize", &in_points(10.0)));
    near(red_at(&pic, 0.0, 0.0), FACE, 1.5, "the face");
    near(red_at(&pic, -33.0, 0.0), 126.7, 2.5, "the left band");
}

#[test]
fn each_of_the_twelve_bevel_types_draws_a_profile_of_its_own() {
    // Twelve 72 pt squares filled with grey 128, no turn, types 1 to 12, 12 pt wide and high, lit at angle 0 on Matte. The shade along the
    // horizontal line through the middle, at 0.5, 1.5, ... 11.5 pt inside the left edge.
    let samples: Vec<Vec<f64>> = (1..=12)
        .map(|kind| {
            let pic = one(bevelled(kind, 12.0));
            (0..12).map(|i| inside_left(&pic, 0.5 + f64::from(i))).collect()
        })
        .collect();
    for (i, own) in samples.iter().enumerate() {
        // The band shows: a sample differs from the face by more than 2 of 255.
        assert!(own.iter().any(|v| (v - FACE).abs() > 2.0), "type {} shows no band: {own:?}", i + 1);
        for (j, other) in samples.iter().enumerate().skip(i + 1) {
            let apart = own.iter().zip(other).any(|(a, b)| (a - b).abs() > 2.0);
            assert!(apart, "types {} and {} look alike: {own:?} {other:?}", i + 1, j + 1);
        }
    }
}

#[test]
fn the_convex_profile_is_steep_at_the_outer_edge_and_the_concave_one_at_the_face() {
    // A profile read from the face outward, not from the outer edge in, swaps them. Steep is darker here: it turns away from the key light.
    let (convex, concave) = (one(bevelled(1, 12.0)), one(bevelled(8, 12.0)));
    let (outer, inner) = (|pic: &Pic| inside_left(pic, 0.5), |pic: &Pic| inside_left(pic, 11.5));
    assert!(outer(&convex) < inner(&convex) - 3.0, "convex: {} then {}", outer(&convex), inner(&convex));
    assert!(outer(&concave) > inner(&concave) + 3.0, "concave: {} then {}", outer(&concave), inner(&concave));
}

#[test]
fn a_bevel_hides_the_soft_edges_and_says_nothing_of_them() {
    // BevelTopType 1 and SoftEdgesSize 10 pt: no soft edge drawn and no row; with BevelTopType 0 the soft edge shows.
    let sized = || bevelled(1, 6.0).cell("SoftEdgesSize", &in_points(10.0));
    let pic = one(sized());
    assert!(alpha_at(&pic, 0.5 + pt(0.4), 1.0) > 0.99, "the edge is not faded");
    assert_eq!(rows(&pic), []);
    same_pixels(&pic, &one(bevelled(1, 6.0)), "the same as the bevel alone");
    let soft = one(sized().cell("BevelTopType", "0"));
    assert!(alpha_at(&soft, 0.5 + pt(0.4), 1.0) < 0.7, "with no bevel the soft edge is drawn");
}

#[test]
fn a_bevel_of_no_width_or_no_height_draws_the_shape_as_it_was_and_says_nothing() {
    let plain = one(square().cell("FillForegnd", "#808080"));
    for (width, height) in [(0.0, 6.0), (6.0, 0.0), (0.0, 0.0)] {
        let pic = one(bevelled(5, 6.0).cell("BevelTopWidth", &in_points(width)).cell("BevelTopHeight", &in_points(height)));
        same_pixels(&pic, &plain, &format!("{width} by {height}"));
        assert_eq!(rows(&pic), [], "{width} by {height}");
    }
}

#[test]
fn a_bottom_bevel_is_hidden_face_on_and_shows_as_a_sloped_band_beyond_the_wall_when_turned() {
    // BevelBottomType 5, BevelTopType 0. Face on, the same pixels as with BevelBottomType 0, and no row.
    let bottom = |kind: &str| {
        square()
            .cell("PinX", "1")
            .cell("PinY", "1")
            .cell("LocPinX", "0.5")
            .cell("LocPinY", "0.5")
            .cell("FillForegnd", "#808080")
            .cell("BevelBottomType", kind)
            .cell("BevelBottomWidth", &in_points(6.0))
            .cell("BevelBottomHeight", &in_points(6.0))
            .cell("BevelDepthSize", &in_points(12.0))
    };
    let flat = one(bottom("0"));
    let face_on = one(bottom("5"));
    same_pixels(&face_on, &flat, "the bottom bevel lies behind the face");
    assert_eq!(rows(&face_on), []);
    // RotationType 1, RotationXAngle 60 degrees, width and height 6 pt, BevelDepthSize 12 pt: the back face's edge in view as a sloped band beyond the side wall.
    let turned = |kind: &str| {
        one(bottom(kind).cell("RotationType", "1").cell("RotationXAngle", &(-60.0_f64).to_radians().to_string()).cell("BevelDepthColor", "#00FF00"))
    };
    let (without, with) = (turned("0"), turned("5"));
    // The wall ends 36 cos 60 + 12 sin 60 = 28.4 pt from the middle; the bevel's foot at 18 pt back and 6 pt in reaches 15 + 15.6 = 30.6.
    assert!(without.is(1.0 - pt(27.5), 1.0, (0, 255, 0), 3), "the wall");
    assert!(alpha_at(&without, 1.0 - pt(29.5), 1.0) < 0.02, "and nothing beyond it");
    let p = with.at(1.0 - pt(29.5), 1.0);
    assert!(p[3] > 250 && p[1] < 200, "the sloped band, lit and in the shape's colour and not the wall's: {p:?}");
    assert!(alpha_at(&with, 1.0 - pt(31.5), 1.0) < 0.02, "it ends at 30.6");
    assert_eq!(rows(&with), []);
}

#[test]
fn a_top_and_a_bottom_bevel_of_different_sizes_are_both_drawn() {
    // Two parts, built one over the other: a top bevel of 6 pt and a bottom one of 4 pt over a 10 pt depth, turned 60 degrees.
    let sb = square()
        .cell("PinX", "1")
        .cell("PinY", "1")
        .cell("LocPinX", "0.5")
        .cell("LocPinY", "0.5")
        .cell("FillForegnd", "#808080")
        .cell("BevelTopType", "1")
        .cell("BevelTopWidth", &in_points(6.0))
        .cell("BevelTopHeight", &in_points(6.0))
        .cell("BevelBottomType", "5")
        .cell("BevelBottomWidth", &in_points(4.0))
        .cell("BevelBottomHeight", &in_points(4.0))
        .cell("BevelDepthSize", &in_points(10.0))
        .cell("BevelDepthColor", "#00FF00")
        .cell("RotationType", "1")
        .cell("RotationXAngle", &(-60.0_f64).to_radians().to_string());
    let pic = one(sb);
    // The wall is 10 pt deep: its far edge is 36 cos 60 + 10 sin 60 = 26.7 pt from the middle. The bottom bevel reaches 32 cos 60 + 14 sin 60 = 28.1 pt.
    assert!(pic.is(1.0 - pt(22.0), 1.0, (0, 255, 0), 3), "the wall");
    let p = pic.at(1.0 - pt(27.5), 1.0);
    assert!(p[3] > 250 && p[1] < 200, "the bottom bevel beyond the wall: {p:?}");
    assert!(alpha_at(&pic, 1.0 - pt(29.0), 1.0) < 0.02);
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_bevel_on_a_round_shape_is_drawn_whole() {
    // An ellipse: the band goes all the way round, and its light changes with the way the edge faces.
    let ellipse = vec![("Ellipse", vec![("X", 0.5), ("Y", 0.5), ("A", 1.0), ("B", 0.5), ("C", 0.5), ("D", 1.0)])];
    let sb = geometry_of(shape_at(1, 0.5, 0.5, 1.0, 1.0), ellipse)
        .cell("FillForegnd", "#808080")
        .cell("LinePattern", "0")
        .cell("BevelTopType", "5")
        .cell("BevelTopWidth", &in_points(8.0))
        .cell("BevelTopHeight", &in_points(8.0));
    let pic = one(sb);
    let (upper_left, lower_right) =
        (red_at(&pic, -36.0 / SQRT_2 + 3.0, 36.0 / SQRT_2 - 3.0), red_at(&pic, 36.0 / SQRT_2 - 3.0, -36.0 / SQRT_2 + 3.0));
    assert!(upper_left > lower_right + 40.0, "{upper_left} against {lower_right}");
    near(red_at(&pic, 0.0, 0.0), FACE, 1.5, "the face");
    assert_eq!(rows(&pic), []);
}

#[test]
fn no_lighter_line_shows_between_the_faces_of_a_round_corner_turned_from_the_light() {
    // The faces of the lower right corner are turned from the key: the straight sides beside it show 0.460 of the grey, the corner between them less, and the front face 0.880.
    let pic = one(bevelled(5, 10.0).cell("Rounding", &in_points(20.0)));
    let most = 128.0 * 0.4598 + 2.0;
    // The band is 10 pt wide, inside an arc of 20 pt about the place 16 pt from the middle each way.
    let mut lighter = Vec::new();
    for degree in 0..=180 {
        let (sin, cos) = (f64::from(degree) / 2.0).to_radians().sin_cos();
        for out in [12.0, 13.5, 15.0, 16.5, 18.0] {
            let red = red_at(&pic, 16.0 + out * cos, -16.0 - out * sin);
            if red > most {
                lighter.push((f64::from(degree) / 2.0, out, red));
            }
        }
    }
    assert!(lighter.is_empty(), "{} places lighter than {most:.0}, the first {:?}", lighter.len(), lighter.first());
}

#[test]
fn a_wall_does_not_show_through_a_clear_front_beside_their_edge() {
    // Half clear and turned, the front shows nothing of the green wall that ends at its left edge.
    let sb = three_d::turned(three_d::deep(square().cell("FillForegnd", "#000000").cell("FillForegndTrans", "0.5"), 20.0), "1", -30.0, 0.0, 0.0);
    let pic = one(sb);
    let edge = -36.0 * 30.0_f64.to_radians().cos();
    let p = pic.at(1.0 + pt(edge) + 1.5 / pic.ppi, 1.0);
    assert!(p[1] == 0 && p[3].abs_diff(128) <= 2, "{p:?}");
}

#[test]
fn a_profile_with_a_groove_draws_every_piece_of_it() {
    // Types 9 and 10 have V grooves whose pieces descend toward the face, steeply enough to have their normals turned the wrong way by `craft-effects`, which then leaves the
    // face out: the page shows through where it was. Every sample along the band is opaque.
    for kind in [9, 10] {
        let pic = one(bevelled(kind, 12.0));
        for i in 0..48 {
            let d = 0.125 + 0.25 * f64::from(i);
            assert!(alpha_at(&pic, 0.5 + pt(d), 1.0) > 0.99, "type {kind} has a gap {d} pt inside the left edge");
        }
    }
    // The riblet's first groove, from 0.5 to 0.6 of the width (6 to 7.2 pt), faces away from the key light: 0.46 of the grey.
    near(inside_left(&one(bevelled(10, 12.0)), 6.5), 58.9, 3.0, "the groove's descending piece");
}

/// The first `bars` of two bars of 30 by 72 pt, 12 pt apart, with a top bevel of type `kind`, 10 pt wide and 12 pt high, and a green depth of 12 pt, turned -40 degrees about
/// the vertical axis midway between them.
fn turned_bars(kind: u32, bars: usize) -> ShapeBuilder {
    let bar = |left: f64| {
        let moved = move |(name, v): (&'static str, f64)| (name, if name == "X" { v + pt(left) } else { v });
        rect_rows(pt(30.0), 1.0).into_iter().map(move |(row, cells)| (row, cells.into_iter().map(moved).collect::<Vec<_>>()))
    };
    let shape = geometry_of(shape_at(1, 1.0, 1.0, 1.0, 1.0), [0.0, 42.0].into_iter().take(bars).flat_map(bar).collect())
        .cell("LocPinX", "0.5")
        .cell("LocPinY", "0.5")
        .cell("LinePattern", "0")
        .cell("FillForegnd", "#808080")
        .cell("BevelTopType", &kind.to_string())
        .cell("BevelTopWidth", &in_points(10.0))
        .cell("BevelTopHeight", &in_points(12.0));
    three_d::turned(three_d::deep(shape, 12.0), "1", -40.0, 0.0, 0.0)
}

#[test]
fn a_groove_of_a_turned_bevel_hides_the_wall_behind_it() {
    // The left wall of the right bar is seen from 4.6 pt right of the middle to 3.1 pt left of it. The grooves of the left bar's right edge stand in front of it there: from 4.6 to
    // 0 pt left of the middle for type 9, and from 2.2 to 0.7 for the outermost one of type 10. Each side of a groove is steeper than 45 degrees.
    for kind in [9, 10] {
        let (alone, both) = (one(turned_bars(kind, 1)), one(turned_bars(kind, 2)));
        let at = |pic: &Pic| pic.at(1.0 - pt(1.5), 1.0);
        let (band, seen) = (at(&alone), at(&both));
        assert!(band[3] > 250 && band[0] == band[1] && band[1] == band[2], "type {kind}: the groove is the shape's grey, lit: {band:?}");
        assert_eq!(seen, band, "type {kind}: the groove before the wall behind it");
        assert!(three_d::is_green(&both, 2.5, 0.0), "type {kind}: the wall beside the groove");
        assert_eq!(rows(&both), [], "type {kind}");
    }
}

/// Where the point `(x, y, z)` of a solid, in points from the pin with z toward the viewer, is seen from the middle of the page once it is turned `about.0` degrees about the vertical axis and
/// then `about.1` about the view.
fn seen_at([x, y, z]: [f64; 3], about: (f64, f64)) -> (f64, f64) {
    let ((s, c), (sin, cos)) = (about.0.to_radians().sin_cos(), about.1.to_radians().sin_cos());
    let across = x * c - z * s;
    (across * cos - y * sin, across * sin + y * cos)
}

#[test]
fn no_line_shows_where_the_walls_meet_a_bottom_bevel() {
    // A red square and a red disc of 72 pt with blue walls 10 pt deep between a top bevel of 6 pt and a bottom one of 8 pt, turned so that the front is in the light and the bottom bevel is not.
    // A pixel on the edge of a wall and the bevel holds a share of the one's blue and the rest of the other's red. A line would hold the front's colour, which lies under the solid: a red
    // more than twice as bright.
    let about = (65.0, -17.0);
    let disc = vec![("Ellipse", vec![("X", 0.5), ("Y", 0.5), ("A", 1.0), ("B", 0.5), ("C", 0.5), ("D", 1.0)])];
    for (name, outline) in [("square", rect_rows(1.0, 1.0)), ("disc", disc)] {
        let shape = geometry_of(shape_at(1, 1.0, 1.0, 1.0, 1.0), outline)
            .cell("LocPinX", "0.5")
            .cell("LocPinY", "0.5")
            .cell("LinePattern", "0")
            .cell("FillForegnd", "#FF0000")
            .cell("BevelTopType", "5")
            .cell("BevelTopWidth", &in_points(6.0))
            .cell("BevelTopHeight", &in_points(6.0))
            .cell("BevelBottomType", "5")
            .cell("BevelBottomWidth", &in_points(8.0))
            .cell("BevelBottomHeight", &in_points(8.0));
        let shape = three_d::turned(three_d::deep(shape, 10.0).cell("BevelDepthColor", "#0000FF"), "1", about.0, 0.0, about.1);
        let pic = bare(&doc(vec![shape]), 288.0);
        assert_eq!(rows(&pic), [], "{name}");
        let at = |(x, y): (f64, f64)| pic.at(1.0 + pt(x), 1.0 + pt(y)).map(f64::from);
        let front = at(seen_at([0.0, 0.0, 6.0], about))[0];
        // The place `along` points of the edge from its middle, `out` points from the axis and `z` high; along the disc's edge, five thirds of a degree for each point.
        let place = |along: f64, out: f64, z: f64| {
            let (sin, cos) = (along * 5.0 / 3.0).to_radians().sin_cos();
            seen_at(if name == "disc" { [out * cos, out * sin, z] } else { [out, along, z] }, about)
        };
        let mut worst = (0.0, 0.0);
        for step in -300..=300 {
            let along = f64::from(step) / 10.0;
            // The bevel beside the edge is in no light. The wall is one of the disc's many, each in a light of its own; a pixel between two of them may hold a hundredth of the front's red.
            let red = at(place(along, 34.5, -11.5));
            assert!(red[0] > 60.0 && red[2] < 8.0 && front > 2.0 * red[0], "{name} {along}: the bevel is {red:?} and the front {front}");
            let walls = [-2.0, 0.0, 2.0].map(|by| at(place(along + by, 36.0, -8.5)));
            assert!(walls.iter().all(|wall| wall[2] > 80.0 && wall[0] < 8.0), "{name} {along}: the walls are {walls:?}");
            let (dim, bright) = walls.iter().fold((255.0_f64, 0.0_f64), |(dim, bright), wall| (dim.min(wall[2]), bright.max(wall[2])));
            // The pixel on the edge and those half a pixel to either side of it.
            let (edge, wall) = (place(along, 36.0, -10.0), place(along, 36.0, -8.5));
            let away = ((wall.0 - edge.0).hypot(wall.1 - edge.1) * 8.0).recip();
            for side in [-1.0, 0.0, 1.0] {
                let p = at((edge.0 + (wall.0 - edge.0) * away * side, edge.1 + (wall.1 - edge.1) * away * side));
                let of_bevel = p[0] / red[0];
                let off = (of_bevel + p[2] / bright - 1.0).max(1.0 - of_bevel - p[2] / dim);
                if off > worst.0 {
                    worst = (off, along);
                }
            }
        }
        assert!(worst.0 < 0.1, "{name}: a share of {:.2} of another colour {} along the edge", worst.0, worst.1);
    }
}

#[test]
fn a_bevel_seen_in_perspective_is_drawn_with_its_light() {
    // `RotationType` 2 with a field of view of 45 degrees and the square straight on: the face and the band look as they do in a
    // parallel view, the band a little larger toward the eye. Nothing is said.
    let in_perspective = |sb: ShapeBuilder| {
        sb.cell("PinX", "1")
            .cell("PinY", "1")
            .cell("LocPinX", "0.5")
            .cell("LocPinY", "0.5")
            .cell("RotationType", "2")
            .cell("Perspective", &45.0_f64.to_radians().to_string())
    };
    let pic = one(in_perspective(bevelled(5, 6.0)));
    assert_eq!(rows(&pic), []);
    near(red_at(&pic, 0.0, 0.0), FACE, 1.5, "the face");
    near(red_at(&pic, -33.0, 0.0), 126.7, 2.5, "the left band");
    near(red_at(&pic, 33.0, 0.0), 58.9, 3.5, "the right band");
    // Turned 30 degrees about the vertical axis, with a depth: drawn, the face in the middle, and nothing said.
    let turned =
        one(in_perspective(bevelled(1, 6.0)).cell("RotationXAngle", &(-30.0_f64).to_radians().to_string()).cell("BevelDepthSize", &in_points(12.0)));
    assert_eq!(rows(&turned), []);
    assert!(alpha_at(&turned, 1.0, 1.0) > 0.99, "the face is drawn");
    // A negative turn shows the left wall, so the face turns 30 degrees to the right, away from the upper left key: 128 by 0.35 + 0.75 (0.707 cos 30
    // - 0.5 sin 30).
    near(red_at(&turned, 0.0, 0.0), 79.6, 3.0, "the face, turned away from the light");
}

#[test]
fn a_steep_groove_seen_in_perspective_has_its_own_light() {
    // The square straight on with a field of view of 45 degrees. The side of the groove that descends toward the face looks away from the key light, whichever its slope: 45 degrees in the
    // riblet as wide as it is high, 63 in the divot twice as high. A side taken for a hidden one would leave the front's colour, which lies under the solid.
    for (kind, height, x, want) in [(10, 12.0, -29.7, 58.9), (9, 24.0, -30.0, 44.8)] {
        let sb = bevelled(kind, 12.0)
            .cell("BevelTopHeight", &in_points(height))
            .cell("PinX", "1")
            .cell("PinY", "1")
            .cell("LocPinX", "0.5")
            .cell("LocPinY", "0.5")
            .cell("RotationType", "2")
            .cell("Perspective", &45.0_f64.to_radians().to_string());
        let pic = one(sb);
        assert_eq!(rows(&pic), [], "type {kind}");
        near(red_at(&pic, x, 0.0), want, 3.5, &format!("type {kind}: the groove's descending side"));
    }
}

#[test]
fn hostile_bevel_cells_do_not_stop_the_frame() {
    for value in ["1.#INF", "-1", "1e300", "-1e300", "NaN", "not a number", "1e-300", "0", "13", "2.5"] {
        let sb = bevelled(5, 6.0)
            .cell("BevelTopType", value)
            .cell("BevelTopWidth", value)
            .cell("BevelTopHeight", value)
            .cell("BevelBottomType", value)
            .cell("BevelBottomWidth", value)
            .cell("BevelBottomHeight", value)
            .cell("BevelContourSize", value)
            .cell("BevelDepthSize", value);
        let pic = one(sb);
        assert!(!pic.r.rgba_premul.is_empty(), "{value}");
    }
}

/// The grey square with a line `weight` points wide of cap `cap`, and an Angle bevel of 12 pt lit from 105 degrees, so that each of its four bands has a shade of its own.
fn lined_bevel(weight: f64, cap: &str) -> ShapeBuilder {
    bevelled(5, 12.0)
        .cell("LinePattern", "1")
        .cell("LineWeight", &in_points(weight))
        .cell("LineColor", "#000000")
        .cell("LineCap", cap)
        .cell("BevelLightingAngle", "30")
}

/// Beside each corner's diagonal, 6 pt inside the edges, a pixel has the shade of the middle of the band it is in, and the two bands of a corner differ.
fn clean_corners(pic: &Pic, what: &str) {
    let (top, bottom, left, right) = (red_at(pic, 0.0, 30.0), red_at(pic, 0.0, -30.0), red_at(pic, -30.0, 0.0), red_at(pic, 30.0, 0.0));
    for (sx, sy) in [(-1.0, 1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        let across = if sy > 0.0 { top } else { bottom };
        let beside = if sx > 0.0 { right } else { left };
        assert!((across - beside).abs() > 10.0, "{what}: the bands of the corner ({sx}, {sy}) are {across} and {beside}");
        near(red_at(pic, sx * 29.0, sy * 30.0), across, 2.0, &format!("{what}: the corner ({sx}, {sy}), in the band across"));
        near(red_at(pic, sx * 30.0, sy * 29.0), beside, 2.0, &format!("{what}: the corner ({sx}, {sy}), in the band beside"));
    }
}

#[test]
fn the_corners_of_a_bevel_are_clean_with_a_line_of_each_cap() {
    for cap in ["0", "1", "2"] {
        let pic = one(lined_bevel(1.0, cap));
        clean_corners(&pic, &format!("cap {cap}"));
        assert_eq!(rows(&pic), [], "cap {cap}");
    }
}

#[test]
fn a_bevel_under_a_thick_line_slopes_in_from_the_outline_of_the_fill() {
    // The line of 6 pt stands 3 pt out of the outline and 3 pt over the band. The 12 pt of the bevel count from the line's outer edge, so the face starts 9 pt inside the outline.
    let pic = one(lined_bevel(6.0, "0"));
    clean_corners(&pic, "6 pt");
    near(red_at(&pic, -28.0, 0.0), red_at(&pic, -30.0, 0.0), 2.0, "the band 8 pt in");
    near(red_at(&pic, -26.0, 0.0), FACE, 2.0, "the face 10 pt in");
    for x in [-38.5, -34.0] {
        assert!(pic.is(1.0 + pt(x), 1.0, (0, 0, 0), 3), "the line at {x}: {:?}", pic.at(1.0 + pt(x), 1.0));
    }
    assert!(alpha_at(&pic, 1.0 - pt(40.0), 1.0) < 0.02, "and no further");
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_line_that_shows_nothing_leaves_the_bevel_as_no_line_does() {
    let clear = one(lined_bevel(6.0, "0").cell("LineColorTrans", "1"));
    same_pixels(&clear, &one(bevelled(5, 12.0).cell("BevelLightingAngle", "30")), "a line that is wholly clear");
}

#[test]
fn with_no_line_the_weight_and_the_cap_change_nothing_of_a_bevel() {
    let none = one(lined_bevel(6.0, "2").cell("LinePattern", "0"));
    same_pixels(&none, &one(bevelled(5, 12.0).cell("BevelLightingAngle", "30")), "no line");
}

#[test]
fn a_turned_shape_with_no_bevel_keeps_its_line_in_its_solid() {
    // Turned 60 degrees, a 72 pt square 12 pt deep with a line of 6 pt is 78 pt wide: its wall ends 39 cos 60 + 12 sin 60 = 29.9 pt left of the middle.
    let sb = three_d::turned(three_d::deep(three_d::mid_square(), 12.0), "1", -60.0, 0.0, 0.0)
        .cell("LinePattern", "1")
        .cell("LineWeight", &in_points(6.0))
        .cell("LineColor", "#000000");
    let pic = one(sb);
    assert!(three_d::is_green(&pic, -29.2, 0.0), "the wall stands on the outer edge of the line");
    assert!(alpha_at(&pic, 1.0 - pt(30.6), 1.0) < 0.02, "and no further");
    assert_eq!(rows(&pic), []);
}

#[test]
fn the_contour_and_the_shadow_of_a_bevel_go_round_its_line() {
    // A contour of 3 pt outside a line of 6 pt reaches 42 pt left of the middle, and the shadow 10 pt left of the line's edge at 39: flat and in perspective.
    for perspective in [false, true] {
        let mut sb = lined_bevel(6.0, "0")
            .cell("BevelContourSize", &in_points(3.0))
            .cell("BevelContourColor", "#FF0000")
            .cell("ShdwPattern", "1")
            .cell("ShapeShdwType", "1")
            .cell("ShdwForegnd", "#00FF00")
            .cell("ShapeShdwOffsetX", &in_points(-10.0))
            .cell("ShapeShdwOffsetY", "0");
        if perspective {
            sb = sb
                .cell("PinX", "1")
                .cell("PinY", "1")
                .cell("LocPinX", "0.5")
                .cell("LocPinY", "0.5")
                .cell("RotationType", "2")
                .cell("Perspective", &45.0_f64.to_radians().to_string());
        }
        let pic = one(sb);
        let what = if perspective { "in perspective" } else { "flat" };
        assert!(pic.is(1.0 - pt(40.5), 1.0, (255, 0, 0), 3), "{what}: the contour: {:?}", pic.at(1.0 - pt(40.5), 1.0));
        assert!(pic.is(1.0 - pt(47.0), 1.0, (0, 255, 0), 3), "{what}: the shadow: {:?}", pic.at(1.0 - pt(47.0), 1.0));
        assert!(alpha_at(&pic, 1.0 - pt(50.5), 1.0) < 0.02, "{what}: and no further");
        assert_eq!(rows(&pic), [], "{what}");
    }
}

#[test]
fn a_bevelled_picture_with_no_fill_has_a_lit_band_in_white() {
    use crate::painting::picture::pictures::{foreign, picture, png_of};
    let black = png_of(4, 4, |_, _| [0, 0, 0, 255]);
    let sb = picture(0.5, 0.5, 1.0, 1.0, foreign("Bitmap", "image/png", black))
        .cell("BevelTopType", "5")
        .cell("BevelTopWidth", &in_points(6.0))
        .cell("BevelTopHeight", &in_points(6.0))
        .cell("BevelLightingType", "1")
        .cell("BevelLightingAngle", "0")
        .cell("BevelMaterialType", "1");
    let pic = one(sb);
    let band = pic.at(1.0, 1.0 + pt(33.0));
    let white = one(bevelled(5, 6.0).cell("FillForegnd", "#FFFFFF"));
    let want = white.at(1.0, 1.0 + pt(33.0));
    assert!(band[3] > 250, "the upper band is drawn: {band:?}");
    for (got, want) in band.iter().zip(want) {
        assert!(got.abs_diff(want) <= 1, "the upper band is the white shape's: {band:?}, not {want:?}");
    }
}

#[test]
fn a_bevelled_picture_with_a_line_is_cut_in_from_its_box() {
    use crate::painting::picture::pictures::{foreign, png_of};
    // With no fill the blue picture shows on the face alone, and the lit band round it is white. A line of 1 pt takes half a point off the 12 of the bevel and one of 6 pt takes 3, so the
    // face ends 11.5 pt and 9 pt inside the picture's box.
    let blue = png_of(4, 4, |_, _| [0, 0, 255, 255]);
    for (weight, face) in [(1.0, 24.5), (6.0, 27.0)] {
        let pic = one(lined_bevel(weight, "0").cell("FillPattern", "0").foreign(foreign("Bitmap", "image/png", blue.clone())));
        let [red_in, _, _, alpha_in] = pic.at(1.0 - pt(face - 0.25), 1.0);
        assert!(alpha_in > 252 && red_in < 30, "{weight} pt: the face: red {red_in}, alpha {alpha_in}");
        let [red_out, _, _, alpha_out] = pic.at(1.0 - pt(face + 0.25), 1.0);
        assert!(alpha_out > 252 && red_out > 40, "{weight} pt: the face ends and the band begins: red {red_out}, alpha {alpha_out}");
        for (sx, sy) in [(-1.0, 1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
            assert!(alpha_at(&pic, 1.0 + pt(sx * 23.5), 1.0 + pt(sy * 23.5)) > 0.99, "{weight} pt: the face's corner ({sx}, {sy})");
        }
    }
}

/// `shape` with a black line of `weight` points.
fn lined(shape: ShapeBuilder, weight: f64) -> ShapeBuilder {
    shape.cell("LinePattern", "1").cell("LineWeight", &in_points(weight)).cell("LineColor", "#000000")
}

#[test]
fn the_width_of_a_bevel_counts_from_the_outer_edge_of_its_line() {
    // A square of 1.1 in with an Angle bevel of 12 pt and a line of 6 pt. The line stands 3 pt out of the outline, which is 39.6 pt from the middle, so the flat face is 61.2 pt wide: it
    // reaches 30.6 from the middle, the band 6 pt more to the outline, and the line 3 pt more.
    let square = geometry_of(shape_at(1, 0.45, 0.45, 1.1, 1.1), rect_rows(1.1, 1.1));
    let pic = one(lined(bevel_on(square, 5, 12.0), 6.0));
    for (side, band) in [(-1.0, 126.7), (1.0, 58.9)] {
        near(red_at(&pic, side * 30.3, 0.0), FACE, 1.5, "the face to 30.6 pt from the middle");
        near(red_at(&pic, side * 30.9, 0.0), band, 3.0, "the band from there");
        near(red_at(&pic, side * 36.3, 0.0), band, 3.0, "to the line, which begins at 36.6");
        for x in [36.9, 42.3] {
            assert!(pic.is(1.0 + pt(side * x), 1.0, (0, 0, 0), 3), "the line at {x}: {:?}", pic.at(1.0 + pt(side * x), 1.0));
        }
        assert!(alpha_at(&pic, 1.0 + pt(side * 42.9), 1.0) < 0.02, "and no further");
    }
    assert_eq!(rows(&pic), []);
}

#[test]
fn a_thin_line_takes_its_half_weight_off_a_bevel() {
    // A line of 1 pt takes half a point off the 12 pt: the face reaches 24.5 pt from the middle of the 72 pt square.
    let pic = one(lined(bevelled(5, 12.0), 1.0));
    near(red_at(&pic, -24.2, 0.0), FACE, 1.5, "the face");
    near(red_at(&pic, -24.8, 0.0), 126.7, 3.0, "the band");
}

#[test]
fn a_circle_bevel_under_a_thick_line_goes_on_along_its_curve() {
    // The pieces of a Circle's curve differ in shade. Under a line of 6 pt a place `d` points inside the outline is the place of the bevel that is `d + 3` inside it under a line of a
    // hair's width: the curve goes on where the line cuts it, and does not begin again at its steep edge.
    let circle = |weight| one(lined(bevelled(1, 12.0), weight));
    let (thick, hair) = (circle(6.0), circle(0.01));
    for d in [3.6, 5.5, 7.8] {
        near(red_at(&thick, 36.0 - d, 0.0), red_at(&hair, 36.0 - d - 3.0, 0.0), 1.0, &format!("{d} pt inside the outline"));
    }
}

#[test]
fn a_line_half_of_which_is_as_wide_as_the_bevel_leaves_no_band() {
    // A line of 24 pt stands 12 pt out of the outline and 12 in, as far as the bevel is wide, and those of 30 and 200 pt reach further. Nothing of a band is left, so a see-through line has
    // the face under it, lit as the face is.
    for weight in [24.0, 30.0, 200.0] {
        let pic = one(lined(bevelled(5, 12.0), weight).cell("LineColorTrans", "0.5"));
        for (x, y) in [(-30.0, 0.0), (30.0, 0.0), (0.0, 30.0), (0.0, -30.0)] {
            near(red_at(&pic, x, y), FACE / 2.0, 1.5, &format!("{weight} pt: under the line at ({x}, {y})"));
        }
        assert_eq!(rows(&pic), [], "{weight} pt");
    }
}

#[test]
fn a_line_wider_than_its_bevels_draws_a_turned_shape_and_one_in_perspective() {
    // Both bevels gone, turned and in perspective: the solid is drawn, the face is whole and nothing is said.
    let both = lined(bevelled(1, 6.0), 30.0)
        .cell("BevelBottomType", "5")
        .cell("BevelBottomWidth", &in_points(8.0))
        .cell("BevelBottomHeight", &in_points(8.0))
        .cell("PinX", "1")
        .cell("PinY", "1")
        .cell("LocPinX", "0.5")
        .cell("LocPinY", "0.5")
        .cell("RotationXAngle", &(-30.0_f64).to_radians().to_string())
        .cell("BevelDepthSize", &in_points(12.0));
    for view in ["1", "2"] {
        let pic = one(both.clone().cell("RotationType", view).cell("Perspective", &45.0_f64.to_radians().to_string()));
        assert!(alpha_at(&pic, 1.0, 1.0) > 0.99, "view {view}: the face is drawn");
        assert_eq!(rows(&pic), [], "view {view}");
    }
}

#[test]
fn a_gradient_line_that_is_clear_all_through_takes_nothing_off_a_bevel() {
    let mut sb = lined(bevelled(5, 12.0), 6.0).cell("LineGradientEnabled", "1").cell("LineGradientDir", "0").cell("LineGradientAngle", "0");
    for (row, at) in [(0, "0"), (1, "1")] {
        sb = sb
            .row_cell("LineGradient", None, RowKey::Ix(row), "GradientStopColor", "#000000")
            .row_cell("LineGradient", None, RowKey::Ix(row), "GradientStopColorTrans", "1")
            .row_cell("LineGradient", None, RowKey::Ix(row), "GradientStopPosition", at);
    }
    same_pixels(&one(sb), &one(bevelled(5, 12.0)), "a line with no ink");
}

#[test]
fn a_bottom_bevel_counts_from_the_outer_edge_of_the_line_too() {
    // A bottom bevel of 6 pt under a line of 6 pt is 3 pt wide and 3 pt high behind a depth of 12 pt. Turned 60 degrees about the vertical axis, the wall ends 36 cos 60 + 12 sin 60
    // = 28.4 pt from the middle, and the far edge of the bevel, 33 pt from the middle and 15 pt back, is seen 16.5 + 13 = 29.5 pt out.
    let sb = turned_by_60(lined(square(), 6.0).cell("FillForegnd", "#808080"))
        .cell("BevelBottomType", "5")
        .cell("BevelBottomWidth", &in_points(6.0))
        .cell("BevelBottomHeight", &in_points(6.0))
        .cell("BevelDepthSize", &in_points(12.0))
        .cell("BevelDepthColor", "#00FF00");
    let pic = one(sb);
    assert!(pic.is(1.0 - pt(27.5), 1.0, (0, 255, 0), 3), "the wall: {:?}", pic.at(1.0 - pt(27.5), 1.0));
    let p = pic.at(1.0 - pt(29.0), 1.0);
    assert!(p[3] > 250 && p[1] < 200, "the sloped band, in the shape's colour: {p:?}");
    assert!(alpha_at(&pic, 1.0 - pt(30.0), 1.0) < 0.02, "it ends at 29.5");
    assert_eq!(rows(&pic), []);
}

/// `shape` turned 60 degrees about the vertical axis through its middle, so that its left side is seen.
fn turned_by_60(shape: ShapeBuilder) -> ShapeBuilder {
    let shape = shape.cell("PinX", "1").cell("PinY", "1").cell("LocPinX", "0.5").cell("LocPinY", "0.5");
    three_d::turned(shape, "1", -60.0, 0.0, 0.0)
}

/// How many pixels of `pic` have more red than green: the grey of the shape, lit or not, and its black line have none.
fn reddened(pic: &Pic) -> usize {
    pic.r.rgba_premul.as_chunks::<4>().0.iter().filter(|p| u16::from(p[0]) > u16::from(p[1]) + 8).count()
}

#[test]
fn a_turned_bevel_under_a_line_has_no_wall_of_its_own() {
    // A square with no depth, a line of 6 pt and a red depth colour: each of the twelve types, at the front and at the back, parallel and in perspective.
    for kind in 1..=12 {
        for (end, view) in [("Top", "1"), ("Top", "2"), ("Bottom", "1")] {
            let sb = turned_by_60(lined(square(), 6.0).cell("FillForegnd", "#808080"))
                .cell(&format!("Bevel{end}Type"), &kind.to_string())
                .cell(&format!("Bevel{end}Width"), &in_points(12.0))
                .cell(&format!("Bevel{end}Height"), &in_points(12.0))
                .cell("RotationType", view)
                .cell("Perspective", &45.0_f64.to_radians().to_string())
                .cell("BevelDepthColor", "#FF0000");
            let pic = one(sb);
            assert_eq!((reddened(&pic), rows(&pic)), (0, Vec::new()), "type {kind}, {end}, view {view}");
        }
    }
}

#[test]
fn a_depth_under_a_line_is_as_deep_as_its_cell_says() {
    // Turned 60 degrees with a depth of 12 pt, the wall starts on the outline, under the line, and ends 36 cos 60 + 12 sin 60 = 28.4 pt from the middle. Nothing of it stands before the
    // shape's plane.
    let sb = turned_by_60(lined(bevelled(1, 12.0), 6.0)).cell("BevelDepthSize", &in_points(12.0)).cell("BevelDepthColor", "#FF0000");
    let pic = one(sb);
    let p = pic.at(1.0 - pt(27.9), 1.0);
    assert!(u16::from(p[0]) > u16::from(p[1]) + 40, "the wall: {p:?}");
    assert!(alpha_at(&pic, 1.0 - pt(29.0), 1.0) < 0.02, "and no further");
    let near_side = pic.at(1.0 - pt(13.0), 1.0);
    assert!(near_side[0] == near_side[1], "no wall between the line and the band: {near_side:?}");
}

#[test]
fn a_turned_face_under_a_line_is_where_a_narrower_bevel_has_it() {
    // An Angle bevel of 12 pt under a line of 6 pt is one of 9 pt, width and height, with the line over it: turned, the face and its text stand where that one has them.
    let with_text = |sb: ShapeBuilder| one(turned_by_60(sb.text("A")));
    let (under, narrower) = (with_text(lined(bevelled(5, 12.0), 6.0)), with_text(bevelled(5, 9.0)));
    let differ = (-40..=130)
        .flat_map(|x| (-80..=80).map(move |y| (1.0 + pt(f64::from(x) / 10.0), 1.0 + pt(f64::from(y) / 10.0))))
        .filter(|&(x, y)| under.at(x, y) != narrower.at(x, y))
        .count();
    assert_eq!(differ, 0, "the middle of the face");
}
