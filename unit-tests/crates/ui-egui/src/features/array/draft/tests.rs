use super::*;

#[test]
fn it_opens_between_centers_with_2_rows_at_half_an_inch_and_3_columns_at_an_inch() {
    let d = Draft::starting(Unit::Inch, 1.0, 0.5);
    assert_eq!(
        (d.rows.as_str(), d.row_spacing.as_str(), d.columns.as_str(), d.column_spacing.as_str(), d.edges, d.match_rotation),
        ("2", "0.5 in", "3", "1 in", false, false)
    );
}

#[test]
fn a_metric_page_opens_at_10_mm_and_25_mm() {
    let d = Draft::starting(Unit::Millimetre, 25.0 / 25.4, 10.0 / 25.4);
    assert_eq!((d.row_spacing.as_str(), d.column_spacing.as_str()), ("10 mm", "25 mm"));
}

#[test]
fn the_rows_are_spaced_by_the_height_and_the_columns_by_the_width() {
    let d = Draft::starting(Unit::Inch, 2.0, 0.75);
    assert_eq!((d.row_spacing.as_str(), d.column_spacing.as_str()), ("0.75 in", "2 in"));
    // A level line has no height, and that is offered: it is the size.
    let d = Draft::starting(Unit::Inch, 2.0, 0.0);
    assert_eq!((d.row_spacing.as_str(), d.column_spacing.as_str()), ("0 in", "2 in"));
}
