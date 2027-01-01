//! What the window remembers of its floating windows, and `panes/dock/kept.rs` keeps with the person's settings: which float and where, where each last stood, which were closed while floating, and the size each had docked.

use egui::{Pos2, Vec2};

use super::Window;
use crate::window::inner_window::Place;
use crate::window::inner_window::outside::Stand;

/// What the window remembers of its floating windows: which float and where, where each last stood, which were closed while floating, and the size each had docked. Never more than one entry for each [`Window`].
#[derive(Debug, Default)]
pub struct Floats {
    /// The windows over the drawing, each where it is shown.
    list: Vec<(Window, Place)>,
    /// The windows of `list` that stand outside the program's window, and where.
    outside: Vec<(Window, Stand)>,
    /// Where each window last stood outside: one sent out again stands there.
    kept_outside: Vec<(Window, Stand)>,
    /// Where each window was put last: a window floated again, or opened again after it was closed while floating, stands there. A program's window that is too small for the place shows
    /// the window moved in, and there again when it has the room.
    kept: Vec<(Window, Place)>,
    /// The windows closed while they floated: opened again, they float, and `true` for one that stood outside.
    reopen: Vec<(Window, bool)>,
    /// The size each window had in its dock in the last frame: a window that floats from its dock has it.
    docked: Vec<(Window, Vec2)>,
}

impl Floats {
    /// Where `window` floats and is shown; `None` while it does not.
    pub fn place(&self, window: Window) -> Option<Place> {
        self.list.iter().find(|(w, _)| *w == window).map(|(_, place)| *place)
    }

    /// Whether `window` floats.
    pub(crate) fn is_floating(&self, window: Window) -> bool {
        self.place(window).is_some()
    }

    /// The windows that float, with their places.
    pub fn iter(&self) -> impl Iterator<Item = (Window, Place)> + '_ {
        self.list.iter().copied()
    }

    /// How many windows float.
    pub fn count(&self) -> usize {
        self.list.len()
    }

    /// Floats `window` at `place`, which is then where it stands the next time it floats.
    pub fn set(&mut self, window: Window, place: Place) {
        put(&mut self.list, window, place);
        put(&mut self.kept, window, place);
        self.reopen.retain(|(w, _)| *w != window);
    }

    /// Moves the corner of a window that floats; nothing for one that does not.
    pub fn move_to(&mut self, window: Window, pos: Pos2) {
        if let Some(wanted) = self.wanted(window) {
            self.set(window, Place { pos, ..wanted });
        }
    }

    /// Where a window that floats was put, which is where it is shown as soon as the program's window has the room; `None` while it does not float.
    pub fn wanted(&self, window: Window) -> Option<Place> {
        self.kept(window).filter(|_| self.is_floating(window))
    }

    /// Notes that a window that floats is shown at `place`, wherever it was put; nothing for one that does not float.
    pub fn show_at(&mut self, window: Window, place: Place) {
        if self.is_floating(window) {
            put(&mut self.list, window, place);
        }
    }

    /// Docks `window`: it floats no more, and does not float again by itself. → whether it floated.
    pub fn dock(&mut self, window: Window) -> bool {
        let before = self.list.len();
        self.list.retain(|(w, _)| *w != window);
        self.outside.retain(|(w, _)| *w != window);
        self.reopen.retain(|(w, _)| *w != window);
        self.list.len() != before
    }

    /// Closes `window` the way a close button does: one that floated comes back floating when it opens again. → whether it floated.
    pub fn close(&mut self, window: Window) -> bool {
        let outside = self.is_outside(window);
        let floated = self.dock(window);
        if floated {
            self.reopen.push((window, outside));
        }
        floated
    }

    /// Whether `window` was closed while it floated, and floats when it is opened again.
    pub(crate) fn reopens(&self, window: Window) -> bool {
        self.reopen.iter().any(|(w, _)| *w == window)
    }

    /// Whether `window` was closed while it stood outside the program's window, and stands there when it is opened again.
    pub(crate) fn reopens_outside(&self, window: Window) -> bool {
        self.reopen.contains(&(window, true))
    }

    /// The place of a window that was closed while it floated and is opened now: it is taken from the list of those that float again. One that stood outside is outside again.
    pub(crate) fn take_reopen(&mut self, window: Window) -> Option<Place> {
        let at = self.reopen.iter().position(|(w, _)| *w == window)?;
        let (_, outside) = self.reopen.remove(at);
        let place = self.kept(window)?;
        if let Some(stand) = self.stood_outside(window).filter(|_| outside) {
            put(&mut self.list, window, place);
            self.leave(window, stand.again());
        }
        Some(place)
    }

    /// Whether `window` stands outside the program's window.
    pub(crate) fn is_outside(&self, window: Window) -> bool {
        self.stand(window).is_some()
    }

    /// Whether any window stands outside the program's window.
    pub(crate) fn has_outside(&self) -> bool {
        !self.outside.is_empty()
    }

    /// The windows outside the program's window, with where they stand.
    pub(crate) fn outside(&self) -> impl Iterator<Item = (Window, Stand)> + '_ {
        self.outside.iter().copied()
    }

    /// Where `window` stands outside; `None` while it does not.
    pub(crate) fn stand(&self, window: Window) -> Option<Stand> {
        self.outside.iter().find(|(w, _)| *w == window).map(|(_, stand)| *stand)
    }

    /// Where `window` stands or last stood outside.
    pub(crate) fn stood_outside(&self, window: Window) -> Option<Stand> {
        self.kept_outside.iter().find(|(w, _)| *w == window).map(|(_, stand)| *stand)
    }

    /// Has a window that floats stand outside, at `stand`; nothing for one that does not float.
    pub(crate) fn leave(&mut self, window: Window, stand: Stand) {
        if self.is_floating(window) {
            put(&mut self.outside, window, stand);
            put(&mut self.kept_outside, window, stand);
        }
    }

    /// Notes where a window that stands outside is now; nothing for one that does not.
    pub(crate) fn put_stand(&mut self, window: Window, stand: Stand) {
        if self.is_outside(window) {
            self.leave(window, stand);
        }
    }

    /// Has `window` float inside the program's window again, where it floated last.
    pub(crate) fn come_in(&mut self, window: Window) {
        self.outside.retain(|(w, _)| *w != window);
    }

    /// Brings all panes inside while keeping each place on the desktop.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn bring_all_inside(&mut self) {
        self.outside.clear();
    }

    /// Where `window` was put when it floated last.
    pub fn kept(&self, window: Window) -> Option<Place> {
        self.kept.iter().find(|(w, _)| *w == window).map(|(_, place)| *place)
    }

    /// Notes the size `window` has in its dock.
    pub(crate) fn note_docked(&mut self, window: Window, size: Vec2) {
        put(&mut self.docked, window, size);
    }

    /// The size `window` had in its dock in the last frame.
    pub(crate) fn docked_size(&self, window: Window) -> Option<Vec2> {
        self.docked.iter().find(|(w, _)| *w == window).map(|(_, size)| *size)
    }

    /// Whether a floating window stands over `at`: what is let go there goes to the window and not to the drawing under it. One outside covers nothing.
    pub fn covers(&self, at: Pos2) -> bool {
        self.list.iter().any(|(window, place)| place.rect().contains(at) && !self.is_outside(*window))
    }
}

/// `entry` put in `list` in place of the one for the same window, or at the end.
fn put<T>(list: &mut Vec<(Window, T)>, window: Window, entry: T) {
    match list.iter_mut().find(|(w, _)| *w == window) {
        Some(slot) => slot.1 = entry,
        None => list.push((window, entry)),
    }
}
