use super::*;

fn holding(held: Held) -> OdfShape {
    OdfShape { held: vec![held], ..OdfShape::default() }
}

fn cell(old_height: Option<f64>) -> CellMark {
    CellMark { row: 3, column: 1, rows_spanned: 2, columns_spanned: 4, old_height }
}

#[test]
fn a_cells_mark_and_the_lines_mark_read_back() {
    for mark in [MemberMark::Cell(cell(None)), MemberMark::Cell(cell(Some(0.375))), MemberMark::Lines] {
        assert_eq!(MemberMark::of(&holding(mark.held())), Some(mark));
    }
}

#[test]
fn a_cells_old_height_that_is_no_height_leaves_no_mark() {
    for text in ["-1", "NaN", "inf", "tall"] {
        let mut held = MemberMark::Cell(cell(None)).held();
        held.attrs.push("old-height", text);
        assert_eq!(MemberMark::of(&holding(held)), None, "{text}");
    }
}

#[test]
fn a_span_of_nothing_reads_as_one_place() {
    let mut held = MemberMark::Cell(cell(None)).held();
    held.attrs = RawAttrs::from_pairs(held.attrs.iter().map(|(name, value)| (name, if name.ends_with("-spanned") { "0" } else { value })));
    let read = MemberMark::of(&holding(held));
    assert!(matches!(read, Some(MemberMark::Cell(CellMark { rows_spanned: 1, columns_spanned: 1, .. }))), "{read:?}");
}

#[test]
fn a_shape_without_a_table_value_is_no_member() {
    assert_eq!(MemberMark::of(&OdfShape::default()), None);
}
