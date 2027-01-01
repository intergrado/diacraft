//! What the window keeps of the two dialogs that read a file, and of the reads.

use super::{DataPickers, Recent};
use crate::features::data::reads::DataReads;

/// What the window keeps of the two dialogs that read a file, and of the reads.
#[derive(Default)]
pub(crate) struct DataUi {
    pub(crate) selector: Option<Box<crate::features::data::selector::Selector>>,
    pub(crate) quick: Option<Box<crate::features::data::quick_import::Quick>>,
    pub(super) pickers: Option<DataPickers>,
    pub(crate) recent: Recent,
    pub(crate) reads: DataReads,
}

impl DataUi {
    /// Whether one of the dialogs is open.
    pub(crate) fn is_open(&self) -> bool {
        self.selector.is_some() || self.quick.is_some()
    }

    /// Gives the state of the drawing that comes to the front, `to`, what is the person's: the choosers and the files used before. The reads under way are each drawing's own.
    pub(crate) fn hand_over(&mut self, to: &mut DataUi) {
        to.pickers = self.pickers.take();
        to.recent = std::mem::take(&mut self.recent);
        to.reads.reader.clone_from(&self.reads.reader);
        to.reads.inline = self.reads.inline;
    }

    /// Closes the dialogs, which were about a drawing that has been replaced. The choosers and the files used before stay.
    pub(crate) fn forget_dialogs(&mut self) {
        self.selector = None;
        self.quick = None;
    }
}
