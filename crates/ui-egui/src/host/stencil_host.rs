//! The stencil files the browser fetches.
//!
//! The browser cannot wait in a command, so the engine's store ([`store::Provider::Fetched`]) answers `not_loaded` to a command that needs a master
//! of a stencil whose file has not come, changes nothing, and notes the request; `docs/commands/stencils.md`, "In the browser", and
//! `docs/commands/file.md` (`File > New` in the browser) say what the window then does. [`StencilHost`] is the page's side, as
//! [`crate::AssetHost`] is for the artwork, and every call returns at once. Each frame [`DiacraftApp::poll_stencil_files`] tells the host
//! what the store noted, hands the engine what the host has fetched, and runs again the command that waited ([`Waiting`]). The Shapes window
//! (`stencils/shapes_window.rs`) and the wait for a template's files (`stencils/stencil_wait.rs`) show the files on their way, and
//! the drawing's prefetch asks for its files at the lowest priority. A window with no host reads the files itself. The rows of the masters, which come
//! before any of the files, are waited for in the same way under a name of their own (`stencil_host/master_rows.rs`).

mod fetching;
mod master_rows;
mod person_drop;

pub use fetching::Fetching;

pub(crate) use person_drop::PersonDrop;

use std::path::Path;
use std::sync::Arc;

use diacraft_engine::EngineError;
use diacraft_engine::stencil::bundled_rows;
use diacraft_engine::stencil::store::{self, LoadState, Want, Why, rows};
use diacraft_i18n::tl;
use egui::Context;
use serde_json::Value;

use crate::answer::id_of;
use crate::app::DiacraftApp;
use crate::stencils::stencil_wait::Gathering;

/// The most fetches the page runs at once; the others wait in order.
pub const MOST_AT_ONCE: usize = 4;

/// The most times a command is run again after it waited for a file: a command needs only a few, and a template or a file waits for all of its stencils at once.
pub(crate) const MOST_RERUNS: u8 = 8;

/// Where one stencil's file stands in the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StencilFetch {
    /// Not here yet: the host is getting it and wakes the window (`Context::request_repaint`) when it has.
    Waiting,
    /// Here: the file's bytes, which the engine checks against the index.
    Ready(Arc<[u8]>),
    /// It could not be had, in the words the engine tells it in.
    Failed(Why),
}

/// The page's side of the stencil files. Every call returns at once; the answer that needs the network comes later, and the host wakes the window when it has it.
pub trait StencilHost: Send + Sync {
    /// Asks for the file `file` names: the first call starts getting it (or puts it in the queue, at most [`MOST_AT_ONCE`] run), and later calls change nothing while it is on its way.
    /// The host keeps `ctx` to wake the window.
    fn want(&self, ctx: &Context, file: &Want);

    /// Where the file of the stencil `id` stands. A stencil nobody asked for is [`StencilFetch::Waiting`].
    fn state(&self, id: &str) -> StencilFetch;

    /// The window has taken what it needs from `id` (the bytes are handed to the engine, or the failure is shown): the host lets them go. A later [`StencilHost::want`] gets the file again.
    fn release(&self, id: &str);
}

/// A command that answered `not_loaded`, kept to run again when its stencil is ready.
#[derive(Clone, Debug)]
pub(crate) struct Waiting {
    /// The command and its parameters, as the window ran them.
    pub id: String,
    pub params: Value,
    /// The stencil it waits for.
    pub stencil: String,
    /// The drawing's generation and its revision when it was run: a command is not run on another drawing, or on this one after it changed.
    generation: u64,
    revision: u64,
    /// How many times it has been run again.
    reruns: u8,
    /// The drop a person made that this command is, if it is one: followed when it is made. A program's command opens nothing.
    person: Option<PersonDrop>,
    /// The stencil this command opens is not put on view when it runs again (`StencilState::keep_view`).
    keep_view: bool,
}

impl Waiting {
    /// The text of the command's parameter `key`.
    fn asked_for(&self, key: &str) -> Option<&str> {
        self.params.get(key).and_then(Value::as_str)
    }

    /// The stencil file a person chose that this command is to open, if it is that: the host holds it until the stencil is closed.
    fn stencil_file(&self) -> Option<&Path> {
        self.asked_for("path").filter(|_| self.id == "stencil.open").map(Path::new)
    }
}

impl DiacraftApp {
    /// Gives the window the page's side of the stencil files ([`StencilHost`]). With one, a command that needs a file that has not come waits for it, the Shapes window shows a stencil that
    /// is on its way, and the files the engine notes are fetched. Without one (the desktop, a test) the engine reads the files itself.
    pub fn with_stencil_host(mut self, host: Arc<dyn StencilHost>) -> DiacraftApp {
        self.stencil_host = Some(host);
        self
    }

    /// Whether the window has a host for the stencil files.
    pub fn has_stencil_host(&self) -> bool {
        self.stencil_host.is_some()
    }

    /// What a frame does for the stencil files: tells the host what the engine noted, takes what the host fetched into the engine, and runs again the command that waited.
    pub(crate) fn poll_stencil_files(&mut self, ctx: &Context) {
        self.poll_master_rows(ctx);
        self.finish_shape_search();
        let Some(host) = self.stencil_host.clone() else { return };
        let mut taken = false;
        for want in store::take_wanted() {
            host.want(ctx, &want);
            self.ui.stencil_files.in_flight.push(want.id);
        }
        let mut still = Vec::new();
        for id in std::mem::take(&mut self.ui.stencil_files.in_flight) {
            match host.state(id) {
                StencilFetch::Waiting => still.push(id),
                StencilFetch::Ready(bytes) => {
                    // A failure is the stencil's, kept by the store with its words: the Shapes window and the status bar read it from there.
                    if let Err(failure) = store::supply(id, bytes.to_vec()) {
                        log::warn!("diacraft: {failure}");
                    }
                    host.release(id);
                    self.ui.stencil_files.arrivals = self.ui.stencil_files.arrivals.wrapping_add(1);
                    taken = true;
                }
                StencilFetch::Failed(why) => {
                    store::fail(id, why);
                    host.release(id);
                    self.ui.stencil_files.arrivals = self.ui.stencil_files.arrivals.wrapping_add(1);
                    taken = true;
                }
            }
        }
        self.ui.stencil_files.in_flight = still;
        if taken {
            // The tiles of the stencil that came are drawn now, a search result gets its picture, and an open flyout its previews.
            self.autoconnect_file_arrived();
            ctx.request_repaint();
        }
        self.open_arrived_stencils(ctx);
        self.run_waiting_command(ctx);
        self.advance_gathering(ctx);
        self.feed_prefetch(ctx, host.as_ref());
    }

    /// The bundled stencils that waited for their files and have them are opened, each in its place, and what the open of the drawing said of them is taken back.
    fn open_arrived_stencils(&mut self, ctx: &Context) {
        if self.session.stencils().awaited().is_empty() {
            return;
        }
        let arrived = self.session.open_arrived_stencils();
        if arrived.is_empty() {
            return;
        }
        for one in &arrived {
            match (&one.refused, &one.note) {
                (Some(why), _) => self.set_notice(why),
                (None, Some(note)) => self.opening.forget_note(note),
                (None, None) => {}
            }
        }
        self.ui.stencils.forget_opened();
        ctx.request_repaint();
    }

    /// The drawing that opened has the files of its stencils fetched: its list, or the stencils its masters came from, in that order ([`diacraft_engine::template::stencils_to_prefetch`]).
    /// Opening it read none: its shapes draw from its own masters. Only with a host.
    pub(crate) fn prefetch_stencils_of_drawing(&mut self) {
        let files = &mut self.ui.stencil_files;
        files.prefetch.clear();
        if self.stencil_host.is_none() {
            return;
        }
        if let Some(doc) = self.session.document() {
            files.prefetch.extend(diacraft_engine::template::stencils_to_prefetch(doc));
        }
    }

    /// The drawing's prefetch is dropped: another drawing replaced it.
    pub(crate) fn forget_prefetch(&mut self) {
        self.ui.stencil_files.prefetch.clear();
    }

    /// The next file of the prefetch is asked for, **at the lowest priority**: one at a time, only when the one before has come, and only while fewer than [`MOST_AT_ONCE`] files are on
    /// their way, so that what a person asks for meanwhile is fetched at once. A stencil already asked for, here or failed is passed over.
    fn feed_prefetch(&mut self, ctx: &Context, host: &dyn StencilHost) {
        let files = &mut self.ui.stencil_files;
        if !rows::are_here() || files.prefetching.is_some_and(|id| files.in_flight.contains(&id)) {
            return;
        }
        files.prefetching = None;
        if files.in_flight.len() >= MOST_AT_ONCE {
            return;
        }
        while let Some(id) = files.prefetch.pop_front() {
            if store::load_state(id) != LoadState::Idle {
                continue;
            }
            store::request(id);
            for want in store::take_wanted() {
                host.want(ctx, &want);
                files.in_flight.push(want.id);
            }
            files.prefetching = Some(id);
            break;
        }
    }

    /// The command that waits runs again when its stencil is ready; when the stencil failed the status bar says why, and the command is dropped.
    fn run_waiting_command(&mut self, ctx: &Context) {
        let Some(waiting) = self.ui.stencil_files.waiting.clone() else { return };
        let changed = self.ui.generation != waiting.generation || self.session.revision() != waiting.revision;
        match store::load_state(&waiting.stencil) {
            LoadState::Ready if changed => self.drop_waiting_command(),
            LoadState::Ready => {
                self.ui.stencil_files.waiting = None;
                self.ui.stencil_files.rerun = waiting.reruns.saturating_add(1);
                self.ui.stencils.keep_view = waiting.keep_view;
                // A program's command is not what a person did last (`features/repeat.rs`).
                let done = match waiting.person {
                    Some(_) => self.execute(&waiting.id, &waiting.params),
                    None => self.without_recording(|app| app.execute(&waiting.id, &waiting.params)),
                };
                self.ui.stencils.keep_view = false;
                self.ui.stencil_files.rerun = 0;
                if let (Err(error), Some(file)) = (&done, waiting.stencil_file()) {
                    self.stencil_not_opened(file, error);
                }
                if let Ok(answer) = &done {
                    self.clear_loading_notice();
                    match waiting.person {
                        Some(drop) => self.follow_drop(ctx, drop, &waiting.params, answer),
                        // A program's drop, and a connector the Connector tool drew, select what they made, as one that did not have to wait does.
                        None => {
                            if matches!(waiting.id.as_str(), "shape.drop" | "connector.add")
                                && let Some(made) = id_of(answer, "id")
                            {
                                self.select(&[made]);
                            }
                        }
                    }
                }
                ctx.request_repaint();
            }
            LoadState::Failed(failure) => {
                self.drop_waiting_command();
                self.set_notice(&failure.to_string());
            }
            LoadState::Idle | LoadState::Loading => {
                if changed {
                    self.drop_waiting_command();
                }
            }
        }
    }

    /// The command that waits is not run again: the stencil file it was to open, if it was, is not kept.
    fn drop_waiting_command(&mut self) {
        let Some(waiting) = self.ui.stencil_files.waiting.take() else { return };
        self.clear_loading_notice();
        if let Some(file) = waiting.stencil_file() {
            self.release_file(file);
        }
    }

    /// The drop a person made, which waited and has now been made: followed as one that did not wait. A person who has gone to another page since is left on it.
    /// Its preview outline, its selection and its dialog follow.
    fn follow_drop(&mut self, ctx: &Context, drop: PersonDrop, params: &Value, answer: &Value) {
        if self.current_page() != Some(drop.page()) {
            return;
        }
        match drop {
            PersonDrop::One { page } => {
                if self.finish_drop(page, answer) {
                    self.give_keyboard_to_drawing(ctx);
                }
            }
            PersonDrop::Many { page } => self.finish_insert(page, answer),
            PersonDrop::Arrow { page } => self.finish_arrow_drop(page, params, answer),
        }
    }

    /// The `stencil.open` that waits for the stencil `id` is not wanted any more: the person closed the stencil.
    pub(crate) fn forget_waiting_open(&mut self, id: &str) {
        let opens = |waiting: &Waiting| waiting.id == "stencil.open" && (waiting.stencil == id || waiting.asked_for("id") == Some(id));
        if self.ui.stencil_files.waiting.as_ref().is_some_and(opens) {
            self.drop_waiting_command();
        }
    }

    /// The command `id` with `params` answered `not_loaded` for `stencil`: it waits for the file, and the status bar says so. Only with a host, which fetches it.
    pub(crate) fn wait_for_stencil(&mut self, id: &str, params: &Value, error: &EngineError) {
        let EngineError::NotLoaded { stencil, .. } = error else { return };
        if self.stencil_host.is_none() {
            return;
        }
        let reruns = self.ui.stencil_files.rerun;
        if reruns >= MOST_RERUNS {
            self.set_notice(&tl!("`{id}` could not be run: it needed more stencils than a command may wait for.").replace("{id}", id));
            return;
        }
        // A new drawing and a file opened wait for every stencil they need, with the card (`stencil_wait.rs`).
        if matches!(id, "file.new" | "file.open") {
            self.gather_for_command(id, params, stencil, reruns);
            return;
        }
        // A bundled stencil a person opens is listed at once, by the title the index has for it, with "Loading…".
        if id == "stencil.open"
            && let Some(opened) = params.get("id").and_then(Value::as_str).and_then(bundled_rows::find)
            && self.session.await_stencil(opened.id)
        {
            if !self.ui.stencils.keep_view {
                self.ui.stencils.current = Some(opened.id.to_owned());
            }
            self.ui.stencils.forget_list();
        }
        self.ui.stencil_files.waiting = Some(Waiting {
            id: id.to_owned(),
            params: params.clone(),
            stencil: stencil.clone(),
            generation: self.ui.generation,
            revision: self.session.revision(),
            reruns,
            person: self.ui.stencil_files.person_drop.take(),
            keep_view: self.ui.stencils.keep_view,
        });
        self.set_loading_notice(&loading_words(stencil));
    }

    /// What the status bar says while a command waits for its stencil, if one does.
    pub(crate) fn loading_words_of_waiting(&self) -> Option<String> {
        self.ui.stencil_files.waiting.as_ref().map(|waiting| loading_words(&waiting.stencil)).or_else(|| self.gathering_words())
    }

    /// The names of the stencils whose files a command, a new drawing or a file waits for.
    pub(crate) fn titles_waited_for(&self) -> Vec<String> {
        let gathered = self.ui.stencil_files.gathering.iter().flat_map(Gathering::stencils);
        let waiting = self.ui.stencil_files.waiting.iter().map(|waiting| waiting.stencil.as_str());
        waiting.chain(gathered).map(store::title_of).collect()
    }

    /// `shapes.retryStencil` (Try Again): the file of the built-in stencil `id` that could not be loaded is asked for once more. Refused in words for a stencil that has not failed.
    pub(crate) fn command_retry_stencil(&mut self, id: &str) -> diacraft_engine::Result<()> {
        if !matches!(store::load_state(id), LoadState::Failed(_)) {
            return Err(diacraft_engine::EngineError::BadParams {
                cmd: "shapes.retryStencil".to_owned(),
                msg: format!("the stencil `{}` has not failed to load", diacraft_engine::shown(id, 64)),
            });
        }
        store::retry(id);
        Ok(())
    }

    /// Where the file of the built-in stencil `id` stands, as the Shapes window shows it: a stencil nobody has asked for is asked for now. Every provider that reads its files itself,
    /// and a stencil of no file, is ready.
    pub(crate) fn stencil_file_state(&self, id: &str) -> LoadState {
        match store::load_state(id) {
            LoadState::Idle => {
                store::request(id);
                LoadState::Loading
            }
            other => other,
        }
    }
}

/// What the status bar says while a command waits for the stencil `id`, or for the list of the stencils' shapes ([`rows::ID`]).
fn loading_words(id: &str) -> String {
    if id == rows::ID {
        return tl!("Loading the list of shapes…").to_owned();
    }
    tl!("Loading {title}…").replace("{title}", &store::title_of(id))
}
