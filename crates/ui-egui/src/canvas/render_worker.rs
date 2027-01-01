//! Drawing a page off the UI thread, so the window never waits for a picture.
//!
//! The window sends a [`Job`] (a page, a view of it and the limits to draw within) and later takes back a [`Done`]. The worker thread owns
//! the drawer and builds it there, so the machine's fonts are scanned off the window's thread ([`MakeDrawer`]); it draws only the newest
//! job when several wait, stops between shapes a job that a newer request has made pointless ([`RenderWorker::submit`]), turns a panic
//! in drawing into the answer's error, and makes the egui image too, so the window's thread only uploads it. Where a thread cannot be
//! had (the web) or a test wants the order of events fixed, the same drawer runs inline ([`RenderWorker::inline`]), and the answer
//! waits for the next [`RenderWorker::poll`]. The shape follows VectorCraft's render worker (`docs/provenance.md`).

mod apart;
mod done;
mod renderer_drawer;

pub use apart::{Apart, Drawn, Earlier};
pub use done::Done;

pub(crate) use apart::ApartImages;

use renderer_drawer::RendererDrawer;

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use diacraft_engine::doc::Document;
use diacraft_engine::guard;
use diacraft_engine::measure::SharedFonts;
use diacraft_fonts::FontDb;
use diacraft_render::{Cancel, Limits, Rendered, Renderer, View};
use egui::ColorImage;
use web_time::Instant;

/// One picture to draw.
pub struct Job {
    /// Which request this answers: the window numbers its requests and drops an answer that is not the latest it wants.
    pub serial: u64,
    pub doc: Arc<Document>,
    pub page: u32,
    pub view: View,
    pub limits: Limits,
    /// Whether this request makes the job in progress pointless, so that the job is stopped: a request for another view does, and the full
    /// picture of the view a rough one is being drawn for does not.
    pub supersedes: bool,
    /// Set by [`RenderWorker::submit`]: the stop a newer request makes. A job a test builds may leave it `None`.
    pub cancel: Option<Cancel>,
    /// A sheet of a print to draw, the pixels to a paper inch to draw it at and its colours (black and white draws it in greys), in place of the
    /// page through `view`: the Print view's preview (`print_preview.rs`). `view` then only says how large the picture is.
    pub sheet: Option<Box<(diacraft_render::print::Sheet, f64, diacraft_render::print::PrintColor)>>,
}

/// What draws a job. The real one is the renderer; a test supplies one that panics or counts.
pub trait Drawer: Send {
    fn draw(&mut self, job: &Job) -> Rendered;

    /// Draws the page of `job` in parts. `None` from a drawer that cannot, which is the default.
    fn draw_apart(&mut self, _job: &Job, _apart: &Apart) -> Option<Drawn> {
        None
    }

    /// Drops what the drawer keeps between jobs (laid-out text, decoded pictures): another document is open. The default keeps nothing.
    fn clear_caches(&mut self) {}

    /// The pages of the jobs from now on are drawn by the members of the group `group` alone, or whole for `None`. The default draws every page whole.
    fn set_group(&mut self, _group: Option<u32>) {}
}

/// What the window tells the thread.
enum Msg {
    Draw(Box<Job>),
    /// The page of the job in parts. **It is drawn though a newer picture waits**, which is asked for after it and stands on it.
    DrawApart(Box<Job>, Box<Apart>),
    /// Everything asked for before this is of a document that is gone: drop what is kept for it.
    ClearCaches,
    /// The jobs after this show the members of this group alone, or the whole page.
    ShowGroup(Option<u32>),
}

enum Mode {
    Thread { jobs: Sender<Msg>, done: Receiver<Done> },
    Inline { drawer: Box<dyn Drawer>, done: VecDeque<Done> },
}

/// Where pictures are drawn.
pub struct RenderWorker {
    mode: Mode,
    /// The newest serial asked for, which every job's [`Cancel`] reads.
    newest: Arc<AtomicU64>,
    /// The highest serial submitted so far.
    submitted: u64,
}

/// Builds a drawer; it runs on the worker thread, where scanning the machine's fonts costs the window nothing.
pub type MakeDrawer = Box<dyn FnOnce() -> Box<dyn Drawer> + Send>;

impl RenderWorker {
    /// A worker thread that builds its drawer with `make` and asks the window for a frame whenever a picture is ready. `None` when
    /// no thread can be had (the web): the caller then uses [`RenderWorker::inline`].
    pub fn spawn(ctx: egui::Context, make: MakeDrawer) -> Option<RenderWorker> {
        if cfg!(target_arch = "wasm32") {
            return None;
        }
        let (jobs, job_rx) = channel::<Msg>();
        let (done_tx, done) = channel::<Done>();
        std::thread::Builder::new()
            .name("diacraft-render".into())
            .spawn(move || {
                let mut drawer = match guard::catch_panic(make) {
                    Ok(drawer) => drawer,
                    Err(msg) => {
                        // The machine's fonts could not be read: draw with the bundled ones rather than not at all. The window is told once.
                        log::error!("the page renderer could not start with the machine's fonts: {msg}");
                        let _ = done_tx.send(Done::bare(0, Duration::ZERO, Err(format!("the machine's fonts could not be read: {msg}"))));
                        ctx.request_repaint();
                        (bundled_drawer())()
                    }
                };
                while let Ok(first) = job_rx.recv() {
                    // Only the newest request matters: the ones it replaces are not worth drawing. A clearing of the caches makes every job
                    // asked for before it one of a document that is gone, so those are dropped.
                    let (mut job, mut apart) = (None, None);
                    let mut next = Some(first);
                    while let Some(msg) = next.take().or_else(|| job_rx.try_recv().ok()) {
                        match msg {
                            Msg::Draw(newer) => job = Some(newer),
                            Msg::DrawApart(job, parts) => apart = Some((job, parts)),
                            Msg::ClearCaches => {
                                drawer.clear_caches();
                                (job, apart) = (None, None);
                            }
                            Msg::ShowGroup(group) => {
                                drawer.set_group(group);
                                (job, apart) = (None, None);
                            }
                        }
                    }
                    if let Some((job, parts)) = apart {
                        if done_tx.send(draw_apart_guarded(drawer.as_mut(), &job, &parts)).is_err() {
                            break;
                        }
                        ctx.request_repaint();
                    }
                    let Some(job) = job else { continue };
                    let answer = draw_guarded(drawer.as_mut(), &job);
                    if done_tx.send(answer).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
            })
            .ok()?;
        Some(RenderWorker { mode: Mode::Thread { jobs, done }, newest: Arc::new(AtomicU64::new(0)), submitted: 0 })
    }

    /// A worker that draws on the calling thread, inside [`RenderWorker::submit`].
    pub fn inline(make: MakeDrawer) -> RenderWorker {
        let drawer = guard::catch_panic(make).unwrap_or_else(|_| (bundled_drawer())());
        RenderWorker { mode: Mode::Inline { drawer, done: VecDeque::new() }, newest: Arc::new(AtomicU64::new(0)), submitted: 0 }
    }

    /// Whether pictures are drawn on the calling thread (the web, which has no thread to give), so that a slow one is a frozen window.
    pub(crate) fn is_inline(&self) -> bool {
        matches!(self.mode, Mode::Inline { .. })
    }

    /// Asks for a picture. A job in progress that this one makes pointless is stopped between shapes; one that waits is replaced.
    pub fn submit(&mut self, mut job: Job) {
        self.take_on(&mut job);
        match &mut self.mode {
            Mode::Thread { jobs, .. } => {
                // The thread is gone only if the process is ending; there is then nobody to draw for.
                let _ = jobs.send(Msg::Draw(Box::new(job)));
            }
            Mode::Inline { drawer, done } => {
                let answer = draw_guarded(drawer.as_mut(), &job);
                done.push_back(answer);
            }
        }
    }

    /// Asks for the page of `job` in parts. The answer has [`Done::apart`], and no picture in [`Done::image`]. A job that makes no other pointless is not stopped by a newer one either: a drag
    /// asks for its shapes once, and the page behind them may be asked for meanwhile.
    pub(crate) fn submit_apart(&mut self, mut job: Job, apart: Apart) {
        self.take_on(&mut job);
        if !job.supersedes {
            job.cancel = None;
        }
        match &mut self.mode {
            Mode::Thread { jobs, .. } => {
                // As in `submit`: a thread that is gone has nobody to draw for.
                let _ = jobs.send(Msg::DrawApart(Box::new(job), Box::new(apart)));
            }
            Mode::Inline { drawer, done } => done.push_back(draw_apart_guarded(drawer.as_mut(), &job, &apart)),
        }
    }

    /// Notes `job` as the newest asked for, stops the one in progress if this one makes it pointless, and gives it the stop a newer one makes.
    fn take_on(&mut self, job: &mut Job) {
        self.submitted = self.submitted.max(job.serial);
        if job.supersedes {
            self.newest.fetch_max(job.serial, Ordering::Relaxed);
        }
        job.cancel = Some(Cancel::new(Arc::clone(&self.newest), job.serial));
    }

    /// Another document replaced the old one: the job in progress is stopped, the jobs waiting are dropped, and what the drawer keeps for
    /// the old document (laid-out text, decoded pictures and the parts of the file they hold on to) is dropped as soon as it is idle.
    pub fn clear_caches(&mut self) {
        // One past the newest submitted: the job in progress is stopped, and the next one asked for (a serial above the last) is not.
        self.newest.fetch_max(self.submitted.saturating_add(1), Ordering::Relaxed);
        match &mut self.mode {
            Mode::Thread { jobs, .. } => {
                let _ = jobs.send(Msg::ClearCaches);
            }
            Mode::Inline { drawer, .. } => drawer.clear_caches(),
        }
    }

    /// The pictures asked for from now on show the members of the group `group` alone, or the whole page. A job that waits is dropped.
    pub(crate) fn show_group(&mut self, group: Option<u32>) {
        match &mut self.mode {
            Mode::Thread { jobs, .. } => {
                // The thread is gone only if the process is ending.
                let _ = jobs.send(Msg::ShowGroup(group));
            }
            Mode::Inline { drawer, .. } => drawer.set_group(group),
        }
    }

    /// The pictures that have arrived since the last call, oldest first.
    pub fn poll(&mut self) -> Vec<Done> {
        match &mut self.mode {
            Mode::Thread { done, .. } => done.try_iter().collect(),
            Mode::Inline { done, .. } => done.drain(..).collect(),
        }
    }
}

/// A drawer over the faces the application found once and shares with everything else that sets text (`DiacraftApp::with_fonts`): the renderer
/// of the page, the one of the Print view's sheets, a print, and the commits that measure text for the blocks the renderer draws (the engine's
/// `measure` module). Nothing is read from the machine here. The faces may still be being read when the window opens: the drawer is made on the
/// worker's thread, which waits for them there, so the window never does.
pub(crate) fn shared_drawer(fonts: SharedFonts) -> MakeDrawer {
    Box::new(move || Box::new(RendererDrawer::new(Renderer::with_shared_fonts(fonts.get()))))
}

/// A drawer over the machine's fonts and the bundled ones, read by the worker's thread for this drawer alone. For a window that was given no
/// shared database (`DiacraftApp::with_fonts`): it shares nothing with the engine's commits, which a drawer of its own must not set (two
/// drawers would each set theirs, and the last would win).
pub fn system_drawer() -> MakeDrawer {
    Box::new(|| Box::new(RendererDrawer::new(Renderer::with_fonts(FontDb::system_and_bundled()))))
}

/// The renderer over the bundled fonts only: nothing is read from the machine. For the web, and for tests that want the same
/// letters on every machine.
pub fn bundled_drawer() -> MakeDrawer {
    Box::new(|| Box::new(RendererDrawer::new(Renderer::new())))
}

/// Draws `job`; a panic in drawing is the answer's error, and the drawer is used again for the next job. A finished picture is made into
/// the egui image here, with its lit pixels counted, so that the window's thread has only to upload it.
fn draw_guarded(drawer: &mut dyn Drawer, job: &Job) -> Done {
    let start = Instant::now();
    let result = guard::catch_panic(|| drawer.draw(job));
    let took = start.elapsed();
    match result {
        Ok(mut rendered) => {
            let (image, lit) = make_image(&mut rendered);
            Done { serial: job.serial, took, result: Ok(rendered), image, lit, apart: None }
        }
        Err(msg) => Done::bare(job.serial, took, Err(msg)),
    }
}

/// What is left of `time` whenever it is asked, counted from now by the machine's clock: the limit of several pictures together. `None` for no limit.
fn countdown(time: Option<Duration>) -> impl Fn() -> Option<Duration> {
    let began = Instant::now();
    move || time.map(|time| time.saturating_sub(began.elapsed()))
}

/// Draws the page of `job` in parts: the images, or an answer with none where they are not whole or drawing them panicked.
fn draw_apart_guarded(drawer: &mut dyn Drawer, job: &Job, apart: &Apart) -> Done {
    let start = Instant::now();
    let drawn = guard::catch_panic(|| drawer.draw_apart(job, apart));
    let took = start.elapsed();
    match drawn {
        Ok(drawn) => Done { apart: drawn.and_then(ApartImages::of).map(Box::new), ..Done::bare(job.serial, took, Err(String::new())) },
        Err(msg) => Done::bare(job.serial, took, Err(msg)),
    }
}

/// The picture of a finished frame as an egui image, and the count of its pixels that are not clear. The pixels leave the frame (the
/// image holds them now). `None` for a frame with no pixels, or whose pixels are not as many as its size says.
fn make_image(rendered: &mut Rendered) -> (Option<ColorImage>, usize) {
    let (w, h) = (rendered.width as usize, rendered.height as usize);
    if w == 0 || h == 0 || rendered.rgba_premul.len() != w.saturating_mul(h).saturating_mul(4) {
        return (None, 0);
    }
    let lit = rendered.rgba_premul.as_chunks::<4>().0.iter().filter(|px| px[3] != 0).count();
    let image = ColorImage::from_rgba_premultiplied([w, h], &rendered.rgba_premul);
    rendered.rgba_premul = Vec::new();
    (Some(image), lit)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/canvas/render_worker/tests.rs"]
mod tests;
