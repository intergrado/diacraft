//! Kani proofs of the counts and the places of a table's grid: [`counted`], [`places`] and [`place`].
//!
//! **Each place of a grid has one cell**, by induction over the places. [`place`] goes over them in order and calls [`begin`] for each that no cell owns yet, with the count of the cells before as its number. A call gives that
//! place a cell, takes free places alone and changes no other, whatever the calls before it did: that is proved here for each grid of up to 4 by 4. So after the last place each has the one cell that took it. The whole of [`place`]
//! puts its cells into a list of a length that the solver does not know, for which it has no memory; the tests go over grids of up to 4 by 4 with it.

use super::*;

/// The most rows and columns of a grid under proof of one step: a cell in the middle has a neighbour on each side, and two spans can meet at a corner, along an edge and one inside the other.
const SIDE: usize = 4;

/// Any element of a row, or none, with spans of `count`.
fn any_stated(count: impl Fn() -> u64) -> Option<Stated> {
    if kani::any() { Some(Stated { covered: kani::any(), columns: count(), rows: count() }) } else { None }
}

fn covers(cell: Placed, row: usize, column: usize) -> bool {
    (cell.row <= row) & (row < cell.row + cell.rows) & (cell.column <= column) & (column < cell.column + cell.columns)
}

/// A number below `most`.
fn below(most: usize) -> usize {
    kani::any_where(|at: &usize| *at < most)
}

/// [`counted`] for **every** three numbers: the sum, or one past the limit where the sum is past it. So a loop that adds the repeats of a file one after another knows for good that the limit is past, and nothing goes round.
#[kani::proof]
fn a_count_is_the_sum_or_one_past_the_limit() {
    let (total, more, limit): (u64, u64, u64) = kani::any();
    // Its reason: no count of a file may be that large, and one past it is no number.
    kani::assume(limit < u64::MAX);
    let sum = u128::from(total) + u128::from(more);
    let now = counted(total, more, limit);
    assert!(u128::from(now) == sum.min(u128::from(limit) + 1));
    assert!((now > limit) == (sum > u128::from(limit)));
    // A count past the limit stays there whatever comes after.
    assert!(!(total > limit) | (now == limit + 1));
    kani::cover!(now == limit, "the last count that is within the limit");
    kani::cover!(sum > u128::from(u64::MAX), "a sum that no 64 bits hold");
}

/// [`places`] for every two counts below 2^16 and every limit: the product, or one past the limit where that is past it.
#[kani::proof]
fn the_places_of_a_grid_are_the_product_or_one_past_the_limit() {
    let (columns, rows, limit): (u16, u16, u64) = kani::any();
    // Its reason: no count of a file may be that large, and one past it is no number.
    kani::assume(limit < u64::MAX);
    let product = u64::from(columns) * u64::from(rows);
    let now = places(columns.into(), rows.into(), limit);
    assert!(now == product.min(limit + 1));
    kani::cover!((now > limit) & (product > limit + 1), "a grid past the limit");
    kani::cover!((now <= limit) & (columns > 1) & (rows > 1), "a grid within it");
}

/// [`fits`] for **every** two spans and each place of each grid: both as they are said where neither runs past an edge, and else one place. So every span that is longer than the side does what one of the side and one more
/// does.
#[kani::proof]
fn a_span_past_an_edge_is_one_place_however_long_it_is() {
    let (rows, columns): (u64, u64) = kani::any();
    let size = (1 + below(SIDE), 1 + below(SIDE));
    let from = (below(size.0), below(size.1));
    let of = |rows: u64, columns: u64| fits(Stated { covered: false, columns, rows }, from, size);
    let span = of(rows, columns);
    let within = (rows <= (size.0 - from.0) as u64) & (columns <= (size.1 - from.1) as u64);
    assert!(span == if within { (rows as usize, columns as usize) } else { (1, 1) });
    assert!(span == of(rows.min(size.0 as u64 + 1), columns.min(size.1 as u64 + 1)));
    kani::cover!(span == (SIDE, SIDE), "the whole grid");
    kani::cover!(!within & (rows == u64::MAX) & (columns == 1), "a span that no grid holds");
}

/// [`begin`] for **every** grid of up to 4 by 4 places, whichever of them have a cell, each free place and each element with any span: the cell begins there, stays in the grid and takes the places that it covers, all of them
/// free before. No other place changes. It has the span that its element says where that is free, and else one place.
#[kani::proof]
#[kani::unwind(5)] // A span has four rows and four columns at the most.
fn a_cell_takes_the_free_places_of_its_span_and_no_other() {
    let (rows, columns) = (1 + below(SIDE), 1 + below(SIDE));
    let before: [usize; SIDE * SIDE] = kani::any();
    let mut owner = before;
    let (at, number) = (below(rows * columns), below(SIDE * SIDE));
    kani::assume(before[at] == usize::MAX);
    // An attribute that counts says 1 or more ([`count_of`]).
    let said = any_stated(|| kani::any_where(|count: &u64| *count > 0));
    let cell = begin(&mut owner[..rows * columns], (rows, columns), (at, said), number);
    assert!((cell.row * columns + cell.column == at) & (cell.element == said.map(|_| at)));
    assert!((cell.rows >= 1) & (cell.columns >= 1) & (cell.row + cell.rows <= rows) & (cell.column + cell.columns <= columns));
    // Any one place stands for all of them.
    let (row, column) = (below(rows), below(columns));
    let place = row * columns + column;
    assert!(owner[place] == if covers(cell, row, column) { number } else { before[place] });
    assert!(!covers(cell, row, column) | (before[place] == usize::MAX));
    let mut is_whole = false;
    if let Some(said) = said {
        let mut is_free = !said.covered & (said.rows <= (rows - cell.row) as u64) & (said.columns <= (columns - cell.column) as u64);
        if is_free {
            for r in cell.row..cell.row + said.rows as usize {
                for c in cell.column..cell.column + said.columns as usize {
                    is_free &= before[r * columns + c] == usize::MAX;
                }
            }
        }
        is_whole = is_free;
        assert!(!is_free | ((cell.rows as u64 == said.rows) & (cell.columns as u64 == said.columns)));
        kani::cover!((cell.rows == SIDE) & (cell.columns == SIDE), "one cell over the whole grid");
        kani::cover!(is_free & (cell.rows == 2) & (cell.columns == 3), "a cell of two rows and three columns");
        kani::cover!(
            !said.covered & (said.rows == 2) & (said.columns == 2) & (at == 0) & (rows == 2) & (columns == 2) & !is_free,
            "a span over a place that has a cell"
        );
    }
    assert!(is_whole | ((cell.rows == 1) & (cell.columns == 1)));
}
