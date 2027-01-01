//! The lines of the vectors: one for each piece of an edge, joined into runs.

use super::support::*;

/// The white lines of the template of the vectors over a full grid.
fn full(rows: u32, columns: u32) -> Vec<String> {
    let across = (0..=rows).map(|edge| format!("#ffffff 0.35 across {edge} 0..{columns}"));
    let down = (0..=columns).map(|edge| format!("#ffffff 0.35 down {edge} 0..{rows}"));
    let mut lines: Vec<String> = across.chain(down).collect();
    lines.sort();
    lines
}

#[test]
fn v1_equal_pieces_in_a_straight_line_are_one_run() {
    assert_eq!(lines(&grid("7cm", "3cm", V1)), full(2, 2));
    assert_eq!(grid("7cm", "3cm", V1).pens.len(), 1);
}

#[test]
fn v7_the_wider_line_of_two_neighbours_is_drawn() {
    let expected = sorted(&[
        "#ff0000 0.62 across 0 0..1",
        "#ff0000 0.62 across 1 0..1",
        "#ff0000 0.62 down 0 0..1",
        "#ff0000 0.62 down 1 0..1",
        "#ffffff 0.35 across 0 1..2",
        "#ffffff 0.35 across 1 1..2",
        "#ffffff 0.35 across 2 0..2",
        "#ffffff 0.35 down 0 1..2",
        "#ffffff 0.35 down 1 1..2",
        "#ffffff 0.35 down 2 0..2",
    ]);
    assert_eq!(lines(&grid("4cm", "2cm", V7)), expected);
}

#[test]
fn v8_widths_a_double_line_and_dashes() {
    let expected = sorted(&[
        "#ff0000 0.62 across 0 0..1",
        "#ff0000 0.62 down 0 0..1",
        "#ff0000 0.62 across 1 0..1",
        "#ff0000 0.62 down 1 1..3",
        "#ff0000 0.62 down 2 1..3",
        "#ff0000 0.62 across 2 1..2",
        "#ff0000 0.62 across 3 1..2",
        "#0000ff 1.25 across 0 1..2",
        "#0000ff 1.25 down 1 0..1",
        "#0000ff 1.25 down 2 0..1",
        "#0000ff 1.25 across 1 1..2",
        "#00aa00 0.62 across 2 0..1 off -0.62",
        "#00aa00 0.62 across 2 0..1 off 0.62",
        "#aa00aa 0.62 across 3 0..1 Dashed",
    ]);
    assert_eq!(lines(&grid("4cm", "3cm", V8)), expected);
}

#[test]
fn v9_a_merged_cell_has_no_line_inside() {
    let expected = sorted(&[
        "#ffffff 0.35 across 0 0..3",
        "#ffffff 0.35 across 1 0..2",
        "#ffffff 0.35 across 2 0..2",
        "#ffffff 0.35 across 3 0..3",
        "#ffffff 0.35 down 0 0..3",
        "#ffffff 0.35 down 1 1..3",
        "#ffffff 0.35 down 2 0..3",
        "#ffffff 0.35 down 3 0..3",
    ]);
    assert_eq!(lines(&grid("9cm", "3cm", V9)), expected);
}

#[test]
fn v17_at_one_width_the_later_cell_wins() {
    let expected = sorted(&[
        "#ff0000 0.62 across 0 0..1",
        "#ff0000 0.62 down 0 0..1",
        "#ff0000 0.62 across 0 2..3",
        "#ff0000 0.62 down 2 0..1",
        "#ff0000 0.62 down 3 0..1",
        "#ff0000 0.62 across 1 1..2",
        "#ff0000 0.62 across 2 1..2",
        "#ff0000 0.62 down 1 1..2",
        "#0000ff 0.62 across 0 1..2",
        "#0000ff 0.62 down 1 0..1",
        "#0000ff 0.62 across 1 0..1",
        "#0000ff 0.62 across 2 0..1",
        "#0000ff 0.62 down 0 1..2",
        "#0000ff 0.62 across 1 2..3",
        "#0000ff 0.62 across 2 2..3",
        "#0000ff 0.62 down 2 1..2",
        "#0000ff 0.62 down 3 1..2",
    ]);
    assert_eq!(lines(&grid("6cm", "2cm", V17)), expected);
}
