//! The order in which Tab goes through the cells of a table: the order of the cells, which leaves out covered places.

/// The cell after `at` among `cells` cells, or `None` after the last one and for a number that is no cell.
pub fn next(cells: usize, at: usize) -> Option<usize> {
    let after = at.checked_add(1)?;
    (after < cells).then_some(after)
}

/// The cell before `at` among `cells` cells, or `None` before the first one and for a number that is no cell.
pub fn previous(cells: usize, at: usize) -> Option<usize> {
    if at >= cells {
        return None;
    }
    at.checked_sub(1)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/table/tab_order/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/odg/src/table/tab_order/kani_proofs.rs"]
mod kani_proofs;
