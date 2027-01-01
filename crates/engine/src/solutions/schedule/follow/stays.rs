//! The shapes that a lock kept from going along, and the words about them.

use crate::draw::layers::Layer;
use crate::draw::move_lock::{Held, held_words};
use crate::text::shown;

/// How the words about the shapes that stay begin.
const START: &str = "Not every shape went along with its timeline or chart: ";

/// The most shapes on locked layers that the words name.
const NAMED: usize = 5;

/// The most characters of a layer's name that the words hold.
const NAME_CHARS: usize = 64;

/// The shapes that a lock kept from going along.
#[derive(Debug, Default)]
pub(super) struct Stays {
    /// Those that a move lock held on an axis.
    pub(super) held: Vec<Held>,
    /// Those on a locked layer: the name of the shape and the layer's.
    on_layers: Vec<(String, String)>,
}

impl Stays {
    /// Notes the shape called `name`, which is on the locked layer `layer`.
    pub(super) fn on_layer(&mut self, name: String, layer: &Layer) {
        self.on_layers.push((name, shown(&layer.name, NAME_CHARS)));
    }

    /// The words for the answer; `None` when every shape went along.
    pub(super) fn words(&self) -> Option<String> {
        let sentences: Vec<String> = [held_words(&self.held), self.layer_words()].into_iter().flatten().collect();
        (!sentences.is_empty()).then(|| format!("{START}{}.", sentences.join(". ")))
    }

    fn layer_words(&self) -> Option<String> {
        if let [(name, layer)] = self.on_layers.as_slice() {
            return Some(format!(
                crate::said!("{name} is on layer \"{layer}\", which is locked, so it was left where it was"),
                name = name,
                layer = layer
            ));
        }
        let named: Vec<String> = self.on_layers.iter().take(NAMED).map(|(name, layer)| format!("{name} (\"{layer}\")")).collect();
        let more = self.on_layers.len().saturating_sub(NAMED);
        if named.is_empty() {
            return None;
        }
        let mut list = named.join(", ");
        if more > 0 {
            list.push_str(&format!(", and {more} more"));
        }
        Some(crate::counted!(
            self.on_layers.len(),
            "{n} shape is on a locked layer, so it was left where it was: {list}",
            "{n} shapes are on locked layers, so they were left where they were: {list}",
            list = list
        ))
    }
}

/// Whether `note`, one of the words of the rules that follow an edit, is about shapes that a lock kept from going along: the answer of the command says it in `notes` too.
pub(crate) fn is_about_a_lock(note: &str) -> bool {
    note.starts_with(START)
}
