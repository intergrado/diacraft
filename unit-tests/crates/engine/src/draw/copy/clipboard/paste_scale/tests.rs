use super::*;

/// The factor goes on saying how many times the size of its master a shape is: there and back is 1 to the last digit.
#[test]
fn the_factor_of_a_pasted_shape_is_the_one_it_had_times_the_ratio() {
    assert_eq!(factor_after(1.0, 48.0), 48.0);
    assert_eq!(factor_after(48.0, 1.0 / 48.0), 1.0);
    assert_eq!(factor_after(100.0, 0.01), 1.0);
    assert_eq!(factor_after(0.393_701, 1.0 / 0.393_701 * (1.0 + 1.0e-12)), 1.0, "a hair from 1 is 1");
    assert_eq!(factor_after(2.0, 10.0), 20.0);
}

#[test]
fn a_factor_that_would_be_no_usable_number_is_the_ratio_alone() {
    assert_eq!(factor_after(1.0e300, 1.0e300), 1.0e300, "an overflow");
    assert_eq!(factor_after(1.0e-300, 1.0e-300), 1.0e-300, "an underflow");
    assert_eq!(factor_after(1.0e6, 48.0), 48.0, "past the cap for a length");
}

/// No coordinate, side or diagonal of the shapes in a box is more than its reach.
#[test]
fn the_reach_of_a_box_is_its_far_side_or_its_diagonal() {
    let of = |x0: f64, y0: f64, x1: f64, y1: f64| reach(&Rect { x0, y0, x1, y1 });
    assert_eq!(of(2.0, 1.0, 5.0, 5.0), 5.0);
    assert_eq!(of(-9.0, 1.0, -6.0, 5.0), 9.0, "left of the page");
    assert_eq!(of(0.0, 0.0, 3.0, 4.0), 5.0, "a line across the box is longer than its sides");
}

/// The scaling of shapes copied at 1 to 1 and pasted at 1 to 48.
fn by_48() -> Scaling {
    let page = |drawing: &str| {
        let sheet = diacraft_testkit::build::PageBuilder::new().cell("PageScale", "1").cell("DrawingScale", drawing).cell("DrawingScaleType", "3");
        diacraft_testkit::build::DocBuilder::new().page(1, sheet).build()
    };
    Scaling::of_paste((&page("1"), 1), (&page("48"), 1), 10.0)
}

/// A plain length is scaled in the unit it is held in; a formula and a text are left.
#[test]
fn a_length_held_as_a_number_is_scaled_and_a_formula_is_not() {
    let scaled = scaled_length(Cell::constant(Value::from_text("0.25")).with_unit("MM"), &by_48()).unwrap();
    assert_eq!((scaled.value.as_ref().and_then(Value::number), scaled.unit.as_deref()), (Some(12.0), Some("MM")));
    assert!(scaled_length(Cell::with_formula("Width*0.5", Some(Value::from_text("1"))), &by_48()).is_none());
    assert!(scaled_length(Cell::constant(Value::from_text("Strip")), &by_48()).is_none());
}

/// Of the formulas only the text block's own form, a length from the box's edge, has that length scaled.
#[test]
fn a_length_from_the_edge_of_the_box_is_scaled_in_its_formula() {
    let text = |source: &str| {
        let held = Cell::with_formula(source, Some(Value::from_text("1"))).with_unit("IN");
        scaled_from_edge(&held, &by_48()).and_then(|cell| cell.formula.text().map(str::to_owned))
    };
    assert_eq!(text("Height-0.1").as_deref(), Some("Height-4.8"));
    assert_eq!(text("Width-0.25").as_deref(), Some("Width-12"));
    for other in ["Height*0.5", "Height-Geometry1.Y2", "(Height+Geometry2.Y1)*0.5", "Height", "Angle-0.1"] {
        assert_eq!(text(other), None, "{other}");
    }
}
