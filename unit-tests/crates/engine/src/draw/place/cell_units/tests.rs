//! The lengths of a shape by the cell whose unit each shows in.

use super::*;

const ALL: [Length; 9] =
    [Length::X, Length::Y, Length::Width, Length::Height, Length::BeginX, Length::BeginY, Length::EndX, Length::EndY, Length::Between];

/// Each length but one has a cell of its own: the length of a line shows in the unit of its width.
#[test]
fn each_length_shows_in_the_unit_of_a_cell() {
    let cells: std::collections::BTreeSet<_> = ALL.iter().map(|length| length.cell()).collect();
    assert_eq!(cells.len(), ALL.len() - 1);
    assert_eq!(Length::Between.cell(), Length::Width.cell());
}

/// The write of a unit leaves the number and the error of the cell, and a cell with no value has nothing to write.
#[test]
fn a_unit_is_written_beside_what_the_cell_holds() {
    let mut cell = Cell::inches(2.0);
    cell.error = Some(Arc::from("#DIV/0!"));
    let write = in_unit(CellAddr::direct("Width"), &cell, "CM").unwrap();
    let CellEdit::Cached { value, error, unit } = write.edit else { panic!("{write:?}") };
    assert_eq!((Some(value), error, unit), (cell.value, cell.error, CachedUnit::Set(Arc::from("CM"))));
    assert!(in_unit(CellAddr::direct("Width"), &Cell::default(), "CM").is_none());
}

/// A cell that says no more than `IN` takes the unit of length it goes over. One that says another keeps its own, and so does a cell that is not a length of the frame.
#[test]
fn a_length_goes_over_another_in_its_unit() {
    let mut sheet = Sheet::default();
    for (name, unit) in [("BeginX", "IN"), ("EndX", "CM"), ("EndY", "DEG"), ("LocPinX", "CM"), ("Width", "F_I")] {
        sheet.set_cell(&CellAddr::direct(name), Cell::number(1.0).with_unit(unit)).unwrap();
    }
    let over = |name: &str, unit: &str| kept_unit(&sheet, name, Cell::number(2.0).with_unit(unit)).unit.as_deref().map(str::to_owned);
    for (name, unit, kept) in
        [("EndX", "IN", "CM"), ("EndX", "MM", "MM"), ("EndY", "IN", "IN"), ("LocPinX", "IN", "IN"), ("Width", "IN", "F_I"), ("PinX", "IN", "IN")]
    {
        assert_eq!(over(name, unit).as_deref(), Some(kept), "{name}: {unit}");
    }
    let with_none = |name: &str| kept_unit(&sheet, name, Cell::number(2.0)).unit;
    assert_eq!(with_none("EndX").as_deref(), Some("CM"), "a cell with no unit says no more");
    assert_eq!(with_none("BeginX"), None, "and is given no IN, which nobody chose");
}
