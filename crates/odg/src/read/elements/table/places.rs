//! Counts and places of a table's grid, over plain values.

/// What one element of a row says: whether it is a `table:covered-table-cell`, and the columns and rows it spans.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Stated {
    pub covered: bool,
    pub columns: u64,
    pub rows: u64,
}

/// A cell of the grid: where it begins and what it covers. `element` is the place of the element that stands for it, when there is one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Placed {
    pub row: usize,
    pub column: usize,
    pub rows: usize,
    pub columns: usize,
    pub element: Option<usize>,
}

/// `total + more`, stopping one past `limit`, which is all a caller needs to know that the limit is past.
pub(super) fn counted(total: u64, more: u64, limit: u64) -> u64 {
    total.saturating_add(more).min(limit.saturating_add(1))
}

/// `columns` times `rows`, stopping one past `limit`.
pub(super) fn places(columns: u64, rows: u64, limit: u64) -> u64 {
    columns.saturating_mul(rows).min(limit.saturating_add(1))
}

/// The grid of `columns` tracks across: `stated[row * columns + column]` is what the element at that place says. Every place goes to exactly one cell and no cell
/// leaves the grid. The cells are in the order of the elements; `owner[place]` is the cell of each place.
pub(super) fn place(stated: &[Option<Stated>], columns: usize) -> (Vec<Placed>, Vec<usize>) {
    let rows = stated.len().checked_div(columns).unwrap_or(0);
    let mut owner = vec![usize::MAX; rows * columns];
    let mut cells = Vec::new();
    for at in 0..owner.len() {
        if owner.get(at).copied() == Some(usize::MAX) {
            let cell = begin(&mut owner, (rows, columns), (at, stated.get(at).copied().flatten()), cells.len());
            cells.push(cell);
        }
    }
    (cells, owner)
}

/// The cell that begins at the place `at`, which no cell owns yet, by what the element there says: it takes the places that it covers, and is the cell `number` of the grid. Its span is one place where it runs past an edge or
/// over a place of another cell.
fn begin(owner: &mut [usize], (rows, columns): (usize, usize), (at, said): (usize, Option<Stated>), number: usize) -> Placed {
    let (row, column) = (at / columns, at % columns);
    let span = said.filter(|s| !s.covered).map_or((1, 1), |s| fits(s, (row, column), (rows, columns)));
    let span = if free(owner, columns, (row, column), span) { span } else { (1, 1) };
    for r in row..row + span.0 {
        for c in column..column + span.1 {
            if let Some(slot) = owner.get_mut(r * columns + c) {
                *slot = number;
            }
        }
    }
    Placed { row, column, rows: span.0, columns: span.1, element: said.map(|_| at) }
}

/// The rows and columns a span covers from `from`: both 1 when it runs past an edge.
fn fits(said: Stated, from: (usize, usize), size: (usize, usize)) -> (usize, usize) {
    let within = |span: u64, from: usize, size: usize| usize::try_from(span).ok().filter(|s| *s <= size.saturating_sub(from));
    match (within(said.rows, from.0, size.0), within(said.columns, from.1, size.1)) {
        (Some(rows), Some(columns)) => (rows, columns),
        _ => (1, 1),
    }
}

/// Whether no cell owns a place of the span.
fn free(owner: &[usize], columns: usize, from: (usize, usize), span: (usize, usize)) -> bool {
    (from.0..from.0 + span.0).all(|r| (from.1..from.1 + span.1).all(|c| owner.get(r * columns + c) == Some(&usize::MAX)))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/read/elements/table/places/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/odg/src/read/elements/table/places/kani_proofs.rs"]
mod kani_proofs;
