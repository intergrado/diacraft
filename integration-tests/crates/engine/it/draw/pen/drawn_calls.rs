//! The two calls that the `C` and `D` of a drawn arc's row hold (
//! with its): what the Arc and Pencil tools write, what a stretch of the shape makes of it, and what an edit of the points writes again. Lengths are
//! inches on a page of the default scale unless a name says millimetres.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::pen::draw_tools::{first_page, kinds, local, near, near_p, num_of, num0, on_page, rows};
use crate::draw::pen::drawn_arcs::{assert_points, drawn_points, pose_of, quarter_stroke, stretched_image};
use crate::draw::pen::vertices::row_formula;
use crate::draw::shapes::edit::{doc, id_of};
use crate::support::native_common::{Dir, opened};
use crate::{blank_session, check_session, run};

const MM: f64 = 1.0 / 25.4;

fn draw(s: &mut Session, tool: &str, points: Json) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": points})))
}

fn mm(p: (f64, f64)) -> [f64; 2] {
    [p.0 * MM, p.1 * MM]
}

/// Takes the end of a drawn line to `x` inches, which stretches its chord.
fn end_x(s: &mut Session, id: u32, x: f64) {
    run(s, "sheet.set_cell", json!({"id": id, "cell": "EndX", "formula": format!("{x} in")}));
}

/// The four numbers of the call that the cell `C` or `D` of row `row` holds: `_ELLIPSE_THETA(c, d, w, h, Width, Height)`, or `_ELLIPSE_ECC` of those six and the row's own `C`.
fn call(d: &Document, id: u32, row: u32, cell: &str) -> [f64; 4] {
    let formula = row_formula(d, id, row, cell).unwrap_or_else(|| panic!("{cell}{row} holds no formula"));
    let (name, tail) = match cell {
        "C" => ("_ELLIPSE_THETA(", ",Width,Height)".to_owned()),
        _ => ("_ELLIPSE_ECC(", format!(",Width,Height,Geometry1.C{row})")),
    };
    let numbers = formula.strip_prefix(name).and_then(|rest| rest.strip_suffix(tail.as_str())).unwrap_or_else(|| panic!("{cell}{row}: {formula}"));
    let numbers: Vec<f64> = numbers.split(',').map(|n| n.parse().unwrap()).collect();
    numbers.try_into().unwrap_or_else(|_| panic!("{cell}{row}: {formula}"))
}

/// Both calls of row `row` hold the numbers `want`: the axis angle, the axis ratio, the width and the height.
fn assert_calls(d: &Document, id: u32, row: u32, want: [f64; 4]) {
    for cell in ["C", "D"] {
        let got = call(d, id, row, cell);
        assert!(got.iter().zip(&want).all(|(a, b)| (a - b).abs() < 1.0e-6), "{cell}{row}: {got:?} for {want:?}");
    }
}

/// The calls of row `row` were written with the values the row and its box have now.
fn assert_written_again(d: &Document, id: u32, row: u32) {
    let cells = &rows(d, id)[usize::try_from(row).unwrap() - 1].1;
    assert_calls(d, id, row, [cells["C"], cells["D"], num_of(d, id, "Width"), num_of(d, id, "Height")]);
}

/// The values of row `row`, by cell.
fn assert_row(d: &Document, id: u32, row: usize, want: &[(&str, f64)]) {
    let cells = &rows(d, id)[row - 1].1;
    for (cell, value) in want {
        assert!(near(cells[*cell], *value), "row {row} {cell}: {} for {value}", cells[*cell]);
    }
}

/// The formulas of the cells `C` and `D` of row 2, `None` for a value.
fn both(d: &Document, id: u32) -> [Option<String>; 2] {
    ["C", "D"].map(|cell| row_formula(d, id, 2, cell))
}

/// The point (`A`, `B`) of row 2, on the page: the middle of the arc.
fn middle(d: &Document, id: u32) -> (f64, f64) {
    let cells = &rows(d, id)[1].1;
    pose_of(d, id).up((cells["A"], cells["B"]))
}

/// Every point of the arc of row 2 lies on the ellipse centred at `centre` with the half-axes `axes`, level on the page, from `from` to `to`.
fn assert_quarter(d: &Document, id: u32, centre: (f64, f64), axes: (f64, f64), from: (f64, f64), to: (f64, f64)) {
    let points = drawn_points(d, id, 2);
    assert!(near_p(points[0], from) && near_p(*points.last().unwrap(), to), "{points:?}");
    for p in points {
        let at = ((p.0 - centre.0) / axes.0).powi(2) + ((p.1 - centre.1) / axes.1).powi(2);
        assert!(near(at, 1.0), "{p:?} is off the ellipse about {centre:?}");
    }
}

#[test]
fn earc_v9_the_quarter_of_a_two_by_one_drag_holds_the_two_calls_and_follows_a_stretch() {
    let mut s = blank_session();
    let id = draw(&mut s, "arc", json!([[1, 5], [3, 6]]));
    let d = doc(&s);
    assert_eq!(kinds(d, id), ["MoveTo", "EllipticalArcTo"]);
    assert!(near(num_of(d, id, "Width"), 2.236_068_0) && near(num_of(d, id, "Height"), 0.370_483_9));
    assert_eq!(["X", "Y", "B"].map(|c| row_formula(d, id, 2, c)), ["Width*1", "Height*0", "Height*1"].map(|f| Some(f.to_owned())));
    assert!(row_formula(d, id, 2, "A").is_some_and(|f| f.starts_with("Width*0.375735931")));
    assert_row(d, id, 2, &[("A", 0.840_171_1), ("B", 0.370_483_9), ("C", -0.463_647_6), ("D", 2.0)]);
    assert_calls(d, id, 2, [-0.463_647_609_0, 2.0, 2.236_067_977_5, 0.370_483_873_1]);
    assert!(near_p(middle(d, id), (1.585_786_4, 5.707_106_8)), "{:?}", middle(d, id));
    assert_quarter(d, id, (3.0, 5.0), (2.0, 1.0), (1.0, 5.0), (3.0, 6.0));
    let (formulas, was, before) = (both(d, id), drawn_points(d, id, 2), pose_of(d, id));
    // Twice as wide on the page, its height on the page left.
    end_x(&mut s, id, 5.0);
    let d = doc(&s);
    assert!(near(num_of(d, id, "Width"), 4.123_105_6));
    assert_row(d, id, 2, &[("A", 1.549_199_1), ("B", 0.370_483_9), ("C", -0.209_058_3), ("D", 3.261_940_0)]);
    assert_eq!(both(d, id), formulas, "a resize writes neither cell");
    let want = stretched_image(&was, &before, &pose_of(d, id), (17.0_f64 / 5.0).sqrt());
    assert_points(&drawn_points(d, id, 2), &want, 1.0e-6, "the stretched image");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn earc_v10_the_quarter_of_a_circle_holds_c_0_and_d_1_by_the_calls() {
    let mut s = blank_session();
    let id = draw(&mut s, "arc", json!([[5, 5], [6, 6]]));
    let d = doc(&s);
    assert!(near(num_of(d, id, "Width"), std::f64::consts::SQRT_2) && near(num_of(d, id, "Height"), 0.292_893_2));
    assert_eq!(["A", "B"].map(|c| row_formula(d, id, 2, c)), ["Width*0.5", "Height*1"].map(|f| Some(f.to_owned())));
    assert_row(d, id, 2, &[("C", 0.0), ("D", 1.0)]);
    assert_calls(d, id, 2, [-std::f64::consts::FRAC_PI_4, 1.0, std::f64::consts::SQRT_2, 0.292_893_218_8]);
    assert_quarter(d, id, (6.0, 5.0), (1.0, 1.0), (5.0, 5.0), (6.0, 6.0));
    end_x(&mut s, id, 7.0);
    let d = doc(&s);
    assert!(near(num_of(d, id, "Width"), 2.236_068_0));
    assert_row(d, id, 2, &[("C", 0.0), ("D", 1.581_138_8)]);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn earc_v11_an_upright_drag_holds_plain_numbers_and_no_call() {
    let mut s = blank_session();
    let id = draw(&mut s, "arc", json!([[4, 5], [4, 7]]));
    let d = doc(&s);
    assert!(near(num_of(d, id, "Width"), 2.0) && num_of(d, id, "Height") == 0.0);
    assert_eq!(row_formula(d, id, 2, "X").as_deref(), Some("Width*1"));
    assert_eq!(row_formula(d, id, 2, "A").as_deref(), Some("Width*0.5"));
    assert_eq!(["Y", "B", "C", "D"].map(|c| row_formula(d, id, 2, c)), [None, None, None, None]);
    assert_row(d, id, 2, &[("Y", 0.0), ("A", 1.0), ("B", 0.0), ("C", -std::f64::consts::FRAC_PI_2), ("D", 1.0)]);
    assert!(on_page(d, id).iter().all(|p| near(p.0, 4.0)), "a straight line");
    assert_eq!(check_session(&s), Ok(()));
}

/// The centre of the circle through three points.
fn centre_of(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> (f64, f64) {
    let square = |p: (f64, f64)| p.0 * p.0 + p.1 * p.1;
    let det = 2.0 * (a.0 * (b.1 - c.1) + b.0 * (c.1 - a.1) + c.0 * (a.1 - b.1));
    let x = (square(a) * (b.1 - c.1) + square(b) * (c.1 - a.1) + square(c) * (a.1 - b.1)) / det;
    let y = (square(a) * (c.0 - b.0) + square(b) * (a.0 - c.0) + square(c) * (b.0 - a.0)) / det;
    (x, y)
}

#[test]
fn earc_v12_numbers_and_other_formulas_stay_through_a_save_a_stretch_and_an_open() {
    let mut s = blank_session();
    let numbers = draw(&mut s, "arc", json!([[1, 5], [3, 6]]));
    let other = draw(&mut s, "arc", json!([[5, 5], [7, 6]]));
    run(&mut s, "sheet.add_section", json!({"id": other, "section": "User"}));
    run(&mut s, "sheet.add_row", json!({"id": other, "section": "User", "name": "Ratio"}));
    run(&mut s, "sheet.set_cell", json!({"id": other, "cell": "User.Ratio", "formula": "2"}));
    for (id, cell, formula) in [(numbers, "C", "0"), (numbers, "D", "1"), (other, "D", "User.Ratio")] {
        run(&mut s, "sheet.set_cell", json!({"id": id, "cell": format!("Geometry1.{cell}2"), "formula": formula}));
    }
    let want = [both(doc(&s), numbers), both(doc(&s), other)];
    assert_eq!(want[1][1].as_deref(), Some("User.Ratio"));
    let dir = Dir::new();
    let path = dir.path("other.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut again = opened(&path);
    assert_eq!([both(doc(&again), numbers), both(doc(&again), other)], want, "no cell is changed on open");
    end_x(&mut again, numbers, 5.0);
    end_x(&mut again, other, 9.0);
    let stretched = dir.path("stretched.vsdx");
    run(&mut again, "file.save_as", json!({"path": stretched}));
    let last = opened(&stretched);
    let d = doc(&last);
    assert_eq!([both(d, numbers), both(d, other)], want);
    assert_row(d, numbers, 2, &[("C", 0.0), ("D", 1.0)]);
    // A part of a circle through the three stretched points.
    let points = drawn_points(d, numbers, 2);
    let centre = centre_of(points[0], middle(d, numbers), *points.last().unwrap());
    let radius = (points[0].0 - centre.0).hypot(points[0].1 - centre.1);
    assert!(points.iter().all(|p| near((p.0 - centre.0).hypot(p.1 - centre.1), radius)), "{points:?}");
}

/// Where the middle of the arc of row 2 goes, on the page, for the arc to stand `height` over its chord with the `C` and `D` it has: the point of the ellipse where it runs along the
/// chord.
fn crest(d: &Document, id: u32, height: f64) -> (f64, f64) {
    let (width, cells) = (num_of(d, id, "Width"), rows(d, id)[1].1.clone());
    let ((sin, cos), ratio) = (cells["C"].sin_cos(), cells["D"]);
    // Turned back by `C` and divided by `D` along it, the ellipse is a circle, and there the middle of the arc is beside the middle of the chord.
    let chord = (width * cos / ratio, -width * sin);
    let normal = (-chord.1, chord.0);
    let beside = (cos * ratio * normal.0 - sin * normal.1, sin * ratio * normal.0 + cos * normal.1);
    pose_of(d, id).up((width / 2.0 + beside.0 * height / beside.1, height))
}

#[test]
fn earc_v13_an_arc_bent_after_a_stretch_has_both_calls_written_again() {
    let mut s = blank_session();
    let id = draw(&mut s, "arc", json!([[1, 5], [3, 6]]));
    end_x(&mut s, id, 5.0);
    let (x, y) = crest(doc(&s), id, 0.5);
    run(&mut s, "shape.segment_bend", json!({"id": id, "section": 0, "row": 2, "x": x, "y": y}));
    let d = doc(&s);
    assert!((num_of(d, id, "Height") - 0.5).abs() < 1.0e-6, "{}", num_of(d, id, "Height"));
    assert_row(d, id, 2, &[("C", -0.209_058_3), ("D", 3.261_940_0)]);
    assert_calls(d, id, 2, [-0.209_058_3, 3.261_940_0, 4.123_105_6, 0.5]);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn earc_r8_the_arcs_of_a_group_made_twice_as_wide_stay_the_stretched_images() {
    let mut s = blank_session();
    let first = draw(&mut s, "arc", json!([[1, 5], [3, 6]]));
    let second = draw(&mut s, "arc", json!([[5, 5], [6, 6]]));
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [first, second]})));
    let d = doc(&s);
    let formulas = [both(d, first), both(d, second)];
    let (width, height) = (num_of(d, group, "Width"), num_of(d, group, "Height"));
    let (x, y) = (num_of(d, group, "PinX") - num_of(d, group, "LocPinX"), num_of(d, group, "PinY") - num_of(d, group, "LocPinY"));
    run(&mut s, "shape.resize", json!({"id": group, "x": x, "y": y, "width": 2.0 * width, "height": height}));
    let d = doc(&s);
    assert!(near(num_of(d, first, "Width"), 4.123_105_6) && near(num_of(d, second, "Width"), 2.236_068_0));
    assert_row(d, first, 2, &[("A", 1.549_199_1), ("B", 0.370_483_9), ("C", -0.209_058_3), ("D", 3.261_940_0)]);
    assert_row(d, second, 2, &[("A", 1.118_034_0), ("B", 0.292_893_2), ("C", 0.0), ("D", 1.581_138_8)]);
    assert_eq!([both(d, first), both(d, second)], formulas, "a resize writes neither cell");
    assert_eq!(check_session(&s), Ok(()));
}

/// Two elliptical arcs of the Arc tool and an arc of the Pencil: shapes 1, 2 and 3.
fn three_arcs() -> Session {
    let mut s = blank_session();
    draw(&mut s, "arc", json!([[1, 5], [3, 6]]));
    draw(&mut s, "arc", json!([[5, 5], [6, 6]]));
    draw(&mut s, "pencil", json!(quarter_stroke([1.0, 1.0], [5.0, 1.0])));
    s
}

#[test]
fn earc_r8_a_save_and_open_in_diacraft_vsdx_and_odg_keeps_the_calls() {
    let want = three_arcs();
    let dir = Dir::new();
    for ext in ["diacraft", "vsdx", "odg"] {
        let path = dir.path(&format!("calls.{ext}"));
        run(&mut three_arcs(), "file.save_as", json!({"path": path}));
        let mut again = opened(&path);
        for id in 1..=3 {
            assert_eq!(both(doc(&again), id), both(doc(&want), id), "{ext}: shape {id}");
        }
        // The calls are worked out in the file that was opened.
        end_x(&mut again, 1, 5.0);
        assert_row(doc(&again), 1, 2, &[("C", -0.209_058_3), ("D", 3.261_940_0)]);
        assert_eq!(check_session(&again), Ok(()), "{ext}");
    }
}

#[test]
fn earc_r8_undo_takes_back_a_stretch_a_bend_and_the_drawing() {
    let mut s = blank_session();
    let blank = doc(&s).clone();
    let id = draw(&mut s, "arc", json!([[1, 5], [3, 6]]));
    let drawn = doc(&s).clone();
    end_x(&mut s, id, 5.0);
    let stretched = doc(&s).clone();
    let (x, y) = crest(doc(&s), id, 0.5);
    run(&mut s, "shape.segment_bend", json!({"id": id, "section": 0, "row": 2, "x": x, "y": y}));
    for want in [&stretched, &drawn, &blank] {
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(doc(&s), want);
    }
}

/// The formula of a cell of row 2 of shape `id`, its own or its master's.
fn inherited_formula(d: &Document, id: u32, cell: &str) -> Option<String> {
    let at = d.find_shape(Owner::Page(first_page(d)), id).unwrap();
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), &CellAddr::in_row("Geometry", Some(0), RowKey::Ix(2), cell))?;
    found.formula.cell?.formula.text().map(str::to_owned)
}

#[test]
fn earc_r8_a_copy_and_a_master_of_a_drawn_arc_keep_the_calls() {
    let mut s = blank_session();
    let id = draw(&mut s, "arc", json!([[1, 5], [3, 6]]));
    let formulas = both(doc(&s), id);
    run(&mut s, "edit.copy", json!({"ids": [id], "page": 1}));
    let copy = u32::try_from(run(&mut s, "edit.paste", json!({"page": 1}))["ids"][0].as_u64().unwrap()).unwrap();
    assert_eq!(both(doc(&s), copy), formulas);
    run(&mut s, "master.from_shapes", json!({"stencil": "document", "page": 1, "shapes": [id], "name": "Arched"}));
    let dropped = id_of(&run(&mut s, "shape.drop", json!({"master": "Arched", "stencil": "document", "page": 1, "x": 6.0, "y": 3.0})));
    assert_eq!(["C", "D"].map(|c| inherited_formula(doc(&s), dropped, c)), formulas);
    for made in [copy, dropped] {
        let begin = num_of(doc(&s), made, "BeginX");
        end_x(&mut s, made, begin + 4.0);
        assert_row(doc(&s), made, 2, &[("C", -0.209_058_3), ("D", 3.261_940_0)]);
    }
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn earc_r8_an_edit_that_writes_the_row_again_writes_both_calls_with_the_new_box() {
    let mut s = blank_session();
    let id = draw(&mut s, "arc", json!([[1, 5], [3, 6]]));
    // A vertex moved: the arc turns and stretches with its chord, and keeps its `C` and `D` in the frame.
    run(&mut s, "shape.vertex_move", json!({"id": id, "section": 0, "row": 2, "x": 5, "y": 7}));
    assert_row(doc(&s), id, 2, &[("C", -0.463_647_6), ("D", 2.0)]);
    assert_written_again(doc(&s), id, 2);
    // A segment drawn on: a shape with a box, whose arc takes the box's sides.
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[5, 7], [7, 7]], "continue": id}));
    assert_eq!(kinds(doc(&s), id), ["MoveTo", "EllipticalArcTo", "LineTo"]);
    assert_written_again(doc(&s), id, 2);
    // An arc drawn on: its axis is the level of the page in the turned frame, its ratio the drag's one across over two up.
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "arc", "points": [[7, 7], [8, 9]], "continue": id}));
    let d = doc(&s);
    assert_calls(d, id, 4, [-num0(d, id, "Angle"), 0.5, num_of(d, id, "Width"), num_of(d, id, "Height")]);
    assert_written_again(d, id, 2);
    // The frame fitted anew.
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Geometry1.X3", "formula": "Width*1.5"}));
    run(&mut s, "shape.update_alignment_box", json!({"ids": [id]}));
    for row in [2, 4] {
        assert_written_again(doc(&s), id, row);
    }
    // A flip writes neither cell.
    let formulas = both(doc(&s), id);
    run(&mut s, "shape.flip", json!({"ids": [id], "axis": "horizontal"}));
    assert_eq!(both(doc(&s), id), formulas);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn pen_arc_1_v8_the_arc_tool_draws_the_quarter_of_the_ellipse_of_its_drag() {
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let cases = [
        ((0.0, 0.0), (2.0, 2.0), (2.0, 0.0), (2.0, 2.0), (2.0 - 2.0 * half, 2.0 * half)),
        ((2.0, 2.0), (0.0, 0.0), (0.0, 2.0), (2.0, 2.0), (2.0 * half, 2.0 - 2.0 * half)),
        ((0.0, 0.0), (2.0, 1.0), (2.0, 0.0), (2.0, 1.0), (2.0 - 2.0 * half, half)),
        ((0.0, 1.0), (2.0, 0.0), (0.0, 0.0), (2.0, 1.0), (2.0 * half, half)),
    ];
    // The vector's drags, three inches in from the page's edges.
    let moved = |p: (f64, f64)| (p.0 + 3.0, p.1 + 3.0);
    for (from, to, centre, axes, crown) in cases {
        let mut s = blank_session();
        let id = draw(&mut s, "arc", json!([moved(from), moved(to)]));
        let d = doc(&s);
        assert!(near_p(middle(d, id), moved(crown)), "{from:?} to {to:?}: {:?} for {crown:?}", middle(d, id));
        assert_quarter(d, id, moved(centre), axes, moved(from), moved(to));
    }
    let mut s = blank_session();
    let id = draw(&mut s, "arc", json!([[3, 3], [5, 3]]));
    assert_eq!(num_of(doc(&s), id, "Height"), 0.0);
    assert!(on_page(doc(&s), id).iter().all(|p| near(p.1, 3.0)), "drawn as the line between the two");
}

/// The cells of the frame of a drawn arc, `lengths` in millimetres.
fn assert_frame(d: &Document, id: u32, lengths: &[(&str, f64)], angle: f64) {
    for (name, want) in lengths {
        let got = num_of(d, id, name) / MM;
        assert!((got - want).abs() < 1.0e-3, "{name}: {got} for {want}");
    }
    assert!((num0(d, id, "Angle").to_degrees() - angle).abs() < 1.0e-3, "{}", num0(d, id, "Angle").to_degrees());
}

#[test]
fn d1d_v2_a_slanted_arc_of_the_arc_tool_holds_the_calls_and_follows_its_end() {
    // The calls' first number is the chord's angle with its sign turned round: half a turn on for the drag the other way, whose `C` is the same.
    let drags = [
        ((50.0, 80.0), (130.0, 140.0), 36.8699, -0.643_501_1, (73.4315, 122.4264)),
        ((130.0, 140.0), (50.0, 80.0), -143.1301, 2.498_091_5, (106.5685, 97.5736)),
    ];
    for (from, to, angle, axis, crown) in drags {
        let mut s = blank_session();
        let id = draw(&mut s, "arc", json!([mm(from), mm(to)]));
        let d = doc(&s);
        let ends = [("BeginX", from.0), ("BeginY", from.1), ("EndX", to.0), ("EndY", to.1), ("PinX", 90.0), ("PinY", 110.0), ("Width", 100.0)];
        assert_frame(d, id, &ends, angle);
        assert_frame(d, id, &[("Height", 19.8823)], angle);
        assert_eq!(kinds(d, id), ["MoveTo", "EllipticalArcTo"]);
        for (row, x) in [(1, "Width*0"), (2, "Width*1")] {
            assert_eq!([row_formula(d, id, row, "X"), row_formula(d, id, row, "Y")], [x, "Height*0"].map(|f| Some(f.to_owned())));
        }
        assert!(row_formula(d, id, 2, "A").is_some_and(|f| f.starts_with("Width*0.44201")));
        assert_eq!(row_formula(d, id, 2, "B").as_deref(), Some("Height*1"));
        assert_row(d, id, 2, &[("C", -0.643_501_1), ("D", 1.333_333_3)]);
        assert_calls(d, id, 2, [axis, 1.333_333_3, 3.937_007_9, 0.782_765_8]);
        let at = middle(d, id);
        assert!((at.0 / MM - crown.0).abs() < 1.0e-3 && (at.1 / MM - crown.1).abs() < 1.0e-3, "{at:?}");
        assert_eq!(check_session(&s), Ok(()));
    }
    // The end taken along the chord: twice the width, the same height.
    let mut s = blank_session();
    let id = draw(&mut s, "arc", json!([mm((50.0, 80.0)), mm((130.0, 140.0))]));
    for (cell, millimetres) in [("EndX", 210), ("EndY", 200)] {
        run(&mut s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": format!("{millimetres} mm")}));
    }
    let d = doc(&s);
    assert_frame(d, id, &[("Width", 200.0), ("Height", 19.8823)], 36.8699);
    assert_row(d, id, 2, &[("C", -0.153_481_0), ("D", 2.289_982_0)]);
}

#[test]
fn d1d_v3_the_pencils_arc_holds_the_calls_of_a_circle_and_follows_its_end() {
    // The circle through (50, 40), (100, 60) and (150, 40) mm: its centre at (100, -12.5), its radius 72.5 mm.
    let (from, to) = (52.5_f64.atan2(-50.0), 52.5_f64.atan2(50.0));
    let stroke: Vec<[f64; 2]> = (0..=20)
        .map(|k| {
            let (sin, cos) = (from + (to - from) * f64::from(k) / 20.0).sin_cos();
            mm((100.0 + 72.5 * cos, -12.5 + 72.5 * sin))
        })
        .collect();
    let mut s = blank_session();
    let id = draw(&mut s, "pencil", json!(stroke));
    let d = doc(&s);
    assert_eq!(kinds(d, id), ["MoveTo", "EllipticalArcTo"]);
    assert_frame(d, id, &[("BeginX", 50.0), ("BeginY", 40.0), ("EndX", 150.0), ("EndY", 40.0), ("Height", 20.0)], 0.0);
    assert_eq!(local(d, id, "LocPinY").and_then(|(f, _)| f).as_deref(), Some("Height*0"));
    let at = middle(d, id);
    assert!((at.0 / MM - 100.0).abs() < 1.0e-3 && (at.1 / MM - 60.0).abs() < 1.0e-3, "{at:?}");
    assert_row(d, id, 2, &[("C", 0.0), ("D", 1.0)]);
    assert_calls(d, id, 2, [0.0, 1.0, 3.937_007_9, 0.787_401_6]);
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "EndX", "formula": "250 mm"}));
    assert_row(doc(&s), id, 2, &[("C", 0.0), ("D", 2.0)]);
    assert_eq!(check_session(&s), Ok(()));
}
