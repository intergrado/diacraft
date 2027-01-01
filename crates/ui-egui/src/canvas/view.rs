//! The view of a page: how far it is zoomed and which point of it is in the middle of the drawing area.
//!
//! Page coordinates are inches with y up, as the drawing's page sheet has them; the screen has y down and counts points, and at 100% one
//! inch is [`POINTS_PER_INCH`] points (a CSS inch, the reference density display scaling is set against), whatever the display's scale
//! factor. The zoom is the reference application's: its range, what 100% is,
//! the steps of the wheel, the magnifier, the keys, the slider and its buttons and Fit
//! are rows there, and each constant and function below names its row. The zoom-about-a-point and fit arithmetic is the shape of the
//! sibling craft apps' canvas views (`docs/provenance.md`), rewritten for a page measured in inches.

use egui::{Event, InputState, MouseWheelSource, MouseWheelUnit, Pos2, Rect, Vec2, pos2};

/// Points to one inch at 100%.
pub const POINTS_PER_INCH: f64 = 96.0;

/// The smallest zoom, as a fraction (1%): the bottom of the wheel's, the keys', the magnifier's and the Zoom dialog's range.
pub const MIN_ZOOM: f64 = 0.01;

/// The lowest the top of the range ever is, as a fraction (1,000%): a page too large for `TOP_DEVICE_PX` still zooms this far.
pub(crate) const TOP_FLOOR: f64 = 10.0;

/// The device pixels the page's longest side measures at the top of the range (the measured tops put it at about 32,717).
pub(crate) const TOP_DEVICE_PX: f64 = 32_717.0;

/// The highest any top may be, as a fraction: a bound for hostile numbers. The engine's smallest page (a tenth of an inch) at 100% display
/// scaling has its top near 3,408 (340,800%), under it.
pub(crate) const MAX_TOP: f64 = 5_000.0;

/// The smallest and the largest zoom of the status bar's slider and its two buttons, as fractions (10% and 400%).
pub(crate) const BAR_MIN: f64 = 0.10;
pub(crate) const BAR_MAX: f64 = 4.0;

/// The presets Ctrl with the wheel, the magnifier and the zoom keys step to, as fractions, from the smallest to the largest ("The
/// presets", observed): 1% to 3,000%, with 66⅔%, 133⅓% and 166⅔% where the run read 67, 133 and 166.
pub const PRESETS: [f64; 24] = [
    0.01,
    0.03,
    0.05,
    0.07,
    0.10,
    0.25,
    0.50,
    2.0 / 3.0,
    0.75,
    1.0,
    4.0 / 3.0,
    5.0 / 3.0,
    2.0,
    3.0,
    4.0,
    6.0,
    8.0,
    10.0,
    12.5,
    15.0,
    17.5,
    20.0,
    25.0,
    30.0,
];

/// The points of wheel travel that make one notch, for a wheel that counts in points (a browser, a trackpad). A wheel that counts in lines
/// gives one line a notch.
pub(crate) const WHEEL_NOTCH_POINTS: f32 = 50.0;

/// The most steps one frame's wheel events make: the presets are fewer, so this only bounds the work of a hostile stream.
const MAX_WHEEL_STEPS: i32 = 32;

/// Screen points one line of wheel travel scrolls: egui's line scroll speed on a desktop, and its lower browser speed.
const WHEEL_LINE_POINTS: f32 = if cfg!(target_arch = "wasm32") { 8.0 } else { 40.0 };

/// How far the middle of the view may be from the page's origin, in inches: a hostile pan cannot send it to a
/// number the arithmetic would lose precision at.
const MAX_CENTER: f64 = 100_000.0;

/// Inches of the page left beside it by a fit, across in all: a quarter of an inch on each side.
const FIT_BESIDE: f64 = 0.5;

/// Points left above and below a fit's page in all.
const FIT_ABOVE_BELOW: f64 = 54.0;

/// Half of [`FIT_ABOVE_BELOW`]: the room that Page Width keeps above the top of the page, and that Home and End keep beside a corner.
pub(crate) const FIT_ROOM: f64 = FIT_ABOVE_BELOW / 2.0;

/// Points to the inch at which a fit stops taking whole numbers and steps by [`FIT_STEP_BELOW`].
const FIT_WHOLE_FROM: f64 = 10.0;

/// Points to the inch a fit steps by below [`FIT_WHOLE_FROM`].
const FIT_STEP_BELOW: f64 = 0.4;

/// What a page is zoomed to and where it is looked at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// 1.0 is 100%.
    pub zoom: f64,
    /// The page point (inches, y up) in the middle of the drawing area.
    pub center: (f64, f64),
    /// The fit mode: one that follows the drawing area until changed by hand, or none.
    pub fit: Fit,
    /// The highest zoom of this page on this display (`top_zoom`), as the drawing area last worked it out: every zoom is held to it, and it is
    /// `TOP_FLOOR` until the area has drawn the page.
    pub top: f64,
}

/// How the view fits the drawing area: not fitted, the whole page, or the page's width. A view in a fit mode is worked out again when the area changes its size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fit {
    /// The person placed it.
    None,
    /// The whole page fits the drawing area.
    Page,
    /// The page is as wide as the drawing area. It holds the inches from the middle of the view up to the page height that stays where it is while the area changes its size:
    /// the top of the page until the person scrolls (`View::scrolled_as`).
    Width(f64),
}

impl View {
    /// Points to one inch at this zoom.
    pub fn scale(&self) -> f64 {
        self.zoom * POINTS_PER_INCH
    }

    /// The screen point of the page point `p` when the drawing area is `rect`.
    pub fn to_screen(&self, rect: Rect, p: (f64, f64)) -> Pos2 {
        let s = self.scale();
        let c = rect.center();
        pos2(c.x + ((p.0 - self.center.0) * s) as f32, c.y - ((p.1 - self.center.1) * s) as f32)
    }

    /// The page point under the screen point `s` when the drawing area is `rect`.
    pub fn to_page(&self, rect: Rect, s: Pos2) -> (f64, f64) {
        let k = self.scale();
        let c = rect.center();
        (self.center.0 + f64::from(s.x - c.x) / k, self.center.1 - f64::from(s.y - c.y) / k)
    }

    /// The part of the page the drawing area `rect` shows, in inches: lower left, then upper right.
    pub fn visible(&self, rect: Rect) -> ((f64, f64), (f64, f64)) {
        let (a, b) = (self.to_page(rect, rect.left_bottom()), self.to_page(rect, rect.right_top()));
        ((a.0.min(b.0), a.1.min(b.1)), (a.0.max(b.0), a.1.max(b.1)))
    }

    /// The screen rectangle of a page of `size` inches whose lower left corner is the page origin.
    pub fn page_rect(&self, rect: Rect, size: (f64, f64)) -> Rect {
        let a = self.to_screen(rect, (0.0, size.1));
        let b = self.to_screen(rect, (size.0, 0.0));
        Rect::from_min_max(a, b)
    }

    /// Sets the zoom (held to 1% and the view's top) keeping the page point under the screen point `anchor` where it is.
    pub(crate) fn zoom_about(&mut self, rect: Rect, anchor: Pos2, zoom: f64) {
        if !zoom.is_finite() || !(anchor.x.is_finite() && anchor.y.is_finite()) {
            return;
        }
        let before = self.to_page(rect, anchor);
        self.zoom = zoom.clamp(MIN_ZOOM, self.top_or_floor());
        let after = self.to_page(rect, anchor);
        self.set_center((self.center.0 + before.0 - after.0, self.center.1 + before.1 - after.1));
        self.fit = Fit::None;
    }

    /// Puts the page point `p`, in inches, in the middle of the drawing area: where a followed link shows the shape it names. A point that is no number changes nothing.
    pub(crate) fn centre_on(&mut self, p: (f64, f64)) {
        if !(p.0.is_finite() && p.1.is_finite()) {
            return;
        }
        self.center_on(p);
    }

    /// Zooms so that the screen rectangle `r` fills as much of the drawing area `rect` as it can hold, with the page point at its middle in the
    /// middle of the area (the magnifier's drag), the zoom held to the range. A rectangle of no size or no number changes
    /// nothing; → whether the view changed.
    pub(crate) fn zoom_to_rect(&mut self, rect: Rect, r: Rect) -> bool {
        let sizes = [r.width(), r.height(), rect.width(), rect.height()];
        if !sizes.iter().all(|s| s.is_finite() && *s >= 1.0) || !(r.center().x.is_finite() && r.center().y.is_finite()) {
            return false;
        }
        let factor = (f64::from(rect.width()) / f64::from(r.width())).min(f64::from(rect.height()) / f64::from(r.height()));
        let middle = self.to_page(rect, r.center());
        let zoom = self.zoom * factor;
        if !zoom.is_finite() {
            return false;
        }
        self.zoom = zoom.clamp(MIN_ZOOM, self.top_or_floor());
        self.set_center(middle);
        self.fit = Fit::None;
        true
    }

    /// Moves the content by `by` screen points (the page follows a drag by the same amount).
    pub(crate) fn pan_by(&mut self, by: Vec2) {
        if !(by.x.is_finite() && by.y.is_finite()) {
            return;
        }
        let s = self.scale();
        self.set_center((self.center.0 - f64::from(by.x) / s, self.center.1 + f64::from(by.y) / s));
        self.moved_by_hand(by.x != 0.0);
    }

    /// Ends the fit that a move breaks: Fit to Window by any move, Page Width by a move across alone, so that a scroll up or down keeps it.
    fn moved_by_hand(&mut self, across: bool) {
        if across || !matches!(self.fit, Fit::Width(_)) {
            self.fit = Fit::None;
        }
    }

    /// This fit at the height that `kept` was scrolled to, where both are Page Width; else this fit as it is.
    pub(crate) fn scrolled_as(self, kept: &View) -> View {
        match (self.fit, kept.fit) {
            (Fit::Width(rise), Fit::Width(before)) => View { center: (self.center.0, kept.center.1 + (before - rise)), ..self },
            _ => self,
        }
    }

    /// The view's top, or the floor for one that is no number.
    fn top_or_floor(&self) -> f64 {
        if self.top.is_finite() { self.top.clamp(TOP_FLOOR, MAX_TOP) } else { TOP_FLOOR }
    }

    /// Takes the top of the range for a page of `size` inches on a display of `ppp` (`top_zoom`), and brings a zoom above it down to it,
    /// keeping the middle of the view (and a fitted view fitted). The drawing area calls it each frame, as the page or the display can change.
    pub(crate) fn set_top(&mut self, size: (f64, f64), ppp: f32) {
        self.top = top_zoom(size, ppp);
        if self.zoom.is_finite() {
            self.zoom = self.zoom.clamp(MIN_ZOOM, self.top);
        } else {
            self.zoom = 1.0;
        }
    }

    /// Puts the page point `c` in the middle of the drawing area, at the same zoom.
    pub(crate) fn center_on(&mut self, c: (f64, f64)) {
        let from = self.center.0;
        self.set_center(c);
        self.moved_by_hand(self.center.0 != from);
    }

    fn set_center(&mut self, c: (f64, f64)) {
        if c.0.is_finite() && c.1.is_finite() {
            self.center = (c.0.clamp(-MAX_CENTER, MAX_CENTER), c.1.clamp(-MAX_CENTER, MAX_CENTER));
        }
    }

    /// The view that shows the whole page of `size` inches in the drawing area `rect`, centred, leaving `FIT_BESIDE` inches of the page across and
    /// `FIT_ABOVE_BELOW` points above and below; its zoom takes whole points to the inch, or steps of 0.4 below 10. Its top is the floor until the
    /// drawing area sets it (`View::set_top`); a fit never needs more, as the page then fills the area, far fewer device pixels than `TOP_DEVICE_PX`.
    pub fn fit_page(rect: Rect, size: (f64, f64)) -> View {
        let zoom = fit_zoom(rect, size, false);
        View { zoom, center: (size.0 / 2.0, size.1 / 2.0), fit: Fit::Page, top: zoom.max(TOP_FLOOR) }
    }

    /// The view that makes the page as wide as the drawing area, leaving `FIT_BESIDE` inches of the page across, with the top of the page `FIT_ROOM` points below the top of the area:
    /// its zoom takes whole points to the inch, or steps of 0.4 below 10.
    pub(crate) fn fit_width(rect: Rect, size: (f64, f64)) -> View {
        let zoom = fit_zoom(rect, size, true);
        let rise = (f64::from(rect.height()) / 2.0 - FIT_ROOM) / (zoom * POINTS_PER_INCH);
        View { zoom, center: (size.0 / 2.0, size.1 - rise), fit: Fit::Width(rise), top: zoom.max(TOP_FLOOR) }
    }
}

impl Default for View {
    fn default() -> Self {
        View { zoom: 1.0, center: (0.0, 0.0), fit: Fit::None, top: TOP_FLOOR }
    }
}

/// The zoom a fit takes for a page of `size` inches in `rect`: the largest whole number of points to the inch at which the page has `FIT_BESIDE`
/// inches of it beside it across, and, unless it is Page Width, `FIT_ABOVE_BELOW` points above and below. Below 10 points the fit steps by 0.4, and a
/// page too big for even the least zoom keeps the least zoom.
fn fit_zoom(rect: Rect, size: (f64, f64), width: bool) -> f64 {
    let across = f64::from(rect.width()) / (size.0.max(1e-6) + FIT_BESIDE);
    let down = if width { f64::INFINITY } else { (f64::from(rect.height()) - FIT_ABOVE_BELOW) / size.1.max(1e-6) };
    let most = across.min(down);
    let points = if !most.is_finite() {
        most
    } else if most >= FIT_WHOLE_FROM {
        (most + 1e-9).floor()
    } else {
        ((most / FIT_STEP_BELOW) + 1e-9).floor() * FIT_STEP_BELOW
    };
    let zoom = points / POINTS_PER_INCH;
    if zoom.is_finite() { zoom.clamp(MIN_ZOOM, MAX_TOP) } else { 1.0 }
}

/// The top of the range for a page of `size` inches on a display of `ppp` device pixels to a point: the larger of `TOP_FLOOR` and the zoom
/// at which the page's longest side is `TOP_DEVICE_PX` device pixels (that the longest side counts is the specification's
/// reading). A side or a density that is no number, or not above 0, gives the floor, whatever the other side is.
pub(crate) fn top_zoom(size: (f64, f64), ppp: f32) -> f64 {
    let ppp = f64::from(ppp);
    if ![size.0, size.1, ppp].iter().all(|v| v.is_finite() && *v > 0.0) {
        return TOP_FLOOR;
    }
    let z = TOP_DEVICE_PX / (size.0.max(size.1) * POINTS_PER_INCH * ppp);
    if z.is_finite() && z > 0.0 { z.clamp(TOP_FLOOR, MAX_TOP) } else { TOP_FLOOR }
}

/// How far a zoom may be from a preset and count as it: a fit or a float's last digit is not a step of its own.
fn slack(zoom: f64) -> f64 {
    zoom.abs() * 1e-9
}

/// Where a step that would pass the top of the range lands: on the top, from below it; nowhere, from the top.
fn capped(zoom: f64, next: Option<f64>, top: f64) -> f64 {
    match next {
        Some(p) if p <= top + slack(top) => p,
        Some(_) if zoom < top - slack(top) => top,
        _ => zoom,
    }
}

/// One notch of Ctrl with the wheel, or a click of the magnifier, from `zoom` in (`up`) or out, with `top` the top of the range:
/// the next preset that way, so 117% goes to 133⅓% in and 100% out; a step past the top lands on it (2,000% to 2,478.56% on Letter
/// at 125% scaling) and one from the top or the bottom stays. A zoom that is no number is given back (the view ignores it).
pub(crate) fn preset_step(zoom: f64, up: bool, top: f64) -> f64 {
    if !zoom.is_finite() {
        return zoom;
    }
    if up {
        capped(zoom, PRESETS.iter().copied().find(|p| *p > zoom + slack(zoom)), top)
    } else {
        PRESETS.iter().rev().copied().find(|p| *p < zoom - slack(zoom)).unwrap_or(zoom)
    }
}

/// One press of Alt+F6 (`up`) or Alt+Shift+F6 from `zoom`, with `top` the top of the range (the rule is the specification's reading
/// of the sequences): the smallest preset at least 1.25 times the zoom, or the largest at most 0.8 times it; a step past the top lands on it,
/// and with no such preset the zoom stays (2,500% at 100% scaling on Letter, whose next would need 3,125%).
pub(crate) fn key_step(zoom: f64, up: bool, top: f64) -> f64 {
    if !zoom.is_finite() {
        return zoom;
    }
    if up {
        let at_least = zoom * 1.25;
        capped(zoom, PRESETS.iter().copied().find(|p| *p >= at_least - slack(at_least)), top)
    } else {
        let at_most = zoom * 0.8;
        PRESETS.iter().rev().copied().find(|p| *p <= at_most + slack(at_most)).unwrap_or(zoom)
    }
}

/// This frame's wheel gestures for the drawing area of height `viewport_height`: the zoom turns and the scroll they make. With `zoom_with_wheel`
/// off, Ctrl with the wheel turns the zoom and egui's own scroll moves the page. On, a physical wheel changes the two places: alone it turns the
/// zoom and with Ctrl it scrolls, and Shift only gives the scroll its direction, so Shift alone zooms and Ctrl+Shift scrolls across, a notch up
/// moving the paper to the right. A trackpad's two-finger scroll still scrolls where the system tells them apart; a source the system leaves
/// unknown counts as the wheel. The turns are in their units and step the presets one notch at a time (`view::wheel_steps`); a turn across with
/// Shift held (some systems send the wheel that way) counts as one along.
pub(crate) fn wheel_gestures(i: &InputState, zoom_with_wheel: bool, viewport_height: f32) -> (Vec<(MouseWheelUnit, f32)>, Vec2) {
    let mut turns = Vec::new();
    let mut scroll = Vec2::ZERO;
    let keep_egui = !zoom_with_wheel || matches!(i.scroll_source(), Some(MouseWheelSource::Trackpad | MouseWheelSource::Momentum));
    if keep_egui {
        scroll += i.smooth_scroll_delta;
    }
    for event in &i.events {
        let Event::MouseWheel { unit, delta, modifiers, source, .. } = event else { continue };
        let wheel = !matches!(source, MouseWheelSource::Trackpad | MouseWheelSource::Momentum);
        let axis = if delta.y == 0.0 { delta.x } else { delta.y };
        if !(zoom_with_wheel && wheel) {
            if modifiers.command {
                turns.push((*unit, axis));
            }
        } else if !modifiers.command {
            turns.push((*unit, axis));
        } else if modifiers.shift {
            scroll.x += wheel_points(*unit, delta.x + delta.y, viewport_height);
        } else {
            scroll.y += wheel_points(*unit, delta.y, viewport_height);
        }
    }
    (turns, scroll)
}

/// Screen points `delta` of wheel travel makes in `unit`.
fn wheel_points(unit: MouseWheelUnit, delta: f32, viewport_height: f32) -> f32 {
    match unit {
        MouseWheelUnit::Line => delta * WHEEL_LINE_POINTS,
        MouseWheelUnit::Point => delta,
        MouseWheelUnit::Page => delta * viewport_height,
    }
}

/// The steps a frame's wheel events make, positive in, and what is left of a notch to carry to the next frame. `rest` is what the frames before
/// left. **One event of a notch or more is one step**, as a wheel sends one event a notch and a browser can send three lines for one; smaller
/// events (a high-resolution wheel, a trackpad) add up to notches. A turn the other way drops what was left. Events that are no number are
/// skipped.
pub(crate) fn wheel_steps(events: impl IntoIterator<Item = (MouseWheelUnit, f32)>, rest: f32) -> (i32, f32) {
    let mut rest = if rest.is_finite() { rest } else { 0.0 };
    let mut steps = 0i32;
    for (unit, delta) in events {
        let notches = match unit {
            MouseWheelUnit::Line => delta,
            MouseWheelUnit::Point => delta / WHEEL_NOTCH_POINTS,
            MouseWheelUnit::Page if delta == 0.0 => 0.0,
            MouseWheelUnit::Page => delta.signum(),
        };
        if !notches.is_finite() || notches == 0.0 {
            continue;
        }
        if notches.abs() >= 1.0 {
            steps += notches.signum() as i32;
            rest = 0.0;
            continue;
        }
        rest = if rest.signum() == notches.signum() { rest + notches } else { notches };
        if rest.abs() >= 1.0 {
            steps += rest.signum() as i32;
            rest -= rest.signum();
        }
    }
    (steps.clamp(-MAX_WHEEL_STEPS, MAX_WHEEL_STEPS), rest)
}

/// The zoom at the place `f` along a zoom slider, from 0 at its left end to 1 at its right, as a fraction (observed): two straight
/// halves that meet at 100% in the middle, the left one from 10% and the right one to 400%, the zoom a whole percentage, rounded to the nearest.
/// The status bar's slider; the Pan & Zoom pane's takes the same (its own was not observed).
pub(crate) fn slider_zoom(f: f64) -> f64 {
    let f = if f.is_finite() { f.clamp(0.0, 1.0) } else { 0.0 };
    let percent = if f <= 0.5 { 10.0 + f * 2.0 * 90.0 } else { 100.0 + (f - 0.5) * 2.0 * 300.0 };
    percent.round() / 100.0
}

/// Where the zoom `zoom` is along a zoom slider, from 0 to 1: the inverse of `slider_zoom`, at an end for a zoom past the slider's range.
pub(crate) fn slider_place(zoom: f64) -> f64 {
    let percent = zoom * 100.0;
    let f = if percent <= 100.0 { (percent - 10.0) / 90.0 / 2.0 } else { 0.5 + (percent - 100.0) / 300.0 / 2.0 };
    if f.is_finite() { f.clamp(0.0, 1.0) } else { 0.0 }
}

/// `zoom` as a whole percentage, as each readout writes it: a half goes up, as in the steps of the zoom buttons.
pub(crate) fn whole_percent(zoom: f64) -> f64 {
    (zoom * 100.0).round()
}

/// One press of the status bar's plus (`up`) or minus from `zoom`, as a fraction. It steps by points to the inch, 96 times
/// the zoom: 12 up to 128, then 16 from 128, 24 from 160, 32 from 256 and 48 from 384; the result is rounded to the nearest multiple of 4 for the
/// 12-point step and of 8 for the others, halves upward. A step that would pass 100% stops there, and the ends are 10% and 400%. A press never goes
/// the wrong way: from past 400% plus stays and minus goes to 400%, and from 10% or below minus stays.
pub(crate) fn button_step(zoom: f64, up: bool) -> f64 {
    let held = if up { zoom > BAR_MAX } else { zoom <= BAR_MIN };
    if !zoom.is_finite() || held {
        return zoom;
    }
    if zoom > BAR_MAX {
        return BAR_MAX;
    }
    let points = zoom * POINTS_PER_INCH;
    let step = if points < 128.0 {
        12.0
    } else if points < 160.0 {
        16.0
    } else if points < 256.0 {
        24.0
    } else if points < 384.0 {
        32.0
    } else {
        48.0
    };
    let multiple = if step == 12.0 { 4.0 } else { 8.0 };
    let target = if up { points + step } else { points - step };
    let passed = (up && points < POINTS_PER_INCH && target > POINTS_PER_INCH) || (!up && points > POINTS_PER_INCH && target < POINTS_PER_INCH);
    let result = if passed { POINTS_PER_INCH } else { (target / multiple + 0.5).floor() * multiple };
    (result / POINTS_PER_INCH).clamp(BAR_MIN, BAR_MAX)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/canvas/view/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/ui-egui/src/canvas/view/kani_proofs.rs"]
mod kani_proofs;
