//! **The rows of the masters**, which the browser's program does not carry (`docs/architecture.md`, "Built-in stencils"): every other program has them, and here they are always ready.
//!
//! The browser's program comes with each stencil's id, title, folder, what is open and its Quick Shapes, and with the rows of the basic set. The page fetches the rest after the first
//! frame, whether or not a person needs it yet, and hands it over once ([`provide`]). Until then the rows are waited for as a stencil's file is, under the name [`ID`]:
//!
//! - A command that looks for a master by an id or a name that no row here holds changes nothing and answers `not_loaded` ([`Asked`]); the window runs it again when the rows are here.
//! - A file, a paste or a recovered drawing is not read before the rows are here ([`needed`]): a master of a built-in stencil is known by its identity, and without the row it would be
//!   taken for somebody else's, and saved so.
//! - A listing and a search answer what there is, and say what is still to come.
//!
//! Rows that could not be had leave the basic set and what is drawn with it working. The next command that needs them asks for them once more.

use std::cell::Cell;
use std::sync::{Mutex, MutexGuard, PoisonError};

use super::{LoadState, Unavailable, Why};
use crate::draw::Problem;
use crate::error::Result;
use crate::stencil::index;

/// What the rows are waited for by, where a stencil's id stands: the name of their file in the page's manifest, and no stencil's id.
pub const ID: &str = "stencil-masters";

/// What the rows are called, in the words a stencil's title stands in.
pub(super) const TITLE: &str = "The list of shapes";

/// Why the rows could not be had, until they are asked for again.
static FAILED: Mutex<Option<Why>> = Mutex::new(None);

thread_local! {
    /// Whether the command this thread runs looked for a master that no row holds, before every row was here.
    static MISSED: Cell<bool> = const { Cell::new(false) };
}

/// Why [`provide`] did not take the rows.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum NotTaken {
    /// They are here: a program takes them once.
    #[error("{TITLE} is here already.")]
    Here,
    /// They are not those of this program.
    #[error(transparent)]
    Unavailable(#[from] Unavailable),
}

/// What a command that runs asked of the rows, from its start: it holds what the command it runs in had asked before.
struct Asked(bool);

impl Asked {
    /// A command starts.
    fn new() -> Asked {
        Asked(MISSED.replace(false))
    }

    /// What the command `cmd` answers, where its own answer is `outcome`: `not_loaded` if it looked for a master whose row has not come, whatever it made of finding none. Where the rows
    /// could not be had, what it did without them stands, and what it could not do asks for them once more.
    fn answer<T>(self, cmd: &str, outcome: Result<T>) -> Result<T> {
        let stands = !MISSED.replace(self.0) || (outcome.is_ok() && matches!(state(), LoadState::Failed(_)));
        if stands {
            return outcome;
        }
        needed_by(cmd)?;
        outcome
    }
}

/// Runs the command `cmd`. It answers `not_loaded`, whatever `run` made of it, if it looked for a master whose row has not come.
pub(crate) fn asked<T>(cmd: &str, run: impl FnOnce() -> Result<T>) -> Result<T> {
    let asked = Asked::new();
    let outcome = run();
    asked.answer(cmd, outcome)
}

/// Whether the rows of every stencil's masters are here.
pub fn are_here() -> bool {
    index::is_whole()
}

/// Where the rows stand: never [`LoadState::Idle`], as the page asks for them unasked.
pub fn state() -> LoadState {
    if are_here() {
        return LoadState::Ready;
    }
    match failure().clone() {
        Some(why) => LoadState::Failed(unavailable(why)),
        None => LoadState::Loading,
    }
}

/// The page hands over the rows, the text of the whole index as `cargo xtask site --web` writes it: from now on every lookup, listing and search has them.
///
/// # Errors
/// The rows are here already, or `text` is not that of this program: damaged, or of another version. The program then has what it came with, and [`state`] says so.
pub fn provide(text: &[u8]) -> std::result::Result<(), NotTaken> {
    if are_here() {
        return Err(NotTaken::Here);
    }
    if index::take(text) {
        *failure() = None;
        return Ok(());
    }
    fail(Why::OtherVersion);
    Err(unavailable(Why::OtherVersion).into())
}

/// The page could not get the rows, and says why.
pub fn fail(why: Why) {
    *failure() = Some(why);
}

/// The rows that could not be had are asked for once more.
pub fn ask_again() {
    *failure() = None;
}

/// What is read from outside the program needs the rows: a refusal in words while they are not here, which the window waits out. Rows that could not be had are asked for once more.
pub fn needed() -> std::result::Result<(), Unavailable> {
    if are_here() {
        return Ok(());
    }
    ask_again();
    Err(unavailable(Why::NotLoaded))
}

/// [`needed`], as the command `cmd` answers it.
pub(crate) fn needed_by(cmd: &str) -> Result<()> {
    needed().map_err(|waits| Problem::from(waits).into_engine(cmd))
}

/// A master was looked for that no row here holds: where rows are still to come, nobody knows yet whether there is one.
pub(in crate::stencil) fn missed() {
    if !are_here() {
        MISSED.set(true);
    }
}

fn failure() -> MutexGuard<'static, Option<Why>> {
    FAILED.lock().unwrap_or_else(PoisonError::into_inner)
}

fn unavailable(why: Why) -> Unavailable {
    Unavailable { stencil: ID, title: TITLE, why }
}
