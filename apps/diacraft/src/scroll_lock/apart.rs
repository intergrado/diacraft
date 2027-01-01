//! The state of a lock, read on a thread of its own, so that a system that is slow to answer holds the window up once, and for a short time.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use diacraft_ui_egui::ScrollLock;

/// A reader of a lock's state on its own thread. One question is on its way at a time: while an answer is overdue nothing more is asked, nobody waits, and the state is not known.
pub struct Apart {
    ask: Sender<()>,
    answers: Receiver<Option<bool>>,
    /// The longest a question waits for its answer.
    within: Duration,
    /// The last question got no answer in time.
    overdue: bool,
}

impl Apart {
    /// Starts the thread, which opens the reader with `open` at the first question. It ends when there is no reader to be had, and when this is dropped. `None` when the system gives no
    /// thread.
    pub fn new<R: FnMut() -> Option<bool>>(within: Duration, open: impl FnOnce() -> Option<R> + Send + 'static) -> Option<Apart> {
        let (ask, asked) = channel::<()>();
        let (answer, answers) = channel();
        let work = move || {
            if asked.recv().is_err() {
                return;
            }
            let Some(mut read) = open() else { return };
            while answer.send(read()).is_ok() && asked.recv().is_ok() {}
        };
        match std::thread::Builder::new().name("scroll-lock".to_owned()).spawn(work) {
            Ok(_) => Some(Apart { ask, answers, within, overdue: false }),
            Err(why) => {
                log::warn!("no thread to read Scroll Lock with: {why}");
                None
            }
        }
    }
}

impl ScrollLock for Apart {
    fn is_on(&mut self) -> Option<bool> {
        if self.overdue {
            // What comes late is the answer to an older press. It is let go, and shows that the system answers again.
            self.answers.try_recv().ok()?;
            self.overdue = false;
        }
        self.ask.send(()).ok()?;
        let answer = self.answers.recv_timeout(self.within);
        self.overdue = answer.is_err();
        answer.ok().flatten()
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft/src/scroll_lock/apart/tests.rs"]
mod tests;
