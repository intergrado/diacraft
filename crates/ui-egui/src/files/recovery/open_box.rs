//! The words of a text box that is open and not sent yet: which copy holds them, the version that copy has then, and the session it is taken from. A copy is taken of the drawing as leaving the box
//! would leave it, while the box stays open (`edit/typing/text/typed/unsent.rs`).

use std::any::Any;
use std::sync::Weak;

use diacraft_engine::Session;
use diacraft_engine::recovery::Version;

use super::CopyOf;
use crate::app::DiacraftApp;
use crate::state::drawings::ParkedDrawing;

impl DiacraftApp {
    /// The copy that holds what the open box has and the drawing does not: that of the drawing in the window's fields, or of the stencil whose master window is active. None with no such box.
    fn copy_of_the_box(&self) -> Option<(CopyOf, Weak<dyn Any + Send + Sync>)> {
        let words = self.unsent_words()?;
        let drawing = self.drawings.held()?;
        let of = match self.session.recovery_stencil_of_active() {
            Some(id) => CopyOf::stencil(drawing, id.to_owned()),
            None => drawing.into(),
        };
        Some((of, words))
    }

    /// Whether words of `of` are only in the open box: its copy is not taken away then.
    pub(super) fn has_words_in_the_box(&self, of: &CopyOf) -> bool {
        self.copy_of_the_box().is_some_and(|(boxed, _)| boxed == *of)
    }

    /// The version a copy of `of` holds: that of the documents of its session, with the words of the open box where they are words of `of`.
    pub(super) fn version_of_copy(&self, of: &CopyOf) -> Version {
        let parked = self.drawings.parked(of.drawing).filter(|_| self.drawings.held() != Some(of.drawing));
        let session = parked.map_or(&self.session, ParkedDrawing::session);
        let documents = match &of.stencil {
            Some(stencil) => session.stencil_recovery_version(stencil),
            None => session.drawing_recovery_version(),
        };
        match self.copy_of_the_box() {
            Some((boxed, words)) if boxed == *of => documents.with_words(words),
            _ => documents,
        }
    }

    /// Puts the copy of the open box among the copies to keep, though its documents may have no change: with the version that has the words.
    pub(super) fn list_the_box(&self, drawings: &mut [(CopyOf, Option<Version>)], stencils: &mut Vec<(CopyOf, Option<Version>)>) {
        let Some((of, _)) = self.copy_of_the_box() else { return };
        let version = Some(self.version_of_copy(&of));
        match drawings.iter_mut().chain(stencils.iter_mut()).find(|(listed, _)| *listed == of) {
            Some(entry) => entry.1 = version,
            None => stencils.push((of, version)),
        }
    }

    /// The session a copy of `of` is taken from where its words are in the open box: a trial copy with them sent. None for the session as it is.
    pub(super) fn session_of_the_box(&self, of: &CopyOf) -> Option<Session> {
        if self.has_words_in_the_box(of) { self.session_with_unsent_words() } else { None }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/files/recovery/open_box/tests.rs"]
mod tests;
