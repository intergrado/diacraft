//! The keys that scroll the view. With nothing selected they are the arrows, alone or with Shift, and Page Up, Page Down, Home and End. With something
//! selected the last four scroll too, and the arrows move it, except while Scroll Lock is on, when they scroll as well.

use egui::{Context, Event, Key, Modifiers, Rect};

use super::bar::Dir;
use super::content::Content;
use super::view_bars::{ARROW_STEP, scroll_axis, scroll_by};
use crate::app::DiacraftApp;
use crate::canvas::view::{FIT_ROOM, Fit, View};

/// The most presses one frame acts on: more than a key that repeats gives while a slow frame waits, and a bound on what one frame does.
const MOST_PRESSES: usize = 64;

/// How much of the view's height Page Up and Page Down go. A press on the track of a scroll bar goes one view (`bar.rs`).
const PAGE_SHARE: f64 = 0.75;

/// The keys that scroll by [`ARROW_STEP`].
const ARROWS: [Key; 4] = [Key::ArrowLeft, Key::ArrowRight, Key::ArrowUp, Key::ArrowDown];

impl DiacraftApp {
    /// The keys pressed in this frame with nothing selected, each moving the view of page `page`: an arrow by 64 points, alone or with Shift, Page Up and Page Down by three quarters of a view,
    /// Home to the upper left of the page and End to its lower left. The view goes no farther than the bars do.
    pub(crate) fn run_scroll_keys(&mut self, ctx: &Context, page: u32) {
        // Nothing here goes by the lock, but the window says what the system last said of it, so it is asked for the same keys as with a selection.
        self.scroll_lock_on(ctx, false);
        let presses = take_presses(ctx, |key, held| (ARROWS.contains(&key) && is_scroll_arrow(held)) || (is_page_key(key) && held.is_none()));
        self.scroll_by_keys(ctx, page, &presses);
    }

    /// The keys pressed in this frame with something selected: Page Up, Page Down, Home and End move the view of page `page` as they do with nothing selected, and with Scroll Lock on the
    /// arrows do too, so what is selected stays. → whether the lock is on. Without a press of such a key nobody is asked, and the answer is no.
    pub(crate) fn run_selection_scroll_keys(&mut self, ctx: &Context, page: u32) -> bool {
        let locked = self.scroll_lock_on(ctx, true);
        let presses = take_presses(ctx, |key, held| (is_page_key(key) && held.is_none()) || (locked && lock_takes(key, held, true)));
        self.scroll_by_keys(ctx, page, &presses);
        locked
    }

    /// Whether Scroll Lock is on, asked when this frame has a press of a key that it changes, once for all of them.
    fn scroll_lock_on(&mut self, ctx: &Context, selected: bool) -> bool {
        let pressed = ctx.input(|input| input.events.iter().filter_map(press_of).any(|(key, held)| lock_takes(key, held, selected)));
        pressed && self.ui.scroll.lock.ask()
    }

    /// Moves the view of page `page` by the presses of `keys`, in their order, and no farther than the bars do.
    pub(crate) fn scroll_by_keys(&mut self, ctx: &Context, page: u32, keys: &[Key]) {
        if keys.is_empty() {
            return;
        }
        let Some(area) = self.ui.canvas_rect else { return };
        let Some(size) = self.page_settings_now(page).map(|settings| settings.size) else { return };
        let (mut view, content) = (self.view_of(page, area, size), self.scroll_content(page, size));
        for key in keys {
            scroll_by_key(*key, content, area, &mut view);
        }
        self.ui.views.insert(page, view);
        ctx.request_repaint();
    }
}

/// Moves `view`, shown in the drawing area `area`, by one press of `key`.
fn scroll_by_key(key: Key, content: Content, area: Rect, view: &mut View) {
    let (dir, sign, by_page) = match key {
        Key::ArrowLeft => (Dir::Across, -1.0, false),
        Key::ArrowRight => (Dir::Across, 1.0, false),
        Key::ArrowUp => (Dir::Down, -1.0, false),
        Key::ArrowDown => (Dir::Down, 1.0, false),
        Key::PageUp => (Dir::Down, -1.0, true),
        Key::PageDown => (Dir::Down, 1.0, true),
        Key::Home | Key::End => return to_left_end(view, area.size(), content, key == Key::End),
        _ => return,
    };
    let axis = scroll_axis(content, view, area, dir);
    let by = if by_page { axis.view_length * PAGE_SHARE } else { ARROW_STEP / view.scale() };
    scroll_by(view, dir, axis.step(by * sign));
}

/// Whether an arrow with `held` scrolls: alone or with Shift. Ctrl and Alt with an arrow are other keys.
fn is_scroll_arrow(held: Modifiers) -> bool {
    held.is_none() || held.matches_exact(Modifiers::SHIFT)
}

/// Whether `key` is Page Up, Page Down, Home or End: those scroll whatever is selected.
fn is_page_key(key: Key) -> bool {
    matches!(key, Key::PageUp | Key::PageDown | Key::Home | Key::End)
}

/// Whether a press of `key` with `held` asks for Scroll Lock: Page Up and Page Down alone, and an arrow alone or with Shift. With something `selected` that is every press of an arrow that would
/// move it, so also one with Alt that AutoConnect has left. Ctrl with an arrow is no such press. With the lock on, such an arrow scrolls.
fn lock_takes(key: Key, held: Modifiers, selected: bool) -> bool {
    match key {
        Key::PageUp | Key::PageDown => held.is_none(),
        _ if !ARROWS.contains(&key) => false,
        _ if selected => held.matches_logically(Modifiers::NONE),
        _ => is_scroll_arrow(held),
    }
}

/// Puts the left edge of `content`, the page or the box of a group, at the left of a view of `area` points, with its upper edge at the top, or with `lower` its lower edge at the bottom,
/// each with the room that Fit to Window leaves above and below. Page Width shows the whole width already, so the view keeps its place across and stays fitted.
fn to_left_end(view: &mut View, area: egui::Vec2, content: Content, lower: bool) {
    let scale = view.scale();
    let (half_width, half_height) = (f64::from(area.x) / scale / 2.0, f64::from(area.y) / scale / 2.0);
    let margin = FIT_ROOM / scale;
    let (left, bottom) = content.corner;
    let across = if matches!(view.fit, Fit::Width(_)) { view.center.0 } else { left + half_width - margin };
    view.center_on((across, if lower { bottom + half_height - margin } else { bottom + content.size.1 + margin - half_height }));
}

/// The key that `event` says went down, and what is held with it.
fn press_of(event: &Event) -> Option<(Key, Modifiers)> {
    if let Event::Key { key, pressed: true, modifiers, .. } = event { Some((*key, *modifiers)) } else { None }
}

/// The presses of the keys that `takes` says yes to, in the order they came, taken from the input. Those past [`MOST_PRESSES`] are taken too, and dropped.
fn take_presses(ctx: &Context, takes: impl Fn(Key, Modifiers) -> bool) -> Vec<Key> {
    ctx.input_mut(|input| {
        let mut presses = Vec::new();
        input.events.retain(|event| {
            let Some((key, _)) = press_of(event).filter(|(key, held)| takes(*key, *held)) else { return true };
            if presses.len() < MOST_PRESSES {
                presses.push(key);
            }
            false
        });
        presses
    })
}
