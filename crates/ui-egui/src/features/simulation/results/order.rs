//! The order in which the rows of a table stand when it is sorted by a column.

use std::cmp::Ordering;

use diacraft_engine::simulation::Cell;

/// A cell by what it is compared as.
enum Key<'a> {
    Number(f64),
    Words(&'a str),
    Nothing,
}

/// The positions of `rows` in the order shown. `by` is the column and whether it runs down; none keeps the order of the process. Numbers sort as numbers, texts as texts, a
/// cell with nothing to tell stands last whichever way the column runs, and rows that are equal keep their order. The last `pinned` rows stay where they are.
pub(super) fn order(rows: &[Vec<Cell>], by: Option<(usize, bool)>, pinned: usize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..rows.len()).collect();
    let Some((column, is_descending)) = by else { return order };
    let keys: Vec<Key<'_>> = rows.iter().map(|row| key_of(row.get(column))).collect();
    let sorted = rows.len().saturating_sub(pinned);
    if let Some(free) = order.get_mut(..sorted) {
        free.sort_by(|&a, &b| compare(keys.get(a), keys.get(b), is_descending));
    }
    order
}
fn key_of(cell: Option<&Cell>) -> Key<'_> {
    match cell {
        Some(Cell::Count(count)) => Key::Number(*count as f64),
        Some(Cell::Time(number) | Cell::Money(number) | Cell::Share(number)) => Key::Number(*number),
        Some(Cell::Text(words)) if !words.is_empty() => Key::Words(words),
        Some(Cell::Text(_) | Cell::None) | None => Key::Nothing,
    }
}

fn compare(a: Option<&Key<'_>>, b: Option<&Key<'_>>, is_descending: bool) -> Ordering {
    let (a, b) = (a.unwrap_or(&Key::Nothing), b.unwrap_or(&Key::Nothing));
    let ways = |ordering: Ordering| if is_descending { ordering.reverse() } else { ordering };
    match (a, b) {
        (Key::Nothing, Key::Nothing) => Ordering::Equal,
        (Key::Nothing, _) => Ordering::Greater,
        (_, Key::Nothing) => Ordering::Less,
        (Key::Number(a), Key::Number(b)) => ways(a.total_cmp(b)),
        (Key::Words(a), Key::Words(b)) => ways(a.to_lowercase().cmp(&b.to_lowercase())),
        (Key::Number(_), Key::Words(_)) => ways(Ordering::Less),
        (Key::Words(_), Key::Number(_)) => ways(Ordering::Greater),
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/features/simulation/results/order/tests.rs"]
mod tests;
