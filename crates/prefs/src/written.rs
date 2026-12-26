//! A write through `craft-atomic` whose file is in place counts as written.
//!
//! `craft-atomic` reports a write whose new file is in place but whose folder could not be flushed after it (some network shares and mounted
//! file systems refuse the flush) as an error, which [`craft_atomic::written_but_not_flushed`] tells apart from a write that did not happen.
//! The file holds the new bytes, so DiaCraft takes such a write as done: a save says it saved. [`landed`] also says that the folder was not
//! confirmed, for a caller that keeps something back until a write is safe.

/// Whether a write that put the new file in place is known to be on the disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Landed {
    /// The file holds the new bytes, and the system confirmed its folder.
    Safe,
    /// The file holds the new bytes, but the system did not confirm that its folder is on the disk: after a loss of power the old file may be there again.
    Unconfirmed,
}

/// `result`, the outcome of a `craft-atomic` write, with a write whose file is in place but whose folder could not be flushed afterwards
/// taken as written. Every other error stays an error.
pub fn written(result: std::io::Result<()>) -> std::io::Result<()> {
    landed(result).map(|_| ())
}

/// What `result`, the outcome of a `craft-atomic` write, did: a write that put the file in place is done, and says whether its folder was confirmed.
pub fn landed(result: std::io::Result<()>) -> std::io::Result<Landed> {
    match result {
        Err(e) if craft_atomic::written_but_not_flushed(&e) => Ok(Landed::Unconfirmed),
        other => other.map(|()| Landed::Safe),
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/prefs/src/written/tests.rs"]
mod tests;
