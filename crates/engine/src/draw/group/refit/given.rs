//! The groups whose frame a resize gave them in the edit that runs: the size the person gave wins over the box of the members.

use std::cell::RefCell;
use std::collections::HashSet;

thread_local! {
    /// The groups, by page and `ID`, that a resize of the edit running on this thread gave a size their members do not all follow; `None` outside an edit.
    static GIVEN: RefCell<Option<HashSet<(u32, u32)>>> = const { RefCell::new(None) };
}

/// For as long as it lives, the frames the resizes on this thread give are kept for the refit of one edit. One taken while another lives leaves the other's in place.
pub(crate) struct EditGiven {
    entered: bool,
}

impl EditGiven {
    pub(crate) fn enter() -> EditGiven {
        let entered = GIVEN.with(|given| {
            let mut given = given.borrow_mut();
            if given.is_some() {
                return false;
            }
            *given = Some(HashSet::new());
            true
        });
        EditGiven { entered }
    }
}

impl Drop for EditGiven {
    fn drop(&mut self) {
        if self.entered {
            GIVEN.with(|given| *given.borrow_mut() = None);
        }
    }
}

/// Notes that the group `group` of page `page` has the size a resize gave it, if an edit is running: a resize made outside one has no refit to leave it to.
pub(in crate::draw) fn note(page: u32, group: u32) {
    GIVEN.with(|given| {
        if let Some(given) = given.borrow_mut().as_mut() {
            given.insert((page, group));
        }
    });
}

/// Whether a resize of the edit gave the group `group` of page `page` its size.
pub(super) fn is_given(page: u32, group: u32) -> bool {
    GIVEN.with(|given| given.borrow().as_ref().is_some_and(|given| given.contains(&(page, group))))
}
