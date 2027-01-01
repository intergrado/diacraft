//! The pointer of a drag that crosses from a window outside to the program's: where it is there, whether its button is down, and the cursor it shows.

use egui::{Context, CursorIcon, Pos2};

use super::hand::Hand;
use crate::app::DiacraftApp;
use crate::window::inner_window::Window;

impl DiacraftApp {
    /// Where the pointer is, in points of the program's window: that of a drag that began in a window outside, else the program's own.
    pub(crate) fn pointer_at(&self, ctx: &Context) -> Option<Pos2> {
        match self.ui.panes.outside.hand {
            Some(hand) => hand.at,
            None => ctx.input(|i| i.pointer.latest_pos()),
        }
    }

    /// Where the pointer pressed, in points of the program's window.
    pub(crate) fn pointer_began(&self, ctx: &Context) -> Option<Pos2> {
        match self.ui.panes.outside.hand {
            Some(hand) => hand.began,
            None => ctx.input(|i| i.pointer.press_origin()),
        }
    }

    /// Whether the pointer's button is down.
    pub(crate) fn pointer_is_down(&self, ctx: &Context) -> bool {
        self.ui.panes.outside.hand.map_or_else(|| ctx.input(|i| i.pointer.primary_down()), |hand| hand.down)
    }

    /// Whether Alt is held with the pointer.
    pub(crate) fn pointer_has_alt(&self, ctx: &Context) -> bool {
        self.ui.panes.outside.hand.map_or_else(|| ctx.input(|i| i.modifiers.alt), |hand| hand.alt)
    }

    /// The pointer of a drag that began in a window outside.
    pub(crate) fn hand_from_outside(&self) -> Option<Hand> {
        self.ui.panes.outside.hand
    }

    /// Shows `icon` at the pointer of a drag: the window the drag began in has the pointer, and shows it in its next pass.
    pub(crate) fn show_drag_cursor(&mut self, ctx: &Context, icon: CursorIcon) {
        match self.ui.panes.outside.hand {
            Some(hand) => self.ui.panes.outside.cursor = Some((hand.window, icon)),
            None => ctx.set_cursor_icon(icon),
        }
    }

    /// The end of the pass of the window outside `window`: notes the pointer that holds something in it, and shows the cursor the drag asked for.
    pub(super) fn note_the_hand(&mut self, ctx: &Context, window: Window) {
        let hand = Hand::of(ctx, window, self.ui.panes.outside.ground.desk);
        let outside = &mut self.ui.panes.outside;
        if hand.is_some() {
            outside.hand = hand;
        }
        if let Some((_, icon)) = outside.cursor.take_if(|(shown, _)| *shown == window)
            && hand.is_some()
        {
            ctx.set_cursor_icon(icon);
        }
    }
}
