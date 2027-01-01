//! Which folded pane stands open over the drawing, and when it opens and folds again. It is told the time and what the frame saw, and reads neither itself.

use std::time::Duration;

use egui::{Pos2, Rect};

use crate::window::inner_window::Window;

/// How long the pointer rests on the strip before the pane opens, and how long the pane stays open after the pointer has left it.
pub(super) const OPENS_AFTER: Duration = Duration::from_millis(300);
pub(super) const FOLDS_AFTER: Duration = Duration::from_millis(700);

/// Which folded pane stands open over the drawing, and when it opens and folds again.
#[derive(Debug, Default)]
pub(crate) struct Hiding {
    open: Option<Open>,
    /// The folded window whose part of a strip the pointer rests on, and since when.
    rests: Option<(Window, Duration)>,
}

/// The folded window that stands open.
#[derive(Debug)]
struct Open {
    window: Window,
    /// It stays without the pointer: a finger, a key or a command opened it. It is an ordinary one once the pointer has been in it or the keyboard has left it.
    stays: bool,
    /// It had the keyboard in the last frame.
    had_keys: bool,
    /// Since when nothing holds it open.
    left: Option<Duration>,
    /// Where it was drawn last.
    area: Option<Rect>,
}

/// What a frame saw of the window that stands open.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Seen {
    /// The pointer is over it or over its part of the strip.
    pub inside: bool,
    /// It has the keyboard.
    pub keys: bool,
    /// Something of it is not done: a list or a dialog is open, a button that went down on it is still down, or a box holds a text that was not sent.
    pub busy: bool,
    /// A button or a finger went down beside it.
    pub pressed_beside: bool,
}

impl Hiding {
    /// The folded window that stands open.
    pub(crate) fn window(&self) -> Option<Window> {
        self.open.as_ref().map(|open| open.window)
    }

    /// Opens `window` in place of any other; with `stays`, until the pointer has been in it, the keyboard has left it or something beside it is pressed.
    pub(crate) fn bring(&mut self, window: Window, stays: bool) {
        self.rests = None;
        match &mut self.open {
            Some(open) if open.window == window => open.stays |= stays,
            _ => self.open = Some(Open { window, stays, had_keys: false, left: None, area: None }),
        }
    }

    /// Folds the window that stands open.
    pub(crate) fn fold(&mut self) {
        self.open = None;
    }

    /// Notes where the open window is drawn.
    pub(super) fn drawn_in(&mut self, area: Rect) {
        if let Some(open) = &mut self.open {
            open.area = Some(area);
        }
    }

    /// Whether the open window stands over `at`.
    pub(crate) fn covers(&self, at: Pos2) -> bool {
        self.open.as_ref().and_then(|open| open.area).is_some_and(|area| area.contains(at))
    }

    /// The pointer rests at `now` on the part of a strip that stands for `on`, or on none. It opens when it has rested long enough. → how long that still is.
    pub(super) fn rest(&mut self, on: Option<Window>, now: Duration) -> Option<Duration> {
        let on = on.filter(|on| self.window() != Some(*on));
        let Some(on) = on else {
            self.rests = None;
            return None;
        };
        let since = match self.rests {
            Some((window, since)) if window == on => since,
            _ => now,
        };
        let wait = OPENS_AFTER.saturating_sub(now.saturating_sub(since));
        if wait.is_zero() {
            self.bring(on, false);
            return None;
        }
        self.rests = Some((on, since));
        Some(wait)
    }

    /// What a frame at `now` saw of the open window. It folds when nothing has held it open long enough. → how long that still is.
    pub(super) fn watch(&mut self, seen: Seen, now: Duration) -> Option<Duration> {
        let open = self.open.as_mut()?;
        if open.stays && seen.pressed_beside && !seen.keys && !seen.busy {
            self.open = None;
            return None;
        }
        open.stays &= !seen.inside && (seen.keys || !open.had_keys);
        open.had_keys = seen.keys;
        if seen.inside || seen.keys || seen.busy || open.stays {
            open.left = None;
            return None;
        }
        let left = *open.left.get_or_insert(now);
        let wait = FOLDS_AFTER.saturating_sub(now.saturating_sub(left));
        if wait.is_zero() {
            self.open = None;
            return None;
        }
        Some(wait)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/dock/hiding/tests.rs"]
mod tests;
