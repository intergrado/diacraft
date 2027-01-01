use super::*;

#[test]
fn a_comment_without_an_end_costs_the_rest_of_its_paragraph() {
    assert_eq!(open_comment_bytes("a <!-- b --> c"), 0);
    assert_eq!(open_comment_bytes("a<!--b"), 6);
    assert_eq!(open_comment_bytes("a<!--b\n\n<!--c<!--"), 6 + 2 * 9);
    // What stands before the last end is read once: "-->" and the mark after it are left.
    assert_eq!(open_comment_bytes("<!--<!--x--><!--"), 7);
}

#[test]
fn a_text_that_only_opens_comments_is_not_read() {
    assert!(may_be_read(&"a <!-- b --> ".repeat(5_000)));
    assert!(may_be_read(&"a<!--".repeat(500)));
    assert!(!may_be_read(&"a<!--".repeat(13_000)));
}

#[test]
fn what_looks_like_a_table_is_counted_before_a_cell_is_made() {
    assert_eq!(seeming_cells("a|b\n-|-\nc|d\ne|f\n\ng|h"), 3 * 2);
    assert_eq!(seeming_cells("> |a|b|\n> |:-|-:|\n> |c|d|"), 2 * 4);
    assert_eq!(seeming_cells("a\n---\nb|c"), 0);
    // 63 columns and a row for each two characters: the reader would make 260,000 cells.
    let wide = format!("{}\n{}\n{}", "|".repeat(64), "-|".repeat(63), "|\n".repeat(30_000));
    assert_eq!(seeming_cells(&wide), 63 * 30_001);
    assert!(!may_be_read(&wide));
}
