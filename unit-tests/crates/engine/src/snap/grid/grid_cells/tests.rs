use super::*;

/// The ruler's unit is the `U` of the page's `DrawingScale`, which a cell holds whether or not its value is saved beside its formula.
#[test]
fn a_drawing_scale_that_is_a_formula_and_no_saved_value_counts_the_ruler_in_the_unit_of_its_cell() {
    let read = |value: Option<&str>| {
        let cell = diacraft_doc::Cell::with_formula("1 mm", value.map(diacraft_doc::Value::from_text)).with_unit("MM");
        let page = diacraft_testkit::build::PageBuilder::new().set(CellAddr::direct("DrawingScale"), cell);
        let doc = diacraft_testkit::build::DocBuilder::new().page(1, page).build();
        GridCells::read(&Reader::new(&doc), 1).ruler_unit
    };
    let saved = read(Some("0.0393700787401575"));
    assert_ne!(saved, Unit::Inch, "the control counts in millimetres");
    assert_eq!(read(None), saved);
}

/// The places of a drag and of a press on a ruler are the ticks it draws, in paper inches, at the drawing's scale.
#[test]
fn the_marks_of_the_ruler_are_the_ticks_it_draws() {
    for (unit, density, tick) in
        [(Unit::InchFine, 32.0, 1.0 / 32.0), (Unit::InchFine, 8.0, 1.0 / 8.0), (Unit::Inch, 32.0, 0.2), (Unit::Inch, 20.0, 0.2)]
    {
        let cells = GridCells { ruler_unit: unit, ruler_density: (density, density), ..GridCells::default() };
        let got = cells.ruler(Axis::X, 1.0, 96.0, 1.0).unwrap().pitch;
        assert!((got - tick).abs() < 1e-12, "{unit:?} {density}: {got}");
    }
    // A page at 1:2: a drawing inch is half a paper inch, and the marks are in paper inches.
    let fine = GridCells { ruler_unit: Unit::InchFine, ..GridCells::default() };
    let ticks = fine.ruler(Axis::X, 2.0, 96.0, 1.0).unwrap();
    assert!((ticks.pitch - 1.0 / 32.0).abs() < 1e-12, "{ticks:?}");
    let mm = GridCells { ruler_unit: Unit::Millimetre, ..GridCells::default() };
    let ticks = mm.ruler(Axis::Y, 1.0, 96.0, 1.0).unwrap();
    assert!((ticks.pitch - 5.0 / 25.4).abs() < 1e-12, "{ticks:?}");
    assert_eq!(fine.ruler(Axis::X, 1.0, 0.0, 1.0), None);
}

/// A fixed grid of 0.01 in at 25% draws every 15th line (0.15 in), while a drag goes by the spacing; a variable grid's drag is the lines it draws; no spacing and a spacing so
/// small that the numbers make no lines pull nothing, as the drawn grid draws nothing.
#[test]
fn a_fixed_grid_pulls_a_drag_to_its_spacing_and_an_arrow_key_to_the_lines_drawn() {
    let dense = GridCells { density: (0.0, 0.0), spacing: (0.01, 0.01), ..GridCells::default() };
    let drawn = dense.look(Axis::X, 1.0, 24.0, 1.0).unwrap();
    assert!((drawn.lines.pitch - 0.15).abs() < 1e-12, "0.01 in at 25% draws every 15th line: {drawn:?}");
    let dragged = dense.drag_grid(Axis::X, 1.0, 24.0, 1.0).unwrap();
    assert!((dragged.pitch - 0.01).abs() < 1e-12, "a drag goes by the spacing: {dragged:?}");
    assert!((dragged.nearest(1.333).unwrap() - 1.33).abs() < 1e-12, "{dragged:?}");
    let variable = GridCells::default();
    let look = variable.look(Axis::X, 1.0, 96.0, 1.0).unwrap();
    assert_eq!(variable.drag_grid(Axis::X, 1.0, 96.0, 1.0), Some(look.lines));
    let tiny = GridCells { density: (0.0, 0.0), spacing: (1.0e-320, 1.0e-320), ..GridCells::default() };
    assert_eq!((tiny.grid(Axis::X, 1.0, 24.0, 1.0), tiny.drag_grid(Axis::X, 1.0, 24.0, 1.0)), (None, None));
    let none = GridCells { density: (0.0, 0.0), spacing: (0.0, 0.0), ..GridCells::default() };
    assert_eq!((none.grid(Axis::X, 1.0, 24.0, 1.0), none.drag_grid(Axis::X, 1.0, 24.0, 1.0)), (None, None));
}
