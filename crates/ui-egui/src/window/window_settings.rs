//! What a drawing says of how its windows show it, and what each window shows: the View tab's Ruler, Grid, Guides and Page Breaks boxes and its Visual Aids' Connection Points.
//!
//! **Each window of a drawing has its own five boxes** (`drawing_views/boxes.rs`); those of the window in front are in [`crate::state::UiState`]'s `show_grid` and the rest. A drawing
//! holds one set, as a VSDX file's windows part holds it (`diacraft_doc::WindowFlags`, and its Page Breaks box), so that a save writes it in every format, and the engine says what
//! a drawing shows ([`diacraft_engine::view`]). That set is the boxes of **the first window**, the one with the lowest number after the colon. A box turned there runs
//! `window.settings.set` or `page_breaks.set`, which makes the drawing unsaved and is no undo step, so Ctrl+Z leaves the boxes as they were turned. A box turned in another window
//! changes nothing in the drawing. A window shows the drawing's boxes when a drawing is opened or made (`showed_drawings_window_settings`), and the first window shows what a command
//! changes of them (`followed_window_settings`). A window of a group (`drawing_views/group_view.rs`) is never the first. While none of the page is open, nothing is written, and what a
//! program sets goes to the next window of the page (`boxes_of_a_window_of_the_page`). The window of a master (`drawing_views/documents.rs`) has boxes that no file keeps.

pub use diacraft_engine::view::{NEW_DRAWING, ViewSettings};

use std::sync::Arc;

use diacraft_engine::doc::{Document, RawElement, WindowFlags};
use diacraft_engine::view::page_breaks_on;
use diacraft_i18n::tl;
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_reason;
use crate::state::drawings::Tab;
use crate::window::drawing_views::ViewBoxes;

impl DiacraftApp {
    /// Shows `boxes` in the window in the window's fields, and what hangs on them: hidden guides are not selected or dragged there.
    pub(crate) fn show_boxes(&mut self, boxes: ViewBoxes) {
        boxes.put_in(&mut self.ui);
        self.set_show_guides(boxes.guides);
    }

    /// The boxes of the window `tab`, of whichever drawing.
    pub(crate) fn boxes_of(&self, tab: Tab) -> ViewBoxes {
        let held = || self.ui.drawing_views.boxes_of(tab.view, &self.ui);
        if Some(tab.drawing) == self.drawings.held() {
            return held();
        }
        self.drawings.parked(tab.drawing).map_or_else(held, |parked| parked.boxes_of(tab.view))
    }

    /// A box of the View tab turned (`view.grid`, `view.rulers`, `view.guides`, `view.connectionPoints`), or the guides shown by a drag from a ruler: the window in front shows
    /// it, and no other. In the first window **the drawing holds it** (`window.settings.set`: no undo step and no new revision, and the drawing is unsaved, so a save keeps it
    /// and closing asks first). A drawing that cannot hold it (its file's windows part is one DiaCraft does not read) still shows it, and the status bar says why it is not
    /// kept. With no drawing open the window only shows it.
    pub(crate) fn turn_view_settings(&mut self, change: WindowFlags) {
        if let Some(on) = change.grid {
            self.ui.show_grid = on;
        }
        if let Some(on) = change.rulers {
            self.ui.show_rulers = on;
        }
        if let Some(on) = change.guides {
            self.set_show_guides(on);
        }
        if let Some(on) = change.connection_points {
            self.ui.show_connection_points = on;
        }
        if self.session().document().is_some() && self.front_is_first() {
            self.write_boxes(change);
        }
    }

    /// The Page Breaks box turned (`view.pageBreaks`), as the other boxes. In the first window, and with no drawing, a drawing that cannot hold it refuses in the engine's words
    /// and the box stays as it was.
    pub(crate) fn turn_page_breaks(&mut self, on: bool) -> diacraft_engine::Result<()> {
        if self.session().document().is_some() && !self.front_is_first() {
            self.ui.show_page_breaks = on;
            return Ok(());
        }
        self.execute("page_breaks.set", &json!({"on": on}))?;
        self.ui.show_page_breaks = on;
        // A window that has become the first writes all its boxes with the one turned.
        self.write_boxes(WindowFlags::default());
        Ok(())
    }

    /// Shows what the drawing open now shows in the window, its only one, and notes it: a new drawing's boxes when no drawing is open.
    pub(crate) fn showed_drawings_window_settings(&mut self) {
        self.show_boxes(ViewBoxes::of_drawing(self.session().drawing_document()));
        self.note_seen();
    }

    /// After the command `id` with `params` (`done`: it succeeded): the first window shows what the command changed of the drawing's boxes, or named (a program's
    /// `window.settings.set` or `page_breaks.set`). The other windows keep theirs. An undo and a redo leave the drawing's boxes, and so they leave the windows'.
    pub(crate) fn followed_window_settings(&mut self, id: &str, params: &Value, done: bool) {
        let named = if done { named_boxes(id, params) } else { ViewBoxes::default() };
        if named != ViewBoxes::default() && self.ui.drawing_views.shows_a_master() {
            // It went to the document in front: the window of the master shows it for as long as it is open.
            let now = ViewBoxes::of_drawing(self.session().document());
            self.show_boxes(ViewBoxes::of(&self.ui).following(now, now, named));
            return;
        }
        let part = windows_part(self.session().drawing_document());
        let pages = self.session().drawing_document().is_some_and(page_breaks_on);
        // A command that wrote nothing into the drawing's boxes leaves the very part and the page breaks the window saw.
        if named == ViewBoxes::default() && pages == self.ui.seen_boxes.page_breaks && same_part(part.as_ref(), self.ui.windows_seen.as_ref()) {
            return;
        }
        let was = self.ui.seen_boxes;
        let Some(first) = self.ui.drawing_views.first() else {
            self.ui.seen_boxes = was.kept_for_later(ViewBoxes::of_drawing(self.session().drawing_document()), named);
            return;
        };
        self.note_seen();
        let now = self.ui.seen_boxes;
        self.in_view(first, |app| {
            let boxes = ViewBoxes::of(&app.ui).following(was, now, named);
            app.show_boxes(boxes);
        });
    }

    /// The boxes of a window of the page made out of a window of a group, or from one, whose boxes are `own`. It has the drawing's guides and page breaks, which a window of a group
    /// does not show. Where no window of the page is open yet, it also takes what a command changed or named of the drawing's boxes meanwhile.
    pub(crate) fn boxes_of_a_window_of_the_page(&mut self, own: ViewBoxes) -> ViewBoxes {
        let now = ViewBoxes::of_drawing(self.session().drawing_document());
        let mut boxes = own;
        if self.ui.drawing_views.first().is_none() {
            boxes = own.following(self.ui.seen_boxes, now, ViewBoxes::default());
            self.note_seen();
        }
        boxes.guides = now.guides;
        boxes.page_breaks = now.page_breaks;
        boxes
    }

    /// Whether the window in front is the one whose boxes the file keeps.
    fn front_is_first(&self) -> bool {
        self.ui.drawing_views.first() == Some(self.ui.drawing_views.held())
    }

    /// Writes the boxes of the window in front, which is the first, into the drawing: those turned (`change`), and those that do not say what the drawing shows (a window that
    /// has become the first keeps its own until one is turned, and then writes them all).
    fn write_boxes(&mut self, change: WindowFlags) {
        let Some(doc) = self.session().document() else { return };
        let held = ViewBoxes::of_drawing(Some(doc));
        let now = ViewBoxes::of(&self.ui);
        let put = |turned: bool, now: bool, held: bool| (turned || now != held).then_some(now);
        let grid = put(change.grid.is_some(), now.grid, held.grid);
        let rulers = put(change.rulers.is_some(), now.rulers, held.rulers);
        let guides = put(change.guides.is_some(), now.guides, held.guides);
        let points = put(change.connection_points.is_some(), now.connection_points, held.connection_points);
        let mut refused = None;
        if [grid, rulers, guides, points].iter().any(Option::is_some) {
            let params = json!({"grid": grid, "rulers": rulers, "guides": guides, "connection_points": points});
            refused = self.session.execute("window.settings.set", &params).err();
        }
        if now.page_breaks != held.page_breaks
            && let Err(e) = self.session.execute("page_breaks.set", &json!({"on": now.page_breaks}))
        {
            refused = Some(e);
        }
        self.note_seen();
        if let Some(e) = refused {
            self.set_notice(&tl!("{why} (the box is turned in this window only)").replace("{why}", &refusal_reason(&e)));
        }
    }

    /// Notes what the drawing shows, for the next command to be compared with.
    fn note_seen(&mut self) {
        self.ui.windows_seen = windows_part(self.session().drawing_document());
        self.ui.seen_boxes = ViewBoxes::of_drawing(self.session().drawing_document());
    }
}

/// What `doc` shows ([`diacraft_engine::view::view_settings`]).
pub(crate) fn window_settings_of(doc: &Document) -> ViewSettings {
    diacraft_engine::view::view_settings(doc)
}

/// The windows part a drawing holds: what the window compares, by pointer, to know that a command changed it.
pub(crate) fn windows_part(doc: Option<&Document>) -> Option<Arc<RawElement>> {
    doc.and_then(|d| d.vsdx.as_ref()).and_then(|held| held.windows.clone())
}

/// Whether two windows parts are the same allocation (or both none): a part a command did not write is the very one the drawing held.
pub(crate) fn same_part(a: Option<&Arc<RawElement>>, b: Option<&Arc<RawElement>>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        (None, None) => true,
        _ => false,
    }
}

/// The boxes the command `id` named in `params`, each `true` for one it did.
fn named_boxes(id: &str, params: &Value) -> ViewBoxes {
    let has = |key: &str| params.get(key).is_some_and(|value| !value.is_null());
    match id {
        "window.settings.set" => ViewBoxes {
            rulers: has("rulers"),
            grid: has("grid"),
            guides: has("guides"),
            connection_points: has("connection_points"),
            page_breaks: false,
        },
        "page_breaks.set" => ViewBoxes { page_breaks: true, ..ViewBoxes::default() },
        _ => ViewBoxes::default(),
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/window/window_settings/tests.rs"]
mod tests;
