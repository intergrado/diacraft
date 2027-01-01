use diacraft_doc::{Cell, CellName, Sheet};

use super::{is_turned_by_its_master, rides_as_frame_formula, rides_in_entry, stands_beside_the_markup};

fn cell(formula: Option<&str>, value: Option<&str>) -> Cell {
    Cell::read(formula, value, None, None, &mut 1_000)
}

fn sheet(cells: &[(&str, Cell)]) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, cell) in cells {
        sheet.cells.insert(CellName::new(name), cell.clone());
    }
    sheet
}

#[test]
fn a_formula_and_a_value_of_no_number_ride_and_a_number_and_the_middle_do_not() {
    for (name, formula, value, rides) in [
        ("PinX", Some("Sheet.1!PinX"), "3", true),
        ("LocPinX", Some("Width*0.5"), "1.5", false),
        ("LocPinY", Some("Height*0.5"), "1", false),
        ("LocPinY", Some("Width*0.5"), "1", true),
        ("LocPinX", None, "1.5", false),
        ("Angle", None, "Themed", true),
        ("LocPinX", Some("Width*0.5"), "wide", true),
    ] {
        assert_eq!(rides_as_frame_formula(name, &cell(formula, Some(value))), rides, "{name} {formula:?} {value}");
    }
}

/// The turn that a group has from a formula of its master rides, for the markup says the number alone; a size from there is the box of the members, and a turn of 0 is no cell.
#[test]
fn a_turn_that_the_master_gives_rides_and_a_size_from_there_does_not() {
    for (name, value, rides) in
        [("Angle", "0.5", true), ("FlipY", "1", true), ("Angle", "0", false), ("Angle", "Themed", false), ("Width", "3", false)]
    {
        let inherited = cell(Some("Inh"), Some(value));
        assert_eq!(is_turned_by_its_master(name, &inherited), rides, "{name} {value}");
        assert_eq!(rides_in_entry(&sheet(&[(name, inherited.clone())]), name, &inherited), rides || value == "Themed", "{name} {value}");
        assert_eq!(stands_beside_the_markup(name, &inherited), rides || value == "Themed", "{name} {value}");
    }
    assert!(!is_turned_by_its_master("Angle", &cell(None, Some("0.5"))), "a turn of the group's own");
}

#[test]
fn a_middle_whose_number_is_another_rides_in_the_entry() {
    let pin = cell(Some("Width*0.5"), Some("1.5"));
    for (width, rides) in [(Some("3"), false), (Some("3.0000001"), false), (Some("2"), true), (Some("-3"), true), (Some("wide"), true), (None, false)]
    {
        let mut cells = vec![("LocPinX", pin.clone())];
        cells.extend(width.map(|width| ("Width", cell(None, Some(width)))));
        assert_eq!(rides_in_entry(&sheet(&cells), "LocPinX", &pin), rides, "{width:?}");
    }
    // A pin with no value says no number to keep.
    let none = cell(Some("Width*0.5"), None);
    assert!(!rides_in_entry(&sheet(&[("LocPinX", none.clone()), ("Width", cell(None, Some("3")))]), "LocPinX", &none));
}
