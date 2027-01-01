//! The keys that move the choice in the grid.

use egui::Key;

/// What the grid and the list of the special characters are known as, to egui: each takes the keyboard and keeps the keys that move in it.
pub(super) const GRID_ID: &str = "symbol_grid_keys";
pub(super) const LIST_ID: &str = "symbol_special_keys";

/// The keys the grid takes.
pub(super) const GRID_KEYS: [Key; 8] =
    [Key::ArrowLeft, Key::ArrowRight, Key::ArrowUp, Key::ArrowDown, Key::Home, Key::End, Key::PageUp, Key::PageDown];

/// The cell chosen after `key`, in a grid of `len` cells, `per_row` to a row and `page_rows` rows to a page. With no cell chosen (`from` is
/// `None`), End goes to the last cell and every other key to the first. `None` for an empty grid or another key.
pub(super) fn moved(key: Key, from: Option<usize>, len: usize, per_row: usize, page_rows: usize) -> Option<usize> {
    let last = len.checked_sub(1)?;
    if !GRID_KEYS.contains(&key) {
        return None;
    }
    let Some(from) = from.map(|at| at.min(last)) else { return Some(if key == Key::End { last } else { 0 }) };
    let page = per_row.saturating_mul(page_rows.max(1));
    Some(match key {
        Key::ArrowLeft => from.saturating_sub(1),
        Key::ArrowRight => from.saturating_add(1).min(last),
        Key::ArrowUp => from.checked_sub(per_row).unwrap_or(from),
        Key::ArrowDown => Some(from.saturating_add(per_row)).filter(|to| *to <= last).unwrap_or(from),
        Key::Home => 0,
        Key::End => last,
        Key::PageUp => from.saturating_sub(page),
        Key::PageDown => from.saturating_add(page).min(last),
        _ => from,
    })
}
