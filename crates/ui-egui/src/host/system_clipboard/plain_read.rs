//! The read of the plain words alone for a paste into an open text: the one read of Unformatted Unicode Text, as Paste Special makes it.

use super::{OneRead, PendingAnswer, PendingOffer, ShapesOffer};

/// A read of one format on its way, as the read of a paste.
pub(super) struct PlainRead(pub(super) Box<dyn PendingAnswer<OneRead>>);

impl PendingOffer for PlainRead {
    fn poll(&mut self) -> Option<ShapesOffer> {
        self.0.poll().map(|answer| match answer {
            OneRead::Read(offer) => offer,
            // Nothing to take: the box keeps what egui put in it.
            OneRead::Changed => ShapesOffer::Other,
        })
    }
}
