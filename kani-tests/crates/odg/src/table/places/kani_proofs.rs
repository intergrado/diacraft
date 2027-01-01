//! Kani proofs of the places that the cells of a table hold ([`owners`]).
//!
//! **Each place of a grid belongs to at most one cell**, by induction over the cells: [`owners`] calls [`take`] for each in order, and a call takes free places alone, whatever the calls before it did, or refuses the grid. That is
//! proved for each grid of up to 4 by 4, and the whole of [`owners`], which numbers the cells and goes on or ends, for two cells on one row of three.

use super::*;

/// The most rows and columns of a grid under proof of one step: a cell in the middle has a neighbour on each side, and two spans can meet at a corner, along an edge and one inside the other.
const SIDE: usize = 4;

/// The rows and the columns of the grid under proof of the whole of [`owners`]. They differ, so that a row taken for a column shows.
const WHOLE: (usize, usize) = (1, 3);

/// Any span, of any numbers.
fn any_span() -> Span {
    Span { row: kani::any(), column: kani::any(), rows: kani::any(), columns: kani::any() }
}

/// A number below `most`.
fn below(most: usize) -> usize {
    kani::any_where(|at: &usize| *at < most)
}

/// Whether the span covers at least a place and none outside the grid, in numbers that no sum passes.
fn is_inside(span: Span, (rows, columns): (usize, usize)) -> bool {
    let end = |from: u32, count: u32| u64::from(from) + u64::from(count);
    (span.rows >= 1) & (span.columns >= 1) & (end(span.row, span.rows) <= rows as u64) & (end(span.column, span.columns) <= columns as u64)
}

fn covers(span: Span, row: usize, column: usize) -> bool {
    let holds = |from: u32, count: u32, at: usize| (u64::from(from) <= at as u64) & ((at as u64) < u64::from(from) + u64::from(count));
    holds(span.row, span.rows, row) & holds(span.column, span.columns, column)
}

/// [`take`] for **every** grid of up to 4 by 4 places, whichever of them are held, and each span of any numbers of 32 bits: it is taken just where it lies in the grid and all its places are free. They are its own then, and no other
/// place changes. No sum goes round.
#[kani::proof]
#[kani::unwind(5)] // A span has four rows and four columns at the most.
fn a_cell_takes_the_places_it_covers_where_all_are_free_and_is_refused_else() {
    let size = (1 + below(SIDE), 1 + below(SIDE));
    // One by one: an array of them is made in a loop, which would have to be unwound with the others.
    let any = || kani::any::<Option<u32>>();
    let before: [Option<u32>; SIDE * SIDE] =
        [any(), any(), any(), any(), any(), any(), any(), any(), any(), any(), any(), any(), any(), any(), any(), any()];
    let (mut held, number, span) = (before, kani::any(), any_span());
    let taken = take(&mut held[..size.0 * size.1], (size.0 as u32, size.1 as u32), number, span).is_some();
    let inside = is_inside(span, size);
    let mut free = inside;
    if inside {
        for row in span.row..span.row + span.rows {
            for column in span.column..span.column + span.columns {
                free &= before[row as usize * size.1 + column as usize].is_none();
            }
        }
    }
    assert!(taken == free);
    // Any one place stands for all of them.
    let (row, column) = (below(size.0), below(size.1));
    let place = row * size.1 + column;
    let is_covered = covers(span, row, column);
    assert!(!taken | (held[place] == if is_covered { Some(number) } else { before[place] }));
    kani::cover!(taken & (span.rows == 4) & (span.columns == 4), "one cell over the whole grid");
    kani::cover!(taken & (span.rows == 2) & (span.columns == 3), "a cell of two rows and three columns");
    kani::cover!(inside & !taken, "a cell over a place of another");
    kani::cover!(!inside & span.row.checked_add(span.rows).is_none(), "an end past 32 bits");
}

/// [`owners`] for **every** two spans on one row of three, of numbers up to one more than its longer side, since [`take`] refuses each larger one: a grid just where both lie in it and have no place in common, and each place has the span that covers it, or none.
#[kani::proof]
#[kani::unwind(4)] // The grid has three places.
fn each_place_of_a_grid_belongs_to_one_cell_at_the_most_and_no_cell_leaves_it() {
    let number = || u32::from(kani::any_where(|number: &u8| *number <= 4));
    let span = || Span { row: number(), column: number(), rows: number(), columns: number() };
    let spans = [span(), span()];
    let held = owners(&spans, WHOLE.0 as u32, WHOLE.1 as u32);
    let inside = is_inside(spans[0], WHOLE) & is_inside(spans[1], WHOLE);
    let ends_before = |a: u32, count: u32, b: u32| u64::from(a) + u64::from(count) <= u64::from(b);
    let apart = |a: Span, b: Span| ends_before(a.row, a.rows, b.row) | ends_before(a.column, a.columns, b.column);
    assert!(held.is_some() == (inside & (apart(spans[0], spans[1]) | apart(spans[1], spans[0]))));
    // Any one place stands for all of them.
    let (row, column) = (below(WHOLE.0), below(WHOLE.1));
    let covered = [covers(spans[0], row, column), covers(spans[1], row, column)];
    if let Some(held) = &held {
        assert!(held.len() == WHOLE.0 * WHOLE.1);
        let owner = held[row * WHOLE.1 + column];
        let expected = match covered {
            [true, _] => Some(0),
            [_, true] => Some(1),
            _ => None,
        };
        assert!(owner == expected);
        kani::cover!(owner == Some(1), "a place of the second cell");
        kani::cover!(owner.is_none(), "a place of no cell");
        kani::cover!(
            (spans[0].column == 1) & (spans[0].columns == 2) & (spans[1].columns == 1),
            "two cells fill the grid, the second before the first"
        );
    }
    kani::cover!(held.is_none() & inside, "two cells that share a place");
}
