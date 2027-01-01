//! The ShapeSheet windows go with the document they show: a shape of a master and one of the drawing's page may have one `ID`, and what is typed in a sheet goes to the active document.

use super::ViewDocument;
use crate::app::DiacraftApp;
use crate::sheet::SheetState;
use crate::window::drawing_views::{DrawingViews, ViewId};

impl DrawingViews {
    /// The document `from` gives way to `to`: its sheets are kept, and those of `to` are open again as they were left.
    fn change_sheets(&mut self, from: ViewDocument, to: ViewDocument, open: &mut SheetState) {
        let kept = self.sheets.iter().position(|(document, _)| *document == to).map(|at| self.sheets.swap_remove(at).1);
        let left = open.change_tabs(kept.unwrap_or_default());
        if !left.is_empty() {
            self.sheets.push((from, left));
        }
    }

    /// Lets go of the sheets of a document whose window is closed.
    pub(super) fn forget_sheets_of(&mut self, document: ViewDocument) {
        self.sheets.retain(|(kept, _)| *kept != document);
    }
}

impl DiacraftApp {
    /// The window `incoming` takes the place of `outgoing`: what the program window shows of the document of the one gives way to what it shows of the document of the other.
    pub(in crate::window::drawing_views) fn follow_the_document(&mut self, outgoing: ViewId, incoming: ViewId) {
        let views = &self.ui.drawing_views;
        let (from, to) = (views.document_of(outgoing), views.document_of(incoming));
        if from == to {
            return;
        }
        // The simulation is of a page of the drawing.
        self.close_simulation();
        self.ui.drawing_views.change_sheets(from, to, &mut self.ui.sheet);
    }
}
