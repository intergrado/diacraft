//! Where the window keeps its recovery copies: a folder on the desktop, the store of the page in a browser.

use std::path::PathBuf;
use std::sync::Arc;

use super::Recovery;
use crate::app::DiacraftApp;
use crate::host::recovery_host::RecoveryStore;

/// Where the window keeps its recovery copies.
pub(super) enum Place {
    /// A private folder of the desktop program, which a thread writes in (`store.rs`).
    Folder(PathBuf),
    /// What the page gives (`page_store.rs`). There is no thread, so the bytes of a copy are made between two frames.
    Page(Arc<dyn RecoveryStore>),
}

impl Recovery {
    /// The folder of the copies. The build for the browser has none, whatever was given: the code that works in the folder is then left out of it.
    pub(super) fn root(&self) -> Option<PathBuf> {
        match &self.place {
            Some(Place::Folder(root)) if !cfg!(target_arch = "wasm32") => Some(root.clone()),
            _ => None,
        }
    }

    /// The store of the page.
    pub(super) fn page(&self) -> Option<Arc<dyn RecoveryStore>> {
        match &self.place {
            Some(Place::Page(store)) => Some(Arc::clone(store)),
            _ => None,
        }
    }
}

impl DiacraftApp {
    /// Enable desktop recovery under a private application state directory.
    pub fn with_recovery(self, root: PathBuf) -> Self {
        self.keeping_copies_in(Place::Folder(root))
    }

    /// Gives a window in a page the store of the page for its recovery copies: what is not saved is copied into it from time to time, and offered again at the next visit.
    pub fn with_recovery_store(self, store: Arc<dyn RecoveryStore>) -> Self {
        self.keeping_copies_in(Place::Page(store))
    }

    fn keeping_copies_in(mut self, place: Place) -> Self {
        self.recovery.place = Some(place);
        self.recovery.scan = true;
        self
    }

    /// Whether the recovery copies are a page's: the page gave its store, or the window is in a browser that gave none.
    pub(crate) fn keeps_copies_in_a_page(&self) -> bool {
        match &self.recovery.place {
            Some(place) => matches!(place, Place::Page(_)),
            None => self.in_browser(),
        }
    }
}
