//! The arrangement of the panes from one start of the program to the next: what a person set is kept with their settings (`[interface.docks]`), and a start puts it back. A window with no
//! settings keeps it for as long as it runs. Of two windows, each writes what is changed in it, so the next start has what was changed last.

mod docks_prefs;
mod outside_prefs;

pub(crate) use docks_prefs::DocksPrefs;

use docks_prefs::{DockSizes, PanePrefs};
use egui::{Context, pos2, vec2};
use outside_prefs::OutsidePrefs;

use super::{Side, Space};
use crate::app::DiacraftApp;
use crate::panes::Pane;
use crate::window::inner_window::outside::Stand;
use crate::window::inner_window::{Place, Window};

impl DiacraftApp {
    /// Keeps the arrangement with the person's settings when a person or a program changed it in this window. Not while a button of the pointer is down: a pane or an edge that is held has not found its
    /// place.
    pub(crate) fn keep_docks(&mut self, ctx: &Context) {
        if ctx.input(|i| i.pointer.any_down()) || self.ui.panes.docks.drag.is_some() {
            return;
        }
        self.keep_docks_now();
    }

    /// [`DiacraftApp::keep_docks`] as the window closes.
    pub(crate) fn keep_docks_now(&mut self) {
        if self.prefs().is_none() {
            return;
        }
        // Against what this window wrote last, and not against the profile, which takes over what another window of the program wrote: that one's arrangement is its own.
        let now = self.docks_as_kept();
        if self.ui.panes.docks.kept == now {
            return;
        }
        self.ui.panes.docks.kept = now.clone();
        if let Some(profile) = self.prefs_mut() {
            profile.update(|prefs| prefs.interface.docks = now);
        }
    }

    /// The arrangement as the settings keep it.
    fn docks_as_kept(&self) -> DocksPrefs {
        let docks = &self.ui.panes.docks;
        let windows = std::iter::once(Window::Shapes).chain(Pane::ALL.map(Window::Pane));
        let panes = windows.filter_map(|window| Some((window.word().to_owned(), self.pane_as_kept(window)?))).collect();
        DocksPrefs { sizes: sizes_as_kept(docks.wanted), shapes_sizes: sizes_as_kept(docks.shapes_wanted), panes, ..DocksPrefs::default() }
    }

    /// `window` as the settings keep it; `None` for one that a person never touched.
    fn pane_as_kept(&self, window: Window) -> Option<PanePrefs> {
        let panes = &self.ui.panes;
        let mut kept = PanePrefs::default();
        if let Some(side) = panes.docks.noted_home(window) {
            side.word().clone_into(&mut kept.side);
        }
        if let Some(place) = panes.floats.kept(window) {
            [kept.x, kept.y, kept.width, kept.height] = [place.pos.x, place.pos.y, place.size.x, place.size.y].map(tenths);
            if self.has_the_height_of_its_rows(window) {
                kept.height = 0.0;
            }
        }
        kept.outside = panes.floats.stood_outside(window).map(|stand| OutsidePrefs {
            now: panes.floats.is_outside(window) || panes.floats.reopens_outside(window),
            at: stand.corner.map(|at| [at.x, at.y].map(|n| f64::from(n.round()))),
            unit: (f64::from(stand.unit) * 1.0e3).round() / 1.0e3,
            width: tenths(stand.size.x),
            height: if self.has_the_height_of_its_rows(window) { 0.0 } else { tenths(stand.size.y) },
        });
        kept.floats = panes.floats.is_floating(window) || panes.floats.reopens(window);
        kept.auto_hide = self.hides_by_itself(window);
        match window {
            Window::Shapes => kept.minimized = self.ui.shapes_collapsed,
            Window::Pane(pane) => {
                // A pane that shows what a command found has nothing to show at the next start.
                kept.open = panes.is_open(pane) && !pane.shows_a_result();
                kept.auto_hide |= panes.docks.hides_when_open(pane);
                kept.auto_fit = panes.docks.chosen_fit(pane);
                if let Some((space, holds)) = panes.spaces.iter().enumerate().find(|(_, s)| s.panes.contains(&pane)) {
                    let tab = holds.panes.iter().position(|other| *other == pane).unwrap_or(0);
                    [kept.space, kept.tab] = [space, tab].map(|n| u32::try_from(n).unwrap_or(u32::MAX));
                    kept.front = holds.on_top() == Some(pane);
                    kept.share = (f64::from(holds.share) * 1.0e6).round() / 1.0e6;
                }
            }
        }
        (kept != PanePrefs::default()).then_some(kept)
    }

    /// Puts back the arrangement that the settings keep, before the first frame.
    pub(crate) fn restore_docks(&mut self) {
        let Some(kept) = self.prefs().map(|profile| profile.get().interface.docks.clone()) else { return };
        self.arrange_as_kept(&kept);
        self.ui.panes.docks.kept = self.docks_as_kept();
    }

    /// Arranges the panes and the Shapes window as `kept` says. What does not hold together is left out: a pane stands in one place.
    fn arrange_as_kept(&mut self, kept: &DocksPrefs) {
        self.ui.panes.docks.wanted = sizes_wanted(kept.sizes);
        self.ui.panes.docks.shapes_wanted = sizes_wanted(kept.shapes_sizes);
        let mut docked: Vec<(Pane, Side, &PanePrefs)> = Vec::new();
        for (word, entry) in &kept.panes {
            let Some(window) = Window::from_name(word) else { continue };
            let side = Side::from_word(&entry.side);
            if let Some(side) = side {
                self.ui.panes.docks.note_home(window, side);
            }
            if let (Window::Pane(pane), Some(on)) = (window, entry.auto_fit) {
                self.ui.panes.docks.choose_fit(pane, on);
            }
            let floats = self.restore_float(window, entry);
            match window {
                Window::Shapes => {
                    self.ui.shapes_collapsed = entry.minimized;
                    self.ui.panes.docks.shapes_hides = entry.auto_hide && !entry.minimized;
                }
                Window::Pane(pane) if entry.open && !floats => docked.push((pane, side.unwrap_or(self.ui.panes.docks.home(window)), entry)),
                Window::Pane(pane) => self.ui.panes.docks.note_closed(pane, entry.auto_hide),
            }
        }
        docked.sort_by_key(|(_, _, entry)| (entry.space, entry.tab));
        let mut last = None;
        for (pane, side, entry) in docked {
            let joins = last == Some((side, entry.space));
            last = Some((side, entry.space));
            self.ui.panes.docks.note_home(Window::Pane(pane), side);
            match self.ui.panes.spaces.last_mut().filter(|_| joins) {
                Some(space) => {
                    space.panes.push(pane);
                    if entry.front {
                        space.active = space.panes.len() - 1;
                    }
                }
                None => {
                    let share = if entry.share > 0.0 { entry.share as f32 } else { 1.0 };
                    self.ui.panes.spaces.push(Space { share, hides: entry.auto_hide, ..Space::of(pane, side) });
                }
            }
        }
    }

    /// Puts `window` back where it floats, or notes where it floated last. → whether it floats, now or when it is opened.
    fn restore_float(&mut self, window: Window, entry: &PanePrefs) -> bool {
        let [x, y, width, mut height] = [entry.x, entry.y, entry.width, entry.height].map(|n| n as f32);
        if height <= 0.0 && self.has_the_height_of_its_rows(window) {
            // The first frame has its rows.
            height = window.least().y;
        }
        if width <= 0.0 || height <= 0.0 || !window.can_float() {
            return false;
        }
        let floats = &mut self.ui.panes.floats;
        floats.set(window, Place::new(pos2(x, y), vec2(width, height)));
        if let Some(outside) = entry.outside {
            // The first frame looks whether a screen shows its title, and brings it in when none does.
            let at = outside.at.map(|[x, y]| pos2(x as f32, y as f32));
            let size = vec2(outside.width as f32, outside.height as f32).max(window.least_outside());
            floats.leave(window, Stand::new(at, size, outside.unit as f32));
            if !outside.now {
                floats.come_in(window);
            }
        }
        if !entry.floats {
            floats.dock(window);
        } else if matches!(window, Window::Pane(_)) && !entry.open {
            floats.close(window);
        }
        entry.floats
    }

    /// Whether `window` is a pane with AutoFit: its height is that of its rows, which another selection changes, and nothing that a person set.
    fn has_the_height_of_its_rows(&self, window: Window) -> bool {
        matches!(window, Window::Pane(pane) if self.fits_its_rows(pane))
    }
}

/// A place or a size as the settings keep it, to a tenth of a point.
fn tenths(points: f32) -> f64 {
    f64::from((points.max(0.0) * 10.0).round()) / 10.0
}

/// The thickness at each side as the settings keep it.
fn sizes_as_kept(wanted: [Option<f32>; 4]) -> DockSizes {
    let [left, right, top, bottom] = wanted.map(|size| size.map_or(0.0, tenths));
    DockSizes { left, right, top, bottom }
}

/// The thickness a person gave each side, from what the settings keep.
fn sizes_wanted(kept: DockSizes) -> [Option<f32>; 4] {
    [kept.left, kept.right, kept.top, kept.bottom].map(|size| (size > 0.0).then_some(size as f32))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/dock/kept/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/panes/dock/kept/kani_proofs.rs"]
mod kani_proofs;
