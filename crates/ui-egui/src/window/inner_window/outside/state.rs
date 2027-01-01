//! What the program keeps between frames of the windows that stand outside its own.

use egui::{CursorIcon, Id, Pos2};

use super::ground::Ground;
use super::hand::Hand;
use super::handed::{Handed, KeysFrom};
use super::screens::Screens;
use crate::edit::drawing::tiles::TileStep;
use crate::stencils::MasterInfo;
use crate::window::inner_window::Window;

/// What the program keeps between frames of the windows that stand outside its own. Where each stands is in `Floats`.
#[derive(Debug, Default)]
pub(crate) struct OutsideState {
    /// The program's window as the last frame found it.
    pub(super) ground: Ground,
    /// A dialog was open when a window outside was to be drawn in this frame.
    pub(super) under_dialog: bool,
    /// The screens as they were read last.
    pub(super) screens: Screens,
    /// A screen came or went since the frame before.
    pub(super) screens_changed: bool,
    /// The window outside that is drawn now, or whose keys are read; `None` for the program's window.
    pub(super) here: Option<Window>,
    /// The window whose title was dragged and that the system moves, with the corner it had: the move is over at the first word of the pointer after the corner has changed.
    pub(super) moving: Option<(Window, Pos2)>,
    /// What this frame did to the drag of a tile in a Shapes window outside, for the program's window to do (`edit/drawing/tiles/step.rs`).
    pub(crate) tile_step: Option<(TileStep, MasterInfo)>,
    /// The pointer of this frame while it holds something from a window outside.
    pub(super) hand: Option<Hand>,
    /// The cursor that a drag from a window outside asked for: that window shows it.
    pub(super) cursor: Option<(Window, CursorIcon)>,
    /// The window that a person sized last by an edge: the height that the system gives it is theirs, and not that of its rows.
    pub(super) sizing: Option<Window>,
    /// The keys on their way to the program's window.
    pub(super) handed: Handed,
    /// Where the keys of this frame of the program's window come from, when a window outside handed them on.
    pub(super) keys_from: Option<KeysFrom>,
    /// The control in a window outside that takes the keyboard when it is drawn next.
    pub(super) wants_keyboard: Option<(Window, Id)>,
    /// The window outside that the control channel's queued input is for; `None` for the program's window.
    pub(super) input_to: Option<Window>,
    /// The windows that let go of the keyboard and close their menus, because another was pressed: `None` is the program's window.
    pub(super) lets_go: Vec<Option<Window>>,
}

impl OutsideState {
    /// Whether a pane must float inside when it reopens.
    pub(crate) fn keeps_panes_inside(&self) -> bool {
        self.ground.keeps_panes_inside()
    }

    /// The window outside that is drawn now; `None` for the program's window.
    pub(crate) fn here(&self) -> Option<Window> {
        self.here
    }

    /// The window outside that the control channel's input went to last.
    pub(crate) fn input_window(&self) -> Option<Window> {
        self.input_to
    }

    /// Whether a text box in a window outside had the keyboard when the keys of this frame were pressed: only the shortcuts that work beside a box run.
    pub(crate) fn keys_from_a_box(&self) -> bool {
        self.keys_from.is_some_and(|from| from.in_box)
    }

    /// Whether a control in a window outside had the keyboard when the keys of this frame were pressed: they are none of the drawing's.
    pub(crate) fn keys_from_a_control(&self) -> bool {
        self.keys_from.is_some_and(|from| from.focused.is_some())
    }

    /// The window outside in which the keys of this frame were pressed.
    pub(crate) fn keys_window(&self) -> Option<Window> {
        self.keys_from.map(|from| from.window)
    }
}
