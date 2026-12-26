//! The numbers of the resources of a file in the drawing. A file that DiaCraft wrote says them in its ids, and there they stay what they were, so that a second save gives the same ids.

use std::collections::HashSet;

use crate::solutions::process::resources::MAX_NUMBER;

/// What stands in an id before the number of a resource, and before the place of a name that no numbered row of the list held.
const NUMBERED: &str = "resource_";
const OTHER: &str = "resource_other_";

/// Gives the numbers.
pub(super) struct Numbers {
    /// The numbers that the ids of the file say.
    said: HashSet<u32>,
    given: HashSet<u32>,
    /// No number below it is free for a resource whose id says none.
    free: u32,
}

impl Numbers {
    /// No number given yet, in a file whose resources have the ids `ids`.
    pub(super) fn beside<'a>(ids: impl Iterator<Item = &'a str>) -> Numbers {
        Numbers { said: ids.filter_map(said_by).collect(), given: HashSet::new(), free: 1 }
    }

    /// The number of the resource whose id is `id`: the one that the id says, else the lowest that no id says. One that the file calls a name without a number has none, unless something
    /// `needs_one`.
    pub(super) fn give(&mut self, id: &str, needs_one: bool) -> Option<u32> {
        if let Some(number) = said_by(id).filter(|number| self.given.insert(*number)) {
            return Some(number);
        }
        if !needs_one && id.strip_prefix(OTHER).and_then(whole).is_some() {
            return None;
        }
        while self.said.contains(&self.free) {
            self.free = self.free.saturating_add(1);
        }
        let number = self.free;
        self.free = number.saturating_add(1);
        (number <= MAX_NUMBER).then_some(number)
    }
}

/// The number that the id `id` of a resource says.
fn said_by(id: &str) -> Option<u32> {
    id.strip_prefix(NUMBERED).and_then(whole).filter(|number| *number <= MAX_NUMBER)
}

/// The number that `text` is, as the writer puts it: from 1, of digits alone and without a zero before them.
fn whole(text: &str) -> Option<u32> {
    let is_plain = !text.starts_with('0') && text.bytes().all(|byte| byte.is_ascii_digit());
    text.parse().ok().filter(|_| is_plain)
}
