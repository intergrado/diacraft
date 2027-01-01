//! The documents that the windows of a drawing show: the drawing itself, and a master in a window of its own.
//!
//! **A window names its document, and the window in front shows the document that commands work on.** To bring a window of another document to the front is to make that document the active one
//! (`switch.rs`), and after every command the two are compared the other way round ([`DiacraftApp::follow_documents`]): a master that was opened gets a window, the window of the document that
//! a command made active comes to the front, and one whose document is gone closes. A master has one window, which stands after those of the drawing and has no number.

mod on_view;
mod sheets;
mod view_document;

pub(super) use on_view::DrawnFrom;
pub(crate) use view_document::ViewDocument;

use diacraft_engine::MasterWindow;
use diacraft_engine::said;
use diacraft_engine::shown;
use serde_json::json;

use super::{DrawingViews, Entry, ParkedView, ViewBoxes, ViewId};
use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::stencils::{DOCUMENT_TITLE, document_stencil_title};

/// The command that makes a document the active one.
const ACTIVATE: &str = "document.activate";

/// The most characters of a master window's name that a title shows.
const TITLE_MOST: usize = 128;

/// Why New Window opens none like the window of a master.
pub(crate) const ONE_WINDOW: &str = said!("A master has only one window: choose the drawing's window first.");

/// What a program is told that closes the window of a master as any other window.
pub(super) const CLOSED_BY_ITS_OWN: &str = "Close it with master.close, and say whether to update the master.";

/// A master window as its tab names it.
pub(crate) struct MasterTitle {
    /// The master's name and that of what the master belongs to.
    pub(crate) name: String,
    /// Whether it has changes that are not in its master.
    pub(crate) unsaved: bool,
}

impl DrawingViews {
    /// The document that the window `id` shows.
    pub(crate) fn document_of(&self, id: ViewId) -> ViewDocument {
        self.entries.iter().find(|entry| entry.id == id).map_or(ViewDocument::Drawing, |entry| entry.document)
    }

    /// The page the window `id` shows, `held` being the page of the view whose state is in the window's fields.
    pub(crate) fn page_of(&self, id: ViewId, held: Option<u32>) -> Option<u32> {
        self.entries.iter().find(|entry| entry.id == id)?.parked.as_ref().map_or(held, |parked| parked.page)
    }

    /// The document of the window whose state is in the window's fields.
    pub(crate) fn document_held(&self) -> ViewDocument {
        self.document_of(self.held())
    }

    /// Whether the window in front is that of a master.
    pub(crate) fn shows_a_master(&self) -> bool {
        self.document_of(self.active()).is_master()
    }

    /// The window of `document` that was in front last.
    pub(crate) fn window_of(&self, document: ViewDocument) -> Option<ViewId> {
        self.stack.iter().rev().copied().find(|id| self.document_of(*id) == document)
    }

    /// The windows of masters, each with its document.
    fn of_masters(&self) -> impl Iterator<Item = (ViewId, ViewDocument)> + '_ {
        self.entries.iter().filter(|entry| entry.document.is_master()).map(|entry| (entry.id, entry.document))
    }

    /// Adds the window of the master `document` whose state is `parked`, at the back and after every other window. → its id, `None` when no id is left.
    fn add_master(&mut self, document: ViewDocument, parked: ParkedView, next_id: impl FnOnce() -> Option<ViewId>) -> Option<ViewId> {
        let id = next_id()?;
        self.entries.push(Entry { id, number: 0, group: None, document, parked: Some(Box::new(parked)), hidden_at: 0 });
        self.stack.insert(0, id);
        Some(id)
    }
}

impl DiacraftApp {
    /// Brings the windows in line with the documents of the session, as every command may have opened, closed or chosen one. Nothing is done with no master open.
    pub(crate) fn follow_documents(&mut self) {
        let views = &self.ui.drawing_views;
        if views.lent.is_some() || (views.of_masters().next().is_none() && self.session.master_windows().next().is_none()) {
            return;
        }
        let open: Vec<(ViewDocument, bool)> =
            self.session.master_windows().filter_map(|window| Some((ViewDocument::of_master(&window.id)?, window.in_front))).collect();
        let new: Vec<ViewDocument> = open.iter().map(|(document, _)| *document).filter(|document| views.window_of(*document).is_none()).collect();
        let gone: Vec<ViewId> =
            views.of_masters().filter(|(_, shown)| !open.iter().any(|(document, _)| document == shown)).map(|(id, _)| id).collect();
        let chosen = open.iter().find(|(_, in_front)| *in_front).map_or(ViewDocument::Drawing, |(document, _)| *document);
        for document in &new {
            self.add_window_of_master(*document);
        }
        let changed = self.follow_the_active_document(chosen);
        for id in &gone {
            if let Some(entry) = self.ui.drawing_views.remove(*id) {
                self.ui.drawing_views.forget_sheets_of(entry.document);
            }
        }
        if (changed || !new.is_empty() || !gone.is_empty()) && self.drawings.tiles.is_on() {
            self.give_areas();
        }
    }

    /// What a person reads for the master window `id`, whose title by the engine is `title`.
    pub(crate) fn master_window_read(&self, id: &str, title: &str) -> String {
        self.session.master_windows().find(|window| window.id == id).map_or_else(|| title.to_owned(), |window| title_as_read(&window))
    }

    /// A master was opened: its window, at the back, with the rulers and without the grid, and the page fitted.
    fn add_window_of_master(&mut self, document: ViewDocument) {
        let mut parked = ParkedView::opened_like(&self.ui, &self.ui.drawing_views.source());
        parked.page = None;
        parked.views.clear();
        parked.set_boxes(ViewBoxes { grid: false, ..ViewBoxes::NEW });
        self.ui.drawing_views.add_master(document, parked, || self.drawings.next_view());
    }

    /// The window of `chosen`, the document that a command made the active one, comes to the front. What was typed in the window that was there has been sent before the command ran
    /// (`commands::ends_text_edit`). → whether another window is in front now.
    fn follow_the_active_document(&mut self, chosen: ViewDocument) -> bool {
        let outgoing = self.ui.drawing_views.active();
        if self.ui.drawing_views.document_of(outgoing) == chosen {
            return false;
        }
        let Some(incoming) = self.ui.drawing_views.window_of(chosen) else { return false };
        self.show_in_front(outgoing, incoming);
        true
    }

    /// Makes the document that the window `id` shows the active one, before that window comes to the front. It is no step of any document. The `Err` says in words why it is not: **no document is
    /// switched under a dialog or a question**, which names a shape or a page by a number that another document has too.
    pub(super) fn activate_document_of(&mut self, id: ViewId) -> Result<(), String> {
        let views = &self.ui.drawing_views;
        let document = views.document_of(id);
        if document == views.document_of(views.active()) {
            return Ok(());
        }
        // A save that is under way is finished in the document that it was begun in.
        if let Some(why) = self.refused_by_a_save(ACTIVATE) {
            return Err(why);
        }
        self.switch_verdict()?;
        // The picture of the window that goes to the back is still that of its document.
        self.note_documents();
        self.session.execute(ACTIVATE, &json!({ "document": document.to_string() })).map(|_| ()).map_err(|why| refusal_words(&why))
    }
}

/// The master window `document` of `session` as its tab names it; `None` once it is closed.
pub(crate) fn master_title(session: &diacraft_engine::Session, document: ViewDocument) -> Option<MasterTitle> {
    let window = session.master_windows().find(|window| ViewDocument::of_master(&window.id) == Some(document))?;
    Some(MasterTitle { name: shown(&title_as_read(&window), TITLE_MOST), unsaved: window.unsaved })
}

/// What a person reads for the master window `window`: the engine's title, which a program reads, with the Document Stencil's title in the window's language.
pub(crate) fn title_as_read(window: &MasterWindow<'_>) -> String {
    // The engine writes `Box (Document Stencil)`.
    let name = window.title.strip_suffix(')').and_then(|title| title.strip_suffix(DOCUMENT_TITLE)?.strip_suffix(" (")).filter(|_| window.of_drawing);
    name.map_or_else(|| window.title.to_owned(), |name| format!("{name} ({})", document_stencil_title()))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/drawing_views/documents/tests.rs"]
mod tests;
