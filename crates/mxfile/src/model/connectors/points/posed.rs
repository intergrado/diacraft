//! How the fixed points of one shape stand in its own frame (S-R30).
//!
//! * **draw.io turns a point** by the shape's `direction`, as it turns the drawing, unless the shape has `anchorPointDirection=0`. The frame of an annotation is turned already.
//! * **draw.io mirrors a point** by a flip of the shape when the point's perimeter is off or the shape has `legacyAnchorPoints=0`, and leaves it where it is in any other case. A
//!   shape with a flip cell mirrors every row it has, so a point that draw.io leaves is mirrored here first. A group has no flip cell: one that draw.io mirrors is mirrored here.

use super::Cp;
use crate::model::passes::shapes::Turned;
use crate::style::{Direction, Key, Style};

/// How the fixed points of one shape stand in its own frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::model) struct Posed {
    /// The turn of the points in the frame.
    direction: Direction,
    /// The flips of the style, from left to right and from top to bottom of the frame.
    flip: (bool, bool),
    /// Whether the frame holds the flips.
    in_frame: bool,
    /// Whether a flip mirrors a point whose perimeter is on too.
    mirrors_all: bool,
}

impl Posed {
    /// The points of a shape whose own cell has the style `own`; `group` says that it is a group.
    pub(in crate::model) fn of(own: &Style, group: bool) -> Posed {
        let flip = own.flips();
        let mirrors_all = !own.flag(Key::LegacyAnchorPoints);
        match Turned::of(own, group) {
            Some(turned) => Posed { direction: Direction::East, flip: turned.flips(flip), in_frame: true, mirrors_all },
            None => {
                let direction = if own.flag(Key::AnchorPointDirection) { own.direction() } else { Direction::East };
                Posed { direction, flip, in_frame: !group, mirrors_all }
            }
        }
    }

    /// The point `given` by the style, in the shape's own frame.
    pub(in crate::model) fn place(self, given: Cp) -> Cp {
        let turned = given.turned(self.direction);
        let mirrored = self.mirrors_all || !given.perimeter;
        if mirrored == self.in_frame { turned } else { turned.mirrored(self.flip) }
    }
}
