//! The commands of the docks: `window.paneDock`, `window.paneAutoHide`, `window.paneAutoFit`, `window.paneTab` and `window.paneMove`, and what the window state says of the docks.

use diacraft_engine::{EngineError, Result, shown};
use serde_json::{Map, Value, json};

use super::Side;
use crate::app::DiacraftApp;
use crate::panes::Pane;
use crate::window::inner_window::Window;

impl DiacraftApp {
    /// `window.paneDock`: puts a pane in the space of another (tabs along the bottom), at a side of the drawing, or in a space of its own where it docked last. The Shapes window docks at a
    /// side and shares no space.
    pub(crate) fn pane_dock_command(&mut self, name: &str, with: Option<&str>, side: Option<&str>) -> Result<()> {
        const ID: &str = "window.paneDock";
        let window = known(ID, name, Window::from_name(name))?;
        let side = side
            .map(|word| {
                let found = Side::from_word(word);
                found.ok_or_else(|| bad(ID, format!("no side `{}`: the sides are left, right, top and bottom", shown(word, 32))))
            })
            .transpose()?;
        let with = with.map(|w| known(ID, w, Pane::from_name(w))).transpose()?;
        if with.is_some() && side.is_some() {
            return Err(bad(ID, "give `with` or `side`, one of them".to_owned()));
        }
        let Window::Pane(pane) = window else {
            if with.is_some() {
                return Err(bad(ID, "the Shapes window shares its space with no pane".to_owned()));
            }
            self.dock_window_at(window, side.unwrap_or(self.ui.panes.docks.home(window)));
            return Ok(());
        };
        self.refuse_unready_pane(pane, ID)?;
        match side {
            Some(side) => self.dock_window_at(window, side),
            // The External Data window that never docked opens below the drawing when it is shown, and is a pane like the others when it is docked by this command.
            None if with.is_none() && pane == Pane::ExternalData => {
                self.dock_window_at(window, self.ui.panes.docks.noted_home(window).unwrap_or(Side::Right));
            }
            None if !self.ui.panes.dock(pane, with) => {
                return Err(bad(ID, format!("`{}` is not docked, so a pane cannot share its space", with.map_or("", Pane::title))));
            }
            None => {}
        }
        if pane == Pane::ExternalData
            && let Some(side) = self.ui.panes.side_of(window)
        {
            self.keep_external_data_place(side);
        }
        self.unfold(window);
        Ok(())
    }

    /// `window.paneAutoHide`: turns AutoHide of a docked pane on or off, and without `on` the other way. The panes that share its space hide with it.
    pub(crate) fn pane_auto_hide_command(&mut self, name: &str, on: Option<bool>) -> Result<()> {
        const ID: &str = "window.paneAutoHide";
        let window = known(ID, name, Window::from_name(name))?;
        let docked = self.ui.panes.side_of(window).is_some();
        let on = on.unwrap_or(!self.hides_by_itself(window));
        if !docked {
            // Off is off already.
            return if on { Err(bad(ID, format!("`{}` is not docked, so it cannot hide by itself", window.title()))) } else { Ok(()) };
        }
        match window {
            Window::Shapes => {
                // The strip of the minimized window has its stencil's shapes, and that of a folded one its title: it is one or the other.
                self.ui.shapes_collapsed &= !on;
                self.ui.panes.docks.shapes_hides = on;
            }
            Window::Pane(pane) => {
                if let Some(space) = self.ui.panes.spaces.iter_mut().find(|s| s.panes.contains(&pane)) {
                    space.hides = on;
                }
            }
        }
        self.ui.panes.docks.hiding.fold();
        Ok(())
    }

    /// `window.paneAutoFit`: turns AutoFit of a pane that has it on or off, and without `on` the other way.
    pub(crate) fn pane_auto_fit_command(&mut self, name: &str, on: Option<bool>) -> Result<()> {
        const ID: &str = "window.paneAutoFit";
        let pane = known(ID, name, Pane::from_name(name))?;
        if pane.first_fit().is_none() {
            return Err(bad(ID, format!("the {} pane has no AutoFit. Size & Position and Shape Data have it", pane.title())));
        }
        let on = on.unwrap_or(!self.fits_its_rows(pane));
        self.ui.panes.docks.choose_fit(pane, on);
        self.ask_anew_outside(pane);
        Ok(())
    }

    /// `window.paneTab`: brings a pane that shares a space to the top of it.
    pub(crate) fn pane_tab_command(&mut self, name: &str) -> Result<()> {
        const ID: &str = "window.paneTab";
        let pane = known(ID, name, Pane::from_name(name))?;
        if !self.ui.panes.raise(pane) {
            return Err(bad(ID, format!("`{}` is not open", pane.title())));
        }
        Ok(())
    }

    /// `window.paneMove`: moves the space of a pane one place up or down its dock, or to the left or the right in a dock above or below the drawing.
    pub(crate) fn pane_move_command(&mut self, name: &str, up: bool) -> Result<()> {
        const ID: &str = "window.paneMove";
        let pane = known(ID, name, Pane::from_name(name))?;
        if !self.ui.panes.is_open(pane) {
            return Err(bad(ID, format!("`{}` is not open", pane.title())));
        }
        self.ui.panes.move_space(pane, up);
        Ok(())
    }

    /// The window state's word for the four docks: the panes of each, a list for each space from the top down or from the left, and each space's part of the dock's length.
    pub(crate) fn docks_state(&self) -> Value {
        let dock = |side: Side| (side.word().to_owned(), json!({ "panes": self.ui.panes.layout_at(side), "shares": self.pane_shares(side) }));
        Value::Object(Map::from_iter(Side::ALL.map(dock)))
    }

    /// The windows that hide by themselves, by their words.
    pub(crate) fn auto_hide_state(&self) -> Value {
        let windows = std::iter::once(Window::Shapes).chain(Pane::ALL.map(Window::Pane));
        json!(windows.filter(|window| self.hides_by_itself(*window)).map(Window::word).collect::<Vec<_>>())
    }

    /// The panes whose AutoFit is on, by their words.
    pub(crate) fn auto_fit_state(&self) -> Value {
        json!(Pane::ALL.into_iter().filter(|pane| self.fits_its_rows(*pane)).map(Pane::word).collect::<Vec<_>>())
    }

    /// The folded window that stands open over the drawing, by its word, and `null` when none does.
    pub(crate) fn unfolded_state(&self) -> Value {
        json!(self.ui.panes.docks.hiding.window().map(Window::word))
    }

    /// The window whose title is held, with the side at which it is docked at this moment, `null` while it floats. `null` when no title is held.
    pub(crate) fn held_title_state(&self) -> Value {
        let held = self.ui.panes.docks.drag.as_ref().map(|drag| drag.window());
        held.map_or(Value::Null, |window| json!({ "pane": window.word(), "side": self.ui.panes.side_of(window).map(Side::word) }))
    }
}

/// The window or the pane that was `found` by `name`, and the refusal when there is none.
fn known<T>(id: &str, name: &str, found: Option<T>) -> Result<T> {
    found.ok_or_else(|| bad(id, format!("no pane `{}`", shown(name, 32))))
}

fn bad(id: &str, msg: String) -> EngineError {
    EngineError::BadParams { cmd: id.to_owned(), msg }
}
