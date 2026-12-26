//! The error of a write that finds no room in the store beside the copies of the drawings that are open.

use std::error::Error;
use std::fmt;
use std::io;

use diacraft_engine::said;

/// The error of a write that finds no room in the store beside the copies of the drawings that are open: those are never taken away for a new one.
#[derive(Debug)]
pub(in crate::files::recovery) struct NoRoom;

impl NoRoom {
    /// Whether `error` is this one.
    pub(in crate::files::recovery) fn caused(error: &io::Error) -> bool {
        error.get_ref().is_some_and(|inner| inner.is::<NoRoom>())
    }
}

impl fmt::Display for NoRoom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(said!("the copies of the drawings that are open need more room than the recovery store gives"))
    }
}

impl Error for NoRoom {}

impl From<NoRoom> for io::Error {
    fn from(why: NoRoom) -> io::Error {
        io::Error::other(why)
    }
}
