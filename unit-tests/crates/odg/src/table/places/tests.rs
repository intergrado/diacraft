use super::*;

fn span(row: u32, column: u32, rows: u32, columns: u32) -> Span {
    Span { row, column, rows, columns }
}

#[test]
fn each_place_names_the_span_that_holds_it() {
    let held = owners(&[span(0, 0, 2, 1), span(0, 1, 1, 2), span(1, 1, 1, 1)], 2, 3);
    assert_eq!(held, Some(vec![Some(0), Some(1), Some(1), Some(0), Some(2), None]));
}

#[test]
fn spans_that_leave_the_grid_overlap_or_cover_nothing_are_no_grid() {
    for spans in
        [vec![span(0, 0, 3, 1)], vec![span(0, 2, 1, 2)], vec![span(0, 0, 1, 2), span(0, 1, 1, 1)], vec![span(0, 0, 0, 1)], vec![span(0, 0, 1, 0)]]
    {
        assert_eq!(owners(&spans, 2, 3), None, "{spans:?}");
    }
    assert_eq!(owners(&[span(u32::MAX, 0, 2, 1)], 2, 3), None);
}

#[test]
fn a_grid_with_no_place_or_too_many_is_no_grid() {
    assert_eq!(owners(&[], 0, 3), None);
    assert_eq!(owners(&[], 3, 0), None);
    assert_eq!(owners(&[], 2_000_000_000, 2_000_000_000), None);
    assert_eq!(owners(&[], 1_001, 1_000), None);
}
