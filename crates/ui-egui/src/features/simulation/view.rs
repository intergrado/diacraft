//! The view is turned on and off.

use diacraft_engine::{EngineError, Result};
use diacraft_i18n::tl;

use super::{SimulationState, commands};
use crate::app::DiacraftApp;
use crate::edit::Tool;
use crate::panes::Pane;

impl DiacraftApp {
    /// Turns the view on, of the page on view. A view that is on takes that page in the place of its own, and shows its pane again when that was closed.
    pub(super) fn open_simulation(&mut self) -> Result<()> {
        self.simulation_view_verdict().map_err(|reason| EngineError::Disabled { cmd: commands::VIEW.to_owned(), reason })?;
        let Some(page) = self.current_page() else { return Ok(()) };
        if self.ui.simulation.page != Some(page) {
            self.end_simulation();
            // The pointer selects, pans and zooms in the view, and nothing that was begun before ends in it.
            self.set_tool(Tool::Pointer);
            self.ui.edit.call_off_drag();
            self.ui.simulation.page = Some(page);
        }
        self.ui.panes.open(Pane::Simulation);
        Ok(())
    }

    /// Ends the view with its run, and says so when the run had not ended. Nothing happens when the view is off.
    pub(crate) fn close_simulation(&mut self) {
        if !self.ui.simulation.on() {
            return;
        }
        let was_under_way = self.ui.simulation.is_under_way();
        self.end_simulation();
        self.ui.panes.close(Pane::Simulation);
        if was_under_way {
            // i18n: The view in which a process is tried out was closed while its run went on.
            let words = tl!("The simulation was stopped.");
            self.set_drawing_notice(words);
            self.ui.simulation.note = Some(words.to_owned());
        }
    }

    /// Another drawing took the place of this one: the view ends, and no scenario or level is chosen.
    pub(crate) fn forget_simulation(&mut self) {
        self.close_simulation();
        self.ui.simulation.scenario = None;
        self.ui.simulation.level = None;
    }

    /// Lets go of everything but what the person chose for the drawing.
    fn end_simulation(&mut self) {
        let was = std::mem::take(&mut self.ui.simulation);
        self.ui.simulation = SimulationState {
            scenario: was.scenario,
            level: was.level,
            portion: was.portion,
            pace: was.pace,
            export: was.export,
            numbers: was.numbers,
            ..SimulationState::default()
        };
    }

    /// Ends a view whose page is gone, as an undo can take one, and a view that Presentation Mode covers.
    pub(super) fn end_view_without_its_page(&mut self) {
        let page = self.ui.simulation.page;
        let is_there = self.session.document().zip(page).is_some_and(|(doc, page)| doc.page(page).is_some());
        if !is_there || self.presenting() {
            self.close_simulation();
        }
    }

    /// Whether the view can be turned on or off: a drawing is open, and no master is edited in its place.
    pub(super) fn simulation_view_verdict(&self) -> std::result::Result<(), String> {
        if self.session.document().is_none() {
            return Err("no document open".to_owned());
        }
        if self.session.master_windows().any(|window| window.in_front) {
            // i18n: Why the simulation of a process cannot be opened now: a master is edited in the window.
            return Err(tl!("A master is open. Close its window to run a process.").to_owned());
        }
        Ok(())
    }
}
