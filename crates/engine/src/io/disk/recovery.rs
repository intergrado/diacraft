//! Native crash recovery: what a recovery copy is made of, its encoding, and the read of one, in a file of the recovery folder or as bytes a page keeps.
//!
//! A copy is of the drawing or of a stencil open for editing, and holds the changes of its master windows beside it ([`pending_masters`]).

pub(crate) mod pending_masters;
mod recovered;
mod version;

pub use recovered::Recovered;
pub use version::Version;

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use diacraft_doc::{COUNTED_ID_LIMIT, Document};
use diacraft_native::{Kind, Ledger, Limits, State, WriteOptions};

use crate::draw::counted_ids::counted_highest;
use crate::file::FileError;
use crate::memory::Reservation;
use crate::stencil::store::{LoadState, rows};
use pending_masters::PendingWindow;

/// Most bytes one recovery package may hold.
pub const MAX_BYTES: u64 = 64 * 1024 * 1024;
const WRITER: &str = "DiaCraft recovery";

/// The immutable data a background snapshot writer needs, not a second editing session.
pub struct Capture {
    pub(crate) unsaved: Unsaved,
    pub(crate) doc: Arc<Document>,
    pub(crate) baseline: Option<Arc<Document>>,
    pub(crate) ids: BTreeMap<u32, u32>,
    /// The master windows of the document that have changes.
    pub(crate) windows: Vec<PendingWindow>,
    pub(crate) _memory: crate::memory::Hold,
}

/// What a recovery copy is of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Subject {
    Drawing,
    /// A stencil open for editing: its id in `stencil.list`, what the window calls it, and the file it stands on (a path of the disk, or a place in My Shapes), none for a new one.
    Stencil {
        id: String,
        title: String,
        file: Option<PathBuf>,
    },
}

/// A document whose changes only the memory of the session holds, or those of one of its master windows.
#[derive(Clone, Debug)]
pub struct Unsaved {
    pub subject: Subject,
    pub version: Version,
}

impl Capture {
    /// What the copy is of.
    pub fn subject(&self) -> &Subject {
        &self.unsaved.subject
    }

    /// Which state of the document, and of its master windows, the copy holds.
    pub fn version(&self) -> &Version {
        &self.unsaved.version
    }

    /// This snapshot as the copy of `version`: for a snapshot taken of a trial of the session ([`Session::recovery_trial`](crate::Session::recovery_trial)), which is the copy of the
    /// session that was tried and not of the trial.
    #[must_use]
    pub fn of_version(mut self, version: Version) -> Capture {
        self.unsaved.version = version;
        self
    }

    /// Puts the changes of the master windows into the copy, each in a master of its own at the end, and says the names of those masters. The documents of the session are not touched. It is
    /// work for the thread that writes: [`Capture::write`] does it when nobody did before.
    pub fn take_in_windows(&mut self) -> Vec<String> {
        let windows = std::mem::take(&mut self.windows);
        if windows.is_empty() {
            return Vec::new();
        }
        let (doc, names) = pending_masters::with_pending(&self.doc, &windows);
        self.doc = Arc::new(doc);
        names
    }

    /// Writes only to the recovery store's temporary path. The current file is not accessed.
    pub fn write(&self, path: &Path) -> Result<(), String> {
        let bytes = self.to_bytes()?;
        let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(path).map_err(|why| why.to_string())?;
        file.write_all(&bytes).and_then(|()| file.sync_all()).map_err(|why| why.to_string())
    }

    /// The copy as the bytes of a `.diacraft` file of at most [`MAX_BYTES`], made within the memory a save may take: what [`Capture::write`] puts in its file, for a window whose copies are
    /// kept by its page. The `Err` says in words what made the drawing too large for one.
    pub fn to_bytes(&self) -> Result<Vec<u8>, String> {
        let held = crate::memory::held();
        let mut limits = Limits::for_save(held).map_err(|why| why.to_string())?;
        limits.max_file_bytes = limits.max_file_bytes.min(MAX_BYTES);
        let mut ids = self.ids.clone();
        if let Some(baseline) = &self.baseline {
            for page in baseline.pages.iter() {
                let shapes = page.shapes.walk().filter(|(shape, _)| !shape.del);
                let highest = counted_highest(shapes.map(|(shape, _)| shape.id)).min(COUNTED_ID_LIMIT);
                ids.entry(page.id).and_modify(|stored| *stored = (*stored).max(highest)).or_insert(highest);
            }
        }
        let state = State { ledger: Ledger(ids), content_stamp: None };
        let kind = match self.unsaved.subject {
            Subject::Drawing => Kind::Drawing,
            Subject::Stencil { .. } => Kind::Stencil,
        };
        let options = WriteOptions { kind, written_by: WRITER.to_owned(), preview: None, limits };
        let doc =
            if self.windows.is_empty() { Cow::Borrowed(&*self.doc) } else { Cow::Owned(pending_masters::with_pending(&self.doc, &self.windows).0) };
        // The copy, with the masters of the windows in it, holds what a save holds: nothing a deletion took from the comments, no document of a deleted shape and no picture of the drawing as it
        // was before.
        let written = crate::draw::comments::as_written(&doc);
        let less = crate::across::let_go::for_native(&written, || true);
        let made = diacraft_native::write(less.as_ref().unwrap_or(&written), &state, None, &options).map_err(|why| why.to_string())?;
        Ok(made.bytes)
    }
}

/// Read under the package and process budgets, without binding the result to a file.
pub fn read(path: &Path) -> Result<Recovered, String> {
    let reservation = crate::memory::reserve_read();
    let bytes = crate::file::read_file(path, MAX_BYTES.min(reservation.bytes())).map_err(|why| why.to_string())?;
    opened(&bytes, &reservation)
}

/// [`read`] of a copy that is in memory already, as a page hands one over: under the same budgets, and refused in the same words.
pub fn read_bytes(bytes: Vec<u8>) -> Result<Recovered, String> {
    let reservation = crate::memory::reserve_read();
    let limit = MAX_BYTES.min(reservation.bytes());
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > limit {
        return Err(FileError::TooLarge { limit }.to_string());
    }
    opened(&bytes, &reservation)
}

/// The drawing in `bytes`, read within what `reservation` leaves.
fn opened(bytes: &[u8], reservation: &Reservation) -> Result<Recovered, String> {
    // In the browser the rows of the stencils' masters come first, as for any file.
    let stand = rows::state();
    rows::needed().map_err(|waits| if let LoadState::Failed(why) = stand { why } else { waits }.to_string())?;
    let limits = crate::nativefile::open::limits_of(reservation);
    let mut read = crate::nativefile::read_native(bytes, &limits).map_err(|why| why.to_string())?;
    let memory = crate::memory::Hold::new(read.model_bytes);
    crate::draw_stand_ins(&mut read.doc);
    Ok(Recovered { read, title: None, _memory: memory })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/disk/recovery/tests.rs"]
mod tests;
