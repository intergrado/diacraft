//! One window for the files a person opens on Windows and Linux: a double-click on a file opens a tab in the window that runs.
//!
//! The first start takes a file lock in the settings folder, listens there where only this person's starts reach it, and writes where, with a fresh token.
//! A later start with a file finds the lock taken, sends the file's path, and ends once a frame of that window has queued it
//! ([`DocumentOpens::hand_over`]). When it hears nothing in time it opens a window of its own, so a file is never taken and lost. The system lets
//! go of the lock of a program that crashed. `docs/architecture.md`, "One window for the files", gives the rules and the limits.
//!
//! macOS needs none of this: the system gives a double-clicked file to the program that runs.

mod again;
mod deadline;
mod endpoint;
mod listener;
mod lock;
mod part;
mod request;
mod running;
mod service;
mod stream;
mod token;
mod transport;

pub use part::{Place, Surroundings};
pub use running::Running;
pub use transport::Transport;

use std::path::Path;
use std::time::{Duration, Instant};

use diacraft_ui_egui::{DocumentOpens, HandedOver};

use crate::args::Options;
use endpoint::Endpoint;
use lock::Lock;
use request::Request;
use stream::Stream;

/// How long the starts wait for each other, generous enough for a window that is still being made.
pub const TIMING: Timing =
    Timing { handoff: Duration::from_secs(10), silence: Duration::from_secs(2), frame: Duration::from_secs(8), request: Duration::from_secs(5) };

/// How long a start waits before it tries the lock again.
const RETRY: Duration = Duration::from_millis(100);

/// What is kept back of a start's own wait, so that the window has answered or given up before the start gives up on it.
const ANSWER_MARGIN: Duration = Duration::from_millis(500);

/// What the window answers once it has the files. It answers nothing else.
const TAKEN: &[u8] = b"ok";

/// How long each side waits. The tests use shorter ones.
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    /// A later start's whole time to hand its files over, or to take the place of a window that ends.
    pub handoff: Duration,
    /// How long it goes on where nobody listens at all.
    pub silence: Duration,
    /// How long a connection waits for a frame of the window to take the files.
    pub frame: Duration,
    /// How long a connection has to send its whole request.
    pub request: Duration,
}

/// What came of a start's try ([`claim`]).
pub enum Launch {
    /// The window of this start takes the files of later ones, for as long as [`Running`] lives.
    First(Running),
    /// The window that runs has the files: this start ends.
    HandedOver,
    /// Neither, and why: this start opens its files in a window of its own.
    Apart(String),
}

/// Why the files were not handed over this time.
enum Unsent {
    /// Nobody listens: the lock's holder is only just starting, or ends.
    Silent(String),
    /// Somebody listens and did not say that it took them.
    Untaken(String),
    /// It will never take them.
    Never(String),
}

/// Gives the file of this start to the window that runs, where there is one and the start may ([`part`]). → whether it did: the start is over then. Else this start's window takes
/// the files of later starts through `opens`, or none, and the log says why.
pub fn handed_over(options: &Options, opens: &DocumentOpens) -> bool {
    let program = std::env::current_exe().ok();
    let env = |name: &str| std::env::var_os(name);
    handed_over_in(options, opens, &Surroundings { env: &env, exe_dir: program.as_deref().and_then(Path::parent) }, TIMING)
}

/// [`handed_over`] in the surroundings `around`, with the waits of `timing`: the seam of the tests.
pub fn handed_over_in(options: &Options, opens: &DocumentOpens, around: &Surroundings<'_>, timing: Timing) -> bool {
    let (place, files) = match part::place(options, around).and_then(|place| Ok((place, part::files(options, around)?))) {
        Ok(asked) => asked,
        Err(why) => {
            log::info!("this start hands no file over and takes none: {why}");
            return false;
        }
    };
    match claim(&place, &files, opens, timing) {
        Launch::HandedOver => {
            log::info!("the file went to the window of DiaCraft that runs: this start ends");
            true
        }
        Launch::First(mut running) => {
            log::info!("a file that is opened from now on opens in this window");
            opens.at_the_end(move |left| {
                running.end();
                again::start_for(&left);
            });
            false
        }
        Launch::Apart(why) => {
            log::info!("this start opens a window of its own: {why}");
            false
        }
    }
}

/// Becomes the start whose window takes the files, or gives `files` to the one that is. Until `timing.handoff` is over, each round tries the lock, which is free once a window has
/// ended, and then the window that holds it. A start with no file never waits: it opens a window of its own.
pub fn claim(place: &Place, files: &HandedOver, opens: &DocumentOpens, timing: Timing) -> Launch {
    let lock = match Lock::open(&place.folder) {
        Ok(lock) => lock,
        Err(why) => return Launch::Apart(why),
    };
    let began = Instant::now();
    let mut silent_since = None;
    loop {
        match lock.try_take() {
            Ok(true) => return Running::begin(lock, place, opens, timing).map_or_else(Launch::Apart, Launch::First),
            Ok(false) if files.paths.is_empty() => return Launch::Apart("it has no file to give to the window that runs".to_owned()),
            Ok(false) => {}
            Err(why) => return Launch::Apart(why),
        }
        let left = timing.handoff.saturating_sub(began.elapsed());
        let (why, over) = match hand_to(place, files, left) {
            Ok(()) => return Launch::HandedOver,
            Err(Unsent::Never(why)) => (why, true),
            Err(Unsent::Untaken(why)) => {
                silent_since = None;
                (why, false)
            }
            Err(Unsent::Silent(why)) => {
                let since = *silent_since.get_or_insert_with(Instant::now);
                (why, since.elapsed() >= timing.silence)
            }
        };
        if over || began.elapsed() >= timing.handoff {
            return Launch::Apart(format!("the window that runs did not take the file ({why})"));
        }
        std::thread::sleep(RETRY);
    }
}

/// Offers `files` to the window that runs, with `left` for all of it.
fn hand_to(place: &Place, files: &HandedOver, left: Duration) -> Result<(), Unsent> {
    let endpoint = Endpoint::read(&place.folder).ok_or_else(|| Unsent::Silent("it does not say where it listens".to_owned()))?;
    if endpoint.screen != place.screen {
        return Err(Unsent::Never("it is on another screen".to_owned()));
    }
    let request = Request { files: files.clone(), wait: left.saturating_sub(ANSWER_MARGIN) };
    let line = request.line(&endpoint.token).ok_or_else(|| Unsent::Never("the file's name cannot be sent".to_owned()))?;
    let silent = |e: std::io::Error| Unsent::Silent(e.to_string());
    let until = Instant::now().checked_add(left).ok_or_else(|| Unsent::Never("the wait is too long".to_owned()))?;
    let stream = Stream::connect(&endpoint.at, left).map_err(silent)?;
    stream.write_line(&line, until).map_err(|e| Unsent::Untaken(e.to_string()))?;
    match stream.read_line(until, TAKEN.len()) {
        Some(answer) if answer == TAKEN => Ok(()),
        _ => Err(Unsent::Untaken("it gave no answer".to_owned())),
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft/src/single_instance/tests.rs"]
mod tests;
