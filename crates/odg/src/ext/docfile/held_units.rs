//! The `units` that the entries of the file hold for its groups, which a save leaves there while they are true.
//!
//! **A save does not always know the unit its own markup gives a group.** The first member of a group it writes anew may take the unit of the page or the one it was read in, so the group's entry names
//! its lengths for both. The next save reads what was written and may have no need of the words. Without them the entry would be another one, and a save with nothing changed would write the file again.

use std::collections::HashMap;

use diacraft_container::xml::El;
use diacraft_doc::Sheet;

use super::{Sc, Steps, charge_sheet};
use crate::ext::units::{ATTR, Units};

/// The lists of `units` of the file's group entries, by the key of the entry.
#[derive(Default)]
pub(super) struct HeldUnits(HashMap<Key, String>);

/// The attributes an entry is found by, as the list of a group is looked up by them.
type Key = [Option<String>; 4];

impl HeldUnits {
    /// Those of the document file `old`: a step for each of its entries.
    pub(super) fn of(old: Option<&El>, steps: &mut Steps) -> HeldUnits {
        let mut out = HashMap::new();
        let Some(old) = old else { return HeldUnits(out) };
        let sc = Sc::empty().enter(old);
        for entry in old.elements() {
            if !steps.take(1) {
                break;
            }
            if let Some(units) = entry.attr(ATTR).filter(|_| sc.enter(entry).is(entry, "group")) {
                out.insert(key(&entry.attrs), units.to_owned());
            }
        }
        HeldUnits(out)
    }

    /// The list the file holds for the group whose entry has the attributes `attrs`, when it may stay in the place of `list`, which the save worked out for the group's sheet `sheet`.
    pub(super) fn staying(&self, attrs: &[(String, String)], list: &Units, sheet: &Sheet, steps: &mut Steps) -> Option<Units> {
        if self.0.is_empty() {
            return None;
        }
        let (held, unread) = Units::parse(self.0.get(&key(attrs))?);
        // The sheet is walked for each of the lists that are put on a copy of it.
        let walked = (0..4).all(|_| charge_sheet(steps, sheet));
        (walked && unread == 0 && held.says_for(list, sheet)).then_some(held)
    }
}

/// The key among the attributes `attrs` of an entry.
fn key(attrs: &[(String, String)]) -> Key {
    super::KEY.map(|name| attrs.iter().find(|(key, _)| key == name).map(|(_, value)| value.clone()))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/docfile/held_units/tests.rs"]
mod tests;
