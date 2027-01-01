//! The page picture of Pan & Zoom: when it is asked for, how long it is waited for, and when the outlines of the shapes stand in for it.
//!
//! The pane has a picture maker of its own, so that its page and the drawing area's do not push each other out. A picture is asked for
//! [`SETTLE`] after the page, its revision or the size of the thumb last changed, one at a time, and never while a drag or typing is on. One
//! that is refused, or takes too long, leaves the outlines, and the next change asks again with twice the wait, up to [`LONGEST`].

use std::time::Duration;

use diacraft_engine::doc::Document;
use egui::{Context, Rect, Vec2};

use super::Map;
use crate::canvas::picture::{MARGIN, PageImage, Pictures, Want, has_content};
use crate::work;

/// How long after the last change a picture is asked for.
const SETTLE: Duration = Duration::from_millis(300);
/// The longest wait after askings that gave no picture.
const LONGEST: Duration = Duration::from_secs(10);
/// A picture that takes longer than this is none.
const TOO_SLOW: Duration = Duration::from_secs(2);
/// The same where the picture is drawn on the window's own thread (the web), which stands still meanwhile.
const TOO_SLOW_ON_THE_WINDOW: Duration = Duration::from_millis(30);
/// The longest side of the picture, in device pixels.
const MOST_PIXELS: f32 = 600.0;
/// The room left under [`MOST_PIXELS`]: a picture starts and ends on whole pixels.
const PIXEL_SLACK: f32 = 4.0;

/// The maker of the pane's picture, and what it has been asked.
#[derive(Default)]
pub(crate) struct PanPicture {
    pictures: Pictures,
    /// The subject last seen, and when it was first seen.
    seen: Option<(Subject, Duration)>,
    /// The subject of the last asking: it is not asked for again until it changes.
    tried: Option<Subject>,
    /// Since when the answer of the last asking is awaited.
    asked: Option<Duration>,
    /// Whether the maker's picture is shown in place of the outlines.
    shows: bool,
    /// Askings in a row that gave no picture: each doubles the wait.
    failures: u8,
}

/// What a picture is of: the drawing, the page and its revision, and the size of the thumb.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Subject {
    pub(super) generation: u64,
    pub(super) page: u32,
    pub(super) revision: u64,
    /// The thumb in points, and the device pixels to a point.
    pub(super) thumb: Vec2,
    pub(super) ppp: f32,
}

impl PanPicture {
    /// Gives the maker `pictures`: what was drawn with the maker before is forgotten.
    pub(super) fn set_maker(&mut self, pictures: Pictures) {
        self.forget();
        self.pictures = pictures;
    }

    /// Lets go of the picture and of what was asked: it is of another drawing or page, or another maker draws from now.
    pub(super) fn forget(&mut self) {
        self.pictures.reset();
        (self.seen, self.tried, self.asked) = (None, None, None);
        (self.shows, self.failures) = (false, 0);
    }

    /// The picture to paint for `page` of the drawing `generation`, or `None` where the outlines are to stand.
    pub(super) fn image(&self, generation: u64, page: u32) -> Option<&PageImage> {
        self.seen.filter(|(s, _)| self.shows && (s.generation, s.page) == (generation, page))?;
        self.pictures.image(page)
    }

    /// One frame of the pane: takes an answer in, gives up on a late one, and asks once `subject` has stood long enough and `quiet` says no
    /// drag or typing is on.
    pub(super) fn frame(&mut self, ctx: &Context, doc: &Document, subject: Subject, want: &Want, now: Duration, quiet: bool) {
        if self.seen.is_some_and(|(s, _)| (s.generation, s.page) != (subject.generation, subject.page)) {
            self.forget();
        }
        if self.seen.is_none_or(|(s, _)| s != subject) {
            self.seen = Some((subject, now));
        }
        self.take_in(ctx, now);
        self.ask(ctx, doc, want, now, quiet);
    }

    /// The caught panics of the maker since the last call, for the window's own count.
    pub(super) fn take_panics(&mut self) -> u64 {
        self.pictures.take_panics()
    }

    /// Takes in the answer of the asking that is waited for.
    fn take_in(&mut self, ctx: &Context, now: Duration) {
        let Some(since) = self.asked else { return };
        let failure = self.pictures.collect(ctx, now);
        let waited = now.saturating_sub(since);
        if self.pictures.busy() {
            match TOO_SLOW.checked_sub(waited) {
                Some(left) if !left.is_zero() => ctx.request_repaint_after(left),
                _ => self.give_up(),
            }
            return;
        }
        self.asked = None;
        self.judge(failure.is_some());
    }

    /// Keeps the picture that came, or gives it up: refused, lost or too slow.
    fn judge(&mut self, failed: bool) {
        let Some(page) = self.tried.map(|s| s.page) else { return };
        let made = self.pictures.image(page).is_some() && self.pictures.lost(page).is_none();
        if failed || !made || !in_time(self.pictures.last_took, self.pictures.drawn_on_the_ui_thread()) {
            self.give_up();
        } else {
            (self.shows, self.failures) = (true, 0);
        }
    }

    /// No picture can be made of what was asked: the outlines stand, and the next change waits longer.
    fn give_up(&mut self) {
        self.pictures.reset();
        (self.asked, self.shows) = (None, false);
        self.failures = self.failures.saturating_add(1);
    }

    /// Asks for the subject on view once its change has settled and nothing is under way.
    fn ask(&mut self, ctx: &Context, doc: &Document, want: &Want, now: Duration, quiet: bool) {
        let Some((subject, since)) = self.seen else { return };
        if !quiet || self.asked.is_some() || self.tried == Some(subject) {
            return;
        }
        let wait = wait_after(self.failures);
        let waited = now.saturating_sub(since);
        if waited < wait {
            ctx.request_repaint_after(wait - waited);
            return;
        }
        self.tried = Some(subject);
        if !has_content(doc, subject.page) {
            // A page with nothing on it is its paper: no picture is needed.
            self.pictures.reset();
            self.shows = false;
            return;
        }
        let before = self.pictures.requested;
        self.pictures.hold_still(want);
        let failure = self.pictures.update_doc(ctx, doc, subject.revision, want, now);
        let requested = self.pictures.requested != before;
        if requested {
            work::count(|w| w.thumb_asks += 1);
        }
        if failure.is_some() {
            self.give_up();
        } else if requested {
            self.asked = Some(now);
            // A maker on this thread has answered already.
            self.take_in(ctx, now);
        } else {
            // The picture held serves as it is.
            self.shows = self.pictures.image(subject.page).is_some();
        }
    }
}

/// What the maker is asked for: the whole thumb of `map`, `page` of `size` inches on it, in device pixels of `ppp` to a point and no side over
/// [`MOST_PIXELS`] or the back end's `max_side`.
pub(super) fn want_of(map: &Map, page: u32, size: (f64, f64), ppp: f32, max_side: f32) -> Want {
    let (width, height) = (map.thumb.width().max(1.0), map.thumb.height().max(1.0));
    let most = MOST_PIXELS - PIXEL_SLACK;
    let ppp = ppp.min(most / width).min(most / height);
    // The thumb at the origin: a pane that moves is no view that moves.
    let origin = map.thumb.min.to_vec2();
    let paper = Rect::from_two_pos(map.thumb_point((0.0, size.1)), map.thumb_point((size.0, 0.0)));
    // The maker draws `MARGIN` past what is asked for on each side, so what is asked for is the thumb without it.
    let area = Rect::from_center_size(map.thumb.center() - origin, map.thumb.size() / (1.0 + 2.0 * MARGIN));
    Want { page, page_rect: paper.translate(-origin), scale: map.k, area, ppp, max_side: max_side.min(MOST_PIXELS) }
}

/// How long after a change a picture is asked for, after `failures` askings in a row that gave none.
fn wait_after(failures: u8) -> Duration {
    SETTLE.saturating_mul(1 << failures.min(6)).min(LONGEST)
}

/// Whether a picture that took `took` to draw, on the window's own thread or not, is quick enough to be one.
fn in_time(took: Duration, on_the_window: bool) -> bool {
    took <= if on_the_window { TOO_SLOW_ON_THE_WINDOW } else { TOO_SLOW }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/pan_zoom/picture/tests.rs"]
mod tests;
