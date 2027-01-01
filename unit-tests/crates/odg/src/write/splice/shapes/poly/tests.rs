use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Value};

use super::super::super::shapes::poly::*;

const OPEN: [(&str, f64); 1] = [("NoFill", 1.0)];

/// A composite of two cubics as the Freeform tool writes it: a hump above the chord and a dip below it, whose control points reach past the curve's peak and trough.
const WAVE: &str = "NURBS(2,3,0,0,0.2,1,0,1,0.35,1,0,1,0.5,0.5,0,1,0.65,0,1,1,0.8,0,1,1)";

fn number(sheet: &mut Sheet, name: &str, v: f64) {
    sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_number(v).unwrap()));
}

fn row(kind: &str, ix: u32, x: f64, y: f64) -> Row {
    let mut r = Row { row_type: Some(Arc::from(kind)), ix: Some(ix), ..Row::default() };
    r.cells.insert(CellName::new("X"), Cell::constant(Value::from_number(x).unwrap()));
    r.cells.insert(CellName::new("Y"), Cell::constant(Value::from_number(y).unwrap()));
    r
}

/// A segment from (3.25, 3) to (4.75, 3) whose pin is the middle of its ends, with `rows` (in its own frame) as its one `Geometry` section.
fn segment(rows: Vec<Row>, cells: &[(&str, f64)]) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, v) in [("BeginX", 3.25), ("BeginY", 3.0), ("EndX", 4.75), ("EndY", 3.0), ("PinX", 4.0), ("PinY", 3.0), ("Width", 1.5), ("Height", 0.0)]
    {
        number(&mut sheet, name, v);
    }
    number(&mut sheet, "LocPinX", 0.75);
    number(&mut sheet, "LocPinY", 0.0);
    let mut section = Section::new("Geometry", Some(0));
    for (name, v) in cells {
        section.cells.insert(CellName::new(name), Cell::constant(Value::from_number(*v).unwrap()));
    }
    section.rows = rows.into_iter().map(Arc::new).collect();
    sheet.sections.push(Arc::new(section));
    sheet
}

fn zigzag() -> Vec<Row> {
    vec![
        row("MoveTo", 1, 0.0, 0.0),
        row("LineTo", 2, 0.3, 0.1),
        row("LineTo", 3, 0.6, -0.1),
        row("LineTo", 4, 0.9, 0.1),
        row("LineTo", 5, 1.2, -0.1),
        row("LineTo", 6, 1.5, 0.0),
    ]
}

/// The zigzag of a Comm-link is a polyline of six points from the corner of its box, on a page 8.5 inches high.
#[test]
fn the_zigzag_is_a_polyline_in_hundredths_of_a_millimetre_from_the_corner_of_its_box() {
    let sheet = segment(zigzag(), &OPEN);
    let mut steps = 0;
    let segs = segs_of(&sheet, &Affine::IDENTITY, &mut steps).unwrap();
    assert_eq!(steps, 6, "a step for each row");
    let placed = placed(&segs, false, 8.5).unwrap();
    assert_eq!(placed.data, "0,254 762,0 1524,508 2286,0 3048,508 3810,254");
    assert_eq!(placed.view_box, "0 0 3810 508");
    assert_eq!((placed.left, placed.top, placed.width, placed.height), (8255, 13716, 3810, 508));
    assert!(!placed.path);
    let frame = placed.frame();
    assert!(
        frame.iter().zip([("x", 3.25), ("y", 5.4), ("width", 1.5), ("height", 0.2)]).all(|(a, b)| a.0 == b.0 && (a.1 - b.1).abs() < 1e-9),
        "{frame:?}"
    );
}

/// A pin that is not the middle, and a turn, are the shape's own: the points go through the map of its frame cells.
#[test]
fn the_points_follow_the_pin_the_turn_and_the_groups_around() {
    // Turned a quarter turn about its pin: the line runs up the page from (4, 2.25) to (4, 3.75).
    let sheet = segment(zigzag(), &[("NoFill", 1.0)]);
    let mut turned = sheet.clone();
    number(&mut turned, "Angle", std::f64::consts::FRAC_PI_2);
    let segs = segs_of(&turned, &Affine::IDENTITY, &mut 0).unwrap();
    let first = match segs.first() {
        Some(Seg::Move(p)) => *p,
        other => panic!("{other:?}"),
    };
    assert!((first.0 - 4.0).abs() < 1e-9 && (first.1 - 2.25).abs() < 1e-9, "{first:?}");
    // A group around it that shifts the page by (1, 2) moves every point by that.
    let outer = Affine { e: 1.0, f: 2.0, ..Affine::IDENTITY };
    let shifted = segs_of(&sheet, &outer, &mut 0).unwrap();
    let plain = segs_of(&sheet, &Affine::IDENTITY, &mut 0).unwrap();
    for (a, b) in shifted.iter().zip(plain.iter()) {
        match (a, b) {
            (Seg::Line(p) | Seg::Move(p), Seg::Line(q) | Seg::Move(q)) => {
                assert!((p.0 - q.0 - 1.0).abs() < 1e-9 && (p.1 - q.1 - 2.0).abs() < 1e-9)
            }
            other => panic!("{other:?}"),
        }
    }
}

/// What is not a stroked outline of lines and cubics is not written as one: more than one section, a row that is no line, a section that fills, or has no line, is not shown or has a
/// cell of its own, a row that holds no number, one row, and a section that is not the first.
#[test]
fn a_geometry_the_writer_does_not_say_is_none() {
    let ok = |sheet: &Sheet| segs_of(sheet, &Affine::IDENTITY, &mut 0).is_some();
    assert!(ok(&segment(zigzag(), &OPEN)));
    assert!(!ok(&segment(zigzag(), &[])), "no NoFill: the section fills");
    assert!(!ok(&segment(zigzag(), &[("NoFill", 0.0)])), "NoFill 0");
    assert!(!ok(&segment(zigzag(), &[("NoFill", 1.0), ("NoLine", 1.0)])), "no line");
    assert!(!ok(&segment(zigzag(), &[("NoFill", 1.0), ("NoShow", 1.0)])), "not shown");
    assert!(!ok(&segment(zigzag(), &[("NoFill", 1.0), ("Extra", 1.0)])), "a cell of its own");
    assert!(ok(&segment(zigzag(), &[("NoFill", 1.0), ("NoSnap", 1.0), ("NoQuickDrag", 0.0)])), "the flags that draw nothing differently");
    let mut gone = zigzag();
    gone[2].del = true;
    assert!(ok(&segment(gone, &OPEN)), "a deleted row is left out");
    let mut arc = zigzag();
    arc[3].row_type = Some(Arc::from("ArcTo"));
    assert!(!ok(&segment(arc, &OPEN)), "an arc");
    let mut line_first = zigzag();
    line_first[0].row_type = Some(Arc::from("LineTo"));
    assert!(!ok(&segment(line_first, &OPEN)), "a line first");
    assert!(!ok(&segment(vec![row("MoveTo", 1, 0.0, 0.0)], &OPEN)), "one row");
    let mut empty = zigzag();
    empty[1].cells = Default::default();
    assert!(!ok(&segment(empty, &OPEN)), "a row that holds no number");
    let mut second = segment(zigzag(), &OPEN);
    let mut other = Section::new("Geometry", Some(1));
    other.cells.insert(CellName::new("NoFill"), Cell::constant(Value::from_number(1.0).unwrap()));
    second.sections.push(Arc::new(other));
    assert!(!ok(&second), "two sections");
    let mut ix = segment(zigzag(), &OPEN);
    let mut moved = (*ix.sections[0]).clone();
    moved.ix = Some(1);
    ix.sections = vec![Arc::new(moved)];
    assert!(!ok(&ix), "a section that is not the first");
}

/// The dashes of a figure's own line are no outline here: a glued one has the one line they lie on as its path. The two lines along a connector's route are one, in the section after the route.
#[test]
fn a_second_move_is_only_that_of_a_pair_of_lines_along_a_route() {
    let two = || vec![row("MoveTo", 1, 0.0, 0.1), row("LineTo", 2, 0.6, 0.1), row("MoveTo", 3, 0.9, -0.1), row("LineTo", 4, 1.5, -0.1)];
    let dashes = segment(two(), &OPEN);
    assert_eq!(segs_of(&dashes, &Affine::IDENTITY, &mut 0), None);
    let mut pair = segment(two(), &OPEN);
    let mut outline = (*pair.sections[0]).clone();
    outline.ix = Some(connector_block::OUTLINE_IX);
    let mut user = Section::new("User", None);
    user.rows = [Arc::new(Row { name: Some(Arc::from(connector_block::KIND_ROW)), ..Row::default() })].into_iter().collect();
    pair.sections = vec![Arc::new(Section::new("Geometry", Some(0))), Arc::new(outline), Arc::new(user)];
    let segs = segs_of(&pair, &Affine::IDENTITY, &mut 0).expect("a pair of lines");
    assert_eq!(segs.iter().filter(|seg| matches!(seg, Seg::Move(_))).count(), 2);
}

/// A segment 1.5 by 1 about the pin (4, 3) whose one section is a move to (0, `from`) and a `NURBSTo` row to (1.5, `to`) with the constructor `e` (its control points shares of the box),
/// the first knot 0 and the last but one `a`, and the weight `weight` at both ends.
fn spline_segment(from: f64, to: f64, a: f64, weight: f64, e: &str) -> Sheet {
    let mut curve = row("NURBSTo", 2, 1.5, to);
    for (name, v) in [("A", a), ("B", weight), ("C", 0.0), ("D", weight)] {
        curve.cells.insert(CellName::new(name), Cell::constant(Value::from_number(v).unwrap()));
    }
    curve.cells.insert(CellName::new("E"), Cell::constant(Value::from_text(e)).with_unit("NURBS"));
    let mut sheet = segment(vec![row("MoveTo", 1, 0.0, from), curve], &OPEN);
    number(&mut sheet, "Height", 1.0);
    number(&mut sheet, "LocPinY", 0.5);
    sheet
}

/// The points of the curves of `segs`, forty on each.
fn sampled(segs: &[Seg]) -> Vec<(f64, f64)> {
    let mut pen = (0.0, 0.0);
    let mut out = Vec::new();
    for seg in segs {
        match *seg {
            Seg::Move(p) | Seg::Line(p) => {
                pen = p;
                out.push(p);
            }
            Seg::Curve(c1, c2, p) => {
                out.extend((1..=40).map(|k| cubic_at(pen, c1, c2, p, f64::from(k) / 40.0)));
                pen = p;
            }
        }
    }
    out
}

/// The box of the control points of `segs` is the box of the curve they draw.
fn assert_box_is_the_curves(segs: &[Seg]) {
    let [x0, y0, x1, y1] = segs
        .iter()
        .flat_map(|seg| match *seg {
            Seg::Move(p) | Seg::Line(p) => vec![p],
            Seg::Curve(a, b, p) => vec![a, b, p],
        })
        .fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)]);
    let points = sampled(segs);
    let curve = points.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)]);
    for (of_controls, of_curve) in [x0, y0, x1, y1].into_iter().zip(curve) {
        assert!((of_controls - of_curve).abs() < 1e-3, "{:?} for {curve:?}", [x0, y0, x1, y1]);
    }
}

/// **A Freeform's row is written as the cubics it is, cut where they turn on the page**: each of the two here turns once in y, so four curves are made of them,
/// and the box of their control points is the box of the curve.
#[test]
fn a_composite_of_cubics_is_written_as_its_cubics_cut_where_they_turn_on_the_page() {
    let sheet = spline_segment(0.5, 0.5, 1.0, 1.0, WAVE);
    let mut steps = 0;
    let segs = segs_of(&sheet, &Affine::IDENTITY, &mut steps).unwrap();
    assert!(steps >= 7, "the rows and the control points are counted: {steps}");
    assert!(matches!(segs.first(), Some(Seg::Move(p)) if (p.0 - 3.25).abs() < 1e-9 && (p.1 - 3.0).abs() < 1e-9), "{segs:?}");
    assert_eq!(segs.len(), 5, "two cubics, each cut at its turn: {segs:?}");
    assert!(segs.iter().skip(1).all(|s| matches!(s, Seg::Curve(..))), "{segs:?}");
    assert!(matches!(segs.last(), Some(Seg::Curve(_, _, p)) if (p.0 - 4.75).abs() < 1e-9 && (p.1 - 3.0).abs() < 1e-9), "{segs:?}");
    assert_box_is_the_curves(&segs);
    // The same curve: every point of the pieces is on one of the row's two cubics, in page coordinates.
    let cubics = [[(3.25, 3.0), (3.55, 3.5), (3.775, 3.5), (4.0, 3.0)], [(4.0, 3.0), (4.225, 2.5), (4.45, 2.5), (4.75, 3.0)]];
    let original: Vec<(f64, f64)> = cubics.iter().flat_map(|c| (0..=2000).map(|k| cubic_at(c[0], c[1], c[2], c[3], f64::from(k) / 2000.0))).collect();
    for p in sampled(&segs) {
        let off = original.iter().map(|q| (p.0 - q.0).hypot(p.1 - q.1)).fold(f64::INFINITY, f64::min);
        assert!(off < 1e-3, "{p:?} is {off} off the curve");
    }
}

/// A cubic that goes one way in x and in y but whose control point reaches past its end is cut until its control points are in its box.
#[test]
fn a_cubic_whose_control_point_passes_its_end_is_cut_until_its_box_is_the_curves() {
    let sheet = spline_segment(0.0, 0.5, 0.0, 1.0, "NURBS(1,3,0,0,0.333333333333,0.55,0,1,0.666666666667,0.25,0,1)");
    let segs = segs_of(&sheet, &Affine::IDENTITY, &mut 0).unwrap();
    assert!(segs.len() > 2, "cut: {segs:?}");
    assert_box_is_the_curves(&segs);
}

/// A spline that is not a composite of cubics of one weight is not written so: a rational one, and one of degree 2.
#[test]
fn a_rational_spline_and_a_quadratic_one_are_not_written_as_cubics() {
    let rational = spline_segment(0.5, 0.5, 1.0, 1.0, "NURBS(2,3,0,0,0.2,1,0,1,0.35,1,0,1,0.5,0.5,0,2,0.65,0,1,1,0.8,0,1,1)");
    assert_eq!(segs_of(&rational, &Affine::IDENTITY, &mut 0), None);
    let end_weight = spline_segment(0.5, 0.5, 1.0, 2.0, WAVE);
    assert_eq!(segs_of(&end_weight, &Affine::IDENTITY, &mut 0), None);
    let quadratic = spline_segment(0.5, 0.5, 1.0, 1.0, "NURBS(1,2,0,0,0.5,1,0,1)");
    assert_eq!(segs_of(&quadratic, &Affine::IDENTITY, &mut 0), None);
}

/// An outline with no width or no height has no view box, and one point is no outline.
#[test]
fn a_box_of_no_size_is_none() {
    let level = [Seg::Move((1.0, 1.0)), Seg::Line((2.0, 1.0)), Seg::Line((3.0, 1.0))];
    assert_eq!(placed(&level, false, 8.0), None, "every point on one level");
    let plumb = [Seg::Move((1.0, 1.0)), Seg::Line((1.0, 2.0))];
    assert_eq!(placed(&plumb, false, 8.0), None, "every point in one column");
    assert_eq!(placed(&[Seg::Move((1.0, 1.0))], false, 8.0), None, "one point");
    assert_eq!(placed(&[], false, 8.0), None);
    assert_eq!(placed(&[Seg::Line((1.0, 1.0)), Seg::Line((2.0, 2.0))], false, 8.0), None, "not begun with a move");
    assert_eq!(placed(&[Seg::Move((1.0, 1.0)), Seg::Move((2.0, 2.0))], false, 8.0), None, "a second move");
    let two = [Seg::Move((1.0, 1.0)), Seg::Line((2.0, 1.0)), Seg::Move((1.0, 2.0)), Seg::Line((2.0, 2.0))];
    let pair = placed(&two, false, 8.0).expect("a pair of lines");
    assert_eq!((pair.path, pair.runs, pair.data.as_str()), (true, 2, "M 0 2540 L 2540 2540 M 0 0 L 2540 0"));
    assert_eq!(placed(&[&two[..], &[Seg::Move((3.0, 3.0))]].concat(), false, 8.0), None, "a move at the end");
    assert_eq!(placed(&[Seg::Move((f64::NAN, 1.0)), Seg::Line((2.0, 2.0))], false, 8.0), None, "not a number");
    assert_eq!(placed(&[Seg::Move((1.0, 1.0)), Seg::Line((1e300, 2.0))], false, 8.0), None, "past what a path can hold");
}

/// A route with a curve is a path of absolute commands from the corner of the box of what it draws.
#[test]
fn a_curve_makes_a_path() {
    let route = [Seg::Move((1.0, 1.0)), Seg::Curve((1.5, 2.0), (2.5, 0.0), (3.0, 1.0)), Seg::Line((4.0, 1.0))];
    let placed = placed(&route, false, 4.0).unwrap();
    assert!(placed.path);
    // The page is 4 inches high. The control points reach from y 0 to y 2 up the page, the curve itself from 0.71 to 1.29 inches, which is 6886.77 to 8353.23 hundredths down from its top.
    assert_eq!(placed.view_box, "0 0 7620 1468", "x from 1 to 4 inches, and the whole numbers round the curve");
    assert_eq!(placed.data, "M 0 734 C 1270 -1806 3810 3274 5080 734 L 7620 734", "{placed:?}");
}

/// **The box of a curve is that of its extremes, not of its control points**: another program puts the box of the path itself at the frame's corner, so a view box wider than the path would
/// move the shape.
#[test]
fn the_box_of_a_curve_is_that_of_its_extremes_and_not_of_its_control_points() {
    // From (1, 1) to (3, 1) with both control points 2 inches up: the curve rises to 1 + 3/4 of 2 = 2.5 inches.
    let route = [Seg::Move((1.0, 1.0)), Seg::Curve((1.0, 3.0), (3.0, 3.0), (3.0, 1.0))];
    let placed = placed(&route, false, 4.0).unwrap();
    assert_eq!(placed.view_box, "0 0 5080 3810", "x from 1 to 3 inches, y from 1 to 2.5 inches");
    assert_eq!(placed.data, "M 0 3810 C 0 -1270 5080 -1270 5080 3810", "{placed:?}");
    assert_eq!((placed.left, placed.top), (2540, 3810));
}

/// A row of `kind` with the cells `cells` (each a number).
fn row_with(kind: &str, ix: u32, cells: &[(&str, f64)]) -> Row {
    let mut r = Row { row_type: Some(Arc::from(kind)), ix: Some(ix), ..Row::default() };
    for (name, v) in cells {
        r.cells.insert(CellName::new(name), Cell::constant(Value::from_number(*v).unwrap()));
    }
    r
}

/// A point of a cubic at `t`.
fn cubic_at(p0: (f64, f64), c1: (f64, f64), c2: (f64, f64), p1: (f64, f64), t: f64) -> (f64, f64) {
    let u = 1.0 - t;
    let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
    (a * p0.0 + b * c1.0 + c * c2.0 + d * p1.0, a * p0.1 + b * c1.1 + c * c2.1 + d * p1.1)
}

/// Every point of every curve of `segs` (at nine places each) lies within `tolerance` of the circle about `centre` of radius `radius`, and the box of the control points is the box of
/// those points within `tolerance`: no control point stands outside the curve's own extent.
fn assert_on_circle(segs: &[Seg], centre: (f64, f64), radius: f64, tolerance: f64) {
    let mut at = match segs.first() {
        Some(Seg::Move(p)) => *p,
        other => panic!("a move first: {other:?}"),
    };
    let (mut drawn, mut controls) = ([f64::MAX, f64::MAX, f64::MIN, f64::MIN], [f64::MAX, f64::MAX, f64::MIN, f64::MIN]);
    let grow = |b: &mut [f64; 4], p: (f64, f64)| *b = [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)];
    grow(&mut drawn, at);
    grow(&mut controls, at);
    for seg in segs.iter().skip(1) {
        let Seg::Curve(c1, c2, p) = *seg else { panic!("curves only: {seg:?}") };
        for k in 1..=9 {
            let q = cubic_at(at, c1, c2, p, f64::from(k) / 10.0);
            let off = ((q.0 - centre.0).hypot(q.1 - centre.1) - radius).abs();
            assert!(off < tolerance, "{q:?} is {off} off the circle");
            grow(&mut drawn, q);
        }
        for q in [c1, c2, p] {
            grow(&mut controls, q);
        }
        grow(&mut drawn, p);
        at = p;
    }
    for (a, b) in drawn.iter().zip(controls.iter()) {
        assert!((a - b).abs() < tolerance, "the box of the control points {controls:?} is the curve's own {drawn:?}");
    }
}

/// **An arc of an `EllipticalArcTo` is the curves of the renderer's arc**: a half circle of radius 0.75 over the segment's length, from its begin through its top to its
/// end, is cubics of at most an eighth of a turn that leave the begin and reach the end exactly, lie on the circle, and are cut at its top, where it turns on the page, so that the box of
/// their control points is the half circle's own box.
#[test]
fn an_elliptical_arc_is_the_curves_of_the_arc_cut_where_it_turns_on_the_page() {
    let rows =
        vec![row("MoveTo", 1, 0.0, 0.0), row_with("EllipticalArcTo", 2, &[("X", 1.5), ("Y", 0.0), ("A", 0.75), ("B", 0.75), ("C", 0.0), ("D", 1.0)])];
    let sheet = segment(rows, &OPEN);
    let outline = outline_of(&sheet, &Affine::IDENTITY, &mut 0).unwrap();
    assert!(!outline.filled);
    assert_eq!(outline.segs.len(), 5, "a move and a half turn in four eighths: {:?}", outline.segs);
    assert_eq!(outline.segs.first(), Some(&Seg::Move((3.25, 3.0))));
    assert!(matches!(outline.segs.last(), Some(Seg::Curve(_, _, p)) if *p == (4.75, 3.0)), "the end exactly");
    assert!(matches!(outline.segs.get(2), Some(Seg::Curve(_, _, p)) if (p.0 - 4.0).abs() < 1e-12 && (p.1 - 3.75).abs() < 1e-12), "cut at the top");
    assert_on_circle(&outline.segs, (4.0, 3.0), 0.75, 1e-5);
    // Turned an eighth of a turn about its pin, the arc turns on the page at other places: it is still cut where it does, and the box of the control points is the arc's.
    let mut turned = sheet.clone();
    number(&mut turned, "Angle", std::f64::consts::FRAC_PI_4);
    let outline = outline_of(&turned, &Affine::IDENTITY, &mut 0).unwrap();
    assert_on_circle(&outline.segs, (4.0, 3.0), 0.75, 1e-5);
}

/// **A lone `Ellipse` that fills is a closed area**: a move to its first point, a full turn of curves back to it exactly, and the path closed with `Z`.
#[test]
fn a_lone_ellipse_that_fills_is_a_closed_path() {
    let ellipse = row_with("Ellipse", 1, &[("X", 0.0), ("Y", 0.0), ("A", 0.5), ("B", 0.0), ("C", 0.0), ("D", 0.5)]);
    let sheet = segment(vec![ellipse], &[("NoFill", 0.0)]);
    let outline = outline_of(&sheet, &Affine::IDENTITY, &mut 0).unwrap();
    assert!(outline.filled);
    assert_eq!(outline.segs.len(), 9, "a move and eight eighths of a turn");
    let (Some(Seg::Move(first)), Some(Seg::Curve(_, _, last))) = (outline.segs.first(), outline.segs.last()) else { panic!("{:?}", outline.segs) };
    assert_eq!(first, last, "back to the first point, to the last digit");
    // The ellipse is about the frame's origin, which the pin puts at (3.25, 3) on the page.
    assert_on_circle(&outline.segs, (3.25, 3.0), 0.5, 1e-5);
    let placed = placed(&outline.segs, outline.filled, 8.5).unwrap();
    assert!(placed.path && placed.data.starts_with("M ") && placed.data.ends_with(" Z"), "{}", placed.data);
    assert_eq!((placed.width, placed.height), (2540, 2540), "the circle's box, a diameter of an inch");
}

/// **A lone `Ellipse` that does not fill is a closed path too**: a full turn has no ends, so the path closes with `Z` and no caps show at the seam.
#[test]
fn a_lone_ellipse_that_does_not_fill_is_closed_all_the_same() {
    let ellipse = row_with("Ellipse", 1, &[("X", 0.0), ("Y", 0.0), ("A", 0.5), ("B", 0.0), ("C", 0.0), ("D", 0.5)]);
    let sheet = segment(vec![ellipse], &[("NoFill", 1.0)]);
    let outline = outline_of(&sheet, &Affine::IDENTITY, &mut 0).unwrap();
    let placed = placed(&outline.segs, outline.filled, 8.5).unwrap();
    assert!(placed.path && placed.data.starts_with("M ") && placed.data.ends_with(" Z"), "{}", placed.data);
}

/// **A closed polygon that fills is a path closed with `Z`**, its last point its first; one that fills and is open has no form (DiaCraft fills it as if closed and strokes it open); one that
/// does not fill is the polyline it was, open.
#[test]
fn a_closed_area_that_fills_is_a_closed_path_and_an_open_one_has_no_form() {
    let closed = || vec![row("MoveTo", 1, 0.0, 0.0), row("LineTo", 2, 1.5, 0.0), row("LineTo", 3, 0.75, 0.5), row("LineTo", 4, 0.0, 0.0)];
    let outline = outline_of(&segment(closed(), &[("NoFill", 0.0)]), &Affine::IDENTITY, &mut 0).unwrap();
    assert!(outline.filled);
    let written = placed(&outline.segs, outline.filled, 8.5).unwrap();
    assert!(written.path, "a path, which may be closed");
    assert_eq!(written.data, "M 0 1270 L 3810 1270 L 1905 0 L 0 1270 Z");
    // Within the tolerance of a closed path (1E-5 of an inch) the last point is put on the first.
    let mut near = closed();
    near[3] = row("LineTo", 4, 0.000_001, 0.0);
    let outline = outline_of(&segment(near, &[("NoFill", 0.0)]), &Affine::IDENTITY, &mut 0).unwrap();
    assert_eq!(outline.segs.first().map(|s| ends_of(std::slice::from_ref(s))), outline.segs.last().map(|s| ends_of(std::slice::from_ref(s))));
    let mut open = closed();
    open[3] = row("LineTo", 4, 0.1, 0.0);
    assert_eq!(outline_of(&segment(open, &[("NoFill", 0.0)]), &Affine::IDENTITY, &mut 0), None, "filled and open");
    let outline = outline_of(&segment(closed(), &OPEN), &Affine::IDENTITY, &mut 0).unwrap();
    assert!(!outline.filled);
    assert!(!placed(&outline.segs, outline.filled, 8.5).unwrap().path, "an outline that does not fill is the polyline it was");
}

/// The arcs DiaCraft draws as their chord are written as that chord: an `ArcTo` of no bow, and an `EllipticalArcTo` whose three points are on one line; one of ratio 0 on a frame of no
/// height is the way to its middle point and on to its end.
#[test]
fn an_arc_drawn_as_its_chord_is_written_as_the_chord() {
    let flat = vec![row("MoveTo", 1, 0.0, 0.0), row_with("ArcTo", 2, &[("X", 1.5), ("Y", 0.0), ("A", 0.0)]), row("LineTo", 3, 1.5, 0.2)];
    let outline = outline_of(&segment(flat, &OPEN), &Affine::IDENTITY, &mut 0).unwrap();
    assert_eq!(outline.segs.get(1), Some(&Seg::Line((4.75, 3.0))));
    let on_a_line = vec![
        row("MoveTo", 1, 0.0, 0.0),
        row_with("EllipticalArcTo", 2, &[("X", 1.5), ("Y", 0.0), ("A", 0.75), ("B", 0.0), ("C", 0.0), ("D", 1.0)]),
        row("LineTo", 3, 1.5, 0.2),
    ];
    let outline = outline_of(&segment(on_a_line, &OPEN), &Affine::IDENTITY, &mut 0).unwrap();
    assert_eq!(outline.segs.get(1), Some(&Seg::Line((4.75, 3.0))));
    let ratio_0 =
        vec![row("MoveTo", 1, 0.0, 0.0), row_with("EllipticalArcTo", 2, &[("X", 1.5), ("Y", 0.0), ("A", 0.75), ("B", 0.3), ("C", 0.0), ("D", 0.0)])];
    let outline = outline_of(&segment(ratio_0, &OPEN), &Affine::IDENTITY, &mut 0).unwrap();
    assert_eq!(outline.segs.get(1..), Some(&[Seg::Line((4.0, 3.3)), Seg::Line((4.75, 3.0))][..]));
    // An arc whose arithmetic overflows has no form: the renderer draws its chord and warns.
    let huge = vec![row("MoveTo", 1, 0.0, 0.0), row_with("ArcTo", 2, &[("X", 1.5), ("Y", 0.0), ("A", 1e200)])];
    assert_eq!(outline_of(&segment(huge, &OPEN), &Affine::IDENTITY, &mut 0), None);
}
