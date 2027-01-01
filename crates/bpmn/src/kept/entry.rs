//! The entry of one holder while it is filled.

use diacraft_container::xml::El;

use super::Once;
use crate::model::{Of, Part, Settings};
use crate::write::model::Text;

/// The entry of one holder while it is filled: a shape, a connector, a page or the whole drawing.
#[derive(Debug, Default)]
pub(crate) struct Entry<'a> {
    settings: Settings,
    /// The ids by which its details name root elements.
    pub(super) names: Once<'a>,
}

impl<'a> Entry<'a> {
    /// The entry that holds `settings` so far.
    pub(crate) fn of(settings: Settings) -> Entry<'a> {
        Entry { settings, names: Once::default() }
    }

    /// Puts `details`, those of an element called `was`, into the part `of`, beside what the drawing gave for a name.
    pub(super) fn add(&mut self, of: Of, details: El, was: &str, beside: Option<Text>) {
        let parts = &mut self.settings.parts;
        let place = parts.iter().position(|part| part.of == of).unwrap_or_else(|| {
            parts.push(Part::new(of));
            parts.len().saturating_sub(1)
        });
        if let Some(part) = parts.get_mut(place) {
            part.details = Some(details);
            part.was = matches!(of, Of::Element | Of::Behind).then(|| was.into());
            part.beside = beside;
        }
    }

    /// The settings with every part at its place, and the ids of the root elements that they name.
    pub(super) fn close(self) -> (Settings, Once<'a>) {
        let Entry { mut settings, names } = self;
        settings.parts.sort_by_key(|part| part.of);
        (settings, names)
    }
}
