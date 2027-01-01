//! What is read of the document that a window shows, while the active document of the session is another: a window beside the one in front (`tiles/behind.rs`) shows its own.

use std::sync::{Arc, Weak};

use diacraft_engine::doc::Document;

use super::ViewDocument;
use crate::app::DiacraftApp;
use crate::window::drawing_views::DrawingViews;

/// A document as a window last drew it. The revision of a session moves with every command and with every change of the active document, so it does not say whether one that is not active has
/// changed: the allocation does.
pub(in crate::window::drawing_views) struct DrawnFrom {
    document: ViewDocument,
    held: Weak<Document>,
    /// The revision of the session that its picture is counted by.
    revision: u64,
}

impl DrawingViews {
    /// Whether the window whose state is in the window's fields shows the active document of the session, so that a scene, a snap and a command are of what it shows. The window in front does.
    pub(crate) fn shows_the_active_document(&self) -> bool {
        self.lent.is_none_or(|lent| self.document_of(lent) == self.document_of(self.active()))
    }

    /// Notes that `document` is `held` at `revision`. One that has not changed keeps its revision, but for the one in front, whose picture follows the session.
    fn note_drawn(&mut self, document: ViewDocument, held: &Arc<Document>, revision: u64) {
        let follows_the_session = document == self.document_of(self.active());
        match self.drawn_from.iter_mut().find(|drawn| drawn.document == document) {
            Some(drawn) => {
                if follows_the_session || !std::ptr::eq(drawn.held.as_ptr(), Arc::as_ptr(held)) {
                    (drawn.held, drawn.revision) = (Arc::downgrade(held), revision);
                }
            }
            None => self.drawn_from.push(DrawnFrom { document, held: Arc::downgrade(held), revision }),
        }
    }
}

impl DiacraftApp {
    /// The document that the window in the window's fields shows: the active one for the window in front, and for one that is painted beside it the one that it names.
    pub(crate) fn document_on_view(&self) -> Option<&Document> {
        self.document_shown_as(self.ui.drawing_views.document_held())
    }

    /// The document that a window names `document`, whether it is the active one or not.
    pub(crate) fn document_shown_as(&self, document: ViewDocument) -> Option<&Document> {
        let views = &self.ui.drawing_views;
        if document == views.document_of(views.active()) {
            return self.session.document();
        }
        self.session.document_in(&document.to_string()).map(|held| &**held)
    }

    /// The revision that what is kept of the document on view is counted by: the session's, and for a document that is not active the one that it was last changed at.
    pub(crate) fn revision_on_view(&self) -> u64 {
        let views = &self.ui.drawing_views;
        if views.shows_the_active_document() {
            return self.session.revision();
        }
        let document = views.document_held();
        views.drawn_from.iter().find(|drawn| drawn.document == document).map_or_else(|| self.session.revision(), |drawn| drawn.revision)
    }

    /// Notes which documents have changed since the windows were last drawn. Nothing is done with no master open.
    pub(in crate::window::drawing_views) fn note_documents(&mut self) {
        let views = &mut self.ui.drawing_views;
        if views.of_masters().next().is_none() {
            views.drawn_from.clear();
            return;
        }
        let mut documents: Vec<ViewDocument> = views.of_masters().map(|(_, document)| document).collect();
        documents.push(ViewDocument::Drawing);
        views.drawn_from.retain(|drawn| documents.contains(&drawn.document));
        for document in documents {
            if let Some(held) = self.session.document_in(&document.to_string()) {
                views.note_drawn(document, held, self.session.revision());
            }
        }
    }
}
