//! The bundled stencils read beside the window's thread for the pictures of the tiles in view, two at a time at most.
//!
//! No read waits in a queue: a tile in view asks again in each frame until its stencil has been read, so the tiles in view come first and a new search leaves nothing behind. A stencil
//! that has been read is kept aside by the window's session, so that its icons, its outlines and a drop of its shapes read nothing.

use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Duration;

use diacraft_engine::stencil::store::LoadState;
use diacraft_engine::stencil::{Units, bundled_rows};
use diacraft_engine::{Session, guard, memory};
use egui::Context;

use super::{MasterInfo, Scratch};
use crate::app::DiacraftApp;

/// The most stencils read for tiles at once.
const MOST_AT_ONCE: usize = 2;

/// How often the window looks again at a reading thread if the thread has not woken it.
const POLL: Duration = Duration::from_millis(250);

/// The reads of bundled stencils that run.
#[derive(Default)]
pub(crate) struct TileReads {
    running: Vec<TileRead>,
    /// What a read that ends wakes: the window's, kept from the frames before.
    wake: Option<Context>,
}

/// A bundled stencil being read.
struct TileRead {
    id: String,
    /// The window's count of drawings when the read began: what it brings back is for that drawing.
    generation: u64,
    done: Receiver<TileOutcome>,
}

/// What a reading thread brings back.
enum TileOutcome {
    /// A session for the tiles, with the stencil open.
    Read(Box<Scratch>),
    /// It was refused room while a file was being read.
    Busy,
    /// It cannot be read.
    Unreadable,
}

impl TileReads {
    /// Whether the read of the stencil `id` can begin: it does not run, and fewer run than may.
    fn has_room_for(&self, id: &str) -> bool {
        self.running.len() < MOST_AT_ONCE && !self.running.iter().any(|read| read.id == id)
    }

    fn began(&mut self, read: TileRead) {
        self.running.push(read);
    }

    fn is_running(&self) -> bool {
        !self.running.is_empty()
    }

    /// Takes the reads that have ended, each with its stencil's id, its count of drawings and what it brought back.
    fn ended(&mut self) -> Vec<(String, u64, TileOutcome)> {
        let mut ended = Vec::new();
        for read in std::mem::take(&mut self.running) {
            match read.done.try_recv() {
                Ok(outcome) => ended.push((read.id, read.generation, outcome)),
                Err(TryRecvError::Empty) => self.running.push(read),
                Err(TryRecvError::Disconnected) => ended.push((read.id, read.generation, TileOutcome::Unreadable)),
            }
        }
        ended
    }
}

impl DiacraftApp {
    /// Whether the window's session holds the stencil that `master`'s picture is read from. A search result of a bundled stencil that is closed is of a file the session has not read: **it is
    /// read beside the window's thread, once, and the stencil is not opened**, and this is `false` until it has been (the tile is a box). In the browser, which has no thread, it is read here, and
    /// the file is asked for first. A master of a built-in stencil, of a stencil file and of an open stencil is ready as it was. `false` also where the file is not here, or cannot be read (not
    /// tried again), or was refused room while a file was being read (tried again when no read holds the budget).
    pub(super) fn read_for_tile(&mut self, master: &MasterInfo) -> bool {
        let Some(id) = master.stencil.as_deref() else { return true };
        if self.session.stencils().get(id).is_some() || bundled_rows::find(id).is_none() {
            return true;
        }
        if self.ui.stencils.unreadable.contains(id) || self.stencil_file_state(id) != LoadState::Ready {
            return false;
        }
        if memory::reserved() == 0 {
            self.ui.stencils.deferred.remove(id);
        } else if self.ui.stencils.deferred.contains(id) {
            return false;
        }
        if self.has_file_host() {
            return self.read_for_tile_here(id);
        }
        self.start_tile_read(id);
        // A read that had answered by the time it was started has been kept.
        self.session.stencils().get(id).is_some()
    }

    /// Keeps what the reads for tiles have brought back: the window's session keeps each model aside, and the session made for the tiles draws their outlines. Runs before every frame.
    pub(crate) fn advance_tile_reads(&mut self, ctx: &Context) {
        if self.ui.stencils.tile_reads.wake.is_none() {
            self.ui.stencils.tile_reads.wake = Some(ctx.clone());
        }
        for (id, generation, outcome) in self.ui.stencils.tile_reads.ended() {
            // The tiles in view ask again in the frame that follows.
            ctx.request_repaint();
            // The drawing was replaced meanwhile: what was read for it is dropped, and a tile in view asks again.
            if generation == self.ui.generation {
                self.take_tile_read(id, outcome);
            }
        }
        if self.ui.stencils.tile_reads.is_running() {
            ctx.request_repaint_after(POLL);
        }
    }

    /// The browser's read, on the page's thread: the window's session keeps the stencil.
    fn read_for_tile_here(&mut self, id: &str) -> bool {
        match self.session.load_bundled(id) {
            Ok(_) => true,
            Err(_) if memory::reserved() > 0 => {
                self.ui.stencils.deferred.insert(id.to_owned());
                false
            }
            Err(_) => {
                self.ui.stencils.unreadable.insert(id.to_owned());
                false
            }
        }
    }

    /// Starts the read of the bundled stencil `id`, unless it runs already or as many run as may.
    fn start_tile_read(&mut self, id: &str) {
        if !self.ui.stencils.tile_reads.has_room_for(id) {
            return;
        }
        let (tx, done) = channel();
        let wake = self.ui.stencils.tile_reads.wake.clone();
        let stencil = id.to_owned();
        let units = self.tile_units();
        let spawned = self.run_read(move || {
            // The window may be gone: there is nobody to tell.
            let _ = tx.send(read_bundled(&stencil, units));
            if let Some(ctx) = wake {
                ctx.request_repaint();
            }
        });
        match spawned {
            Ok(()) => match done.try_recv() {
                Ok(outcome) => self.take_tile_read(id.to_owned(), outcome),
                Err(_) => self.ui.stencils.tile_reads.began(TileRead { id: id.to_owned(), generation: self.ui.generation, done }),
            },
            // A thread that does not start: its tiles stay boxes.
            Err(e) => {
                log::warn!("a stencil could not be read in the background: {e}");
                self.ui.stencils.unreadable.insert(id.to_owned());
            }
        }
    }

    fn take_tile_read(&mut self, id: String, outcome: TileOutcome) {
        match outcome {
            TileOutcome::Read(scratch) => self.keep_read_for_tiles(id, *scratch),
            TileOutcome::Busy => {
                self.ui.stencils.deferred.insert(id);
            }
            TileOutcome::Unreadable => {
                self.ui.stencils.unreadable.insert(id);
            }
        }
    }

    fn keep_read_for_tiles(&mut self, id: String, scratch: Scratch) {
        // A stencil that was opened while it was read is the window's own, and the tiles take that one.
        if self.session.stencils().get(&id).is_some() || !self.session.keep_bundled_from(scratch.holds(), &id) {
            return;
        }
        self.ui.stencils.scratch_opens = self.ui.stencils.scratch_opens.saturating_add(1);
        self.ui.stencils.scratch.insert(scratch.held_as().to_owned(), Some(scratch));
    }
}

/// Reads the bundled stencil `id` into a session of its own for the tiles. A reading that panics is one that cannot be read.
fn read_bundled(id: &str, units: Units) -> TileOutcome {
    crate::work::count(|w| w.stencil_reads += 1);
    match guard::catch_panic(|| Scratch::open_bundled_in(id, &Session::new(), units)) {
        Ok(Some(scratch)) => TileOutcome::Read(Box::new(scratch)),
        // This read's own reservation has ended with it: what is reserved is another read's.
        _ if memory::reserved() > 0 => TileOutcome::Busy,
        _ => TileOutcome::Unreadable,
    }
}
