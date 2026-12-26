//! Document paths the desktop delivers before the first window is ready or while it is busy.
//! The producer only copies a bounded local path and wakes the window. Reading it belongs to the same
//! flow as File > Open, one file after the other, each in a tab of its own.
//!
//! **Files another start of the program hands over** ([`DocumentOpens::hand_over`]) are offered first and queued by a frame of the window, which is
//! what tells the other start that it may end: a window that hangs takes none, and the other start opens its own. What was taken and is still
//! waiting when the window ends goes to the hook of [`DocumentOpens::at_the_end`], so that no file is taken and lost.

pub(crate) mod front;

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{SyncSender, sync_channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use diacraft_i18n::{filled, tl};
use egui::Context;

use crate::DiacraftApp;
use crate::files::save::Then;

const MAX_PENDING: usize = 64;

// Well above macOS's filesystem path limit. Bound the bytes retained even for a malformed request.
const MAX_PATH_BYTES: usize = 32 * 1024;

#[derive(Debug, PartialEq)]
enum Request {
    Open(PathBuf),
    /// A file dropped on the window: a drawing opens and a picture is placed. Only a drop is placed: a file the system hands over is an open.
    Drop(PathBuf),
    Refused(String),
    Full,
}

#[derive(Default)]
struct Pending {
    requests: VecDeque<Request>,
    wake: Option<Context>,
    /// What other starts offer, until a frame takes it or the start that offers it gives up.
    offers: VecDeque<Offer>,
    /// The number of the next offer.
    next_offer: u64,
    /// The window has ended, or is about to: nothing more is taken.
    ended: bool,
    at_the_end: Option<EndHook>,
}

/// One hand-over that waits for a frame of the window. Dropped without a word on `taken`, it is refused.
struct Offer {
    number: u64,
    files: HandedOver,
    taken: SyncSender<()>,
}

/// The files another start of the program hands over, in the order it names them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HandedOver {
    pub paths: Vec<PathBuf>,
    /// The activation token that start was given (Wayland), with which this window may take the front.
    pub activation: Option<String>,
}

/// A single queue for one application launch, including its graphics retries. The native callback holds
/// a clone and passes it absolute filesystem paths after validating the file URLs.
#[derive(Clone, Default)]
pub struct DocumentOpens(Arc<Mutex<Pending>>);

/// What is called once when the window ends, with the files it took and did not open.
type EndHook = Box<dyn FnOnce(Vec<PathBuf>) + Send>;

impl DocumentOpens {
    /// The most files that wait at once.
    pub const MOST_WAITING: usize = MAX_PENDING;

    /// The most bytes of one path.
    pub const MOST_PATH_BYTES: usize = MAX_PATH_BYTES;

    /// Whether `path` is one the desktop may deliver: absolute, no longer than [`Self::MOST_PATH_BYTES`] and with no zero byte. The disk is not asked.
    pub fn takes(path: &Path) -> bool {
        let bytes = path.as_os_str().as_encoded_bytes();
        bytes.len() <= MAX_PATH_BYTES && path.is_absolute() && !bytes.contains(&0)
    }

    /// Offers the files of another start to the window and waits up to `wait` for a frame to take them. → whether one did: they open then, one after the other. Else they are
    /// withdrawn and never open here. Called on a thread that is not the window's.
    pub fn hand_over(&self, files: HandedOver, wait: Duration) -> bool {
        let (taken, answer) = sync_channel(1);
        let (number, wake) = {
            let mut pending = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            // What the queue can never hold is not worth waiting for.
            if pending.ended || files.paths.len() > MAX_PENDING {
                return false;
            }
            let number = pending.next_offer;
            pending.next_offer = number.wrapping_add(1);
            pending.offers.push_back(Offer { number, files, taken });
            (number, pending.wake.clone())
        };
        if let Some(ctx) = wake {
            ctx.request_repaint();
        }
        if answer.recv_timeout(wait).is_ok() {
            return true;
        }
        // The window answers while it holds the queue, so what it did is settled here: taken at the last moment, or never.
        let mut pending = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if answer.try_recv().is_ok() {
            return true;
        }
        pending.offers.retain(|offer| offer.number != number);
        false
    }

    /// Queues what other starts offer, as far as the queue has room for all the files of one, and tells them so. → what the frame took, if it took anything.
    fn take_offers(&self) -> Option<HandedOver> {
        let mut all: Option<HandedOver> = None;
        let mut pending = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        while pending.offers.front().is_some_and(|offer| offer.files.paths.len() <= MAX_PENDING.saturating_sub(pending.requests.len())) {
            let Some(Offer { files, taken, .. }) = pending.offers.pop_front() else { break };
            pending.requests.extend(files.paths.iter().map(|path| delivered(path, Request::Open)));
            // A start that gave up at this very moment looks at the answer once more, and there is always room for the one.
            let _ = taken.try_send(());
            let all = all.get_or_insert_default();
            all.paths.extend(files.paths);
            all.activation = files.activation.or(all.activation.take());
        }
        all
    }

    /// Calls `hook` once when the window ends, with the files that were taken and not opened.
    pub fn at_the_end(&self, hook: impl FnOnce(Vec<PathBuf>) + Send + 'static) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).at_the_end = Some(Box::new(hook));
    }

    /// The window ends: what other starts offer is refused from now on, and the hook of [`DocumentOpens::at_the_end`] is called. Only the first call does anything.
    pub fn end(&self) {
        let (hook, left) = {
            let mut pending = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            pending.ended = true;
            pending.offers.clear();
            let left = pending.requests.drain(..).filter_map(|request| if let Request::Open(path) = request { Some(path) } else { None }).collect();
            (pending.at_the_end.take(), left)
        };
        if let Some(hook) = hook {
            hook(left);
        }
    }

    /// eframe keeps raw input for another frame when the window is occluded. Drain the drops once.
    /// One path beyond capacity is enough to queue the overflow notice, regardless of the batch size.
    pub(crate) fn take_dropped_files(&self, input: &mut egui::RawInput) {
        for file in input.dropped_files.drain(..).take(MAX_PENDING + 1) {
            self.push_dropped(file.path());
        }
    }

    /// Queue one file dropped on the window: a drawing among them opens and a picture is placed on the drawing.
    pub fn push_dropped(&self, path: &Path) {
        self.push_as(path, Request::Drop);
    }

    /// Queue one local path in delivery order. Overflow keeps the earlier requests and leaves a
    /// message in their order. Never inspect the filesystem on the native callback thread.
    pub fn push(&self, path: &Path) {
        self.push_as(path, Request::Open);
    }

    /// [`DocumentOpens::push`] as the request `made` makes of the path.
    fn push_as(&self, path: &Path, made: fn(PathBuf) -> Request) {
        self.enqueue(|| delivered(path, made));
    }

    /// Preserve the native decoder's refusal in the same order as the files it could deliver.
    pub fn reject(&self, reason: &str) {
        // i18n: {why}: what the desktop said of the file.
        let refused = || filled(tl!("The desktop could not deliver a file. {why}"), &[("why", &diacraft_engine::shown(reason, 240))]);
        self.enqueue(|| Request::Refused(refused()));
    }

    fn enqueue(&self, request: impl FnOnce() -> Request) {
        let wake = {
            let mut pending = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            let requests = &mut pending.requests;
            if requests.len() < MAX_PENDING {
                requests.push_back(request());
            } else if requests.len() == MAX_PENDING && requests.back() != Some(&Request::Full) {
                // One extra slot is reserved for the notice that further files could not be queued.
                requests.push_back(Request::Full);
            } else {
                return;
            }
            pending.wake.clone()
        };
        if let Some(ctx) = wake {
            ctx.request_repaint();
        }
    }

    /// Whether a request is waiting to be taken.
    pub(crate) fn waiting(&self) -> bool {
        !self.0.lock().unwrap_or_else(PoisonError::into_inner).requests.is_empty()
    }

    fn next(&self) -> Option<Request> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).requests.pop_front()
    }
}

impl DiacraftApp {
    /// Attach the window to this launch's queue. A file received before this call is still pending.
    pub fn with_document_opens(mut self, opens: DocumentOpens, ctx: &Context) -> Self {
        opens.0.lock().unwrap_or_else(PoisonError::into_inner).wake = Some(ctx.clone());
        self.opening.desktop = Some(opens);
        ctx.request_repaint();
        self
    }

    /// The window ends: another start may open a window of its own from now on, before the saves and the recovery copies are waited for.
    pub(crate) fn let_files_go_at_exit(&mut self) {
        if let Some(opens) = &self.opening.desktop {
            opens.end();
        }
        if !std::thread::panicking() {
            self.finish_saves_at_exit();
            self.retire_recovery_at_exit();
        }
    }

    /// Says why a request was not taken, with the File view closed: the message is drawn only then, and one that stands unseen holds back the requests after it.
    fn refuse_request(&mut self, message: String) {
        self.ui.backstage = None;
        self.opening.banner = Some(message);
    }

    /// Give the next request to the window only when it can actually take it. A previous file's
    /// error stays visible until dismissed, and an open or a decision in progress is left alone.
    /// What another start hands over is queued before that, and brings the window to the front: the person sees what the file waits for.
    pub(crate) fn advance_document_opens(&mut self, ctx: &Context, window: &dyn front::Activation) {
        let Some(opens) = self.opening.desktop.clone() else { return };
        // A window that is closing takes no more: the start that offers opens its own.
        let closing = self.saving.may_close || ctx.input(|i| i.viewport().close_requested());
        if let Some(files) = (!closing).then(|| opens.take_offers()).flatten() {
            log::info!("files another start of DiaCraft handed over: {}", files.paths.len());
            self.opening.front = Some(front::ToTheFront::begin(ctx, window, files.activation, self.clock.now()));
        }
        self.advance_to_the_front(ctx);
        if self.switch_verdict().is_err()
            || self.a_save_is_in_the_way()
            || self.splash_kind() == Some(crate::window::splash::SplashKind::About)
            || self.open_error().is_some()
            || closing
            || self.quit_requested()
        {
            return;
        }
        match opens.next() {
            Some(Request::Open(path)) => self.ask_then(ctx, Then::Open(path)),
            Some(Request::Drop(path)) => {
                self.drop_for_person(ctx, &path, None);
            }
            Some(Request::Refused(message)) => self.refuse_request(message),
            Some(Request::Full) => self.refuse_request(tl!("Too many files were waiting to open. Choose the remaining files again.").to_owned()),
            None => return,
        }
        // If taking the path failed synchronously, a later request still gets a turn.
        ctx.request_repaint();
    }
}

/// The request `made` makes of `path`, or its refusal in words when it is not one the desktop may deliver.
fn delivered(path: &Path, made: fn(PathBuf) -> Request) -> Request {
    if DocumentOpens::takes(path) {
        made(path.to_owned())
    } else {
        Request::Refused(tl!("The desktop sent a file path DiaCraft cannot open.").to_owned())
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/files/document_opens/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/ui-egui/src/files/document_opens/seams.rs"]
mod seams;
