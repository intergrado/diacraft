//! Save as PDF's job: the drawing as it was asked for, held back while the handwriting face it prints words in is on its way (`face_waits.rs`), then written
//! on a thread.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::channel;

use diacraft_engine::file::WriteGate;
use diacraft_engine::file_access::ScopeHandle;
use diacraft_engine::print::print_snapshot;
use diacraft_engine::{EngineError, guard, shown};
use diacraft_i18n::tl;
use egui::Context;
use serde_json::{Value, json};

use super::job_end::{Sent, Stopped, Why, sent_from_command};
use super::print_cancel::PrintCancel;
use super::print_refusal::print_refusal;
use super::{Running, close, own_file_words};
use crate::app::DiacraftApp;
use crate::window::fonts::face_waits::PdfAsked;
use crate::window::fonts::print_needs_handwriting;

impl DiacraftApp {
    /// Writes what a printer would be given to `text`, a PDF, with the engine's `file.print` operation, on a thread that holds a
    /// copy of the drawing (as an export does), so that the window is never held. The path has an export's rules: the drawing's own
    /// file is never written, and a link is refused. A print of words drawn in a handwriting face the window has not got waits for it first.
    pub(crate) fn print_pdf_text(&mut self, ctx: &Context, text: &str) {
        self.commit_pending_text();
        let name = shown(&Path::new(text).file_name().map_or_else(|| tl!("the PDF").to_owned(), |n| n.to_string_lossy().into_owned()), 64);
        if crate::files::export::is_own_file(Path::new(text), self.session().drawing_path()) {
            self.opening.banner = Some(own_file_words(&name));
            return;
        }
        // One that could not have the face gives its place to this one.
        if let Some(old) = self.ui.handwriting.waits.take_pdf()
            && old.text != text
        {
            self.release_file(Path::new(&old.text));
        }
        let Some(document) = self.session().document().cloned() else { return };
        let origin = self.print_origin();
        let mut params = self.print_pages().params();
        params.insert("path".to_owned(), json!(text));
        params.insert("color".to_owned(), json!(self.ui.print.choices.color().word()));
        let (params, scope) = (Value::Object(params), ScopeHandle::capture());
        let asked = PdfAsked { name, drawing: self.display_name(), document, origin, params, text: text.to_owned(), scope };
        if self.handwriting_is_missing() {
            let pages: Vec<u32> = self.print_plan().map(|plan| plan.pages.iter().map(|page| page.page).collect()).unwrap_or_default();
            if print_needs_handwriting(&asked.document, &pages) && self.fetch_handwriting(ctx) {
                self.ui.handwriting.waits.hold_pdf(asked);
                ctx.request_repaint();
                return;
            }
        }
        self.print_pdf_asked(ctx, asked);
    }

    /// Writes the PDF of `asked`.
    pub(crate) fn print_pdf_asked(&mut self, ctx: &Context, asked: PdfAsked) {
        let PdfAsked { name, drawing, document, origin, params, text, scope: _ } = asked;
        if let Some(running) = &self.ui.print.running {
            // The file picked for this one is let go, unless the print under way writes it.
            let written_now = running.pdf.as_deref() == Some(Path::new(&text));
            self.opening.banner = Some(tl!("{name} was not printed: another print is still under way.").replace("{name}", &name));
            if !written_now {
                self.release_file(Path::new(&text));
            }
            return;
        }
        let (tx, rx) = channel();
        let wake = ctx.clone();
        let hold = self.ui.print.hold.clone();
        let gate = Arc::new(WriteGate::default());
        let writes = Arc::clone(&gate);
        let spawned = self.run_in_background(close::PRINT_PDF_WORK, move || {
            // The hold is kept to the job's end, so that a test can tell that the job's thread has ended.
            if let Some(hold) = &hold {
                hold.wait_open();
            }
            let outcome = writes
                .around(|| guard::catch_panic(|| print_snapshot(&document, &origin, &params)))
                .unwrap_or_else(|msg| Err(EngineError::Internal { cmd: "file.print".to_owned(), msg }));
            let outcome = outcome.map_err(print_refusal);
            let failed = |why| Stopped { why: Why::Failed(why), sent: Sent::default() };
            let _ = tx.send(outcome.map(|done| sent_from_command(&done)).map_err(failed));
            wake.request_repaint();
        });
        if spawned.is_err() {
            self.opening.banner = Some(tl!("{name} was not printed: this build cannot work in the background.").replace("{name}", &name));
            self.release_file(Path::new(&text));
            return;
        }
        self.ui.print.outcome = None;
        self.set_work_notice(crate::window::notice::Work::Print, &tl!("Saving {name}...").replace("{name}", &name));
        let cancel = Arc::new(PrintCancel::new());
        self.ui.print.running = Some(Running { to: name, drawing, pdf: Some(PathBuf::from(text)), rx, cancel, gate });
        ctx.request_repaint();
    }
}
