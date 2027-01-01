//! The open document and its undo history, and the file it was read from when it was opened from one.

use super::Session;
use super::clipboard;
use super::held::Held;
use super::let_go::LetGo;
use super::saving::{Crossed, DocMark, Forms};
use super::{Recorded, Restamp};
use crate::draw::Clipboard;
use crate::draw::counted_ids::counted;
use crate::draw::protect::document_protection::DocumentProtection;
use crate::error::Result;
use crate::file::{ContentStamp, OpenFile};
use crate::history::{Form, History};
use diacraft_doc::{COUNTED_ID_LIMIT, Document, RawElement};
use std::collections::BTreeMap;
use std::sync::Arc;

/// The open document and its undo history, and the file it was read from when it was opened from one. A session holds one for each of its documents ([`side`](super::side)).
#[derive(Clone)]
pub(crate) struct State {
    pub(super) doc: Arc<Document>,
    pub(super) history: History,
    /// The file's path and bytes, shared by every snapshot of this state: `None` for a document made by `file.new`, and until
    /// it is first saved. A save replaces it with the file it wrote.
    pub(super) source: Option<OpenFile>,
    /// The document that the file (or, for a document never saved, the blank document `file.new` made) holds: the drawing is **unsaved** when
    /// the document is not this very allocation. Compared by pointer, so an edit and its undo are clean again, and no pass over the document
    /// is made to know: no edit audits the document as a whole.
    pub(super) clean: Arc<Document>,
    /// The document as reading `source`'s bytes gives it: the model a save compares the document with, to write what changed and keep the
    /// rest. `None` with no `source`.
    pub(super) baseline: Option<Arc<Document>>,
    /// The **high-water mark** of shape `ID`s, by page: the highest `ID` the session has given to a shape on the page (a drop, a connector). An
    /// `ID` that has been a shape's is not given again, though the shape was deleted or its drop undone: a formula that named it does
    /// not come to name another shape, and the writer does not meet a new shape where the file had a picture. Taken with the `ID`s in the
    /// page now and in the baseline by [`Session::id_floor`](super::Session::id_floor); it goes with the document, so a command that fails puts it back.
    pub(super) given_ids: BTreeMap<u32, u32>,
    /// What `edit.copy` and `edit.cut` put aside: the shapes of this document, with the masters they use, or the shapes of another drawing read from the system clipboard.
    /// It goes with the document, so a new or opened drawing starts with none, and a command that fails puts it back as it was.
    pub(super) clipboard: Option<Clipboard>,
    /// The number of that copy: of the copies of two sessions, the one with the higher number is the newer. It goes with the copy.
    pub(super) copied: u64,
    /// What a window read from another program, for `edit.paste_external`. It goes with the document, as the clipboard does.
    pub(super) incoming: Option<clipboard::Incoming>,
    /// **What the session holds of the model** ([`held`](super::held)): the document, its undo and redo steps and the documents a save keeps, by the allocations they hold between them, each
    /// once, and the characters of the strings. It is kept by what each edit adds and what each step let go of frees, so that no edit counts the drawing whole; it moves with the
    /// document and the history (a failed command puts it back with them), and an undo or a redo leaves it as it is (the documents are the same).
    pub(super) held: Held,
    /// What the count was when the file was opened: the drawing as the reader made it, which the file's own hold ([`OpenFile::held_bytes`]) holds already, by the reader's price. The
    /// session's hold is what the count has grown by since (edits, steps, the model a save keeps), so that the process counts the model once. `0` for a drawing that no file made.
    pub(super) opened: u64,
    /// What the model a save keeps (the baseline) holds that the drawing and its steps do not: what of the file reads otherwise than the drawing says it, held until the next save
    /// (`diacraft_sheetxml::model::hold_once`: the rest is the drawing's own).
    /// It is in the count and in the process's ledger (a read of another file must leave room for it), and the figure of an edit is **that much more**: the figure is what the drawing
    /// and its steps may hold, and a drawing is not refused a shape because it was saved. `0` before a save (the baseline is then the document that was opened).
    pub(super) baseline_extra: u64,
    /// Whether the count above includes the document a pending content stamp keeps (the drawing as it was read from a foreign file, [`crate::file::ContentStamp`]): it is a document the
    /// session holds beside the others, and the stamp lets go of it when it is made, which the count has not been told ([`State::note_read`]).
    pub(super) read_counted: bool,
    /// The document is a stencil that has no file yet ([`Session::be_an_untitled_stencil`](super::Session::be_an_untitled_stencil)). Once it is saved, its file says what it is.
    pub(super) untitled_stencil: bool,
    /// The form the file holds the drawing in. The document has another ([`History::form`]) after a save across that it could not become the reading of, as it was changed while the save was made,
    /// and after an Undo or a Redo over a save across. A save then writes the file whole.
    pub(super) forms: Forms,
    /// How far Auto Size has carried the drawing of each page ([`Carried`](super::Carried)), in paper inches: a command that fails puts it back.
    pub(super) carried: Arc<BTreeMap<u32, (f64, f64)>>,
    /// Tells this document from the one that takes its place: every clone of the state has the same.
    pub(super) mark: Arc<DocMark>,
    /// The drawing as it was before the first edit that the running command made while a box of Protect Document was on: what the command is judged against when it ends
    /// ([`super::protection_watch`]). `None` between commands.
    pub(super) watch: Option<Arc<Document>>,
}

impl State {
    /// The state as a trial copy of the session holds it: the same documents, with no undo steps and no clipboard, so that what the copy's hold counts is what a command adds.
    pub(super) fn trial_copy(&self) -> State {
        let mut copy = self.clone();
        copy.history = History::default();
        copy.clipboard = None;
        copy.incoming = None;
        copy.opened = copy.held.bytes;
        copy.read_counted = false;
        copy
    }

    /// Whether the file holds less than the drawing: the document is not the one it was written from, or the file lacks something drawn ([`OpenFile::lacks_drawn`]).
    pub(super) fn is_unsaved(&self) -> bool {
        !Arc::ptr_eq(&self.doc, &self.clean) || self.source.as_ref().is_some_and(OpenFile::lacks_drawn)
    }

    /// The document a pending content stamp keeps ([`Session::kept_read`]).
    pub(super) fn kept_read(&self) -> Option<Arc<Document>> {
        self.source.as_ref().and_then(|file| file.content_stamp_cell().read_model())
    }

    /// This state with `read`, the document as its file holds it, as what a save into the file compares with, where the open changed the one that the session was given ([`Session::set_read_baseline`]).
    pub(crate) fn with_read_baseline(mut self, read: Option<Document>) -> State {
        if let Some(read) = read {
            self.baseline = Some(Arc::new(read));
        }
        self
    }

    /// Raises the marks of the `ID`s given on each page to the highest the file holds there, before the model of the file (the baseline) is replaced or let go of: a shape of the file that was
    /// deleted is in no later one, and its `ID` is not given again.
    pub(super) fn keep_given_ids(&mut self) {
        let Some(old) = self.baseline.clone() else { return };
        for page in old.pages.iter() {
            if let Some((highest, _)) = crate::draw::page_stats(&old, page.id) {
                self.raise_mark(page.id, highest.min(COUNTED_ID_LIMIT));
            }
        }
    }

    /// Raises the mark of `page` to `id`, an `ID` that a shape of it has or had. A stray's is not taken (`counted_ids.rs`), so a mark is at most [`COUNTED_ID_LIMIT`]: that one says that the page has
    /// no room for new `ID`s.
    pub(super) fn raise_mark(&mut self, page: u32, id: u32) {
        let mark = self.given_ids.entry(page).or_insert(0);
        *mark = (*mark).max(counted(id));
    }

    /// Notes that a save wrote a version of the form `saved`, before its file takes the place of the one the document stands on → the form of the file written ([`Forms::note_saved`]).
    pub(super) fn note_form_saved(&mut self, saved: Form, crossed: Option<Crossed>) -> Form {
        self.forms.note_saved(saved, self.source.as_ref().and_then(OpenFile::format), crossed)
    }

    /// Lets go of `what` ([`super::Session::let_go`]). The drawing is as unsaved as it was.
    pub(super) fn let_go(&mut self, what: LetGo) {
        self.history.let_go_of_all();
        if what == LetGo::AllButTheDrawing {
            self.keep_given_ids();
            self.baseline = None;
            if !Arc::ptr_eq(&self.doc, &self.clean) {
                self.clean = Arc::new(Document::new_blank());
            }
        }
    }

    /// Notes whether the document the stamp keeps is still kept (`kept`): when it was counted and the stamp has been made since, it was let go of and the count has not taken from it what that
    /// freed, so it may be more than what is held, and is made again, whole, when it passes the figure.
    pub(super) fn note_read(&mut self, kept: bool) {
        if self.read_counted && !kept {
            self.read_counted = false;
            self.held.drifted = true;
        }
    }

    /// **A save records its time**: on the drawing that was saved, on the one in the session and on what the next save compares with, all as the file holds it. It is no edit:
    /// the drawing is clean afterwards when it was before. A step of the history keeps its own time, and undo and redo give it the drawing's (`view::carry_settings`). A drawing that was what
    /// its stamp said before the save gave it a time is stamped again over the drawing with the time: the time is no edit of it.
    pub(super) fn record(&mut self, recorded: Recorded) {
        if let Some(at) = recorded.at {
            let same = Arc::ptr_eq(&self.doc, &self.clean);
            self.clean = crate::view::with_modified(Arc::clone(&self.clean), Some(&at));
            self.doc = if same { Arc::clone(&self.clean) } else { crate::view::with_modified(Arc::clone(&self.doc), Some(&at)) };
            self.baseline = self.baseline.take().map(|held| crate::view::with_modified(held, Some(&at)));
        }
        if let Some(restamp) = recorded.restamp
            && let Some(source) = self.source.take()
        {
            let cell = match restamp {
                Restamp::Pending => {
                    let cell = ContentStamp::pending();
                    cell.keep(Arc::clone(&self.clean));
                    cell
                }
                Restamp::Known(stamp) => ContentStamp::known(stamp),
            };
            self.source = Some(source.with_content_stamp_cell(cell));
        }
    }
}

impl Session {
    /// Save As has called the stencil that is open `title` and is no step of the history: a step made before it, undone or redone, keeps that title.
    pub(crate) fn keep_title(&mut self, title: &str) {
        if let Some(state) = self.state.as_mut() {
            state.history.name_documents(&Arc::from(title));
        }
    }

    /// Calls the drawing `title`, as a Save As of a stencil does: no undo step.
    pub(crate) fn call_the_drawing(&mut self, cmd: &str, title: &str) -> Result<()> {
        self.edit_view(cmd, |doc| {
            let changed = *doc.title != *title;
            if changed {
                doc.title = Arc::from(title);
            }
            Ok(((), changed))
        })
    }

    /// Puts `doc`, a copy of the open drawing, in its place as a drawing that has no file, a fresh history and no undo ([`Session::replace_document`]). The copy is a
    /// stencil when the drawing was one, and it holds the ledger of the shape `ID`s given, as the open of the file left it.
    pub(crate) fn replace_with_copy(&mut self, cmd: &str, mut doc: Document) -> Result<()> {
        // A copy has no protected preview, so that its first save makes its picture. The other boxes of Protect Document stay.
        DocumentProtection { preview: false, ..DocumentProtection::of(&doc) }.put(&mut doc);
        let stencil = self.is_stencil();
        let given_ids = self.state.as_ref().map(|state| state.given_ids.clone()).unwrap_or_default();
        self.replace_document(cmd, doc)?;
        if let Some(state) = self.state.as_mut() {
            state.untitled_stencil = stencil;
            for (page, highest) in given_ids {
                let mark = state.given_ids.entry(page).or_insert(0);
                *mark = (*mark).max(highest);
            }
        }
        Ok(())
    }

    /// The baseline of a drawing just opened from its file is `read`, the document as the file holds it, where the open changed the one the drawing was given: it broke a loop of
    /// containers the file holds, or took out values of the simulation that are nobody's. A save into the file then writes what the open repaired, as it writes an
    /// edit (the splice writes the pages that differ from the baseline, and no other), and the drawing is clean all the same: the open is no edit and no step of the
    /// history. `read` shares every page the open left alone with the drawing.
    pub(crate) fn set_read_baseline(&mut self, read: Document) {
        if let Some(state) = self.state.as_mut() {
            state.baseline = Some(Arc::new(read));
        }
        self.publish_held();
    }

    /// [`Session::set_read_baseline`] where the open took something out of DiaCraft's data, which the file holds as `read`; nothing where it did not.
    pub(super) fn keep_data_as_read(&mut self, read: Option<Arc<RawElement>>) {
        let Some(doc) = self.state.as_ref().map(|state| &state.doc) else { return };
        let same = match (&read, &doc.diacraft) {
            (Some(read), Some(now)) => Arc::ptr_eq(read, now),
            (read, now) => read.is_none() && now.is_none(),
        };
        if !same {
            let read = Document { diacraft: read, ..Document::clone(doc) };
            self.set_read_baseline(read);
        }
    }
}
