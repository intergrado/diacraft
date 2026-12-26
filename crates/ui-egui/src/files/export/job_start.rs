//! Starting the job of an export: the drawing as it was asked for, held back while the handwriting face it draws words in is on its way (`face_waits.rs`).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::channel;

use diacraft_engine::doc::Document;
use diacraft_engine::file::WriteGate;
use diacraft_engine::file_access::ScopeHandle;
use diacraft_engine::{EngineError, guard};
use diacraft_i18n::{filled, tl};
use egui::Context;
use serde_json::Value;

use super::{EXPORT_WORK, ExportJob, Then, UNDER_WAY, name_of, not_exported, run_in_working_copy};
use crate::app::DiacraftApp;
use crate::files::save_kinds::is_drawio;
use crate::window::fonts::face_waits::ExportAsked;
use crate::window::fonts::words_need_handwriting;

impl DiacraftApp {
    /// Runs `command` with `params` on a copy of the drawing, on a thread (with a host for files, on the page's thread a frame later), as the one export under way: it writes `text`, and
    /// `then` is what follows its end. The automation roots in force go with it (`run_in_background`). An export of words drawn in a handwriting face the window has not got waits for
    /// it first (`face_waits.rs`), and is of the drawing as it was asked for. → why one cannot begin, as the end of "<name> was not exported: ".
    pub(crate) fn start_export_job(
        &mut self,
        ctx: &Context,
        command: &'static str,
        params: Value,
        text: &str,
        then: Then,
    ) -> Result<(), &'static str> {
        if self.exporting_now() || self.export_waits() {
            return Err(UNDER_WAY);
        }
        // One that could not have the face gives its place to this one.
        if let Some(old) = self.ui.handwriting.waits.take_export()
            && old.text != text
        {
            self.release_file(Path::new(&old.text));
        }
        // What is written is the drawing with the label being typed in it.
        self.commit_pending_text();
        let Some(document) = self.session().document().cloned() else { return Ok(()) };
        let name = name_of(Path::new(text));
        let asked = ExportAsked { name, document, command, params, text: text.to_owned(), then, scope: ScopeHandle::capture() };
        if self.handwriting_is_missing()
            && words_need_handwriting(&asked.document, &drawn_pages(&asked.document, command, &asked.params))
            && self.fetch_handwriting(ctx)
        {
            self.ui.handwriting.waits.hold_export(asked);
            ctx.request_repaint();
            return Ok(());
        }
        self.begin_export_job(ctx, asked)
    }

    /// An export that waited for the face goes on.
    pub(crate) fn export_asked(&mut self, ctx: &Context, asked: ExportAsked) {
        let (name, path) = (asked.name.clone(), PathBuf::from(&asked.text));
        if let Err(why) = self.begin_export_job(ctx, asked) {
            self.opening.banner = Some(not_exported(&name, why));
            // The file picked for it is let go, unless the export under way writes it.
            if self.exporting.job.as_ref().is_none_or(|job| job.path != path) {
                self.release_file(&path);
            }
        }
    }

    /// Starts the job of `asked`. → as `start_export_job`.
    fn begin_export_job(&mut self, ctx: &Context, asked: ExportAsked) -> Result<(), &'static str> {
        if self.exporting_now() {
            return Err(UNDER_WAY);
        }
        let ExportAsked { name, document, command, params, text, then, scope: _ } = asked;
        let (tx, rx) = channel();
        let wake = ctx.clone();
        let hold = self.exporting.hold.clone();
        let gate = Arc::new(WriteGate::default());
        let writes = Arc::clone(&gate);
        let of = params.clone();
        let spawned = self.run_in_background(EXPORT_WORK, move || {
            // The hold is kept to the job's end, so that a test can tell that the job's thread has ended.
            if let Some(hold) = &hold {
                hold.wait_open();
            }
            let outcome = writes
                .around(|| guard::catch_panic(|| run_in_working_copy(document, command, &params)))
                .unwrap_or_else(|msg| Err(EngineError::Internal { cmd: command.to_owned(), msg }));
            // The window may have been closed meanwhile; there is nobody to tell.
            let _ = tx.send(outcome);
            wake.request_repaint();
        });
        if spawned.is_err() {
            return Err("this build cannot work in the background");
        }
        let words = match then {
            Then::ProcessDocument { .. } => filled(tl!("Writing {name}..."), &[("name", &name)]),
            Then::Drawing { .. } | Then::Report(_) => filled(tl!("Exporting {name}..."), &[("name", &name)]),
        };
        self.set_work_notice(crate::window::notice::Work::Export, &words);
        self.exporting.job = Some(ExportJob { name, path: PathBuf::from(text), params: of, scope: ScopeHandle::capture(), rx, then, gate });
        ctx.request_repaint();
        Ok(())
    }
}

/// The pages of `doc` whose words `command` draws with `params`: none for a report of data, a process model, a Mermaid flowchart or a draw.io file.
fn drawn_pages(doc: &Document, command: &str, params: &Value) -> Vec<u32> {
    let wordless = |path: &str| {
        let extension = Path::new(path).extension().and_then(|e| e.to_str()).unwrap_or_default();
        is_drawio(extension) || ["bpmn", "mmd", "mermaid"].iter().any(|known| known.eq_ignore_ascii_case(extension))
    };
    if command == "report.export" || command == "file.export" && params["path"].as_str().is_some_and(wordless) {
        return Vec::new();
    }
    let id = |value: &Value| value.as_u64().and_then(|n| u32::try_from(n).ok());
    if let Some(page) = id(&params["page"]) {
        return vec![page];
    }
    if let Some(ids) = params["pages"].as_array() {
        return ids.iter().filter_map(id).collect();
    }
    doc.pages.iter().filter(|page| !page.background).map(|page| page.id).collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/files/export/job_start/tests.rs"]
mod tests;
