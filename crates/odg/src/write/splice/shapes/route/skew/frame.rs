//! The frame the rule for LibreOffice's own route is told in: the page turned until the connector leaves its start to the right, and mirrored when its end's way
//! out is then down.

use super::bounds::Bounds;
use super::{Place, Way};

/// How the page is turned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Frame {
    /// The quarter turns, clockwise.
    quarters: u8,
    /// Whether top and bottom change places after the turn.
    mirrored: bool,
}

impl Frame {
    /// The frame for a connector that leaves its one glued end by `start`.
    pub(super) fn leaving(start: Way) -> Frame {
        let quarters = match start {
            Way::Up => 1,
            Way::Right => 0,
            Way::Down => 3,
            Way::Left => 2,
        };
        Frame { quarters, mirrored: false }
    }

    /// The frame for a connector that leaves its start by `start` and its end by `end`, and the way out of the end in it.
    pub(super) fn of(start: Way, end: Way) -> (Frame, Way) {
        let frame = Frame::leaving(start);
        match frame.enter(step(end)) {
            (x, _) if x > 0.5 => (frame, Way::Right),
            (x, _) if x < -0.5 => (frame, Way::Left),
            (_, y) => (Frame { mirrored: y > 0.0, ..frame }, Way::Up),
        }
    }

    /// A place of the page in the frame.
    pub(super) fn enter(self, at: Place) -> Place {
        let (x, y) = turned(at, self.quarters);
        (x, if self.mirrored { -y } else { y })
    }

    /// A place of the frame on the page.
    pub(super) fn leave(self, (x, y): Place) -> Place {
        turned((x, if self.mirrored { -y } else { y }), (4 - self.quarters) % 4)
    }

    pub(super) fn enter_box(self, on_page: Bounds) -> Bounds {
        Bounds::round(self.enter((on_page.left, on_page.top)), self.enter((on_page.right, on_page.bottom)))
    }

    /// Whether what leads right in the frame is upright on the page.
    pub(super) fn is_across(self) -> bool {
        self.quarters % 2 == 1
    }

    /// Whether a line that leaves right in the frame leaves up or left on the page.
    pub(super) fn leaves_back(self) -> bool {
        let (x, y) = self.leave((1.0, 0.0));
        x + y < 0.0
    }

    /// Whether what is lower in the frame is lower on the page, or farther right.
    pub(super) fn down_is_onward(self) -> bool {
        let (x, y) = self.leave((0.0, 1.0));
        x + y > 0.0
    }
}

/// `at` turned by `quarters` quarter turns, clockwise on a page whose y runs down.
fn turned((x, y): Place, quarters: u8) -> Place {
    match quarters {
        1 => (-y, x),
        2 => (-x, -y),
        3 => (y, -x),
        _ => (x, y),
    }
}

/// One step by `way`.
fn step(way: Way) -> Place {
    match way {
        Way::Up => (0.0, -1.0),
        Way::Right => (1.0, 0.0),
        Way::Down => (0.0, 1.0),
        Way::Left => (-1.0, 0.0),
    }
}
