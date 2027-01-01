use super::*;
use crate::held::odf::{CellMark, MemberMark};

fn mark() -> TableMark {
    TableMark {
        rows: 2,
        columns: 3,
        column_widths: vec![1.0, 2.5, 0.0],
        row_heights: vec![0.25, 0.125],
        row_growth: Vec::new(),
        open_columns: Vec::new(),
        open_rows: false,
        looks: Stamp(7),
        words: Stamp(9),
    }
}

fn holding(held: impl IntoIterator<Item = Held>) -> OdfShape {
    OdfShape { held: held.into_iter().collect(), ..OdfShape::default() }
}

/// The first held value of `mark` with the attribute `name` set to `text`.
fn with(name: &str, text: &str) -> OdfShape {
    let [mut tracks, words] = mark().held();
    tracks.attrs = RawAttrs::from_pairs(tracks.attrs.iter().map(|(held_name, value)| (held_name, if held_name == name { text } else { value })));
    holding([tracks, words])
}

#[test]
fn a_mark_reads_back_what_it_holds_among_other_values() {
    let other = Held { group: HeldGroup::Fill, stamp: None, attrs: RawAttrs::new(), kept: Passthrough::new() };
    let [tracks, words] = mark().held();
    let odf = holding([other, tracks, words]);
    assert_eq!(TableMark::of(&odf), Some(mark()));
}

#[test]
fn a_mark_whose_tracks_do_not_read_is_none() {
    for (name, text) in
        [("columns", "4"), ("rows", "0"), ("column-widths", "1 -1 2"), ("column-widths", "1 NaN 2"), ("row-heights", "0.25"), ("row-heights", "")]
    {
        assert_eq!(TableMark::of(&with(name, text)), None, "{name} {text}");
    }
}

#[test]
fn a_mark_needs_both_its_values() {
    let [tracks, words] = mark().held();
    assert_eq!(TableMark::of(&holding([tracks])), None);
    assert_eq!(TableMark::of(&holding([words])), None);
    assert_eq!(TableMark::of(&holding([])), None);
}

#[test]
fn a_members_mark_is_no_tables() {
    let cell = MemberMark::Cell(CellMark { row: 0, column: 0, rows_spanned: 1, columns_spanned: 1, old_height: None });
    assert_eq!(TableMark::of(&holding([cell.held()])), None);
    assert_eq!(TableMark::of(&holding([MemberMark::Lines.held()])), None);
}

#[test]
fn a_mark_reads_back_the_tracks_that_state_no_size() {
    let open = TableMark { open_columns: vec![None, Some(1), Some(3)], open_rows: true, ..mark() };
    assert_eq!(TableMark::of(&holding(open.held())), Some(open));
}
