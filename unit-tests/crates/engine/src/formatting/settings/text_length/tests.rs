//! The lengths of a text by their keys and their cells.

use std::collections::BTreeSet;

use super::*;

/// Each length has a key and a cell of its own, and a margin stands in `MARGINS` where `MARGIN_CELLS` has its cell.
#[test]
fn each_length_has_a_key_and_a_cell_of_its_own() {
    let keys: BTreeSet<_> = TextLength::ALL.iter().map(|length| length.key()).collect();
    let cells: BTreeSet<_> = TextLength::ALL.iter().map(|length| length.cell()).collect();
    assert_eq!((keys.len(), cells.len()), (TextLength::ALL.len(), TextLength::ALL.len()));
    assert_eq!(TextLength::MARGINS.map(|length| length.cell().1), crate::formatting::settings::MARGIN_CELLS);
}
