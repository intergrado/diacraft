//! The keys that move the choice in a list of the page: the arrows, Home, End, the page keys, and a letter that goes to the next name that starts with it.

use egui::Key;

/// The keys a list takes while it has the keyboard, besides Enter and letters.
pub(super) const LIST_KEYS: [Key; 6] = [Key::ArrowUp, Key::ArrowDown, Key::Home, Key::End, Key::PageUp, Key::PageDown];

/// The row chosen after `key` in a list of `len` rows, `page` to a page. With no row chosen, End goes to the last one and every other key to the first. `None` for an
/// empty list or another key.
pub(super) fn moved(key: Key, from: Option<usize>, len: usize, page: usize) -> Option<usize> {
    let last = len.checked_sub(1)?;
    if !LIST_KEYS.contains(&key) {
        return None;
    }
    let Some(from) = from.map(|at| at.min(last)) else { return Some(if key == Key::End { last } else { 0 }) };
    let page = page.max(1);
    Some(match key {
        Key::ArrowUp => from.saturating_sub(1),
        Key::ArrowDown => from.saturating_add(1).min(last),
        Key::Home => 0,
        Key::End => last,
        Key::PageUp => from.saturating_sub(page),
        Key::PageDown => from.saturating_add(page).min(last),
        _ => from,
    })
}

/// The next row after `from` whose name starts with `letter`, the list going round from its end to its start. Case does not count.
pub(super) fn next_starting(names: &[&str], from: Option<usize>, letter: &str) -> Option<usize> {
    let letter = letter.to_lowercase();
    if letter.is_empty() {
        return None;
    }
    let after = from.map_or(0, |at| at.saturating_add(1).min(names.len()));
    (0..names.len())
        .filter_map(|step| after.checked_add(step)?.checked_rem(names.len()))
        .find(|&at| names.get(at).is_some_and(|name| name.to_lowercase().starts_with(&letter)))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/backstage/options_dialog/quick_access/keys/tests.rs"]
mod tests;
