//! Which items of a report stand in one list: a new list starts where Word's own numbering would not give the number the item has.

use craft_flow::ListInfo;

use diacraft_report::limits::MAX_LIST_LEVEL;

/// The levels of a list.
const LEVELS: usize = MAX_LIST_LEVEL as usize + 1;

/// The lists of the items seen so far.
#[derive(Default)]
pub(crate) struct Lists {
    last_id: u32,
    open: Option<Open>,
}

/// The list the items go into now, as its levels have been used.
#[derive(Default)]
struct Open {
    id: u32,
    /// Whether the level is numbered.
    numbered: [Option<bool>; LEVELS],
    /// The number the level started at.
    starts: [Option<u32>; LEVELS],
    /// The number that comes next at the level; none before its first item and after an item above it.
    next: [Option<u32>; LEVELS],
}

impl Lists {
    /// The list an item of `level` with `number` (none for a bullet) stands in.
    pub(crate) fn item(&mut self, level: u8, number: Option<u32>) -> ListInfo {
        let at = usize::from(level).min(LEVELS - 1);
        if !self.open.as_ref().is_some_and(|open| goes_on(open, at, number)) {
            self.last_id = self.last_id.saturating_add(1);
            self.open = Some(Open { id: self.last_id, ..Open::default() });
        }
        let mut id = self.last_id;
        if let Some(open) = self.open.as_mut() {
            id = open.id;
            record(open, at, number);
        }
        ListInfo { ordered: number.is_some(), level: level.min(MAX_LIST_LEVEL), start: number.unwrap_or(1), list: id, num: 0, label: None }
    }

    /// Any other block ends the list.
    pub(crate) fn end(&mut self) {
        self.open = None;
    }
}

/// Whether Word numbers the item as asked when it goes on in the list `open`.
fn goes_on(open: &Open, at: usize, number: Option<u32>) -> bool {
    let kind_fits = open.numbered.get(at).copied().flatten().is_none_or(|numbered| numbered == number.is_some());
    let number_fits = number.is_none_or(|number| match open.next.get(at).copied().flatten() {
        Some(next) => next == number,
        None => open.starts.get(at).copied().flatten().is_none_or(|start| start == number),
    });
    kind_fits && number_fits
}

/// Takes the item into the list: the levels below it start again.
fn record(open: &mut Open, at: usize, number: Option<u32>) {
    if let Some(numbered) = open.numbered.get_mut(at) {
        *numbered = Some(number.is_some());
    }
    if let (Some(start), Some(number)) = (open.starts.get_mut(at), number) {
        start.get_or_insert(number);
    }
    if let Some(next) = open.next.get_mut(at) {
        *next = number.map(|number| number.saturating_add(1));
    }
    for below in open.next.iter_mut().skip(at + 1) {
        *below = None;
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/docx/src/lists/tests.rs"]
mod tests;
