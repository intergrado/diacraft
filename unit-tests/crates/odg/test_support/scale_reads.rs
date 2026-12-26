//! **The bytes of text read for the numbers of a drawing's scale**, counted on the thread that asks: a count does not move with the load on the machine, as a time does.

use std::cell::Cell;

thread_local! {
    /// The bytes read for a number on this thread since [`of`] began.
    static READ: Cell<usize> = const { Cell::new(0) };
}

/// Runs `look` on this thread: what it gives, and the bytes of text it read for a number.
pub fn of<T>(look: impl FnOnce() -> T) -> (T, usize) {
    READ.set(0);
    let gave = look();
    (gave, READ.get())
}

/// Adds the `bytes` of a text read for a number.
pub(crate) fn note(bytes: usize) {
    READ.set(READ.get().saturating_add(bytes));
}
