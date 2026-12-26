use std::sync::Arc;

use diacraft_doc::{Cell, CellName};

use super::*;

/// The cells of the shapes 6 and 7 of V207.
const SIX: [Told; 6] = [
    ("PinX", Some("Sheet.5!Width*0.5"), "1"),
    ("PinY", Some("Sheet.5!Height*0.5"), "0.5"),
    ("LocPinX", Some("Width*0.5"), "1"),
    ("LocPinY", Some("Height*0.5"), "0.5"),
    ("Width", Some("Sheet.5!Width*1"), "2"),
    ("Height", Some("Sheet.5!Height*1"), "1"),
];
const SEVEN: [Told; 6] = [
    ("PinX", Some("Sheet.6!Width-0.3"), "1.7"),
    ("PinY", Some("Sheet.5!Height-0.3"), "0.7"),
    ("LocPinX", Some("Width*0"), "0"),
    ("LocPinY", Some("Height*0"), "0"),
    ("Width", Some("GUARD(0.2)"), "0.2"),
    ("Height", Some("GUARD(0.2)"), "0.2"),
];

/// A cell by its name, its formula and its value.
type Told = (&'static str, Option<&'static str>, &'static str);

/// The stamp of a master's shape with these cells.
fn stamp(cells: &[Told]) -> String {
    let mut shape = Shape::new(7);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, formula, value) in cells {
        sheet.cells.insert(CellName::new(name), Cell::read(*formula, Some(value), None, None, &mut 1_000));
    }
    master_frame_fp(&shape).text()
}

/// [`SEVEN`] with these cells in the place of its own, or beside them.
fn seven_with(others: &[Told]) -> String {
    let mut cells = SEVEN.to_vec();
    for other in others {
        cells.retain(|(name, _, _)| *name != other.0);
        cells.push(*other);
    }
    stamp(&cells)
}

/// The stamps of the vectors' masters, worked out apart from this code: they are in files, and stay what they are.
#[test]
fn the_stamp_of_a_masters_frame_is_the_one_files_hold() {
    assert_eq!(stamp(&SIX), "707816b5fb20f405");
    assert_eq!(stamp(&SEVEN), "91efb0fdd3648ba6");
    assert_eq!(seven_with(&[("Angle", Some("GUARD(0 deg)"), "0")]), "a054e48ecc09ee22");
    assert_eq!(seven_with(&[("Angle", Some("GUARD(0 deg)"), "0"), ("FlipX", Some("GUARD(0)"), "0")]), "2fba6a6dd4e4e478");
    assert_eq!(seven_with(&[("Width", Some("GUARD(0.3)"), "0.3")]), "ebac13041634cb8f");
    assert_eq!(seven_with(&[("PinX", Some("Sheet.6!Width-0.4"), "1.6")]), "68530cdf27d46b03");
    assert_eq!(stamp(&[("LocPinX", Some("Width*1"), "2"), ("LocPinY", Some("Height*0"), "0")]), "82b5197b8dfb51db");
}

/// A value, a formula that is a number, a cell that inherits or has no formula, a cell of no frame and the order the cells were read in are no part of it.
#[test]
fn what_is_no_formula_of_the_frame_leaves_the_stamp() {
    let was = stamp(&SEVEN);
    assert_eq!(seven_with(&[("FlipX", Some("0"), "0")]), was);
    assert_eq!(seven_with(&[("FlipX", Some("Inh"), "1"), ("FlipY", Some("No Formula"), "1"), ("Angle", None, "2")]), was);
    assert_eq!(seven_with(&[("PinX", Some("Sheet.6!Width-0.3"), "4"), ("LineWeight", Some("Width*2"), "0.4")]), was);
    let mut turned = SEVEN;
    turned.reverse();
    assert_eq!(stamp(&turned), was);
}
