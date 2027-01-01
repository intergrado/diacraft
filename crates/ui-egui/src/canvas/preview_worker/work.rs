//! What a [`PreviewWorker`](super::PreviewWorker) works out.

use diacraft_engine::PreviewWork;
use diacraft_engine::doc::Document;

use super::Made;

/// Something to work out beside the window: it holds nothing of the window's, so it runs on any thread.
pub(crate) trait Work: Send + 'static {
    type Output: Send + 'static;

    /// Works it out, or says in words why there is nothing (empty where there is nothing to say).
    fn make(self) -> Made<Self::Output>;
}

impl Work for PreviewWork {
    type Output = Document;

    fn make(self) -> Made<Document> {
        self.run()
    }
}
