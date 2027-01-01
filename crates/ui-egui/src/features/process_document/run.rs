//! Saving from the Process Document card: the choices are kept in the drawing, the name is asked and `process.document` writes the file on a thread.

use std::path::{Path, PathBuf};

use diacraft_engine::file_access::ScopeHandle;
use diacraft_engine::process_doc::file_endings;
use diacraft_engine::{EngineError, shown};
use diacraft_i18n::{filled, reason, tl, tn};
use egui::Context;
use serde_json::{Value, json};

use super::card::Card;
use super::words::words;
use super::{FileType, Pending, file_types};
use crate::app::DiacraftApp;
use crate::dialogs::ask::{Replacing, is_there};
use crate::files::export::{Then, export_failure_text, is_own_file, own_file_text, skipped_text};
use crate::files::kind_words::dialog_words::WORD_DOCUMENT;
use crate::files::save_kinds::{SaveKind, stem_of};
use crate::host::file_host::Purpose;

impl DiacraftApp {
    /// Why Save cannot go on: no page is ticked, another export is under way or the window has no way to ask for a name.
    pub(super) fn why_no_document(&self, card: &Card) -> Option<&'static str> {
        if card.pages.ticked().is_empty() {
            return Some(tl!("Choose at least one page."));
        }
        if self.exporting_now() || self.export_waits() || self.export_dialog_open() {
            return Some(tl!("Another export is still under way."));
        }
        (!self.export_dialog_available()).then(|| tl!("This window has no dialog to name a file."))
    }

    /// Save...: keeps the choices in the drawing when the card says to, then asks for the name. → whether the card goes: a drawing that refuses the choices keeps it, with the words.
    pub(super) fn save_process_document(&mut self, ctx: &Context, card: &mut Card) -> bool {
        let pages = card.pages.ticked();
        if card.remember
            && let Err(why) = self.execute("process.document_set", &Value::Object(card.choices.kept(&pages)))
        {
            card.error = Some(crate::commands::refusal::refusal_words(&why));
            return false;
        }
        let file_type = self.exporting.process.file_type;
        let Some(kind) = file_types().into_iter().find(|kind| kind.word == file_type) else { return false };
        let mut params = card.choices.report(&pages);
        params.insert("words".to_owned(), Value::Object(words()));
        // The choices the drawing keeps are not read: the card's are all here.
        params.insert("saved".to_owned(), json!(false));
        let asked = self.exporting.process.open_when_done && self.can_open_the_report();
        // A file is opened for a person's click alone, never for a program's.
        let open = asked && !self.automated();
        let note = (asked && !open).then(|| tl!("Only a person's click opens the file."));
        let suggestion = format!("{}.{}", stem_of(&self.file_title()), kind.ending);
        let kinds = self.report_kinds(&kind);
        self.exporting.process.pending = Some(Pending { params, ending: kind.ending, open, note });
        self.ask_export_name(ctx, suggestion, kinds);
        // Nothing asks: a name that comes later is not this report's.
        if !self.export_dialog_open() && !self.name_card_for(Purpose::Export) {
            self.exporting.process.forget_the_name();
        }
        true
    }

    /// The one kind of file that the Save dialog of a report offers: the type that the card chose.
    fn report_kinds(&self, kind: &FileType) -> Vec<SaveKind> {
        if kind.word == "docx" {
            return vec![SaveKind { label: WORD_DOCUMENT, extension: "docx" }];
        }
        self.export_kinds().into_iter().filter(|of| of.extension == kind.ending).collect()
    }

    /// The name chosen for the report: given the type's ending when it has none, refused when it is the drawing's own file, and asked about when a file that the dialog did not see is there.
    pub(crate) fn write_process_document(&mut self, ctx: &Context, path: PathBuf) {
        let Some(ending) = self.exporting.process.pending.as_ref().map(|pending| pending.ending) else { return };
        let (text, typed) = match self.report_name(&path, ending) {
            Ok(named) => named,
            Err(refusal) => return self.refuse_process_document(refusal),
        };
        // The report is written from a copy of the drawing that has no file, so the window keeps the drawing's own file from being written over.
        if is_own_file(Path::new(&text), self.session().drawing_path()) {
            return self.refuse_process_document(own_file_text(&name_of(Path::new(&text))));
        }
        if typed && matches!(is_there(&text), Ok(true)) {
            self.saving.replacing = Some(Replacing::Export(PathBuf::from(text)));
            self.saving.replacing_scope = ScopeHandle::capture();
            ctx.request_repaint();
            return;
        }
        self.run_process_document(ctx, &text);
    }

    /// The file to write for `path`, and whether the type's ending was added to it. → the words of why it cannot be one.
    fn report_name(&self, path: &Path, ending: &str) -> Result<(String, bool), String> {
        let Some(text) = path.to_str() else {
            return Err(tl!("That file name is not text DiaCraft can use, so nothing was written.").to_owned());
        };
        let Some(extension) = path.extension() else { return Ok((format!("{text}.{ending}"), true)) };
        if file_endings().any(|(known, _)| extension.eq_ignore_ascii_case(known)) {
            return Ok((text.to_owned(), false));
        }
        let endings = file_types().iter().map(|kind| format!(".{}", kind.ending)).collect::<Vec<_>>().join(", ");
        Err(filled(
            tl!("{name} was not written: a process document ends in one of these: {endings}."),
            &[("name", &name_of(path)), ("endings", &endings)],
        ))
    }

    fn refuse_process_document(&mut self, words: String) {
        self.exporting.process.forget_the_name();
        self.opening.banner = Some(words);
    }

    /// Writes the report to `text`, whose type is settled, on a thread.
    pub(crate) fn run_process_document(&mut self, ctx: &Context, text: &str) {
        let Some(Pending { mut params, open, note, .. }) = self.exporting.process.pending.take() else { return };
        params.insert("path".to_owned(), Value::from(text));
        let then = Then::ProcessDocument { open, note };
        if let Err(why) = self.start_export_job(ctx, "process.document", Value::Object(params), text, then) {
            let name = name_of(Path::new(text));
            self.opening.banner = Some(filled(tl!("{name} was not written: {why}."), &[("name", &name), ("why", &reason(why))]));
        }
    }

    /// What the window does when the report has been written, or has not.
    pub(crate) fn finish_process_document(
        &mut self,
        ctx: &Context,
        name: &str,
        path: &Path,
        open: bool,
        note: Option<&'static str>,
        outcome: Result<Value, EngineError>,
    ) {
        let done = match outcome {
            Ok(done) => done,
            Err(e) => {
                self.opening.banner = Some(export_failure_text(name, &e));
                self.release_file(path);
                return;
            }
        };
        self.opening.banner = None;
        let head = wrote_text(name, &done);
        let tail = [skipped_text(&done, true), note.map(str::to_owned)].into_iter().flatten().collect::<Vec<_>>().join(" ");
        self.set_notice(format!("{head} {tail}").trim_end());
        // In the browser the engine wrote the file in memory: it is handed to the person now.
        self.hand_over(ctx, path, &head, &tail);
        if open {
            self.show_written_file(ctx, path);
        }
    }
}

/// The name of the file at `path`, as a message says it.
fn name_of(path: &Path) -> String {
    path.file_name().map_or_else(|| tl!("the file").to_owned(), |n| shown(&n.to_string_lossy(), 64))
}

/// "Wrote Orders.html: 14 elements on 2 pages."
fn wrote_text(name: &str, done: &Value) -> String {
    let elements = done["elements"].as_u64().unwrap_or(0);
    let pages = done["pages"].as_array().map_or(0, |pages| u64::try_from(pages.len()).unwrap_or(u64::MAX));
    filled(
        tl!("Wrote {name}: {elements} on {pages}."),
        &[("name", name), ("elements", &tn!(elements, "{n} element", "{n} elements")), ("pages", &tn!(pages, "{n} page", "{n} pages"))],
    )
}
