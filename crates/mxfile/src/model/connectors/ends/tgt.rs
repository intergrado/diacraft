//! A shape an end names: what its outline and its rows are measured with.

use crate::model::connectors::perimeter::{self, Outline, Rim, Xf};
use crate::model::connectors::points::Posed;
use crate::model::figures::outlines::Family;
use crate::read::cells::Cell;
use crate::read::geom::{Pt, Rect, clamp_px};
use crate::style::{Key, Style};

/// A shape an end names: what its outline and its rows are measured with.
pub(super) struct Tgt<'a> {
    pub(super) index: usize,
    pub(super) id: u32,
    pub(super) cell: &'a Cell,
    pub(super) style: &'a Style,
    pub(super) family: Family,
    pub(super) group: bool,
    pub(super) xf: Xf,
    /// How its fixed points stand in its frame.
    pub(super) posed: Posed,
    /// The cell's box on the page before its rotation, as draw.io's routers have it.
    pub(super) rect: Rect,
}

impl<'a> Tgt<'a> {
    /// Whether the outline is `centerPerimeter`, which has no line at all: every end at the shape is a point at its middle, a fixed one with its perimeter off too (S-R63 point 1).
    pub(super) fn is_centre(&self) -> bool {
        self.style.text(Key::Perimeter) == Some("centerPerimeter")
    }

    /// The place draw.io takes for the centre of the shape at a right-angle end (S-R58): the centre of its box, moved along the page by `routingCenterX` and `routingCenterY`
    /// of the box's width and height before its rotation.
    pub(super) fn routing_centre(&self) -> Pt {
        let (at, share) = (self.rect.centre(), |key| self.style.num(key).unwrap_or(0.0));
        Pt { x: clamp_px(at.x + share(Key::RoutingCenterX) * self.rect.width), y: clamp_px(at.y + share(Key::RoutingCenterY) * self.rect.height) }
    }

    /// Where the box grown by the shape's own `perimeterSpacing` starts and how long it is, along each axis of the shape's own box: draw.io takes the shares of a fixed
    /// end of that box (S-R63 point 4).
    pub(super) fn grown_box(&self) -> ((f64, f64), (f64, f64)) {
        let grow = clamp_px(self.style.num(Key::PerimeterSpacing).unwrap_or(0.0));
        let along = |length: f64| {
            let grown = (length + 2.0 * grow).max(0.0);
            ((length - grown) * 0.5, grown)
        };
        (along(self.xf.w), along(self.xf.h))
    }

    /// The outline an end meets, in the box of the shape grown by its own `perimeterSpacing` and `extra` px more (S-R63 point 4); a stem is not grown. `in_line` for a
    /// connector that routes so, on a shape whose turn leaves level and upright lines level and upright.
    pub(super) fn rim(&self, extra: f64, in_line: bool) -> Rim {
        let turn = self.xf.rotation.rem_euclid(90.0);
        let in_line = in_line && !(1.0e-9..=90.0 - 1.0e-9).contains(&turn);
        // A file can name any number: the spacing is held within the pixels, so that the box stays a number.
        let grow = clamp_px(clamp_px(self.style.num(Key::PerimeterSpacing).unwrap_or(0.0)) + extra);
        let (w, h) = ((self.xf.w + 2.0 * grow).max(0.0), (self.xf.h + 2.0 * grow).max(0.0));
        let outline = perimeter::outline(self.family, self.style, w, h, self.style.group_flip(self.group));
        match outline {
            Outline::Stem { .. } => Rim::new(self.outline(), (self.xf.w, self.xf.h), (0.0, 0.0), in_line),
            // A box that a negative spacing has shrunk to nothing has grown by less than the spacing says, on each side by its own half.
            _ => Rim::new(outline, (w, h), ((w - self.xf.w) * 0.5, (h - self.xf.h) * 0.5), in_line),
        }
    }

    /// Whether an end of the shape is glued to a point of its stem: `end`, a place of the page, lies on the stem of a lifeline.
    pub(super) fn is_on_stem(&self, end: Pt) -> bool {
        self.family == Family::Lifeline && self.outline().stem_holds(self.xf.to_local(end))
    }

    /// The outline of the shape in its own box. A group's outline is built mirrored, a shape's mirror is in [`Xf`].
    pub(super) fn outline(&self) -> Outline {
        perimeter::outline(self.family, self.style, self.xf.w, self.xf.h, self.style.group_flip(self.group))
    }
}
