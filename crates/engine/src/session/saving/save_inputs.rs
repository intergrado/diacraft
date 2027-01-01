//! **What a save takes out of its session at once**, so that the file is made with no session at hand.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, Weak};

use diacraft_doc::Document;
use diacraft_doc::stamp::Stamp;
use jiff::tz::TimeZone;

use super::doc_mark::DocMark;
use super::saved_file::Crossed;
use super::stamps::Stamps;
use crate::draw::page_index::PageIndex;
use crate::file::OpenFile;
use crate::history::{Form, History};
use crate::local_time::{Now, offset_at};
use crate::memory::{Budget, Hold};
use crate::nativefile::StampWork;
use crate::session::let_go::LetGo;
use crate::session::{HeldMemory, held};

/// **What a save takes out of its session at once**: the drawing, its file and what the session knows of them. Every part is shared with the session, so it costs no copy of the drawing, and it
/// may go to another thread. What making a file reads of the session is here and nowhere else.
pub(crate) struct SaveInputs {
    /// The drawing that is saved.
    pub doc: Arc<Document>,
    /// The file it was read from or last saved to.
    pub source: Option<OpenFile>,
    /// The model that file reads as.
    pub baseline: Option<Arc<Document>>,
    /// The drawing as its file holds it: another than `doc` when there are changes that are not saved.
    pub(super) clean: Arc<Document>,
    /// The highest `ID` given on each page.
    pub(super) given_ids: BTreeMap<u32, u32>,
    pub(super) history: History,
    /// What the session holds of the model ([`crate::Session::model_held`]).
    pub(super) model_held: u64,
    pub(super) untitled_stencil: bool,
    /// Set when the drawing has another form than its file ([`Crossed`]).
    pub(super) crossed: Option<Crossed>,
    /// The built-in stencils that are open, those that were named and could not be opened, and what the open stencils hold.
    pub(super) open_stencils: Vec<&'static str>,
    pub(super) unopened_stencils: Vec<&'static str>,
    pub(super) stencil_bytes: u64,
    /// The time the save records, in seconds since 1970, read once.
    pub(super) now: Option<i64>,
    /// The zone the session tells its time in.
    pub(super) zone: TimeZone,
    /// The language a file that is written whole states for its root style: the one a new drawing is made in.
    pub language: diacraft_doc::lang::Tag,
    pub picture_clock: fn() -> diacraft_render::Clock,
    pub budget: Budget,
    pub(super) stamp_work: Arc<Mutex<StampWork>>,
    /// Counts the drawing once its session has let go of it ([`DocMark`]).
    pub hold: Arc<Hold>,
    pub taken_from: TakenFrom,
}

/// Which document of a session a save was taken from, its version then and the form of that: none of them keeps the document alive.
#[derive(Clone)]
pub(crate) struct TakenFrom {
    pub mark: Weak<DocMark>,
    pub version: Weak<Document>,
    pub form: Form,
}

impl SaveInputs {
    /// The drawing that is saved.
    pub(crate) fn document(&self) -> &Document {
        &self.doc
    }

    pub(crate) fn source(&self) -> Option<&OpenFile> {
        self.source.as_ref()
    }

    pub(crate) fn history(&self) -> &History {
        &self.history
    }

    /// [`crate::Session::is_dirty`].
    pub(crate) fn is_dirty(&self) -> bool {
        !Arc::ptr_eq(&self.doc, &self.clean) || self.source.as_ref().is_some_and(OpenFile::lacks_drawn)
    }

    /// [`crate::Session::is_stencil`].
    pub(crate) fn is_stencil(&self) -> bool {
        self.source.as_ref().is_some_and(OpenFile::is_stencil) || self.untitled_stencil
    }

    /// The format whose form the drawing has, when that is not the form of its own file and a save writes the file whole.
    pub(crate) fn crossed(&self) -> Option<Crossed> {
        self.crossed
    }

    /// The time the save records, in seconds since 1970.
    pub(crate) fn now(&self) -> Option<i64> {
        self.now
    }

    /// That time with the offset of the session's zone at it ([`crate::Session::local_now`]).
    pub(crate) fn local_now(&self) -> Option<Now> {
        let unix = self.now?;
        Some(Now { unix, utc_offset: offset_at(&self.zone, unix), zone: self.zone.clone() })
    }

    pub(crate) fn open_stencils(&self) -> &[&'static str] {
        &self.open_stencils
    }

    pub(crate) fn unopened_stencils(&self) -> &[&'static str] {
        &self.unopened_stencils
    }

    /// Calls the drawing `title`, in the copy that is saved.
    pub(crate) fn call_it(&mut self, title: &str) {
        if *self.doc.title != *title {
            let mut called = Document::clone(&self.doc);
            called.title = Arc::from(title);
            self.doc = Arc::new(called);
        }
    }

    /// [`crate::Session::held_memory`], as the process stands now.
    pub(crate) fn held_memory(&self) -> HeldMemory {
        HeldMemory { drawing: self.source.as_ref().map_or(0, OpenFile::held_bytes), stencils: self.stencil_bytes, process: self.budget.held() }
    }

    /// What the session holds of the model, its undo and redo steps included.
    pub(crate) fn model_held(&self) -> u64 {
        self.model_held
    }

    /// What the session would hold of the model with `what` let go of, counted whole.
    pub(crate) fn held_without(&self, what: LetGo) -> u64 {
        let read = self.source.as_ref().and_then(|file| file.content_stamp_cell().read_model());
        let mut docs: Vec<&Document> = vec![&self.doc];
        if what == LetGo::Steps {
            docs.push(&self.clean);
            docs.extend(self.baseline.as_deref());
            docs.extend(read.as_deref());
        }
        held::held_bytes_with_stand_ins(docs)
    }

    /// [`crate::Session::id_floor`], asked of a temporary index.
    pub(crate) fn id_floor(&self, page: u32, index: &mut PageIndex) -> u32 {
        super::id_floor_of(&self.given_ids, self.baseline.as_deref(), page, index)
    }

    fn stamps(&self) -> Stamps<'_> {
        Stamps { doc: &self.doc, source: self.source.as_ref(), budget: &self.budget, work: &self.stamp_work }
    }

    /// [`crate::Session::content_stamp`].
    pub(crate) fn content_stamp(&self) -> Option<Stamp> {
        self.stamps().content_stamp()
    }

    /// [`crate::Session::content_unchanged`].
    pub(crate) fn content_unchanged(&self) -> Option<bool> {
        self.stamps().content_unchanged()
    }

    /// Whether the drawing is saved and is the content its stamp says ([`Stamps::is_as_stamped`]).
    pub(crate) fn is_as_stamped(&self) -> bool {
        !self.is_dirty() && self.stamps().is_as_stamped()
    }

    /// The stamp of the drawing's content with `at` as its modified time.
    pub(crate) fn stamp_at(&self, at: &Arc<str>) -> Option<Stamp> {
        self.stamps().stamp_at(at)
    }
}
