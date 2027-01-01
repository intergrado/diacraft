//! **A save that reads the file it goes into whole**, the pages that its index holds beside the drawing too: a test compares what such a save finds with what an ordinary one does.

use std::cell::Cell;

thread_local! {
    /// Whether the saves made on this thread read the file whole.
    static ASKED: Cell<bool> = const { Cell::new(false) };
}

/// Runs `save` on this thread, each save in it with a whole read of the file it goes into.
pub fn of<T>(save: impl FnOnce() -> T) -> T {
    ASKED.set(true);
    let gave = save();
    ASKED.set(false);
    gave
}

/// Whether a test asks for it now.
pub(crate) fn asked() -> bool {
    ASKED.get()
}
