//! The test hook of the table of US sizes for tests: the rows a test declares on the calling thread for masters built from the tables.

use std::cell::RefCell;

use crate::stencil::model::us_sizes::UsSize;

thread_local! {
    static DECLARED: RefCell<Vec<(&'static str, Option<&'static UsSize>)>> = const { RefCell::new(Vec::new()) };
}

/// Holds a declaration for as long as it lives. Not `Send`: it is the thread's.
#[cfg(test)]
pub(crate) struct Declared {
    master: &'static str,
    _thread: std::marker::PhantomData<*const ()>,
}

#[cfg(test)]
impl Drop for Declared {
    fn drop(&mut self) {
        DECLARED.with(|held| held.borrow_mut().retain(|(master, _)| *master != self.master));
    }
}

/// Declares on this thread what the table says of the master `master`: a row, or that it has none. The program works its table of identities out once, so a test declares before it asks for one.
#[cfg(test)]
#[must_use]
pub(crate) fn declare(master: &'static str, row: Option<UsSize>) -> Declared {
    let row: Option<&'static UsSize> = row.map(|row| &*Box::leak(Box::new(row)));
    DECLARED.with(|held| held.borrow_mut().push((master, row)));
    Declared { master, _thread: std::marker::PhantomData }
}

/// What the declaration of this thread says of the master `id`; `None` where there is none.
pub(crate) fn installed(id: &str) -> Option<Option<&'static UsSize>> {
    DECLARED.with(|held| held.borrow().iter().find(|(master, _)| *master == id).map(|(_, row)| *row))
}
