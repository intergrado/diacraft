//! What a paste into an open text reads of the browser's paste event: the words with their look, or plain ones, and never a picture or a file beside them.

use diacraft_clipboard::ClipboardError;
use diacraft_ui_egui::system_clipboard::ShapesOffer;

use super::{Source, drive};

/// The types of a paste event that hold words, and among them the plain one.
const WORD_TYPES: [&str; 5] = ["text/html", "text/rtf", "application/rtf", "text/richtext", "text/plain"];
const PLAIN_TYPES: [&str; 1] = ["text/plain"];

/// A paste event, as far as its words go.
struct Words<'a, S> {
    event: &'a S,
    kinds: &'static [&'static str],
}

impl<S: Source> Source for Words<'_, S> {
    fn types(&self) -> Vec<String> {
        self.event.types().into_iter().filter(|kind| self.kinds.contains(&kind.as_str())).collect()
    }

    async fn load(&self, kind: &str, cap: usize) -> Result<Option<Vec<u8>>, ClipboardError> {
        self.event.load(kind, cap).await
    }

    async fn mark(&self) -> Option<u64> {
        None
    }
}

/// What a paste into an open text takes from `event`, the data of the browser's paste event, by the rules of a paste; with `plain`, the
/// plain words alone. The clipboard itself is not asked: a page asks nothing of the person for it.
pub async fn resolve_words<S: Source>(event: &S, plain: bool) -> ShapesOffer {
    let kinds: &[&str] = if plain { &PLAIN_TYPES } else { &WORD_TYPES };
    drive(&Words { event, kinds }, false, None).await
}
