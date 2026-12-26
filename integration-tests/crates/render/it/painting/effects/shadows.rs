//! Shadows.

use std::collections::BTreeSet;

use diacraft_render::SkipKind;
use diacraft_testkit::build::ShapeBuilder;

use crate::support::*;

/// What black at 40 percent is on white paper.
const EVEN: u8 = 153;

/// A square, and an L with a corner that turns the other way.
const SQUARE: [(f64, f64); 5] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)];
const ELL: [(f64, f64); 7] = [(0.0, 0.0), (1.0, 0.0), (1.0, 0.4), (0.4, 0.4), (0.4, 1.0), (0.0, 1.0), (0.0, 0.0)];

fn shadowed(angle: f64) -> diacraft_testkit::build::ShapeBuilder {
    rect(1, 1.0, 1.5, 1.0, 1.0)
        .cell("FillForegnd", "#FF0000")
        .cell("LinePattern", "0")
        .cell("ShdwPattern", "1")
        .cell("ShapeShdwType", "1")
        .cell("ShapeShdwOffsetX", "0.3")
        .cell("ShapeShdwOffsetY", "-0.3")
        .cell("ShdwForegnd", "#808080")
        .cell("PinX", "1.5")
        .cell("PinY", "2.0")
        .cell("LocPinX", "0.5")
        .cell("LocPinY", "0.5")
        .cell("Angle", &angle.to_string())
}

#[test]
fn a_shadow_is_behind_its_shape_offset_right_and_down_by_its_cells() {
    // The shape fills [1, 2] x [1.5, 2.5]; offset (0.3, -0.3) puts the shadow at [1.3, 2.3] x [1.2, 2.2].
    let pic = draw(&one_page(vec![shadowed(0.0)]));
    assert!(pic.is_red(1.5, 2.0), "the shape is in front of its shadow");
    assert!(pic.is(2.15, 1.35, (128, 128, 128), 6), "the shadow shows past the shape's lower right");
    assert!(pic.is_white(1.1, 1.25), "and not where it is not: left of 1.3");
    assert!(pic.is_white(2.4, 1.35), "or right of 2.3");
}

#[test]
fn a_shadow_offset_stays_along_the_pages_axes_when_the_shape_is_turned() {
    // A shape turned a quarter turn, with offsets 0.3 right and 0.3 down. The offset does not turn with it:
    // turned with the shape it would be 0.3 right and 0.3 UP.
    let pic = draw(&one_page(vec![shadowed(std::f64::consts::FRAC_PI_2)]));
    // The turned square, 1 by 1 about its pin at (1.5, 2.0), is [1, 2] x [1.5, 2.5] again; the shadow is 0.3 right and 0.3 down.
    assert!(pic.is(2.15, 1.35, (128, 128, 128), 6), "shadow lower right of the shape");
    assert!(pic.is_white(2.15, 2.65), "not upper right");
}

#[test]
fn a_shape_with_shadow_type_zero_takes_the_pages_default() {
    // The page's five cells stand in. A page type of 0 draws a simple shadow.
    let sb = shadowed(0.0).cell("ShapeShdwType", "0").cell("ShapeShdwOffsetX", "0").cell("ShapeShdwOffsetY", "0");
    let p = page(4.0, 4.0)
        .cell("ShdwType", "0")
        .cell("ShdwOffsetX", "0.2")
        .cell("ShdwOffsetY", "-0.2")
        .cell("ShdwScaleFactor", "1")
        .cell("ShdwObliqueAngle", "0")
        .shape(sb);
    let pic = draw(&base().page(1, p).build());
    assert!(pic.is(2.1, 1.35, (128, 128, 128), 6), "{:?}", pic.at(2.1, 1.35));
}

#[test]
fn a_shadow_scale_is_about_the_pin() {
    // A box (0, 0) to (2, 1) with its pin at (1, 0.5), lifted by 2 inches, a factor of 1.5 and offsets 0.1 and -0.1. The shadow is
    // 3 by 1.5 about the pin, then moved: x in [-0.4, 2.6], y in [1.65, 3.15]. Scaled about the shape's corner it would not reach below y = 2.
    let sb = rect(1, 0.0, 0.0, 2.0, 1.0)
        .cell("FillForegnd", "#FF0000")
        .cell("LinePattern", "0")
        .cell("ShdwPattern", "1")
        .cell("ShapeShdwType", "1")
        .cell("ShapeShdwOffsetX", "0.1")
        .cell("ShapeShdwOffsetY", "-0.1")
        .cell("ShapeShdwScaleFactor", "1.5")
        .cell("ShdwForegnd", "#808080")
        .cell("PinX", "1.0")
        .cell("PinY", "2.5")
        .cell("LocPinX", "1.0")
        .cell("LocPinY", "0.5");
    let pic = draw(&one_page(vec![sb]));
    assert!(pic.is_red(1.0, 2.5), "the shape is in front of its shadow");
    assert!(pic.is(1.0, 1.8, (128, 128, 128), 6), "the shadow reaches below the shape: {:?}", pic.at(1.0, 1.8));
    assert!(pic.is_white(1.0, 1.55), "and no further down than 1.65");
    assert!(pic.is(2.4, 2.5, (128, 128, 128), 6), "and past its right side");
}

#[test]
fn a_blurred_shadow_fades_across_its_edge() {
    // The blur cell is 1.5 standard deviations. Shadow edge at x = 2.3 for 0.15 inch of blur (a deviation of 0.1):
    // about half the shadow's darkness at the edge, nearly all of it 0.2 inside, and almost none 0.3 outside. A hard edge is full darkness up
    // to 2.3 and none past it.
    let pic = draw(&one_page(vec![shadowed(0.0).cell("ShapeShdwBlur", "0.15")]));
    let grey = |x: f64| i32::from(pic.at(x, 1.7)[0]);
    let (inside, edge, outside, far) = (grey(2.12), grey(2.3), grey(2.45), grey(2.8));
    assert!(inside < edge && edge < outside && outside <= far, "a profile that lightens outward: {inside} {edge} {outside} {far}");
    assert!(inside < 160 && far > 240, "dark inside and clear far outside: {inside} {far}");
    assert!((130..=215).contains(&edge), "about half way at the edge: {edge}");
}

/// A group with no geometry of its own, its `ShapeShdwShow` at `group_show`, holding a clear 2 by 1 inch rectangle at (1, 1) on the
/// page with a black shadow at 50% transparency 0.1 inch right and down, the member's own `ShapeShdwShow` at `member_show` and its
/// `ShdwPattern` at `member_pattern`.
fn shadowed_member(group_show: &str, member_show: &str, member_pattern: &str) -> diacraft_testkit::build::ShapeBuilder {
    let member = rect(2, 0.0, 0.0, 2.0, 1.0)
        .cell("FillForegndTrans", "1")
        .cell("LinePattern", "0")
        .cell("ShdwPattern", member_pattern)
        .cell("ShdwForegnd", "#000000")
        .cell("ShdwForegndTrans", "0.5")
        .cell("ShapeShdwType", "1")
        .cell("ShapeShdwOffsetX", "0.1")
        .cell("ShapeShdwOffsetY", "-0.1")
        .cell("ShapeShdwShow", member_show);
    shape_at(1, 1.0, 1.0, 2.0, 1.0).group().cell("ShapeShdwShow", group_show).child(member)
}

/// How many pixels of the paper-inch box `(x0, y0)` to `(x1, y1)` are not white paper.
fn ink_in(pic: &Pic, x0: f64, y0: f64, x1: f64, y1: f64) -> usize {
    let step = 1.0 / PPI;
    let mut n = 0;
    let mut y = y0 + step / 2.0;
    while y < y1 {
        let mut x = x0 + step / 2.0;
        while x < x1 {
            let p = pic.at(x, y);
            if p[3] > 0 && (p[0] < 200 || p[1] < 200 || p[2] < 200) {
                n += 1;
            }
            x += step;
        }
        y += step;
    }
    n
}

#[test]
fn a_group_members_shadow_is_drawn_when_its_own_and_its_groups_values_are_zero() {
    // The member's own value 0 and its group's 0. The member is clear at [1, 3] x [1, 2]; its shadow is
    // [1.1, 3.1] x [0.9, 1.9], so the strip from 1.2 to 2.9 just below the member is 50% grey.
    let pic = draw(&one_page(vec![shadowed_member("0", "0", "1")]));
    assert!(pic.is(2.0, 0.95, (128, 128, 128), 6), "the shadow below the member: {:?}", pic.at(2.0, 0.95));
    let below = ink_in(&pic, 1.2, 0.9, 2.9, 1.0);
    assert!((1600..=1800).contains(&below), "0.17 square inches of shadow below the member at 100 pixels to the inch: {below}");
}

#[test]
fn a_group_members_shadow_is_drawn_when_the_groups_value_is_one_or_two() {
    // The member's own value 1, with the group's 1 and with the group's 2. The parent's value carries it.
    for group_show in ["1", "2"] {
        let pic = draw(&one_page(vec![shadowed_member(group_show, "1", "1")]));
        assert!(pic.is(2.0, 0.95, (128, 128, 128), 6), "the shadow below the member under a group's {group_show}: {:?}", pic.at(2.0, 0.95));
        let below = ink_in(&pic, 1.2, 0.9, 2.9, 1.0);
        assert!((1600..=1800).contains(&below), "the group's {group_show} draws the member's shadow: {below}");
    }
}

#[test]
fn a_member_with_no_shadow_pattern_draws_no_shadow_under_a_showing_group() {
    // Control: the group's value 2 would let the member's shadow draw, but the member's pattern is 0.
    let pic = draw(&one_page(vec![shadowed_member("2", "0", "0")]));
    assert_eq!(pic.ink_pixels(), 0, "no shadow and nothing else: {:?}", pic.at(2.0, 0.95));
}

/// Page 1 of `doc` at `ppi` pixels to the inch, the whole page.
fn draw_at(doc: &diacraft_doc::Document, ppi: f64) -> Pic {
    let view = diacraft_render::View::fit_page(doc, 1, ppi).expect("the page has a size");
    let r = diacraft_render::Renderer::new().render(doc, 1, &view);
    Pic { r, ppi, page_h: f64::from(view.height) / ppi }
}

#[test]
fn a_blur_reaches_the_same_paper_inches_at_every_pixel_density() {
    // The rasteriser takes a blur's deviation in the user units of the transform in force when the layer is pushed, and ours is the paper inch,
    // so the same shadow blurs over the same stretch of paper at 100 and at 300 pixels to the inch. A deviation read as pixels would be a hard
    // edge at both (a tenth of a pixel), and one that was never scaled would be the same at both. So each density is held to the profile of
    // `a_blurred_shadow_fades_across_its_edge` (0.1 inch of deviation, a cell of 0.15: about half the darkness at the edge), and the two to each other.
    let doc = one_page(vec![shadowed(0.0).cell("ShapeShdwBlur", "0.15")]);
    let (coarse, fine) = (draw_at(&doc, 100.0), draw_at(&doc, 300.0));
    for (pic, ppi) in [(&coarse, 100), (&fine, 300)] {
        let grey = |x: f64| i32::from(pic.at(x, 1.7)[0]);
        let (inside, edge, outside, far) = (grey(2.12), grey(2.3), grey(2.45), grey(2.8));
        assert!(
            inside < edge && edge < outside && outside <= far,
            "a profile that lightens outward at {ppi} pixels to the inch: {inside} {edge} {outside} {far}"
        );
        assert!(inside < 160 && far > 240, "dark inside and clear far outside at {ppi} pixels to the inch: {inside} {far}");
        assert!((130..=215).contains(&edge), "about half way at the edge at {ppi} pixels to the inch: {edge}");
    }
    for x in [2.0, 2.12, 2.3, 2.45, 2.6, 2.8] {
        let (a, b) = (i32::from(coarse.at(x, 1.7)[0]), i32::from(fine.at(x, 1.7)[0]));
        assert!((a - b).abs() <= 8, "the shadow at x = {x} inch is {a} at 100 pixels to the inch and {b} at 300");
    }
}

#[test]
fn a_shape_with_a_blurred_shadow_is_still_in_front_of_it() {
    let pic = draw(&one_page(vec![shadowed(0.0).cell("ShapeShdwBlur", "0.15")]));
    assert!(pic.is_red(1.5, 2.0));
}

/// A shape of `size` inches at `(x, y)` with a grey shadow 0.3 right and 0.3 down, blurred by this cell text.
fn soft(id: u32, x: f64, y: f64, size: f64, blur: &str) -> diacraft_testkit::build::ShapeBuilder {
    rect(id, x, y, size, size)
        .cell("FillForegnd", "#FF0000")
        .cell("LinePattern", "0")
        .cell("ShdwPattern", "1")
        .cell("ShapeShdwType", "1")
        .cell("ShapeShdwOffsetX", "0.3")
        .cell("ShapeShdwOffsetY", "-0.3")
        .cell("ShdwForegnd", "#808080")
        .cell("ShapeShdwBlur", blur)
}

/// The most the greatest difference between two frames' bytes.
fn most_different(a: &Pic, b: &Pic) -> u8 {
    assert_eq!(a.r.rgba_premul.len(), b.r.rgba_premul.len());
    a.r.rgba_premul.iter().zip(&b.r.rgba_premul).map(|(x, y)| x.abs_diff(*y)).max().unwrap_or(0)
}

#[test]
fn a_blur_wider_than_the_cap_is_drawn_at_the_cap_and_noted() {
    // A blur's reach is three deviations, and the rasteriser's layer grows with it on every side, so a reach past MAX_BLUR_SPREAD_PX pixels is
    // cut to that. At 100 pixels to the inch the cap is a cell of 1.5 * 320 / 300 = 1.6 inches. A cell of 30 draws as 1.6, says so, and still
    // draws a shadow.
    let at_cap = 1.5 * diacraft_render::limits::MAX_BLUR_SPREAD_PX / (3.0 * PPI);
    let draw_blur = |blur: f64| draw(&one_page(vec![soft(1, 1.0, 1.5, 1.0, &blur.to_string())]));
    let (cut, edge, within) = (draw_blur(30.0), draw_blur(at_cap * 0.999), draw_blur(0.15));
    assert_eq!(cut.r.count(SkipKind::ShadowApproximate), 1, "{:?}", cut.r.skipped);
    assert_eq!(within.r.count(SkipKind::ShadowApproximate), 0, "a blur of a real drawing is not cut: {:?}", within.r.skipped);
    assert!(most_different(&cut, &edge) <= 3, "the cut blur is drawn as the blur at the cap, not as no blur and not as a wider one");
    assert!(!cut.is_white(2.15, 1.35), "the shadow is still drawn: {:?}", cut.at(2.15, 1.35));
    assert!(cut.is_red(1.5, 2.0), "and the shape is in front of it");
}

#[test]
fn an_infinite_blur_is_cut_like_any_other_and_still_draws_a_shadow() {
    // `1.#INF` is the text of an infinity, which the cap treats as a cell larger than the cap.
    let draw_blur = |blur: &str| draw(&one_page(vec![soft(1, 1.0, 1.5, 1.0, blur)]));
    let (infinite, huge) = (draw_blur("1.#INF"), draw_blur("1000"));
    assert_eq!(infinite.r.count(SkipKind::ShadowApproximate), 1, "{:?}", infinite.r.skipped);
    assert_eq!(infinite.r.rgba_premul, huge.r.rgba_premul);
    assert!(!infinite.is_white(2.15, 1.35), "{:?}", infinite.at(2.15, 1.35));
}

#[test]
fn shadows_past_the_frames_pixel_budget_are_hard_edged_and_noted() {
    // 90 shapes of 3 inches, each with a blur of 1 inch (a spread of 200 pixels): a layer of about half a million pixels, of which the frame
    // pays for MAX_BLUR_PIXELS_PER_FRAME / 513,000 = 65. The rest are drawn with a hard edge, and the frame says so.
    let shapes: Vec<_> = (1..=90).map(|i| soft(i, 0.2, 0.9, 3.0, "1")).collect();
    let pic = draw_with(&mut untimed(), &one_page(shapes));
    let hard = pic.r.count(SkipKind::ShadowApproximate);
    assert!((10..=60).contains(&hard), "some of the 90 are hard-edged, not none and not all: {hard}, {:?}", pic.r.skipped);
    assert!(pic.is(3.3, 1.5, (128, 128, 128), 6), "a hard-edged shadow is still drawn, at its full colour: {:?}", pic.at(3.3, 1.5));
}

// ---- a see-through shadow is one even shade (the union of what casts it, painted once) ----------------------------------------------

/// `sb` with a black shadow 60 percent clear, 0.3 inch right and 0.3 down.
fn see_through(sb: ShapeBuilder) -> ShapeBuilder {
    sb.cell("ShdwPattern", "1")
        .cell("ShapeShdwType", "1")
        .cell("ShapeShdwOffsetX", "0.3")
        .cell("ShapeShdwOffsetY", "-0.3")
        .cell("ShdwForegnd", "#000000")
        .cell("ShdwForegndTrans", "0.6")
}

/// A red shape through `corners`, its line 0.1 inch heavy with this cap, on a box 1 inch wide and high at (1, 1.5).
fn outlined(corners: &[(f64, f64)], cap: &str) -> ShapeBuilder {
    let rows = corners.iter().enumerate().map(|(i, (x, y))| (if i == 0 { "MoveTo" } else { "LineTo" }, vec![("X", *x), ("Y", *y)])).collect();
    geometry_of(shape_at(1, 1.0, 1.5, 1.0, 1.0), rows)
        .cell("FillForegnd", "#FF0000")
        .cell("LineColor", "#00FF00")
        .cell("LineWeight", "0.1")
        .cell("LineCap", cap)
}

/// The shades of grey from (`x0`, `y0`) to (`x1`, `y1`), each once: the paper, the shadow, and no pixel that has a colour of its own.
fn shades(pic: &Pic, (x0, y0): (f64, f64), (x1, y1): (f64, f64)) -> BTreeSet<u8> {
    let (columns, rows) = (((x1 - x0) * PPI).round() as u32, ((y1 - y0) * PPI).round() as u32);
    let at = |i: u32, j: u32| pic.at(x0 + (f64::from(i) + 0.5) / PPI, y0 + (f64::from(j) + 0.5) / PPI);
    (0..columns).flat_map(|i| (0..rows).map(move |j| at(i, j))).filter(|p| p[0] == p[1] && p[1] == p[2]).map(|p| p[0]).collect()
}

#[test]
fn a_see_through_shadow_of_a_box_with_a_line_is_one_even_shade() {
    // The square and its line cover [0.95, 2.05] by [1.45, 2.55], and their shadow lies 0.3 right and down of it. Beside the shape and below it the shadow is black at 40 percent all over:
    // painted once for the fill and once for the line, it is darker where the line's inner half lies on the fill, from 2.25 to 2.3 across.
    for cap in ["0", "1"] {
        let pic = draw(&one_page(vec![see_through(outlined(&SQUARE, cap))]));
        assert_eq!(shades(&pic, (2.1, 1.3), (2.3, 2.2)), BTreeSet::from([EVEN]), "cap {cap}: beside the shape");
        assert_eq!(shades(&pic, (1.3, 1.2), (2.3, 1.4)), BTreeSet::from([EVEN]), "cap {cap}: below it");
        assert!(pic.is_white(2.4, 1.7) && pic.is_white(1.7, 1.1), "cap {cap}: nothing past the line's outer edge");
        assert!(pic.is_red(1.5, 2.0), "cap {cap}: the shape is in front");
        assert!(pic.r.skipped.is_empty(), "cap {cap}: {:?}", pic.r.skipped);
    }
}

#[test]
fn a_see_through_shadow_is_one_shade_for_an_outline_with_a_corner_inward_a_circle_and_a_dashed_line() {
    let circle =
        geometry_of(shape_at(1, 1.0, 1.5, 1.0, 1.0), vec![("Ellipse", vec![("X", 0.5), ("Y", 0.5), ("A", 1.0), ("B", 0.5), ("C", 0.5), ("D", 1.0)])])
            .cell("FillForegnd", "#FF0000")
            .cell("LineColor", "#00FF00")
            .cell("LineWeight", "0.1");
    // Each with a place where the shadow of the inner half of its line lies on that of its fill, past the shape itself.
    let shapes = [
        ("an L", outlined(&ELL, "0"), (1.7, 1.24)),
        ("a circle", circle, (1.8, 1.225)),
        ("a dashed line", outlined(&SQUARE, "0").cell("LinePattern", "2"), (1.5, 1.225)),
        ("a double line", outlined(&SQUARE, "0").cell("CompoundType", "1"), (1.8, 1.23)),
    ];
    for (what, shape, (x, y)) in shapes {
        let pic = draw(&one_page(vec![see_through(shape)]));
        assert!(pic.is(x, y, (EVEN, EVEN, EVEN), 1), "{what}: where the line lies on the fill: {:?}", pic.at(x, y));
        // Along its edges a pixel is lighter; none is darker anywhere past the shape.
        let darkest = shades(&pic, (0.5, 1.0), (3.0, 1.44)).first().copied();
        assert_eq!(darkest, Some(EVEN), "{what}: no part is darker than the shadow painted once");
        assert!(pic.r.skipped.is_empty(), "{what}: {:?}", pic.r.skipped);
    }
}

#[test]
fn a_blurred_see_through_shadow_is_that_of_the_two_painted_once() {
    // A flat cap gives the line mitred corners, so the square and its line together are a square 1.1 inches wide: its own shadow, with no line, is the same picture past the shape.
    let blurred = |sb: ShapeBuilder| draw(&one_page(vec![see_through(sb).cell("ShapeShdwBlur", "0.0556")]));
    let lined = blurred(outlined(&SQUARE, "1"));
    let one = blurred(rect(1, 0.95, 1.45, 1.1, 1.1).cell("FillForegnd", "#FF0000").cell("LinePattern", "0"));
    for (x, y) in (0..140).flat_map(|i| (0..45).map(move |j| (1.2 + f64::from(i) / PPI + 0.005, 1.0 + f64::from(j) / PPI + 0.005))) {
        let (a, b) = (lined.at(x, y), one.at(x, y));
        assert!(a.iter().zip(&b).all(|(a, b)| a.abs_diff(*b) <= 2), "at ({x}, {y}): {a:?} against {b:?}");
    }
    assert!(lined.is(1.8, 1.275, (EVEN, EVEN, EVEN), 12), "deep inside it is the shadow's own shade: {:?}", lined.at(1.8, 1.275));
}

#[test]
fn an_opaque_shadow_costs_what_it_did_and_a_see_through_one_of_a_box_costs_no_more() {
    let work = |sb: ShapeBuilder| {
        let mut renderer = untimed();
        draw_with(&mut renderer, &one_page(vec![sb]));
        renderer.work_done()
    };
    let opaque = |sb: ShapeBuilder| see_through(sb).cell("ShdwForegndTrans", "0");
    let bare = work(outlined(&SQUARE, "0"));
    assert_eq!(work(opaque(outlined(&SQUARE, "0"))), bare, "two paths in one colour");
    assert_eq!(work(see_through(outlined(&SQUARE, "0"))), bare, "the outer edge of the line is no search for crossings");
    // The fill and the line of the L are 8 pieces of path each, the closing one counted.
    assert_eq!(work(opaque(outlined(&ELL, "0"))), work(outlined(&ELL, "0")));
    assert_eq!(work(see_through(outlined(&ELL, "0"))), work(outlined(&ELL, "0")) + 16 * diacraft_render::limits::WORK_PER_SILHOUETTE_ELEMENT);
}

#[test]
fn a_see_through_shadow_with_no_work_left_for_its_outline_is_painted_in_parts_and_says_so() {
    let doc = one_page(vec![see_through(outlined(&ELL, "0"))]);
    let drawn = |max_work: u64| {
        let mut renderer = untimed();
        renderer.set_limits(diacraft_render::Limits { max_work, ..diacraft_render::Limits::unlimited_time() });
        let pic = draw_with(&mut renderer, &doc);
        (pic, renderer.work_done())
    };
    let (whole, work) = drawn(u64::MAX);
    assert!(whole.r.skipped.is_empty(), "{:?}", whole.r.skipped);
    let (short, _) = drawn(work - 1);
    assert_eq!(short.r.count(SkipKind::ShadowApproximate), 1, "{:?}", short.r.skipped);
    let said = short.r.skipped.iter().find(|s| s.kind == SkipKind::ShadowApproximate).map(|s| s.first.clone()).unwrap_or_default();
    assert!(said.contains("darker where its parts overlap") && said.contains("no work left"), "{said}");
    assert_eq!(short.r.count(SkipKind::WorkLimit), 0, "the frame goes on: {:?}", short.r.skipped);
    assert!(short.is_red(1.2, 2.0) && !short.is_white(1.7, 1.24), "the shape and its shadow are drawn");
}
