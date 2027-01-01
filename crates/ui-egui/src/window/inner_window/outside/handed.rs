//! The keys pressed in a window outside the program's that are for the program's window, on their way to its next frame.

use egui::{Event, Id, Modifiers};

use crate::window::inner_window::Window;

/// The keys pressed in a window outside the program's that are for the program's window, on their way to its next frame.
#[derive(Debug, Default)]
pub(crate) struct Handed {
    events: Vec<Event>,
    from: Option<KeysFrom>,
    /// The keys held with the last ones (Ctrl, Shift, Alt) are still down for the program's window, and go up before anything else.
    lift: bool,
}

/// Where the keys of a frame come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct KeysFrom {
    /// The window they were pressed in.
    pub window: Window,
    /// A text box has the keyboard there.
    pub in_box: bool,
    /// What has the keyboard there.
    pub focused: Option<Id>,
    /// They are the control channel's: what they do is a request's, and is kept to the folders granted to it.
    pub by_request: bool,
}

impl Handed {
    /// Puts `events` on their way. Keys pressed in two windows between two frames go in the order they come.
    pub fn hand(&mut self, events: Vec<Event>, from: KeysFrom) {
        self.events.extend(events);
        self.from = Some(from);
    }

    /// Whether anything waits for the program's next frame.
    pub fn is_waiting(&self) -> bool {
        self.lift || !self.events.is_empty()
    }

    /// Adds what waits to `events`, the input of the program's window. → where the keys come from, when there are any.
    ///
    /// The program's window learns of the keys held from an event of their own, and the system tells it of none while another window has the keyboard.
    pub fn take(&mut self, events: &mut Vec<Event>) -> Option<KeysFrom> {
        if std::mem::take(&mut self.lift) {
            events.insert(0, Event::ModifiersChanged(Modifiers::NONE));
        }
        let handed = std::mem::take(&mut self.events);
        let held = handed.iter().rev().find_map(|event| if let Event::Key { modifiers, .. } = event { Some(*modifiers) } else { None });
        if let Some(held) = held.filter(|held| !held.is_none()) {
            events.push(Event::ModifiersChanged(held));
            self.lift = true;
        }
        events.extend(handed);
        self.from.take()
    }
}
