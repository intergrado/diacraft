//! What the server tells of changes of the clipboard's owner (XFIXES), and the looks at what is waiting that take them in.

use std::time::Duration;
use web_time::Instant;

use super::{EVENTS_PER_SERVE, X11Clipboard};
use crate::ClipboardError;
use crate::x11::port::{Atom, XPort};

/// How long the server has to answer a look at what changed, which has no deadline of its caller's.
const LOOK_BUDGET: Duration = Duration::from_secs(1);
/// The most times one look takes what is waiting before it counts, [`EVENTS_PER_SERVE`] events at a time.
const DRAIN_ROUNDS: usize = 64;

/// The changes of the clipboard's owner the server has told of.
pub(super) struct Changes {
    /// `None` where the server cannot tell.
    count: Option<u64>,
}

impl Changes {
    /// Asks the server to tell of each change of the owner of `clipboard`. A server that cannot, or refuses, leaves a reader to compare the names listed:
    /// the clipboard works without.
    pub(super) fn ask(port: &mut impl XPort, clipboard: Atom) -> Changes {
        let told = port.watch_selection(clipboard).unwrap_or_else(|why| {
            log::debug!("the X server does not tell of the clipboard's changes: {why}");
            false
        });
        Changes { count: told.then_some(0) }
    }

    /// One change more.
    pub(super) fn note(&mut self) {
        self.count = self.count.map(|count| count.wrapping_add(1));
    }
}

impl<P: XPort> X11Clipboard<P> {
    /// Handles what is already waiting, without waiting for more: at most [`EVENTS_PER_SERVE`] events. `true` when more may be waiting.
    pub(super) fn drain(&mut self) -> Result<bool, ClipboardError> {
        for _ in 0..EVENTS_PER_SERVE {
            let Some(event) = self.port.next_event(Instant::now())? else { return Ok(false) };
            self.handle(event)?;
        }
        Ok(true)
    }

    /// Whether we still own the clipboard, as far as the server says.
    pub(super) fn still_owner(&mut self) -> Result<bool, ClipboardError> {
        self.drain()?;
        Ok(self.held.is_some() && self.port.owner(self.atoms.clipboard)? == self.port.window())
    }

    /// The count of the changes told of until now, `None` where the server cannot tell or does not answer. A reply comes after every event the server sent
    /// before it, so the question for the owner brings the changes made so far.
    pub(super) fn count_of_changes(&mut self) -> Option<u64> {
        self.changes.count?;
        self.look().map_err(|why| log::debug!("the X server did not say what changed: {why}")).ok()?;
        self.changes.count
    }

    fn look(&mut self) -> Result<(), ClipboardError> {
        self.bound(Instant::now() + LOOK_BUDGET);
        self.port.owner(self.atoms.clipboard)?;
        for _ in 0..DRAIN_ROUNDS {
            if !self.drain()? {
                break;
            }
        }
        Ok(())
    }
}
