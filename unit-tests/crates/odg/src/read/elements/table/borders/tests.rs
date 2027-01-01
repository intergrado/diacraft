//! Which cell's line an edge shows, and which edges have one.

use super::{BOTTOM, LEFT, Places, RIGHT, Side, later_wins, shown};
use crate::read::styling::styles::table_styles::Line;
use crate::table::{Axis, Dash, Pen};

fn side(width: i64, colour: &str) -> Option<Side> {
    Some(Side { line: Line { width, dash: Dash::default(), double: false, colour: colour.into() }, widths: None })
}

fn pens(rows: usize, columns: usize, owner: &[usize], sides: &[[Option<Side>; 4]]) -> Vec<Pen> {
    Places { rows, columns, owner, sides }.pens()
}

/// `(colour, down, edge, from, to)` of every run.
fn runs(pens: &[Pen]) -> Vec<(&str, bool, u32, u32, u32)> {
    pens.iter().flat_map(|pen| pen.runs.iter().map(move |run| (&*pen.colour, run.axis == Axis::Down, run.edge, run.from, run.to))).collect()
}

#[test]
fn any_line_beats_none_and_the_wider_one_wins() {
    assert_eq!(later_wins(None, None), None);
    assert_eq!(later_wins(Some((0, false)), None), Some(false));
    assert_eq!(later_wins(None, Some((1, false))), Some(true));
    assert_eq!(later_wins(Some((9, false)), Some((8, false))), Some(false));
    assert_eq!(later_wins(Some((8, false)), Some((9, false))), Some(true));
}

#[test]
fn at_one_width_a_single_line_beats_a_double_and_else_the_later_cell_wins() {
    assert_eq!(later_wins(Some((8, false)), Some((8, true))), Some(false));
    assert_eq!(later_wins(Some((8, true)), Some((8, false))), Some(true));
    assert_eq!(later_wins(Some((8, false)), Some((8, false))), Some(true));
    assert_eq!(later_wins(Some((8, true)), Some((8, true))), Some(true));
}

#[test]
fn a_shared_edge_has_the_line_of_one_cell() {
    let mut left: [Option<Side>; 4] = Default::default();
    let mut right: [Option<Side>; 4] = Default::default();
    left[RIGHT] = side(20, "#FF0000");
    right[LEFT] = side(20, "#0000FF");
    let pens = pens(1, 2, &[0, 1], &[left, right]);
    assert_eq!(runs(&pens), [("#0000FF", true, 1, 0, 1)]);
}

#[test]
fn a_merged_cell_has_no_line_inside_and_equal_pieces_make_one_run() {
    let all = |colour: &str| [side(20, colour), side(20, colour), side(20, colour), side(20, colour)];
    let merged = pens(2, 2, &[0, 0, 0, 0], &[all("#000000")]);
    assert_eq!(runs(&merged), [("#000000", false, 0, 0, 2), ("#000000", false, 2, 0, 2), ("#000000", true, 0, 0, 2), ("#000000", true, 2, 0, 2),]);
}

#[test]
fn each_piece_of_a_merged_cells_edge_is_decided_by_itself() {
    let mut tall: [Option<Side>; 4] = Default::default();
    tall[RIGHT] = side(20, "#FF0000");
    let mut thin: [Option<Side>; 4] = Default::default();
    thin[LEFT] = side(10, "#00FF00");
    let mut wide: [Option<Side>; 4] = Default::default();
    wide[LEFT] = side(30, "#0000FF");
    let pens = pens(2, 2, &[0, 1, 0, 2], &[tall, thin, wide]);
    assert_eq!(runs(&pens), [("#FF0000", true, 1, 0, 1), ("#0000FF", true, 1, 1, 2)]);
}

#[test]
fn a_double_line_has_two_strokes_the_inner_one_toward_its_cell() {
    let mut top: [Option<Side>; 4] = Default::default();
    top[BOTTOM] = Some(Side { line: Line { width: 90, dash: Dash::default(), double: true, colour: "#000000".into() }, widths: None });
    let pens = pens(2, 1, &[0, 1], &[top, Default::default()]);
    let offsets: Vec<f64> = pens.iter().flat_map(|p| p.runs.iter().map(|r| r.offset)).collect();
    // The cell that states the line is above the edge, so its inner stroke is the upper one.
    assert_eq!(offsets.len(), 2);
    assert!(offsets[0] < 0.0 && offsets[1] > 0.0, "{offsets:?}");
}

#[test]
fn no_line_is_shown_inside_one_cell() {
    let line = Some((8, false));
    assert_eq!(shown((Some(3), line), (Some(3), line)), None);
    assert_eq!(shown((None, None), (None, None)), None);
    assert_eq!(shown((Some(3), line), (Some(4), None)), Some(false));
    assert_eq!(shown((None, None), (Some(0), line)), Some(true));
}
