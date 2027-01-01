//! The columns, rows, spans and repeats of the vectors, and the sizes scaled to the frame.

use super::support::*;

#[test]
fn v1_two_columns_and_two_rows_that_fill_their_frame() {
    let g = grid("7cm", "3cm", V1);
    assert_eq!((sizes(&g.columns.shown), sizes(&g.rows.shown)), (vec![30.0, 40.0], vec![10.0, 20.0]));
    assert_eq!((sizes(&g.columns.stated), sizes(&g.rows.stated)), (vec![30.0, 40.0], vec![10.0, 20.0]));
    assert_eq!(places(&g), [(0, 0, 1, 1), (0, 1, 1, 1), (1, 0, 1, 1), (1, 1, 1, 1)]);
    assert_eq!(all_words(&g), ["Ab", "Cd", "Ef", ""]);
    assert!(g.cells.last().is_some_and(|c| c.words.text.is_none()), "a cell without characters has no text");
}

#[test]
fn v2_the_tracks_are_scaled_to_the_frame_and_keep_their_stated_sizes() {
    let g = grid("14cm", "1.5cm", V2);
    assert_eq!((sizes(&g.columns.shown), sizes(&g.rows.shown)), (vec![60.0, 80.0], vec![5.0, 10.0]));
    assert_eq!((sizes(&g.columns.stated), sizes(&g.rows.stated)), (vec![30.0, 40.0], vec![10.0, 20.0]));
    assert_eq!(all_words(&g), ["Ab", "Cd", "Ef", "Gh"]);
}

#[test]
fn v3_no_row_is_higher_than_the_frame_gives_it_at_opening() {
    let g = grid("4cm", "2cm", V3);
    assert_eq!(sizes(&g.rows.shown), [3.33, 16.67]);
    assert_eq!(sizes(&g.rows.stated), [2.0, 10.0]);
}

#[test]
fn v4_rows_that_add_up_to_more_than_the_frame_shrink() {
    let g = grid("4cm", "3cm", V4);
    assert_eq!(sizes(&g.rows.shown), [12.0, 6.0, 12.0]);
}

#[test]
fn v9_a_span_is_one_cell_and_its_covered_places_are_none() {
    let g = grid("9cm", "3cm", V9);
    assert_eq!(places(&g), [(0, 0, 1, 2), (0, 2, 3, 1), (1, 0, 1, 1), (1, 1, 1, 1), (2, 0, 1, 1), (2, 1, 1, 1)]);
    assert_eq!(all_words(&g), ["a", "b", "c", "d", "e", "f"]);
    assert_eq!(sizes(&g.columns.shown), [20.0, 30.0, 40.0]);
}

#[test]
fn v10_a_row_whose_places_are_all_covered_keeps_its_height() {
    let g = grid("6cm", "4cm", V10);
    assert_eq!(places(&g), [(0, 0, 2, 1), (0, 1, 2, 1), (2, 0, 1, 1), (2, 1, 1, 1)]);
    assert_eq!(sizes(&g.rows.shown), [10.0, 10.0, 20.0]);
}

#[test]
fn v15_a_span_past_the_last_column_or_row_counts_as_one() {
    let g = grid("4cm", "3cm", V15);
    assert_eq!(places(&g), [(0, 0, 1, 1), (0, 1, 1, 1), (1, 0, 1, 1), (1, 1, 1, 1), (2, 0, 1, 1), (2, 1, 1, 1)]);
    assert_eq!(all_words(&g), ["a", "", "b", "c", "", "d"]);
    assert_eq!(fills(&g), ["#ff0000", "#dddddd", "#0000ff", "#dddddd", "#dddddd", "#dddddd"]);
}

#[test]
fn v19_a_cell_over_two_rows_leaves_them_as_the_frame_gives_them() {
    let g = grid("6cm", "1cm", V19);
    assert_eq!(places(&g), [(0, 0, 2, 1), (0, 1, 1, 1), (1, 1, 1, 1)]);
    assert_eq!(sizes(&g.rows.shown), [5.0, 5.0]);
    assert_eq!(sizes(&g.rows.stated), [2.0, 2.0]);
}

#[test]
fn v20_repeats_and_header_rows_count_each_time() {
    let g = grid("6cm", "3cm", V20);
    assert_eq!(sizes(&g.columns.shown), [20.0, 20.0, 20.0]);
    assert_eq!(sizes(&g.rows.shown), [10.0, 10.0, 10.0]);
    assert_eq!(all_words(&g), ["x", "x", "y", "p", "", "", "p", "", ""]);
    assert_eq!(fills(&g), ["#dddddd"; 9]);
}

#[test]
fn v21_shares_and_a_row_without_a_height_take_what_the_frame_leaves() {
    let shares = r#"<style:style style:name="s1" style:family="table-column"><style:table-column-properties style:rel-column-width="1*"/></style:style><style:style style:name="s3" style:family="table-column"><style:table-column-properties style:rel-column-width="3*"/></style:style><style:style style:name="r0" style:family="table-row"><style:table-row-properties/></style:style>"#;
    let report = styled().auto(shares).page(&framed("10cm", "3cm", V21)).read().1;
    let g = only(&report);
    assert_eq!(sizes(&g.columns.shown), [20.0, 20.0, 60.0]);
    assert_eq!(sizes(&g.rows.shown), [20.0, 10.0]);
}

#[test]
fn v22_the_words_of_a_covered_cell_follow_those_of_the_cell_over_it() {
    let g = grid("6cm", "1cm", V22);
    assert_eq!(places(&g), [(0, 0, 1, 2)]);
    assert_eq!(all_words(&g), ["a\nz"]);
}
