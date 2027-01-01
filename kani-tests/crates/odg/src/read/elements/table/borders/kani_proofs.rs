//! Kani proofs of the line that a piece of an edge shows: [`shown`] and [`later_wins`].

use super::*;

/// The line that a cell states: its whole width, and whether it is double.
type Stated = Option<(i64, bool)>;

/// The line that an edge shows, of the two that its neighbours state.
fn line(earlier: Stated, later: Stated) -> Stated {
    if later_wins(earlier, later)? { later } else { earlier }
}

/// [`later_wins`] for **every** two lines: an edge has a line just where one of its neighbours states one, that line is stated, no line is wider than it, of two lines of one width a single one stands where there is one, and of two that are alike the later cell's
/// does, which says its color.
#[kani::proof]
fn an_edge_shows_the_wider_line_and_the_single_one_of_two_of_a_width() {
    let (earlier, later): (Stated, Stated) = kani::any();
    let now = line(earlier, later);
    assert!(now.is_some() == (earlier.is_some() | later.is_some()));
    if let (Some(now), Some(a), Some(b)) = (now, earlier, later) {
        assert!(now.0 == a.0.max(b.0));
        assert!((a.0 != b.0) | (now.1 == (a.1 & b.1)));
        assert!((a != b) | (later_wins(earlier, later) == Some(true)));
        kani::cover!((a.0 == b.0) & (a.1 != b.1), "a single and a double line of one width");
        kani::cover!((a == b) & a.1, "two double lines of one width");
        kani::cover!(a.0 > b.0, "a wider line of the earlier cell");
        kani::cover!(a.0 < b.0, "a wider line of the later cell");
    }
    // The table turned about shows a line of the same width and kind.
    assert!(line(later, earlier) == now);
    kani::cover!(now.is_none(), "an edge without a line");
}

/// [`shown`] for **every** two places: nothing inside a merged cell and outside the grid, and else the line of one of the two cells.
#[kani::proof]
fn an_edge_inside_a_merged_cell_shows_no_line() {
    let cells: [Option<usize>; 2] = kani::any();
    let (first, second): (Stated, Stated) = kani::any();
    let now = shown((cells[0], first), (cells[1], second));
    assert!(now == if cells[0] == cells[1] { None } else { later_wins(first, second) });
    assert!(!(now == Some(true)) | second.is_some());
    assert!(!(now == Some(false)) | first.is_some());
    kani::cover!((cells[0] == cells[1]) & cells[0].is_some() & first.is_some(), "an edge inside a merged cell");
    kani::cover!(cells[0].is_none() & (now == Some(true)), "the upper or the left edge of the table");
}
