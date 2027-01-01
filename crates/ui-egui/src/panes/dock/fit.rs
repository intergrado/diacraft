//! AutoFit: a floating pane that is as high as its rows, and follows them when they change. Its width is the person's. Docked, a pane has the height of its place.

use egui::{Context, vec2};

use crate::app::DiacraftApp;
use crate::panes::{HEAD_H, Pane};
use crate::window::inner_window::outside::Stand;
use crate::window::inner_window::{Place, Window};

impl DiacraftApp {
    /// Whether AutoFit is on for `pane`: as a person chose it, and at first on for Size & Position and off for Shape Data. No other pane has it.
    pub(crate) fn fits_its_rows(&self, pane: Pane) -> bool {
        pane.first_fit().is_some_and(|first| self.ui.panes.docks.chosen_fit(pane).unwrap_or(first))
    }

    /// Notes how high the rows of `pane` are, with the margins about them, as this frame laid them out.
    pub(in crate::panes) fn note_rows(&mut self, pane: Pane, height: f32) {
        self.ui.panes.docks.frame.rows = Some((pane, HEAD_H + height));
    }

    /// Makes `pane`, which was just drawn floating, as high as its rows when AutoFit is on. `before` is where it stood as the frame began: a person who sized its height by an edge meanwhile
    /// turned AutoFit off.
    pub(crate) fn fit_floating(&mut self, ctx: &Context, pane: Pane, before: Place) {
        let window = Window::Pane(pane);
        let rows = self.take_rows(pane);
        let floats = &self.ui.panes.floats;
        let (Some(shown), Some(mut wanted), Some(height)) = (floats.place(window), floats.wanted(window), rows) else { return };
        if !self.fits_its_rows(pane) {
            return;
        }
        if (shown.size.y - before.size.y).abs() > 0.5 {
            self.ui.panes.docks.choose_fit(pane, false);
            return;
        }
        // Its corner stays where it was put, also while the pane is too high to be shown there.
        wanted.size.y = height;
        let fitted = wanted.fitted(window.least(), ctx.content_rect());
        if (fitted.size.y - shown.size.y).abs() > 0.5 {
            self.ui.panes.floats.set(window, wanted);
            self.ui.panes.floats.show_at(window, fitted);
            ctx.request_repaint();
        }
    }

    /// The same for a pane that stands outside the program's window: the system is asked for the height, which stays large enough for a list of the pane. A person who sizes the window turns AutoFit
    /// off as it is followed (`inner_window/outside/pass.rs`).
    pub(crate) fn fit_outside(&mut self, ctx: &Context, pane: Pane) {
        let window = Window::Pane(pane);
        let (Some(stand), Some(height)) = (self.ui.panes.floats.stand(window), self.take_rows(pane)) else { return };
        let height = height.max(window.least_outside().y);
        if self.fits_its_rows(pane) && (height - stand.asked.y).abs() > 0.5 {
            self.ui.panes.floats.put_stand(window, Stand { asked: vec2(stand.size.x, height), ..stand });
            ctx.request_repaint();
        }
    }

    /// AutoFit of `pane` was turned on or off. The system was asked for a height last that a person has changed since: for a pane outside the program's window it is asked for that height again.
    pub(super) fn ask_anew_outside(&mut self, pane: Pane) {
        let window = Window::Pane(pane);
        if let Some(stand) = self.ui.panes.floats.stand(window) {
            self.ui.panes.floats.put_stand(window, Stand { asked: stand.size, ..stand });
        }
    }

    /// How high `pane` is with all its rows, when it was drawn last of the panes.
    fn take_rows(&mut self, pane: Pane) -> Option<f32> {
        self.ui.panes.docks.frame.rows.take().filter(|(of, _)| *of == pane).map(|(_, height)| height)
    }
}
