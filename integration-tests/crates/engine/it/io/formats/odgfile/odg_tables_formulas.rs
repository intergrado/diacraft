//! **A formula on the place of a table of an `.odg`** comes through a save and an open, also where it gives the very number that the file holds, and a formula that a person typed over
//! with a plain number does not come back.

use diacraft_engine::Session;
use serde_json::{Value, json};

use super::odg_tables_opening::{cell, drawing, frame, open, shape_named};
use crate::run;
use crate::support::odg_build::Dir;

/// The cells of the place of a table, and the height of one of its connection points.
const PLACE: [&str; 5] = ["PinX", "PinY", "Height", "LocPinY", "Connections.Y1"];

/// A table `T` of one cell beside the rectangle `A`.
fn bytes() -> Vec<u8> {
    drawing(&frame(1, 4, &[("r1", cell(1))], 10))
}

/// What the cell `cell` of the shape `name` holds: its value, its formula and its unit.
fn held(s: &mut Session, name: &str, cell: &str) -> (f64, Value, Value) {
    let id = shape_named(s, name).id;
    let said = run(s, "sheet.cell", json!({ "id": id, "cell": cell }));
    let value = said["value"].as_f64().unwrap_or_else(|| panic!("{cell} of {name} has a number: {said}"));
    (value, said["formula"].clone(), said["unit"].clone())
}

fn type_in(s: &mut Session, name: &str, cell: &str, formula: &str) {
    let id = shape_named(s, name).id;
    run(s, "sheet.set_cell", json!({ "id": id, "cell": cell, "formula": formula }));
}

/// The unit the value of `held` is in, as a formula takes it after a number. Each cell has its own: the rectangle and the table state their places in other units.
fn unit_of(held: &(f64, Value, Value)) -> String {
    held.2.as_str().expect("a unit").to_lowercase()
}

/// How many of `unit` an inch holds.
fn an_inch_in(unit: &str) -> f64 {
    match unit {
        "mm" => 25.4,
        "cm" => 2.54,
        "in" => 1.0,
        other => panic!("a unit of length: {other}"),
    }
}

/// The value of `held` in inches.
fn inches(held: &(f64, Value, Value)) -> f64 {
    held.0 / an_inch_in(&unit_of(held))
}

/// A formula for `cell` of the table that gives its number and `more` inches: the place is tied to the rectangle, what is inside the frame to the frame's height.
fn tied(s: &mut Session, cell: &str, more: f64) -> String {
    let now = held(s, "T", cell);
    let wanted = inches(&now) + more;
    if matches!(cell, "PinX" | "PinY" | "Height") {
        let other = shape_named(s, "A").id;
        let unit = unit_of(&now);
        let from = (inches(&held(s, "A", cell)) - wanted) * an_inch_in(&unit);
        format!("Sheet.{other}!{cell}-{from} {unit}")
    } else {
        format!("Height*{}", wanted / inches(&held(s, "T", "Height")))
    }
}

/// Saves the drawing into its file and opens that file.
fn saved_and_opened(s: &mut Session, dir: &Dir) -> (Session, Dir) {
    run(s, "file.save", json!({}));
    let again = Dir::new();
    let back = open(&again, &dir.read("t.odg"));
    (back, again)
}

#[track_caller]
fn assert_same(what: &str, held: &(f64, Value, Value), wanted: &(f64, Value, Value)) {
    assert!((held.0 - wanted.0).abs() < 1e-6, "{what}: {held:?} for {wanted:?}");
    assert_eq!((&held.1, &held.2), (&wanted.1, &wanted.2), "{what}");
}

#[test]
fn a_formula_that_gives_the_number_the_file_holds_comes_through_a_save() {
    for cell in PLACE {
        let dir = Dir::new();
        let mut s = open(&dir, &bytes());
        let before = held(&mut s, "T", cell);
        let formula = tied(&mut s, cell, 0.0);
        type_in(&mut s, "T", cell, &formula);
        let wanted = held(&mut s, "T", cell);
        assert!((inches(&wanted) - inches(&before)).abs() < 1e-9, "{cell}: the formula gives the number that is there: {wanted:?} for {before:?}");
        assert!(wanted.1.as_str().is_some_and(|text| text.contains("Height") || text.contains("Sheet.")), "{cell}: {wanted:?}");
        let (mut back, _again) = saved_and_opened(&mut s, &dir);
        assert_same(cell, &held(&mut back, "T", cell), &wanted);
    }
}

#[test]
fn a_formula_typed_over_with_its_number_does_not_come_back() {
    for cell in PLACE {
        let dir = Dir::new();
        let mut s = open(&dir, &bytes());
        // A formula that moves what it stands for, so that the file holds it.
        let formula = tied(&mut s, cell, 0.02);
        type_in(&mut s, "T", cell, &formula);
        let (mut back, dir) = saved_and_opened(&mut s, &dir);
        let with = held(&mut back, "T", cell);
        assert!(with.1.as_str().is_some_and(|text| text.contains('!') || text.contains("Height*")), "{cell}: the file holds the formula: {with:?}");
        type_in(&mut back, "T", cell, &format!("{} {}", with.0, unit_of(&with)));
        let wanted = held(&mut back, "T", cell);
        assert!((wanted.0 - with.0).abs() < 1e-9, "{cell}: the number typed is the number that is there: {wanted:?} for {with:?}");
        let (mut last, _again) = saved_and_opened(&mut back, &dir);
        assert_same(cell, &held(&mut last, "T", cell), &wanted);
    }
}

#[test]
fn a_new_unit_for_the_same_place_is_kept_as_on_a_rectangle() {
    for (name, cell) in [("A", "PinX"), ("T", "PinX"), ("A", "PinY"), ("T", "PinY")] {
        let dir = Dir::new();
        let mut s = open(&dir, &bytes());
        let before = held(&mut s, name, cell);
        let unit = if unit_of(&before) == "mm" { "cm" } else { "mm" };
        type_in(&mut s, name, cell, &format!("{} {unit}", inches(&before) * an_inch_in(unit)));
        let wanted = held(&mut s, name, cell);
        assert_eq!(unit_of(&wanted), unit, "{cell} of {name}");
        assert!((inches(&wanted) - inches(&before)).abs() < 1e-9, "{cell} of {name}: the same place: {wanted:?} for {before:?}");
        let (mut back, _again) = saved_and_opened(&mut s, &dir);
        assert_same(&format!("{cell} of {name}"), &held(&mut back, name, cell), &wanted);
    }
}
