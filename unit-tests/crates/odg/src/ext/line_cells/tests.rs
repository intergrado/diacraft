use diacraft_doc::{Cell, CellName};

use super::*;

/// The cells of a line from (4, 5) to (4, 8) as the reader gives them.
const READ: [(&str, &str, Option<&str>); 11] = [
    ("PinX", "4", Some("(BeginX+EndX)/2")),
    ("PinY", "6.5", Some("(BeginY+EndY)/2")),
    ("Width", "3", Some("SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)")),
    ("Height", "0", None),
    ("LocPinX", "1.5", Some("Width*0.5")),
    ("LocPinY", "0", Some("Height*0.5")),
    ("Angle", "1.5707963267949", Some("ATAN2(EndY-BeginY,EndX-BeginX)")),
    ("BeginX", "4", None),
    ("BeginY", "5", None),
    ("EndX", "4", None),
    ("EndY", "8", None),
];

/// The line with other cells in the place of its own.
fn line(others: &[(&str, &str, Option<&str>)]) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, value, formula) in READ.iter().chain(others) {
        sheet.cells.insert(CellName::new(name), Cell::read(*formula, Some(value), None, None, &mut 1_000));
    }
    sheet
}

/// The cells of the frame that the ends do not say.
fn unsaid(sheet: &Sheet) -> Vec<&'static str> {
    FROM_THE_ENDS.into_iter().filter(|name| !is_from_the_ends(sheet, name)).collect()
}

#[test]
fn the_frame_of_a_line_as_it_is_read_is_from_its_ends() {
    assert_eq!(unsaid(&line(&[])), [""; 0]);
    assert!(!is_from_the_ends(&line(&[]), "BeginX") && !is_from_the_ends(&line(&[]), "FlipX"), "an end and a flip are no cells of the frame");
    assert_eq!(unsaid(&Sheet::default()), FROM_THE_ENDS, "a sheet with no cell");
}

/// The local pin follows the size by its formula, and the reader gives that formula the value for the size that the ends say.
#[test]
fn a_size_that_is_typed_over_takes_the_local_pin_with_it() {
    let wider = line(&[("Width", "7", None), ("LocPinX", "3.5", Some("Width*0.5"))]);
    assert_eq!(unsaid(&wider), ["Width", "LocPinX"]);
    let higher = line(&[("Height", "1", None), ("LocPinY", "0.5", Some("Height*0.5"))]);
    assert_eq!(unsaid(&higher), ["Height", "LocPinY"]);
}

#[test]
fn a_number_in_the_place_of_a_formula_is_not_from_the_ends() {
    for (name, value, formula) in READ.iter().filter(|(_, _, formula)| formula.is_some()) {
        assert_eq!(unsaid(&line(&[(name, value, None)])), [*name], "{formula:?}");
    }
}
