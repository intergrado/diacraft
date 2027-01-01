//! The two bends of HVAC Ductwork and the ducts that join them: their openings, their size label and the size
//! a joining duct takes, on a page with a scale and on one with none.

use diacraft_doc::{CellAddr, Owner, RowKey, SheetRef};
use serde_json::json;

use super::{drawing, drop, drop_at, held, metric_at, ports, shown_words};
use crate::Session;
use crate::draw::Reader;
use crate::stencil::flowchart::b01_tests::{number, run};

/// What the openings of each bend are drawn at, as a share of its width.
const OPENINGS: [(&str, f64); 2] = [("hvac-ductwork.miter-bend", 0.5), ("hvac-ductwork.variable-bend", 0.8)];

#[test]
fn a_bend_says_its_duct_size_in_millimeters_and_gives_it_to_the_duct_that_joins_it() {
    // The bends keep their width and depth as data of their own (0.6 m in their spec's M10): no size of theirs gives them.
    let mut wrong = Vec::new();
    for units in ["metric", "us"] {
        for master in ["hvac-ductwork.miter-bend", "hvac-ductwork.variable-bend"] {
            let mut s = drawing(units, "hvac-ductwork");
            run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "paper_unit": "mm", "drawing": 100.0, "drawing_unit": "mm"}));
            let bend = drop(&mut s, "hvac-ductwork", master);
            run(&mut s, "shape.run_action", json!({"id": bend, "page": 1, "row": "ShowDuctSize"}));
            let words = shown_words(&s, bend);
            if words != "600 x 600" {
                wrong.push(format!("{units} {master}: {words}"));
            }
            // A straight duct whose end arrives on the bend's right-hand point takes the bend's width: 600 mm of drawing units.
            let of = |cell: &str| held(&s, bend, &CellAddr::direct(cell)).unwrap();
            let point = |axis: &str| held(&s, bend, &CellAddr::in_row("Connection", None, RowKey::Ix(1), axis)).unwrap();
            let end = (of("PinX") - of("Width") / 2.0 + point("X"), of("PinY") - of("Height") / 2.0 + point("Y"));
            // `drop_at` put the bend's pin at 4.0, 4.0; the straight duct is 1.5 m long, so its pin is 750 mm past its end.
            let scale = 4.0 / of("PinX");
            let duct = drop_at(&mut s, "hvac-ductwork", "hvac-ductwork.straight-duct", (end.0 + 750.0 / 25.4) * scale, end.1 * scale);
            let height = held(&s, duct, &CellAddr::direct("Height")).unwrap() * 25.4;
            if (height - 600.0).abs() > 1e-6 {
                wrong.push(format!("{units} {master}: the duct that joins it is {height} mm wide"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The size a duct holds in its Shape Data row `row`, in inches of drawing units.
fn duct_row(s: &Session, id: u32, row: &str) -> f64 {
    held(s, id, &CellAddr::in_row("Property", None, RowKey::name(row), "Value")).unwrap()
}

/// A shape of `master`, dropped beside the page and then moved until its point `port` stands on `at` (drawing units), as a person drags it there: the move is what joins it.
fn moved_onto(s: &mut Session, master: &str, port: usize, at: (f64, f64)) -> u32 {
    let k = crate::draw::units_per_inch(s.document().unwrap(), 1);
    let id = drop_at(s, "hvac-ductwork", master, (at.0 + 20.0) / k, (at.1 + 20.0) / k);
    let end = ports(s, id)[port].0;
    run(s, "shape.move", json!({"ids": [id], "page": 1, "dx": (at.0 - end.0) / k, "dy": (at.1 - end.1) / k}));
    id
}

#[test]
fn a_duct_that_joins_a_bend_on_a_page_with_no_scale_takes_the_width_at_which_the_bend_is_drawn() {
    let mut wrong = Vec::new();
    for units in ["metric", "us"] {
        for (master, opening) in OPENINGS {
            for port in [0, 1] {
                let mut s = drawing(units, "hvac-ductwork");
                let bend = drop(&mut s, "hvac-ductwork", master);
                run(&mut s, "shape.run_action", json!({"id": bend, "page": 1, "row": "ShowDuctSize"}));
                let drawn = opening * number(&mut s, bend, "Width");
                let at = ports(&s, bend)[port].0;
                let duct = moved_onto(&mut s, "hvac-ductwork.straight-duct", 0, at);
                let height = number(&mut s, duct, "Height");
                if (height - drawn).abs() > 1e-6 || (duct_row(&s, duct, "DuctWidth") - drawn).abs() > 1e-6 {
                    wrong.push(format!(
                        "{units} {master} point {port}: the duct is {} mm wide, the bend's opening {} mm",
                        height * 25.4,
                        drawn * 25.4
                    ));
                }
                let words = shown_words(&s, bend);
                let said = if units == "us" { "23 5/8 x 23 5/8" } else { "600 x 600" };
                if words != said {
                    wrong.push(format!("{units} {master}: the bend says {words}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_transition_that_joins_a_bend_on_a_page_with_no_scale_takes_the_drawn_width_as_its_depth_too() {
    let mut s = drawing("metric", "hvac-ductwork");
    let bend = drop(&mut s, "hvac-ductwork", "hvac-ductwork.miter-bend");
    let drawn = 0.5 * number(&mut s, bend, "Width");
    let at = ports(&s, bend)[1].0;
    let transition = moved_onto(&mut s, "hvac-ductwork.transition", 0, at);
    let depth = duct_row(&s, transition, "DuctDepth");
    assert!((depth - drawn).abs() < 1e-6, "depth {} mm, the bend's opening {} mm", depth * 25.4, drawn * 25.4);
}

#[test]
fn with_a_scale_a_duct_that_joins_a_bend_takes_its_true_size() {
    let mut wrong = Vec::new();
    for denominator in [50.0, 100.0] {
        for (master, _) in OPENINGS {
            let mut s = metric_at("hvac-ductwork", denominator);
            let bend = drop_at(&mut s, "hvac-ductwork", master, 8.0, 8.0);
            let at = ports(&s, bend)[1].0;
            let duct = moved_onto(&mut s, "hvac-ductwork.straight-duct", 0, at);
            let height = number(&mut s, duct, "Height") * 25.4;
            if (height - 600.0).abs() > 1e-6 {
                wrong.push(format!("1 : {denominator} {master}: the duct is {height} mm wide"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_duct_size_a_person_sets_on_a_bend_is_the_size_a_joining_duct_takes_with_no_scale() {
    let mut s = drawing("metric", "hvac-ductwork");
    let bend = drop(&mut s, "hvac-ductwork", "hvac-ductwork.miter-bend");
    run(&mut s, "shapedata.set", json!({"id": bend, "page": 1, "row": "DuctWidth", "value": "300 mm"}));
    let set = duct_row(&s, bend, "DuctWidth");
    assert!((set * 25.4 - 300.0).abs() < 1e-6, "the row reads {} mm", set * 25.4);
    let at = ports(&s, bend)[1].0;
    let duct = moved_onto(&mut s, "hvac-ductwork.straight-duct", 0, at);
    let height = number(&mut s, duct, "Height") * 25.4;
    assert!((height - 300.0).abs() < 1e-6, "the duct is {height} mm wide");
}

#[test]
fn a_bend_that_is_made_larger_leaves_the_width_of_the_duct_that_joined_it() {
    let mut s = drawing("metric", "hvac-ductwork");
    let bend = drop(&mut s, "hvac-ductwork", "hvac-ductwork.miter-bend");
    let at = ports(&s, bend)[1].0;
    let duct = moved_onto(&mut s, "hvac-ductwork.straight-duct", 0, at);
    let width = number(&mut s, duct, "Height");
    run(&mut s, "sheet.set_cell", json!({"id": bend, "page": 1, "cell": "Width", "formula": "24 mm"}));
    assert!((number(&mut s, duct, "Height") - width).abs() < 1e-9, "the duct kept its width");
}

#[test]
fn a_bend_moved_onto_a_duct_keeps_its_size_with_no_scale_and_takes_the_ducts_with_one() {
    let mut wrong = Vec::new();
    for (master, _) in OPENINGS {
        // With no scale the duct's numbers are the size it is drawn at, so the bend keeps its own.
        let mut s = drawing("metric", "hvac-ductwork");
        let duct = drop(&mut s, "hvac-ductwork", "hvac-ductwork.straight-duct");
        let at = ports(&s, duct)[1].0;
        let bend = moved_onto(&mut s, master, 0, at);
        run(&mut s, "shape.run_action", json!({"id": bend, "page": 1, "row": "ShowDuctSize"}));
        let words = shown_words(&s, bend);
        if words != "600 x 600" {
            wrong.push(format!("no scale {master}: the bend says {words}"));
        }
        // With a scale the duct's numbers are true sizes, and the bend takes them.
        let mut s = metric_at("hvac-ductwork", 100.0);
        let duct = drop_at(&mut s, "hvac-ductwork", "hvac-ductwork.straight-duct", 8.0, 8.0);
        run(&mut s, "sheet.set_cell", json!({"id": duct, "page": 1, "cell": "Height", "formula": "400 mm"}));
        let at = ports(&s, duct)[1].0;
        let bend = moved_onto(&mut s, master, 0, at);
        run(&mut s, "shape.run_action", json!({"id": bend, "page": 1, "row": "ShowDuctSize"}));
        let words = shown_words(&s, bend);
        if words != "400 x 400" {
            wrong.push(format!("1 : 100 {master}: the bend says {words}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The corners of the outline a shape fills (the rows of its first geometry), in drawing units from its lower left corner.
fn corners(s: &Session, id: u32) -> Vec<(f64, f64)> {
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap());
    let reader = Reader::new(doc);
    let number_at = |row: u32, cell: &str| {
        let addr = CellAddr::in_row("Geometry", Some(0), RowKey::Ix(row), cell);
        reader.is_set(&sheet, &addr).then(|| reader.addr_number(&sheet, &addr))
    };
    (1..64).map_while(|row| Some((number_at(row, "X")?, number_at(row, "Y")?))).collect()
}

#[test]
fn each_opening_of_a_bend_is_centered_on_its_point_and_as_wide_as_the_duct() {
    // M7: the points of the bends; the duct each was read with is 600 mm.
    let mut wrong = Vec::new();
    for (master, share) in OPENINGS {
        let mut s = metric_at("hvac-ductwork", 100.0);
        let bend = drop(&mut s, "hvac-ductwork", master);
        let (width, height) = (number(&mut s, bend, "Width"), number(&mut s, bend, "Height"));
        let (pin_x, pin_y) = (number(&mut s, bend, "PinX"), number(&mut s, bend, "PinY"));
        let outline = corners(&s, bend);
        // The outline is in the shape's own frame: a bend that drops flipped has its points turned back into it.
        let flipped = number(&mut s, bend, "FlipY") != 0.0;
        for port in ports(&s, bend) {
            let up = port.0.1 - pin_y + height / 2.0;
            let at = (port.0.0 - pin_x + width / 2.0, if flipped { height - up } else { up });
            let found = outline.iter().zip(outline.iter().cycle().skip(1)).any(|(a, b)| {
                let middle = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
                let length = (a.0 - b.0).hypot(a.1 - b.1);
                (middle.0 - at.0).hypot(middle.1 - at.1) < 1e-6 && (length - share * width).abs() < 1e-6
            });
            if !found || (share * width * 25.4 - 600.0).abs() > 1e-6 {
                wrong.push(format!("{master}: no opening {} mm wide round the point {at:?} of {outline:?}", share * width * 25.4));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
