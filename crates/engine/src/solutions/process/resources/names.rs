//! The names of resources: what a name may be, when two are one, and how several stand in one value.

use std::collections::HashSet;

use super::name_fault::NameFault;

/// The most characters of a name.
pub(super) const MAX_NAME_CHARS: usize = 100;

/// What stands between two names of one value.
const PARTED_BY: char = ';';

/// The name that `text` gives, the blanks at both ends taken off. Everything that takes a name asks this: a command, a row of a file and a value typed on an activity.
pub(crate) fn judged(text: &str) -> Result<&str, NameFault> {
    let name = text.trim();
    if name.is_empty() {
        return Err(NameFault::Empty);
    }
    if name.contains(PARTED_BY) {
        return Err(NameFault::Semicolon);
    }
    if name.chars().any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}')) {
        return Err(NameFault::Control);
    }
    if name.chars().nth(MAX_NAME_CHARS).is_some() {
        return Err(NameFault::Long);
    }
    Ok(name)
}

/// What a name is known by: two names with one key are one name, for letter case is not looked at.
pub(crate) fn key(name: &str) -> String {
    name.trim().to_lowercase()
}

/// The names of the value `value`, in its order: the blanks beside a `;` are left out, and so is a place between two that holds nothing.
pub(crate) fn split(value: &str) -> impl Iterator<Item = &str> {
    value.split(PARTED_BY).map(str::trim).filter(|name| !name.is_empty())
}

/// The value that holds `names`, each once: the first of two that are one name stays.
pub(crate) fn joined<'n>(names: impl IntoIterator<Item = &'n str>) -> String {
    let mut known = HashSet::new();
    let mut value = String::new();
    for name in names {
        if !known.insert(key(name)) {
            continue;
        }
        if !value.is_empty() {
            value.push(PARTED_BY);
        }
        value.push_str(name);
    }
    value
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/resources/names/tests.rs"]
mod tests;
