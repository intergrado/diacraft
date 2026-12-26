//! The names of a workbook's sheets, mended where the format does not take them.

use std::collections::HashSet;

use diacraft_container::xml::xml_char;

/// The most UTF-16 units of a sheet's name, as the format counts them.
const MAX_NAME_UNITS: usize = 31;

/// The characters a sheet's name may not hold.
const FORBIDDEN: [char; 7] = [':', '\\', '/', '?', '*', '[', ']'];

/// A name that spreadsheet programs keep for themselves (in any case of its letters), so no sheet takes it.
const KEPT: &str = "history";

/// Each of `names` as a sheet may have it, in order, and how many were changed: 1 to 31 UTF-16 units, none of `: \ / ? * [ ]` and no control character, no
/// apostrophe at an end, and unlike each other without regard to case.
pub(super) fn mended<'a>(names: impl IntoIterator<Item = &'a str>) -> (Vec<String>, usize) {
    let mut taken = HashSet::from([KEPT.to_owned()]);
    let mut all = Vec::new();
    let mut changed = 0;
    for (index, given) in names.into_iter().enumerate() {
        let name = unlike(lawful(given, index), &taken);
        taken.insert(name.to_lowercase());
        changed += usize::from(name != given);
        all.push(name);
    }
    (all, changed)
}

/// `given` as a name that is legal on its own: what it may not hold made `_`, cut, with no apostrophe at an end, and `Sheet` with its number when nothing is left.
fn lawful(given: &str, index: usize) -> String {
    let allowed = |c: char| !c.is_control() && xml_char(c) && !FORBIDDEN.contains(&c);
    let mut name = cut(given.chars().map(|c| if allowed(c) { c } else { '_' }), MAX_NAME_UNITS);
    if name.starts_with('\'') {
        name.replace_range(..1, "_");
    }
    if name.ends_with('\'') {
        name.pop();
        name.push('_');
    }
    if name.is_empty() {
        name = format!("Sheet{}", index.saturating_add(1));
    }
    name
}

/// `name`, or the first of `name 2`, `name 3` and so on that no sheet before has.
fn unlike(name: String, taken: &HashSet<String>) -> String {
    if !taken.contains(&name.to_lowercase()) {
        return name;
    }
    // One more candidate than the names taken, so one is free.
    (2..=taken.len().saturating_add(2))
        .map(|number| {
            let end = format!(" {number}");
            let start = cut(name.chars(), MAX_NAME_UNITS.saturating_sub(end.len()));
            format!("{start}{end}")
        })
        .find(|candidate| !taken.contains(&candidate.to_lowercase()))
        .unwrap_or(name)
}

/// The first of `characters` that are at most `units` UTF-16 units together, never half of a pair.
fn cut(characters: impl Iterator<Item = char>, units: usize) -> String {
    let mut left = units;
    characters
        .take_while(|c| match left.checked_sub(c.len_utf16()) {
            Some(rest) => {
                left = rest;
                true
            }
            None => false,
        })
        .collect()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/data/src/book_write/names/tests.rs"]
mod tests;
