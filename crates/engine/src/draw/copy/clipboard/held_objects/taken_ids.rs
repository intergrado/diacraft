//! The relationship `Id`s that a part has, and the free ones that a paste takes there.

use std::collections::HashSet;

/// The `Id`s of one part, in lower case, and the last number that a new one was looked for at.
pub(super) struct Taken {
    ids: HashSet<String>,
    last: u32,
}

impl Taken {
    /// The part that has `ids`, which are in lower case.
    pub(super) fn of(ids: HashSet<String>) -> Taken {
        Taken { ids, last: 0 }
    }

    /// Takes `id`. → whether it was free.
    pub(super) fn take(&mut self, id: &str) -> bool {
        self.ids.insert(id.to_ascii_lowercase())
    }

    /// The first `rId` with a number past the last one given that is not taken, which is from now on. The numbers are walked once, however many are asked for.
    pub(super) fn free(&mut self) -> Option<String> {
        loop {
            self.last = self.last.checked_add(1)?;
            let id = format!("rId{}", self.last);
            if self.take(&id) {
                return Some(id);
            }
        }
    }
}
