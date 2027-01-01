use super::*;

/// A sheet of type 0 has no scale, whatever its two cells say.
#[test]
fn a_type_of_0_is_no_scale_whatever_the_cells_say() {
    for none in [0.0, -0.0] {
        assert_eq!(SheetScale::of_cells(Some(none), Some(0.25), Some(12.0)), SheetScale::NONE);
    }
}

/// Every other type has a scale, at 1:1 too: the type decides, not the ratio.
#[test]
fn every_other_type_has_a_scale_at_one_to_one_too() {
    for kind in [1.0, 2.0, 3.0, 4.0, 5.0, 9.0, f64::NAN] {
        assert_eq!(SheetScale::of_cells(Some(kind), Some(1.0), Some(1.0)), SheetScale { ratio: 1.0, scaled: true }, "{kind}");
        assert_eq!(SheetScale::of_cells(Some(kind), Some(0.25), Some(12.0)), SheetScale { ratio: 0.25 / 12.0, scaled: true }, "{kind}");
    }
}

/// A sheet that holds no type goes by its two cells: it has a scale when their ratio is not 1.
#[test]
fn a_sheet_without_a_type_has_a_scale_when_its_cells_are_not_one_to_one() {
    assert!(!SheetScale::of_cells(None, Some(1.0), Some(1.0)).scaled);
    assert!(!SheetScale::of_cells(None, None, None).scaled);
    assert!(!SheetScale::of_cells(None, Some(0.393_701), Some(0.393_701)).scaled);
    assert_eq!(SheetScale::of_cells(None, Some(1.0), Some(100.0)), SheetScale { ratio: 0.01, scaled: true });
    assert!(SheetScale::of_cells(None, Some(2.0), Some(f64::NAN)).scaled, "the cell that is usable counts");
    assert_eq!(SheetScale::of_cells(Some(1.0), Some(0.0), Some(f64::NAN)).ratio, 1.0, "a cell that cannot be used reads as one inch");
}

/// A factor is no sheet's scale: the range counts for it.
#[test]
fn a_factor_has_no_scale() {
    assert_eq!(SheetScale::factor(48.0), SheetScale { ratio: 48.0, scaled: false });
}
