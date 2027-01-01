//! The pointer while it holds something that was taken hold of in a window outside the program's.

use egui::{Context, Pos2, Rect};

use super::desk::Desk;
use crate::window::inner_window::Window;

/// The pointer while it holds something that was taken hold of in a window outside the program's. The system gives it to that window alone, wherever it goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Hand {
    /// The window outside it pressed in.
    pub window: Window,
    /// Where it is, in points of that window.
    pub own: Pos2,
    /// Whether it is over that window.
    pub over_own: bool,
    /// Where it is in points of the program's window; `None` over the window it pressed in, and where the system tells no places.
    pub at: Option<Pos2>,
    /// Where it pressed, in points of the program's window.
    pub began: Option<Pos2>,
    /// The button is down. It is not in the frame in which it comes up.
    pub down: bool,
    pub alt: bool,
}

impl Hand {
    /// The pointer of the window outside `window`, whose pass runs, while its button is down and in the frame in which it comes up. `home` is where the program's window lies.
    pub fn of(ctx: &Context, window: Window, home: Option<Desk>) -> Option<Hand> {
        let (own, began, down, released, alt) = ctx.input(|i| {
            let pointer = &i.pointer;
            (
                pointer.latest_pos().or(pointer.interact_pos()),
                pointer.press_origin(),
                pointer.primary_down(),
                pointer.primary_released(),
                i.modifiers.alt,
            )
        });
        let own = own.filter(|_| down || released)?;
        let over_own = Rect::from_min_size(Pos2::ZERO, ctx.content_rect().size()).contains(own);
        let to_program = |at: Pos2| Desk::of(ctx).zip(home).map(|(desk, home)| home.to_window(desk.to_desk(at)));
        let at = to_program(own).filter(|_| !over_own);
        Some(Hand { window, own, over_own, at, began: began.and_then(to_program), down, alt })
    }
}
