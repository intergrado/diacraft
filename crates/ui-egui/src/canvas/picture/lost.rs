//! What the window says when the drawing of a page failed: on the page where no picture came or none of its shapes was drawn, and in the status bar.

use diacraft_i18n::{filled, n_, text, tl};

use crate::app::DiacraftApp;

/// What the page says when the drawing of it failed and no picture came: the renderer met a bug and the frame is lost.
pub(super) const LOST_FRAME: &str = n_!("This page could not be drawn. DiaCraft met an internal problem while drawing it. \
    Your drawing is not changed. Please report this bug.");

impl DiacraftApp {
    /// Says in the status bar that the drawing of the page on view failed, with what the program said of it. The window keeps the picture it had.
    pub(crate) fn say_drawing_failed(&mut self, failure: &str) {
        // i18n: {failure}: what the program said, in English.
        let form = tl!("internal error while drawing the page: {failure} (the window carries on with the picture it had; please report this bug)");
        self.set_notice(&filled(form, &[("failure", failure)]));
    }
}

/// [`LOST_FRAME`] in the window's language.
pub(super) fn frame_lost() -> String {
    text(LOST_FRAME).to_owned()
}

/// What a page says when a picture came and none of its `shapes` was drawn, in the window's language.
pub(super) fn shapes_lost(shapes: usize) -> String {
    let words = if shapes == 1 {
        tl!("This page could not be drawn: DiaCraft could not draw the shape on it, because of an internal problem. \
             Your drawing is not changed. Please report this bug.")
    } else {
        tl!("This page could not be drawn: DiaCraft could not draw any of its shapes, because of an internal problem. \
             Your drawing is not changed. Please report this bug.")
    };
    words.to_owned()
}
