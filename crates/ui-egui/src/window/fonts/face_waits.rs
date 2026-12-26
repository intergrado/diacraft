//! What waits for the handwriting face before it goes out (`hand-drawn.md`): an export, the PDF of a print and a picture for the clipboard that hold words
//! drawn in the face. Nothing is written, in another face or at all, until the face has come or the person says to use the stand-in. The window stays usable
//! meanwhile. The card that says so, with its buttons, is `face_wait_card.rs`. A window with no host carries the face, so nothing waits there.
//!
//! What waits is the window's, not a drawing's, and holds all it writes: its drawing may change, go behind another tab or be closed meanwhile.

use std::path::Path;

use diacraft_engine::doc::Document;
use diacraft_engine::file_access::ScopeHandle;
use diacraft_engine::print::PrintOrigin;
use egui::Context;
use serde_json::Value;

use crate::app::DiacraftApp;
use crate::files::export::Then;
use crate::host::system_clipboard::ReadyCopy;

/// What waits for the face, at most one of each kind.
#[derive(Default)]
pub(crate) struct FaceWaits {
    export: Option<ExportAsked>,
    pdf: Option<PdfAsked>,
    copy: Option<ReadyCopy>,
}

/// Which kind of thing waits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Wait {
    Export,
    Pdf,
    Copy,
}

/// An export as it was asked for: the drawing as it was then, and what writes it.
pub(crate) struct ExportAsked {
    /// The file's name, as words say it.
    pub(crate) name: String,
    pub(crate) document: Document,
    pub(crate) command: &'static str,
    pub(crate) params: Value,
    pub(crate) text: String,
    pub(crate) then: Then,
    pub(crate) scope: ScopeHandle,
}

/// The PDF of a print as it was asked for.
pub(crate) struct PdfAsked {
    /// The file's name, as words say it.
    pub(crate) name: String,
    /// The drawing's name.
    pub(crate) drawing: String,
    pub(crate) document: Document,
    pub(crate) origin: PrintOrigin,
    pub(crate) params: Value,
    pub(crate) text: String,
    pub(crate) scope: ScopeHandle,
}

impl FaceWaits {
    /// The kinds that wait, in the order the card tells of them.
    pub(crate) fn kinds(&self) -> impl Iterator<Item = Wait> {
        [(Wait::Export, self.export.is_some()), (Wait::Pdf, self.pdf.is_some()), (Wait::Copy, self.copy.is_some())]
            .into_iter()
            .filter_map(|(kind, waits)| waits.then_some(kind))
    }

    /// The name of the file a kind writes.
    pub(crate) fn name(&self, kind: Wait) -> Option<&str> {
        match kind {
            Wait::Export => self.export.as_ref().map(|asked| asked.name.as_str()),
            Wait::Pdf => self.pdf.as_ref().map(|asked| asked.name.as_str()),
            Wait::Copy => None,
        }
    }

    /// Whether an export waits, and whether a PDF does.
    pub(crate) fn holds(&self, kind: Wait) -> bool {
        self.kinds().any(|held| held == kind)
    }

    /// Whether a copy that holds shapes waits: what a paste takes meanwhile, as of a copy on its way to the system clipboard.
    pub(crate) fn holds_shapes(&self) -> bool {
        self.copy.as_ref().is_some_and(ReadyCopy::holds_shapes)
    }

    /// The export that waits, to say what its end is told with.
    pub(crate) fn export_mut(&mut self) -> Option<&mut ExportAsked> {
        self.export.as_mut()
    }

    pub(crate) fn hold_export(&mut self, asked: ExportAsked) {
        self.export = Some(asked);
    }

    pub(crate) fn hold_pdf(&mut self, asked: PdfAsked) {
        self.pdf = Some(asked);
    }

    pub(crate) fn hold_copy(&mut self, copy: ReadyCopy) {
        self.copy = Some(copy);
    }

    pub(crate) fn take_export(&mut self) -> Option<ExportAsked> {
        self.export.take()
    }

    pub(crate) fn take_pdf(&mut self) -> Option<PdfAsked> {
        self.pdf.take()
    }

    pub(crate) fn take_copy(&mut self) -> Option<ReadyCopy> {
        self.copy.take()
    }
}

impl DiacraftApp {
    /// Whether an export waits for the face that is on its way: another is refused as under way. One that could not have the face is replaced by the next.
    pub(crate) fn export_waits(&self) -> bool {
        self.ui.handwriting.waits.holds(Wait::Export) && !self.ui.handwriting.failed()
    }

    /// As [`DiacraftApp::export_waits`], for the PDF of a print.
    pub(crate) fn pdf_waits(&self) -> bool {
        self.ui.handwriting.waits.holds(Wait::Pdf) && !self.ui.handwriting.failed()
    }

    /// Everything that waits goes out, with the face or in the stand-in.
    pub(crate) fn release_face_waits(&mut self, ctx: &Context) {
        let kinds: Vec<Wait> = self.ui.handwriting.waits.kinds().collect();
        for kind in kinds {
            self.release_face_wait(ctx, kind);
        }
    }

    /// What waits of `kind` goes out now.
    pub(crate) fn release_face_wait(&mut self, ctx: &Context, kind: Wait) {
        match kind {
            Wait::Export => {
                if let Some(asked) = self.ui.handwriting.waits.take_export() {
                    asked.scope.clone().run(|| self.export_asked(ctx, asked));
                }
            }
            Wait::Pdf => {
                if let Some(asked) = self.ui.handwriting.waits.take_pdf() {
                    asked.scope.clone().run(|| self.print_pdf_asked(ctx, asked));
                }
            }
            Wait::Copy => {
                if let Some(copy) = self.ui.handwriting.waits.take_copy() {
                    self.copy_asked(ctx, copy);
                }
            }
        }
    }

    /// The person gave up what waits of `kind`: nothing of it is written.
    pub(crate) fn cancel_face_wait(&mut self, kind: Wait) {
        match kind {
            Wait::Export => {
                if let Some(asked) = self.ui.handwriting.waits.take_export() {
                    self.release_file(Path::new(&asked.text));
                }
            }
            Wait::Pdf => {
                if let Some(asked) = self.ui.handwriting.waits.take_pdf() {
                    self.release_file(Path::new(&asked.text));
                }
            }
            Wait::Copy => self.cancel_waiting_copy(),
        }
    }
}
