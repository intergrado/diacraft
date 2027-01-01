//! The read of the system clipboard for the formats of a paste into the open text box, which holds the plain words already.

use super::super::{PendingOffer, ShapesOffer};
use super::wake;
use crate::app::DiacraftApp;

/// The read of the formats of a paste into the box of shape `id` of `page`, whose words are `inserted` at the character `from` of the box.
pub(crate) struct BoxPaste {
    pub(crate) page: u32,
    pub(crate) id: u32,
    pub(crate) from: usize,
    pub(crate) inserted: String,
    pending: Box<dyn PendingOffer>,
}

impl DiacraftApp {
    /// Asks what a paste just put into the box holds, for the formats of its words (`plain`: for the words alone): a desktop's system clipboard, a page's
    /// paste event.
    pub(crate) fn read_box_paste(&mut self, ctx: &egui::Context, page: u32, id: u32, from: usize, inserted: String, plain: bool) {
        let Some(host) = self.system_clipboard.as_mut() else { return };
        self.board.box_paste = host.read_text_paste(plain, wake(ctx)).map(|pending| BoxPaste { page, id, from, inserted, pending });
    }

    /// What the read of a paste into the box found, once it has ended.
    pub(crate) fn take_box_paste(&mut self) -> Option<(BoxPaste, ShapesOffer)> {
        let mut paste = self.board.box_paste.take()?;
        match paste.pending.poll() {
            Some(offer) => Some((paste, offer)),
            None => {
                self.board.box_paste = Some(paste);
                None
            }
        }
    }
}
