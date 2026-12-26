//! A copy in the storage of the tests' browser.

use diacraft_ui_egui::Kept;

/// A copy in the storage of the tests' browser.
pub(super) struct Stored {
    pub(super) info: Option<String>,
    pub(super) bytes: Vec<u8>,
    /// The visit that holds it.
    pub(super) holder: Option<u32>,
    /// It is not to be offered again.
    pub(super) retired: bool,
}

impl Stored {
    /// What a list says of the copy under `id`: nothing of one that a page holds or has retired.
    pub(super) fn listed(&self, id: &str) -> Option<Kept> {
        let free = self.holder.is_none() && !self.retired;
        free.then(|| Kept { id: id.to_owned(), info: self.info.clone(), bytes_long: self.bytes.len() as u64 })
    }
}
