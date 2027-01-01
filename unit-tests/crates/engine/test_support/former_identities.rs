//! The identities that built-in masters wrote in 0.2.8 and 0.3.0: what the program holds of them, and those a test declares for a master on the calling thread, as if a release had written them.

use std::cell::RefCell;
use std::marker::PhantomData;

use diacraft_doc::Master;

use crate::stencil::catalogue::former_identities;
use crate::stencil::{known_master, stencil_of_guid};

thread_local! {
    static DECLARED: RefCell<Vec<(String, &'static str)>> = const { RefCell::new(Vec::new()) };
}

/// Holds the declaration for as long as it lives. Not `Send`: it is the thread's.
pub struct Declared {
    guid: String,
    _thread: PhantomData<*const ()>,
}

impl Drop for Declared {
    fn drop(&mut self) {
        DECLARED.with(|held| held.borrow_mut().retain(|(guid, _)| *guid != self.guid));
    }
}

/// Declares on this thread that the built-in master of the id `master` wrote the identity `guid` (in capitals) in an earlier release.
#[must_use]
pub fn declare(guid: &str, master: &'static str) -> Declared {
    DECLARED.with(|held| held.borrow_mut().push((guid.to_owned(), master)));
    Declared { guid: guid.to_owned(), _thread: PhantomData }
}

/// The id of the master declared for the identity `guid` on this thread, if any.
pub(crate) fn declared(guid: &str) -> Option<&'static str> {
    DECLARED.with(|held| held.borrow().iter().find(|(of, _)| of == guid).map(|(_, master)| *master))
}

/// The lines of the program's table, in its order: each identity and the id of the master that wrote it.
pub fn rows() -> impl Iterator<Item = (&'static str, &'static str)> {
    former_identities::rows()
}

/// The id of the built-in master that a drawing's master with the `BaseID` `guid` is known as.
pub fn known(guid: &str) -> Option<&'static str> {
    let mut master = Master::default();
    master.raw.push("BaseID", guid);
    known_master(&master).map(|(_, spec)| spec.id)
}

/// Whether a master of a built-in stencil writes the identity `guid` now.
pub fn is_written(guid: &str) -> bool {
    stencil_of_guid(guid).is_some()
}
