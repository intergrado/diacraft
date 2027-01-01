//! And its vectors: a path that stretches at a point, so that round corners stay round.

use diacraft_doc::{CellAddr, RowKey, Shape};

use crate::support::drawing::{Drawing, cell_at, formula, num, only, row_cell, row_type, rows};

/// The type, the view box and the path of the rounded rectangle with its two equations.
const ROUNDED: &str = r#"svg:viewBox="0 0 21600 21600" draw:enhanced-path="M 3600 0 L ?r 0 Q 21600 0 21600 3600 L 21600 ?b Q 21600 21600 ?r 21600 L 3600 21600 Q 0 21600 0 ?b L 0 3600 Q 0 0 3600 0 Z N"><draw:equation draw:name="r" draw:formula="right-3600"/><draw:equation draw:name="b" draw:formula="bottom-3600"/>"#;

/// Both stretch points at 10800, as a program writes them.
const BOTH: &str = r#"draw:path-stretchpoint-x="10800" draw:path-stretchpoint-y="10800""#;

/// A custom shape of `w` by `h` cm whose `enhanced-geometry` holds `geometry`: its attributes, then `>` and its children, or its attributes alone.
fn read(w: f64, h: f64, geometry: &str) -> Shape {
    let close = if geometry.ends_with('"') { ">" } else { "" };
    let element = format!(
        r#"<draw:custom-shape svg:x="1cm" svg:y="1cm" svg:width="{w}cm" svg:height="{h}cm"><draw:enhanced-geometry {geometry}{close}</draw:enhanced-geometry></draw:custom-shape>"#
    );
    let (doc, _) = Drawing::a4().page(&element).read();
    only(&doc).clone()
}

/// The end of row `ix` of `Geometry` section `geo`, in cm from the frame's left and top (`w` by `h` cm). A `Rel` row holds shares of the frame.
fn end(s: &Shape, geo: u32, ix: u32, (w, h): (f64, f64)) -> (f64, f64) {
    let kind = row_type(s, geo, ix).unwrap_or_default();
    let (x, y) = (num(row_cell(s, "Geometry", Some(geo), ix, "X")), num(row_cell(s, "Geometry", Some(geo), ix, "Y")));
    if kind.starts_with("Rel") { (x * w, (1.0 - y) * h) } else { (x * 2.54, h - y * 2.54) }
}

/// A number of a named row's cell.
fn named(s: &Shape, section: &str, row: &str, name: &str) -> f64 {
    num(cell_at(&s.sheet, &CellAddr::in_row(section, None, RowKey::name(row), name)))
}

#[track_caller]
fn near((x, y): (f64, f64), (ex, ey): (f64, f64), what: &str) {
    assert!((x - ex).abs() < 1e-3 && (y - ey).abs() < 1e-3, "{what}: ({x}, {y}) is not ({ex}, {ey})");
}

/// The corners of the rounded rectangle `s` in a frame `w` by `h` cm are `r` cm wide and high.
#[track_caller]
fn corners(s: &Shape, (w, h): (f64, f64), (rx, ry): (f64, f64)) {
    let at = |ix| end(s, 0, ix, (w, h));
    near(at(1), (rx, 0.0), "the start on the upper side");
    near(at(2), (w - rx, 0.0), "the upper line's end");
    near(at(3), (w, ry), "the upper right corner's end");
    near(at(4), (w, h - ry), "the right side's end");
    near(at(6), (rx, h), "the lower line's end");
    near(at(8), (0.0, ry), "the left side's end");
}

#[test]
fn odg_shapes_a_rounded_rectangle_keeps_round_corners_in_every_frame() {
    // A corner is a sixth of the shorter side wide and high, whether the frame is wide, tall or square.
    for (w, h) in [(16.0, 4.0), (4.0, 16.0), (4.0, 4.0), (12.0, 4.0), (4.0, 12.0)] {
        for stated in ["", BOTH] {
            let s = read(w, h, &format!(r#"draw:type="round-rectangle" {stated} {ROUNDED}"#));
            let r = f64::min(w, h) / 6.0;
            corners(&s, (w, h), (r, r));
        }
        let s = read(w, h, &format!(r#"draw:type="non-primitive" {BOTH} {ROUNDED}"#));
        let r = f64::min(w, h) / 6.0;
        corners(&s, (w, h), (r, r));
    }
}

#[test]
fn odg_shapes_the_curve_of_a_stretched_corner_has_its_control_point_in_the_corner() {
    let s = read(16.0, 4.0, &format!(r#"draw:type="round-rectangle" {ROUNDED}"#));
    let at = |name: &str| num(row_cell(&s, "Geometry", Some(0), 3, name));
    // Row 2 is the upper line, which ends where the corner begins, a sixth of the height before the right side.
    near(end(&s, 0, 2, (16.0, 4.0)), (16.0 - 2.0 / 3.0, 0.0), "the upper line's end");
    // Row 3 is the upper right corner's curve: its control point is the frame's upper right corner.
    near((at("A") * 16.0, (1.0 - at("B")) * 4.0), (16.0, 0.0), "the control point");
}

#[test]
fn odg_shapes_x_alone_y_alone_and_neither_stretch_point() {
    let x = r#"draw:path-stretchpoint-x="10800""#;
    let y = r#"draw:path-stretchpoint-y="10800""#;
    // (stated, frame, corner width, corner height)
    let cases = [
        (x, (12.0, 4.0), (2.0 / 3.0, 2.0 / 3.0)),
        (x, (4.0, 12.0), (2.0 / 3.0, 2.0)),
        (y, (12.0, 4.0), (2.0, 2.0 / 3.0)),
        (y, (4.0, 12.0), (2.0 / 3.0, 2.0 / 3.0)),
        ("", (16.0, 4.0), (8.0 / 3.0, 2.0 / 3.0)),
    ];
    for (stated, (w, h), corner) in cases {
        let s = read(w, h, &format!(r#"draw:type="non-primitive" {stated} {ROUNDED}"#));
        corners(&s, (w, h), corner);
    }
}

#[test]
fn odg_shapes_a_number_equal_to_the_view_box_stands_at_the_far_side() {
    // X of 250, 1000 (the box's width), 1000.0, right, width, right-200, width-200, then the constant 1000 and $0 of an equation.
    let geometry = r#"svg:viewBox="0 0 1000 1000" draw:path-stretchpoint-x="500" draw:path-stretchpoint-y="500" draw:modifiers="1000" draw:enhanced-path="M 0 0 L 250 0 1000 0 1000.0 0 ?a 0 ?b 0 ?c 0 ?d 0 ?e 0 ?f 0"><draw:equation draw:name="a" draw:formula="right"/><draw:equation draw:name="b" draw:formula="width"/><draw:equation draw:name="c" draw:formula="right-200"/><draw:equation draw:name="d" draw:formula="width-200"/><draw:equation draw:name="e" draw:formula="1000"/><draw:equation draw:name="f" draw:formula="$0"/>"#;
    let cases = [
        ((12.0, 4.0), [1.0, 12.0, 4.0, 12.0, 4.0, 11.2, 3.2, 4.0, 4.0]),
        ((4.0, 12.0), [1.0, 4.0, 4.0, 4.0, 4.0, 3.2, 3.2, 4.0, 4.0]),
        ((4.0, 4.0), [1.0, 4.0, 4.0, 4.0, 4.0, 3.2, 3.2, 4.0, 4.0]),
    ];
    for ((w, h), expected) in cases {
        let s = read(w, h, geometry);
        for (i, x) in expected.into_iter().enumerate() {
            near(end(&s, 0, 2 + u32::try_from(i).unwrap(), (w, h)), (x, 0.0), &format!("{w} by {h}, point {i}"));
        }
    }
    // A y of 250, 1000 and bottom-200 in the tall frame.
    let s = read(
        4.0,
        12.0,
        r#"svg:viewBox="0 0 1000 1000" draw:path-stretchpoint-x="500" draw:path-stretchpoint-y="500" draw:enhanced-path="M 0 0 L 0 250 0 1000 0 ?c"><draw:equation draw:name="c" draw:formula="bottom-200"/>"#,
    );
    for (ix, y) in [(2, 1.0), (3, 12.0), (4, 11.2)] {
        near(end(&s, 0, ix, (4.0, 12.0)), (0.0, y), "a y");
    }
}

#[test]
fn odg_shapes_a_view_box_that_does_not_start_at_0_or_is_not_square() {
    let both = r#"draw:path-stretchpoint-x="500" draw:path-stretchpoint-y="500""#;
    // With the box 200 100 1000 1000 in 12 by 4 cm: right stands at 13.6 cm, 1000 at 11.2 cm, 1200 (L + VW) stays a number.
    let s = read(
        12.0,
        4.0,
        &format!(
            r#"svg:viewBox="200 100 1000 1000" {both} draw:enhanced-path="M 200 100 L ?a ?b 1000 100 1200 100"><draw:equation draw:name="a" draw:formula="right"/><draw:equation draw:name="b" draw:formula="bottom"/>"#
        ),
    );
    near(end(&s, 0, 2, (12.0, 4.0)), (13.6, 4.0), "right and bottom");
    near(end(&s, 0, 3, (12.0, 4.0)), (11.2, 0.0), "a number equal to the width");
    near(end(&s, 0, 4, (12.0, 4.0)), (4.0, 0.0), "left + width");
    // A box of 2000 by 1000: the form of the box plays no part.
    let flat = |w, h| read(w, h, &format!(r#"svg:viewBox="0 0 2000 1000" {both} draw:enhanced-path="M 0 0 L 500 0 2000 0""#));
    near(end(&flat(4.0, 4.0), 0, 2, (4.0, 4.0)), (1.0, 0.0), "a frame of 4 by 4");
    near(end(&flat(8.0, 4.0), 0, 2, (8.0, 4.0)), (1.0, 0.0), "a frame of 8 by 4");
    near(end(&flat(8.0, 4.0), 0, 3, (8.0, 4.0)), (8.0, 0.0), "its width");
}

#[test]
fn odg_shapes_the_ways_a_stretch_point_is_stated() {
    // A whole number states it, with blanks before it or none and no other writing; -2147483648 switches it off.
    let at = |value: &str| {
        let s = read(12.0, 4.0, &format!(r#"svg:viewBox="0 0 1000 1000" draw:path-stretchpoint-x="{value}" draw:enhanced-path="M 0 0 L 250 0""#));
        end(&s, 0, 2, (12.0, 4.0)).0
    };
    for value in ["0", "-5", " 500", "&#9;500", "21600", "", "  ", "0500", "-0", "99999999999", "500"] {
        assert!((at(value) - 1.0).abs() < 1e-3, "{value:?} states it: {}", at(value));
    }
    for value in ["500 ", "500.0", "500.5", "+500", "5e2", "500cm", "0x1", "x", "-", "-2147483648"] {
        assert!((at(value) - 3.0).abs() < 1e-3, "{value:?} states nothing: {}", at(value));
    }
}

#[test]
fn odg_shapes_the_types_that_stretch_with_no_attribute() {
    for ty in [
        "round-rectangle",
        "octagon",
        "cross",
        "cube",
        "quad-bevel",
        "vertical-scroll",
        "horizontal-scroll",
        "flowchart-alternate-process",
        "mso-spt21",
        "mso-spt189",
        "mso-spt200",
    ] {
        for (w, h) in [(16.0, 4.0), (4.0, 16.0)] {
            let s = read(w, h, &format!(r#"draw:type="{ty}" {ROUNDED}"#));
            let r = f64::min(w, h) / 6.0;
            corners(&s, (w, h), (r, r));
        }
    }
    for ty in ["bracket-pair", "brace-pair"] {
        corners(&read(16.0, 4.0, &format!(r#"draw:type="{ty}" {ROUNDED}"#)), (16.0, 4.0), (2.0 / 3.0, 2.0 / 3.0));
        corners(&read(4.0, 16.0, &format!(r#"draw:type="{ty}" {ROUNDED}"#)), (4.0, 16.0), (2.0 / 3.0, 8.0 / 3.0));
    }
    // No other type, and the name in another case, stretches nothing.
    for ty in ["non-primitive", "Round-Rectangle", "mso-spt22"] {
        corners(&read(16.0, 4.0, &format!(r#"draw:type="{ty}" {ROUNDED}"#)), (16.0, 4.0), (8.0 / 3.0, 2.0 / 3.0));
    }
    // An attribute takes the place of the type's for its own way alone.
    let off = r#"draw:path-stretchpoint-x="-2147483648""#;
    corners(&read(16.0, 4.0, &format!(r#"draw:type="round-rectangle" {off} {ROUNDED}"#)), (16.0, 4.0), (8.0 / 3.0, 2.0 / 3.0));
    corners(&read(4.0, 16.0, &format!(r#"draw:type="round-rectangle" {off} {ROUNDED}"#)), (4.0, 16.0), (2.0 / 3.0, 2.0 / 3.0));
}

#[test]
fn odg_shapes_xstretch_and_ystretch_in_an_equation() {
    let geometry = |ty: &str| {
        format!(
            r#"svg:viewBox="0 0 1000 1000" draw:type="{ty}" draw:enhanced-path="M 0 0 L ?e 0 ?f 0"><draw:equation draw:name="e" draw:formula="if(xstretch,250,750)"/><draw:equation draw:name="f" draw:formula="ystretch"/>"#
        )
    };
    // Not a type of the list: -2147483648, which is not above 0.
    let s = read(12.0, 4.0, &geometry("non-primitive"));
    near(end(&s, 0, 2, (12.0, 4.0)), (9.0, 0.0), "750 of 1000");
    assert!((named(&s, "User", "ODFEq1", "Value") + 2_147_483_648.0).abs() < 1e-3);
    let s = read(12.0, 4.0, &geometry("octagon"));
    near(end(&s, 0, 2, (12.0, 4.0)), (1.0, 0.0), "250 of the stretched 1000");
    assert!((named(&s, "User", "ODFEq1", "Value") - 10800.0).abs() < 1e-3);
}

#[test]
fn odg_shapes_the_half_axes_of_u_and_of_a_box_move_and_those_of_g_do_not() {
    let both = r#"svg:viewBox="0 0 1000 1000" draw:path-stretchpoint-x="500" draw:path-stretchpoint-y="500""#;
    // U: the half-axis 1000 is the box's width, so the whole frame's width of 12 cm, about the centre at 2 cm.
    let s = read(12.0, 4.0, &format!(r#"{both} draw:enhanced-path="U 500 500 1000 1000 0 360 N""#));
    assert_eq!(row_type(&s, 0, 1).as_deref(), Some("Ellipse"));
    let at = |name: &str| num(row_cell(&s, "Geometry", Some(0), 1, name)) * 2.54;
    near((at("A"), at("X")), (14.0, 2.0), "the right point and the centre");
    near((at("C"), at("D")), (2.0, 6.0), "the top point, 2 cm above the frame");
    // B: the box 0 0 1000 1000 is the whole frame, and the ray to (1000, 500) starts at the middle of its right side.
    let s = read(12.0, 4.0, &format!(r#"{both} draw:enhanced-path="B 0 0 1000 1000 1000 500 500 1000 N""#));
    near(end(&s, 0, 1, (12.0, 4.0)), (12.0, 2.0), "the start");
    assert!((num(row_cell(&s, "Geometry", Some(0), 2, "D")) - 3.0).abs() < 1e-6, "half-axes 6 and 2 cm");
    // G: the half-axes stay as written, 4 and 2 cm; from the pen (2, 2) down to the left.
    let s = read(12.0, 4.0, &format!(r#"{both} draw:enhanced-path="M 500 500 G 1000 500 0 90 N""#));
    near(end(&s, 0, 2, (12.0, 4.0)), (-2.0, 4.0), "the end");
    assert!((num(row_cell(&s, "Geometry", Some(0), 2, "D")) - 2.0).abs() < 1e-6);
    assert_eq!(rows(&s, 0), 2);
}

#[test]
fn odg_shapes_the_text_area_and_the_glue_points_follow_the_stretch() {
    // V231.
    let both = r#"svg:viewBox="0 0 1000 1000" draw:path-stretchpoint-x="500" draw:path-stretchpoint-y="500""#;
    let s = read(
        12.0,
        4.0,
        &format!(
            r#"{both} draw:text-areas="200 200 800 800" draw:glue-points="1000 500 500 1000" draw:enhanced-path="M 0 0 L 1000 0 1000 1000 Z N""#
        ),
    );
    let c = |name: &str| num(s.sheet.cell(name)) * 2.54;
    near((c("TxtPinX") - c("TxtWidth") / 2.0, c("TxtPinX") + c("TxtWidth") / 2.0), (0.8, 3.2), "the words across");
    near((4.0 - c("TxtPinY") - c("TxtHeight") / 2.0, 4.0 - c("TxtPinY") + c("TxtHeight") / 2.0), (0.8, 3.2), "the words down");
    let glue = |ix: u32| (num(row_cell(&s, "Connection", None, ix, "X")) * 2.54, num(row_cell(&s, "Connection", None, ix, "Y")) * 2.54);
    near(glue(4), (12.0, 2.0), "the middle of the right side");
    near(glue(5), (2.0, 0.0), "on the lower side");
    let s = read(12.0, 4.0, &format!(r#"{both} draw:text-areas="0 0 1000 1000" draw:enhanced-path="M 0 0 L 1000 0 1000 1000 Z N""#));
    near((num(s.sheet.cell("TxtWidth")) * 2.54, num(s.sheet.cell("TxtPinX")) * 2.54), (12.0, 6.0), "the whole frame");
}

#[test]
fn odg_shapes_a_handle_stands_where_the_stretch_puts_it_and_drives_the_modifier() {
    let s = read(
        12.0,
        4.0,
        r#"svg:viewBox="0 0 1000 1000" draw:path-stretchpoint-x="500" draw:path-stretchpoint-y="500" draw:modifiers="250" draw:enhanced-path="M $0 0 L 1000 0 1000 1000 0 1000 Z N"><draw:handle draw:handle-position="$0 0"/>"#,
    );
    near((named(&s, "Control", "Row_1", "X") * 2.54, named(&s, "Control", "Row_1", "Y") * 2.54), (1.0, 4.0), "the handle");
    assert!((named(&s, "User", "ODFMod0", "Value") - 250.0).abs() < 1e-6);
    let modifier = cell_at(&s.sheet, &CellAddr::in_row("User", None, RowKey::name("ODFMod0"), "Value"));
    assert!(formula(modifier).is_some_and(|f| f.contains("User.ODFViewWidth")), "{:?}", formula(modifier));
    assert!((named(&s, "User", "ODFViewWidth", "Value") - 3000.0).abs() < 1e-6);
}

#[test]
fn odg_shapes_rectangle_and_ooxml_rect_are_the_frames_box_whatever_the_path_says() {
    let triangle = r#"svg:viewBox="0 0 1000 1000" draw:enhanced-path="M 0 0 L 1000 0 1000 1000 Z N""#;
    for ty in ["rectangle", "ooxml-rect"] {
        let s = read(8.0, 4.0, &format!(r#"draw:type="{ty}" {triangle}"#));
        let ends: Vec<(f64, f64)> = (1..=u32::try_from(rows(&s, 0)).unwrap()).map(|ix| end(&s, 0, ix, (8.0, 4.0))).collect();
        for corner in [(0.0, 0.0), (8.0, 0.0), (8.0, 4.0), (0.0, 4.0)] {
            assert!(ends.iter().any(|(x, y)| (x - corner.0).abs() < 1e-3 && (y - corner.1).abs() < 1e-3), "{ty}: {corner:?} in {ends:?}");
        }
    }
    // The name in another case is no rectangle.
    let s = read(8.0, 4.0, &format!(r#"draw:type="Rectangle" {triangle}"#));
    assert_eq!(rows(&s, 0), 4);
}

#[test]
fn odg_shapes_a_shape_no_part_of_the_rule_touches_has_no_row_for_it() {
    for geometry in [ROUNDED.to_owned(), format!(r#"draw:type="non-primitive" {ROUNDED}"#)] {
        let s = read(16.0, 4.0, &geometry);
        let row = cell_at(&s.sheet, &CellAddr::in_row("User", None, RowKey::name("ODFViewWidth"), "Value"));
        assert!(row.is_none(), "{row:?}");
        assert_eq!(formula(row_cell(&s, "Geometry", Some(0), 1, "X")), Some("Width*0.166666667"));
    }
}

#[test]
fn odg_shapes_a_number_within_a_millionth_of_the_frame_width_is_the_far_corner() {
    for (w, stretch, width) in [(3.0, "1500", "3000"), (4.0, "2000", "4000"), (6.1, "3050", "6100"), (7.3, "3650", "7300"), (5.0, "2500", "5000")] {
        let geometry =
            format!(r#"svg:viewBox="0 0 0 0" draw:type="ooxml-can" draw:path-stretchpoint-x="{stretch}" draw:enhanced-path="M 0 0 L {width} 0""#);
        let s = read(w, 1.0, &geometry);
        near(end(&s, 0, 2, (w, 1.0)), (w, 0.0), &format!("a frame {w} cm wide"));
    }
}
