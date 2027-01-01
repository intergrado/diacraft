//! Counts and places of a table's grid, over small bounds.

mod any_grid;

use super::{Placed, Stated, counted, place, places};

const COVERED: Option<Stated> = Some(Stated { covered: true, columns: 1, rows: 1 });

fn cell(columns: u64, rows: u64) -> Option<Stated> {
    Some(Stated { covered: false, columns, rows })
}

fn placed(row: usize, column: usize, rows: usize, columns: usize, element: Option<usize>) -> Placed {
    Placed { row, column, rows, columns, element }
}

#[test]
fn a_sum_stops_one_past_the_limit() {
    assert_eq!(counted(3, 4, 10), 7);
    assert_eq!(counted(3, u64::MAX, 10), 11);
    assert_eq!(counted(u64::MAX, u64::MAX, u64::MAX), u64::MAX);
}

#[test]
fn places_stop_one_past_the_limit() {
    assert_eq!(places(100, 50, 5_000), 5_000);
    assert_eq!(places(2_000_000_000, 2_000_000_000, 5_000), 5_001);
    assert_eq!(places(u64::MAX, u64::MAX, 5_000), 5_001);
    assert_eq!(places(0, u64::MAX, 5_000), 0);
}

#[test]
fn a_span_covers_the_places_under_it() {
    let stated = [cell(2, 2), COVERED, cell(1, 1), COVERED, COVERED, None];
    let (cells, owner) = place(&stated, 3);
    assert_eq!(cells, [placed(0, 0, 2, 2, Some(0)), placed(0, 2, 1, 1, Some(2)), placed(1, 2, 1, 1, None)]);
    assert_eq!(owner, [0, 0, 1, 0, 0, 2]);
}

#[test]
fn a_covered_cell_that_no_span_covers_is_a_cell() {
    let (cells, _) = place(&[COVERED, cell(1, 1)], 2);
    assert_eq!(cells, [placed(0, 0, 1, 1, Some(0)), placed(0, 1, 1, 1, Some(1))]);
}

#[test]
fn a_span_past_an_edge_counts_as_one_in_both_directions() {
    let (cells, _) = place(&[cell(3, 1), None, None, None], 2);
    assert_eq!(cells.first(), Some(&placed(0, 0, 1, 1, Some(0))));
    let (cells, _) = place(&[cell(2, 3), None, None, None], 2);
    assert_eq!(cells.first(), Some(&placed(0, 0, 1, 1, Some(0))));
}

#[test]
fn of_two_spans_that_meet_the_first_stands() {
    // The second cell spans down into the place the third one's span would take across.
    let stated = [cell(1, 1), cell(1, 2), cell(2, 1), COVERED];
    let (cells, owner) = place(&stated, 2);
    assert_eq!(owner, [0, 1, 2, 1]);
    assert_eq!(cells.get(2), Some(&placed(1, 0, 1, 1, Some(2))));
}

/// Every grid of two by two places, each empty or with a span of up to three: each place has one cell and no cell leaves the grid.
#[test]
fn each_place_of_a_small_grid_has_one_cell_inside_it() {
    let mut states: Vec<Option<Stated>> = vec![None, COVERED];
    for columns in 1..=3 {
        for rows in 1..=3 {
            states.push(cell(columns, rows));
        }
    }
    let n = states.len();
    for code in 0..n.pow(4) {
        let stated: Vec<_> = (0..4u32).map(|at| states[(code / n.pow(at)) % n]).collect();
        let (cells, owner) = place(&stated, 2);
        for (at, &of) in owner.iter().enumerate() {
            let (row, column) = (at / 2, at % 2);
            let holders: Vec<usize> = cells
                .iter()
                .enumerate()
                .filter(|(_, c)| (c.row..c.row + c.rows).contains(&row) && (c.column..c.column + c.columns).contains(&column))
                .map(|(index, _)| index)
                .collect();
            assert_eq!(holders, [of], "{stated:?}");
        }
        assert!(cells.iter().all(|c| c.row + c.rows <= 2 && c.column + c.columns <= 2), "{stated:?}");
    }
}
