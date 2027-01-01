//! What holds of any grid of up to 4 by 4 elements: each place has one cell, no cell leaves the grid, and a cell has the span that its element says just where nothing stands in its way.

use proptest::prelude::*;

use super::super::{Stated, place};

/// What an element says: spans of one, of a few places and of more than any side.
fn element() -> impl Strategy<Value = Option<Stated>> {
    let span = || prop_oneof![3 => Just(1u64), 4 => 2..=4u64, 1 => Just(u64::MAX)];
    let stated = (prop::bool::weighted(0.15), span(), span()).prop_map(|(covered, columns, rows)| Some(Stated { covered, columns, rows }));
    prop_oneof![1 => Just(None), 7 => stated]
}

/// The elements of a grid and its columns.
fn grid() -> impl Strategy<Value = (Vec<Option<Stated>>, usize)> {
    (1..=4usize, 1..=4usize).prop_flat_map(|(rows, columns)| (proptest::collection::vec(element(), rows * columns), Just(columns)))
}

/// The places of a span of `rows` and `columns` from the place `at`, or none when it runs past an edge of a grid of `places`.
fn under(at: usize, (rows, columns): (u64, u64), across: usize, places: usize) -> Option<Vec<usize>> {
    let (row, column) = (at / across, at % across);
    let (rows, columns) = (usize::try_from(rows).ok()?, usize::try_from(columns).ok()?);
    let is_inside = rows <= places / across - row && columns <= across - column;
    is_inside.then(|| (0..rows).flat_map(|r| (0..columns).map(move |c| at + r * across + c)).collect())
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 4096,
        failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn each_place_has_one_cell_and_each_cell_the_span_that_is_free_for_it((stated, across) in grid()) {
        let (cells, owner) = place(&stated, across);
        let mut held = vec![None; stated.len()];
        for (number, cell) in cells.iter().enumerate() {
            let at = cell.row * across + cell.column;
            let span = (cell.rows as u64, cell.columns as u64);
            let Some(places) = under(at, span, across, stated.len()) else { return Err(TestCaseError::fail(format!("{cell:?} leaves the grid"))) };
            for place in places {
                prop_assert_eq!(held[place].replace(number), None, "two cells at the place {}", place);
            }
            prop_assert_eq!(cell.element, stated[at].map(|_| at));
            // The places of the cells before it are the only ones that were not free when it began.
            let said = stated[at].filter(|said| !said.covered).map(|said| (said.rows, said.columns));
            let is_free = |said: &(u64, u64)| under(at, *said, across, stated.len()).is_some_and(|places| places.iter().all(|&place| owner[place] >= number));
            prop_assert_eq!(span, said.filter(is_free).unwrap_or((1, 1)), "{:?}", cell);
        }
        prop_assert_eq!(held, owner.into_iter().map(Some).collect::<Vec<_>>());
    }
}
