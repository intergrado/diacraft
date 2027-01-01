//! What the window keeps of its docks: where each window docks, what the person set of them, and what the last frame drew. What a person set is in this one place and in the spaces, and `kept.rs` writes it to the
//! settings.

use egui::{Id, Rect};

use super::{DocksPrefs, Hiding, Side, TitleDrag};
use crate::panes::Pane;
use crate::window::inner_window::Window;

/// What the window keeps of its docks, at the four sides of the drawing.
#[derive(Default)]
pub(crate) struct Docks {
    /// The side at which each window docks or docked last. One that never docked has none, and takes its first place.
    homes: Vec<(Window, Side)>,
    /// The panes that were closed while they hid by themselves: opened again, they do so again.
    hid: Vec<Pane>,
    /// Whether AutoFit is on, for each pane of which a person chose it.
    fits: Vec<(Pane, bool)>,
    /// Whether the Shapes window hides by itself. The panes have it in their space.
    pub(crate) shapes_hides: bool,
    /// How thick a person made each dock, and the Shapes window at each side, by [`Side::index`]. A window too small for it draws them thinner, and gives it back with the room.
    pub(crate) wanted: [Option<f32>; 4],
    pub(crate) shapes_wanted: [Option<f32>; 4],
    /// The arrangement as this window wrote it to the settings last, or read it from them.
    pub(super) kept: DocksPrefs,
    /// Which folded window stands open.
    pub(crate) hiding: Hiding,
    /// The title that is held.
    pub(crate) drag: Option<TitleDrag>,
    /// The folded window that F6 opened takes the keyboard when it is drawn.
    pub(crate) takes_keyboard: Option<Window>,
    pub(crate) frame: DockFrame,
}

/// What the last frame drew of the docks.
#[derive(Default)]
pub(crate) struct DockFrame {
    /// The room of the docks and the drawing: under the ribbon and over the status bar.
    pub(super) outer: Option<Rect>,
    /// The drawing area with its rulers, or the ShapeSheet that stands in its place.
    pub(crate) area: Option<Rect>,
    /// Where the dock of each side stands, by [`Side::index`].
    pub(super) docks: [Option<Rect>; 4],
    /// How thick each dock was drawn last.
    pub(super) thick: [Option<f32>; 4],
    /// The docks that fold because the drawing would have no room between them, and whether the Shapes window does.
    pub(super) crowded: [bool; 4],
    pub(super) shapes_crowded: bool,
    /// The line at the drawing that a drag moves to make what is docked at each side larger. A strip has none.
    pub(crate) handles: [Option<f32>; 4],
    /// How high the pane drawn last would be with all its rows on view.
    pub(super) rows: Option<(Pane, f32)>,
    /// The parts of the strips, one for each folded window.
    pub(super) strips: Vec<StripPart>,
}

/// The part of a strip that stands for a folded window.
#[derive(Clone, Copy)]
pub(super) struct StripPart {
    pub window: Window,
    pub side: Side,
    pub rect: Rect,
    pub id: Id,
}

impl Docks {
    /// The side at which `window` docks: where it docked last, and at first the left for the Shapes window, the bottom for the External Data window and the right for every other pane.
    pub(crate) fn home(&self, window: Window) -> Side {
        self.noted_home(window).unwrap_or(match window {
            Window::Shapes => Side::Left,
            Window::Pane(Pane::ExternalData) => Side::Bottom,
            Window::Pane(_) => Side::Right,
        })
    }

    /// The side at which `window` docked last or was told to; `None` for one that never did.
    pub(crate) fn noted_home(&self, window: Window) -> Option<Side> {
        self.homes.iter().find(|(of, _)| *of == window).map(|(_, side)| *side)
    }

    /// Notes that `window` docks at `side`.
    pub(crate) fn note_home(&mut self, window: Window, side: Side) {
        match self.homes.iter_mut().find(|(of, _)| *of == window) {
            Some(home) => home.1 = side,
            None => self.homes.push((window, side)),
        }
    }

    /// Whether a person turned AutoFit of `pane` on or off; `None` while it is as at first.
    pub(super) fn chosen_fit(&self, pane: Pane) -> Option<bool> {
        self.fits.iter().find(|(of, _)| *of == pane).map(|(_, on)| *on)
    }

    /// Turns AutoFit of `pane` on or off.
    pub(crate) fn choose_fit(&mut self, pane: Pane, on: bool) {
        self.fits.retain(|(of, _)| *of != pane);
        self.fits.push((pane, on));
    }

    /// Notes that `pane` was closed while it hid by itself, or that it did not.
    pub(in crate::panes) fn note_closed(&mut self, pane: Pane, hides: bool) {
        self.hid.retain(|hid| *hid != pane);
        if hides {
            self.hid.push(pane);
        }
    }

    /// Whether `pane` was closed while it hid by itself.
    pub(in crate::panes) fn hides_when_open(&self, pane: Pane) -> bool {
        self.hid.contains(&pane)
    }

    /// Whether `pane`, which opens now, hides by itself as it did when it was closed.
    pub(in crate::panes) fn take_hid(&mut self, pane: Pane) -> bool {
        let hid = self.hides_when_open(pane);
        self.hid.retain(|hid| *hid != pane);
        hid
    }
}
