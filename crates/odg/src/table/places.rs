//! Which cell holds each place of a table's grid, worked out from the cells' spans.

/// The most places of a grid that is looked into. A table of the most cells has far fewer, whatever its spans; a grid past it is no table.
pub(crate) const MOST_PLACES: usize = 1_000_000;

/// The places a cell takes: its top left place, and the rows and columns it covers, each at least 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    pub row: u32,
    pub column: u32,
    pub rows: u32,
    pub columns: u32,
}

/// For each place of a grid of `rows` by `columns`, row by row and in a row from the left, the number of the span that holds it, or `None` for a place no span holds.
///
/// `None` for the whole grid when a span leaves it, covers nothing, or shares a place with another, when there are more spans than 32 bits count, or when the grid has no place or too many.
pub fn owners(spans: &[Span], rows: u32, columns: u32) -> Option<Vec<Option<u32>>> {
    let places = usize::try_from(rows).ok()?.checked_mul(usize::try_from(columns).ok()?)?;
    if places == 0 || places > MOST_PLACES {
        return None;
    }
    let mut held: Vec<Option<u32>> = vec![None; places];
    for (number, span) in spans.iter().enumerate() {
        take(&mut held, (rows, columns), u32::try_from(number).ok()?, *span)?;
    }
    Some(held)
}

/// Gives the span `number` the places that it covers in the grid `held`, or `None` when it leaves the grid, covers nothing or meets a place that is held: some of the places may then be its own already.
fn take(held: &mut [Option<u32>], (rows, columns): (u32, u32), number: u32, span: Span) -> Option<()> {
    let (last_row, last_column) = (span.row.checked_add(span.rows)?, span.column.checked_add(span.columns)?);
    if span.rows == 0 || span.columns == 0 || last_row > rows || last_column > columns {
        return None;
    }
    for row in span.row..last_row {
        for column in span.column..last_column {
            let at = usize::try_from(row).ok()?.checked_mul(usize::try_from(columns).ok()?)?.checked_add(usize::try_from(column).ok()?)?;
            let place = held.get_mut(at)?;
            if place.is_some() {
                return None;
            }
            *place = Some(number);
        }
    }
    Some(())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/table/places/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/odg/src/table/places/kani_proofs.rs"]
mod kani_proofs;
