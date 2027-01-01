//! The read of the face the Symbol dialog shows. A face of an East Asian font lists tens of thousands of characters, so the read runs on a
//! thread of its own (in the browser at once), and only the answer for the font asked for last is kept.

mod data;

use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use diacraft_engine::guard;
use diacraft_engine::measure::{SharedFonts, measure_fonts_now};
use diacraft_fonts::{FontDb, FontStyle};
use egui::Context;

pub(crate) use data::FaceData;

/// How long a frame waits before it looks for the answer again.
const LOOK_AGAIN: Duration = Duration::from_millis(100);

/// One font's read at a time, numbered, so that a late answer for another font is dropped.
pub(crate) struct FaceReader {
    /// The number of the read asked for last.
    asked: u64,
    /// The family of that read, as it was asked for.
    family: Option<String>,
    sender: Sender<(u64, FaceData)>,
    answers: Receiver<(u64, FaceData)>,
    /// The answer of the read numbered `asked`, once it is there.
    data: Option<Arc<FaceData>>,
}

impl FaceReader {
    pub(crate) fn new() -> FaceReader {
        let (sender, answers) = channel();
        FaceReader { asked: 0, family: None, sender, answers, data: None }
    }

    /// Reads the regular face of `family`, unless it was asked for last. `shared` holds the machine's fonts, where there are any; `also` are
    /// characters besides those of the sets that are to be drawn though the face lacks them.
    pub(crate) fn ask(&mut self, ctx: &Context, family: &str, shared: Option<&SharedFonts>, also: &[char]) {
        if self.family.as_deref() == Some(family) {
            return;
        }
        let number = self.next_number(family);
        crate::work::count(|w| w.symbol_face_reads += 1);
        start_read(ctx.clone(), self.sender.clone(), number, (family.to_owned(), also.to_vec()), shared.cloned());
    }

    /// The number of a new read, for `family`; what was found before is let go.
    fn next_number(&mut self, family: &str) -> u64 {
        self.asked = self.asked.wrapping_add(1);
        self.family = Some(family.to_owned());
        self.data = None;
        self.asked
    }

    /// Takes the answer if it came; an answer to an earlier read is dropped.
    pub(crate) fn poll(&mut self, ctx: &Context) {
        while let Ok((number, data)) = self.answers.try_recv() {
            if number == self.asked {
                self.data = Some(Arc::new(data));
            }
        }
        if self.reading() {
            ctx.request_repaint_after(LOOK_AGAIN);
        }
    }

    /// What the read found, once it is there.
    pub(crate) fn data(&self) -> Option<Arc<FaceData>> {
        self.data.clone()
    }

    /// What was found for `family`: `None` while it is being read, and when another font was asked for last.
    pub(crate) fn data_for(&self, family: &str) -> Option<Arc<FaceData>> {
        self.data().filter(|_| self.family.as_deref() == Some(family))
    }

    /// Whether a read was asked for and is not answered.
    pub(crate) fn reading(&self) -> bool {
        self.family.is_some() && self.data.is_none()
    }
}

/// Runs the read on a thread of its own; a thread that cannot start answers with nothing.
#[cfg(not(target_arch = "wasm32"))]
fn start_read(ctx: Context, sender: Sender<(u64, FaceData)>, number: u64, asked: (String, Vec<char>), shared: Option<SharedFonts>) {
    let back = sender.clone();
    let spawned = std::thread::Builder::new().name("diacraft-symbols".into()).spawn(move || {
        // The dialog may be gone by now, and the answer then has no one to go to.
        let _ = back.send((number, read(&asked, shared.as_ref())));
        ctx.request_repaint();
    });
    if spawned.is_err() {
        let _ = sender.send((number, FaceData::empty()));
    }
}

/// The browser has one thread: the read runs at once.
#[cfg(target_arch = "wasm32")]
fn start_read(_ctx: Context, sender: Sender<(u64, FaceData)>, number: u64, asked: (String, Vec<char>), shared: Option<SharedFonts>) {
    let _ = sender.send((number, read(&asked, shared.as_ref())));
}

/// The regular face of the family `asked` names, read with its other characters. It waits for a scan of the machine's fonts that is still going, so it is not for the window's thread;
/// with no fonts shared it reads the bundled ones. A read that panics gives nothing.
fn read(asked: &(String, Vec<char>), shared: Option<&SharedFonts>) -> FaceData {
    let (family, also) = asked;
    guard::catch_panic(|| {
        let db = shared.map(SharedFonts::get).or_else(measure_fonts_now).unwrap_or_else(|| Arc::new(FontDb::bundled()));
        FaceData::of(db.resolve(family, FontStyle::default()).face, &db, also)
    })
    .unwrap_or_else(|_| FaceData::empty())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/insert/symbol/face/tests.rs"]
mod tests;
