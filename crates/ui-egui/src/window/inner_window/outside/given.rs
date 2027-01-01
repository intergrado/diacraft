//! The control channel's input for a window outside the program's.

use egui::plugin::Plugin;
use egui::{Context, Event, RawInput, ViewportId};

/// The control channel's input for a window outside the program's. The program is asked for the input of its own window alone, so this stands in egui as a plugin, which sees the input of
/// every window as its pass begins.
#[derive(Default)]
pub(crate) struct GivenInput(Option<(ViewportId, Vec<Event>)>);

impl GivenInput {
    /// Has the next pass of `window` begin with `events`.
    pub fn give(&mut self, window: ViewportId, events: Vec<Event>) {
        self.0 = Some((window, events));
    }

    /// Forgets events whose window did not come: they are not for a window opened later.
    pub fn forget(&mut self) {
        self.0 = None;
    }
}

impl Plugin for GivenInput {
    fn debug_name(&self) -> &'static str {
        "input given to a pane outside"
    }

    fn input_hook(&mut self, _ctx: &Context, input: &mut RawInput) {
        if let Some((_, events)) = self.0.take_if(|(window, _)| *window == input.viewport_id) {
            input.events.extend(events);
        }
    }
}
