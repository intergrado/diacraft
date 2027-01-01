//! What the desktop program's tests ask of the queue in place of a window, behind the `test-support` feature.

use std::path::PathBuf;

use super::{DocumentOpens, HandedOver, Request};

impl DocumentOpens {
    /// Does what a frame of the window does first: queues the files other starts offer and tells them so. → what it took.
    pub fn frame(&self) -> Option<HandedOver> {
        self.take_offers()
    }

    /// Takes every file that waits out of the queue, as the frames of an idle window do one after the other.
    pub fn open_all(&self) -> Vec<PathBuf> {
        std::iter::from_fn(|| self.next()).filter_map(|request| if let Request::Open(path) = request { Some(path) } else { None }).collect()
    }
}
