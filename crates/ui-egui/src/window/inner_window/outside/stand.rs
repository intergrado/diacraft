//! Where a window stands on the desktop once it has left the program's window.

use egui::{Pos2, Rect, Vec2};

/// How near the place that the system reports is to the corner it was told, to be that corner, in units of the desktop.
const SAME_PLACE: f32 = 2.0;

/// How far from the first such place a report is a move, in units of the desktop.
const MOVED: f32 = 0.5;

/// Where a window stands on the desktop once it has left the program's window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stand {
    /// The top left corner, in the desktop's unit (`desk.rs`); `None` where the desktop alone places its windows and tells nobody where.
    pub corner: Option<Pos2>,
    /// The size, in points of the window.
    pub size: Vec2,
    /// How many units of the desktop a point of the window is.
    pub unit: f32,
    /// The size the system was asked for last: the same again asks it for nothing, so a window that a person sizes stays as they leave it.
    pub asked: Vec2,
    /// Whether the system knows the corner: not when the window opens, nor when a command named another place.
    pub told: bool,
    /// The corner that the system was told, and the place it reported for it.
    pub told_corner: Option<Pos2>,
    pub taken: Option<Pos2>,
    /// The pass of the program's window in which the window was shown last. One that was not shown in the pass before was closed by the system, and opens anew.
    pub shown: u64,
}

impl Stand {
    /// A window to be opened at `corner`, `size` points large.
    pub fn new(corner: Option<Pos2>, size: Vec2, unit: f32) -> Stand {
        Stand { corner, size, unit, asked: size, told: false, told_corner: None, taken: None, shown: 0 }
    }

    /// The same place, for a window the system closed in between and opens anew.
    pub fn again(self) -> Stand {
        Stand::new(self.corner, self.size, self.unit)
    }

    /// The stand of a window that is shown in the pass `pass` of the program's window: opened anew when the pass before did not show it (the File view was open, say).
    pub fn shown_in(self, pass: u64) -> Stand {
        let missed = self.told && self.shown.saturating_add(1) < pass;
        Stand { shown: pass, ..if missed { self.again() } else { self } }
    }

    /// The same stand once the system has been told its corner.
    pub fn now_told(self) -> Stand {
        Stand { told: true, told_corner: self.corner, taken: None, ..self }
    }

    /// Takes the place `reported` that the system says the window has. A system that puts a window a dot or two beside the corner it was told has done as it was told: the stand keeps that
    /// corner, so that the window does not wander from one start to the next. From then on a report beside that place is a move. `None` is a system that tells nobody.
    pub fn follow(&mut self, reported: Option<Pos2>) {
        self.corner = match (reported, self.told_corner, self.taken) {
            (Some(at), Some(told), None) if told.distance(at) <= SAME_PLACE => {
                self.taken = Some(at);
                Some(told)
            }
            (Some(at), Some(told), Some(taken)) if taken.distance(at) <= MOVED => Some(told),
            _ => reported,
        };
    }

    /// The rectangle on the desktop, where the place is known.
    pub fn rect(self) -> Option<Rect> {
        self.corner.map(|corner| Rect::from_min_size(corner, self.size * self.unit))
    }
}
