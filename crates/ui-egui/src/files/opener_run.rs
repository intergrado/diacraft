//! One run of an opener on a thread of its own, on a file the window wrote, and its answer to come.

use std::path::Path;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use diacraft_engine::guard;
use egui::Context;

use crate::files::link_open::OpenError;
use crate::files::web_export::FileOpener;

/// An opener at work: the file's name, for the words, and its answer to come.
pub(crate) struct OpenerRun {
    name: String,
    answer: Receiver<Result<(), OpenError>>,
}

impl OpenerRun {
    /// Starts `opener` on the file at `path`, called `name`, on a thread named `thread`. A panic of the opener is an answer that it could not. → the run, or why no thread
    /// could be started.
    pub(crate) fn start(ctx: &Context, thread: &str, opener: FileOpener, path: &Path, name: String) -> Result<OpenerRun, (String, String)> {
        let (tx, rx) = channel();
        let wake = ctx.clone();
        let written = path.to_path_buf();
        let spawned = std::thread::Builder::new().name(thread.into()).spawn(move || {
            // An opener that panics could not open it.
            let result = guard::catch_panic(|| opener(&written)).unwrap_or_else(|why| Err(OpenError::NotStarted(why)));
            // A window that was closed meanwhile has nobody to tell.
            let _ = tx.send(result);
            wake.request_repaint();
        });
        match spawned {
            Ok(_) => Ok(OpenerRun { name, answer: rx }),
            Err(e) => Err((name, e.to_string())),
        }
    }

    /// The name and the answer of the run in `slot` when it has come, taking the run out; `None` while there is none or it has not, and a frame is then asked for later.
    pub(crate) fn answered(slot: &mut Option<OpenerRun>, ctx: &Context) -> Option<(String, Result<(), OpenError>)> {
        let result = match slot.as_ref()?.answer.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(250));
                return None;
            }
            Err(TryRecvError::Disconnected) => Err(OpenError::NotStarted("the opener stopped".to_owned())),
        };
        slot.take().map(|run| (run.name, result))
    }
}
