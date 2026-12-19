//! The part of a shape's box that draw.io lays its label out in.

use super::figures::{CALLOUT_TAIL, CUBE_SIZE, FRAME_TAB, folder_corner, held, lifeline_head};
use super::{Ctx, Family};
use crate::model::lengths::Len;
use crate::style::{Direction, Key};

/// How far in from each side of a shape's box its label is laid out, as lengths.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::model) struct Inset {
    pub(in crate::model) left: Len,
    pub(in crate::model) top: Len,
    pub(in crate::model) right: Len,
    pub(in crate::model) bottom: Len,
}

impl Inset {
    /// The sides turned by `direction` and mirrored by `flip`, as a [`Spot`](super::Spot) is: the lengths already name the sides of the box ([`Ctx::sides`]).
    fn oriented(self, direction: Direction, flip: (bool, bool)) -> Inset {
        let Inset { left, top, right, bottom } = self;
        let (left, top, right, bottom) = match direction {
            Direction::East => (left, top, right, bottom),
            Direction::South => (bottom, left, top, right),
            Direction::West => (right, bottom, left, top),
            Direction::North => (top, right, bottom, left),
        };
        let (left, right) = if flip.0 { (right, left) } else { (left, right) };
        let (top, bottom) = if flip.1 { (bottom, top) } else { (top, bottom) };
        Inset { left, top, right, bottom }
    }

    /// The width and the height of what is left of the box, at least nothing.
    pub(in crate::model) fn size(&self) -> (Len, Len) {
        let left = |side: &Len, a: &Len, b: &Len| side.minus(a).minus(b).max(&Len::ZERO);
        (left(&Len::WIDTH, &self.left, &self.right), left(&Len::HEIGHT, &self.top, &self.bottom))
    }

    /// The middle of it in the model's own frame, `y` up from the bottom of the box.
    pub(in crate::model) fn middle(&self) -> (Len, Len) {
        let half = |side: &Len, from: &Len, to: &Len| side.plus(from).minus(to).times(0.5);
        (half(&Len::WIDTH, &self.left, &self.right), half(&Len::HEIGHT, &self.bottom, &self.top))
    }

    /// The left, the top, the right and the bottom in a box of `w` by `h` inches.
    pub(in crate::model) fn values(&self, w: f64, h: f64) -> [f64; 4] {
        [&self.left, &self.top, &self.right, &self.bottom].map(|side| side.value(w, h))
    }
}

/// What `tabWidth` and `tabHeight` count for in the place of a `folder`'s label when the style says nothing, in px: not what the tab is drawn with then.
const LABEL_TAB: f64 = 15.0;

/// Where draw.io lays out the label of a shape of `family`, turned and mirrored as [`paths`](super::paths) turns the outline; `None` for the whole box. With `boundedLbl=1` the label of a `cube` is
/// on its front, and that of a `folder` in its body, or in its tab with `labelInHeader=1`. That of a `umlFrame` is always in its tab, that of a `callout`
/// in its body, and that of a `umlLifeline` in its head.
///
/// Adapted from draw.io's `getLabelMargins` of `CubeShape`, `FolderShape`, `UmlFrame` and `CalloutShape` and `getLabelBounds` of `UmlLifeline`
/// (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd): the same margins, as lengths in the box, not rounded to a whole px.
/// A folder or a frame turned a quarter has its label in its turned tab, where draw.io measures the tab along the other side of the box; a lifeline turned or mirrored has it in its
/// head, where draw.io leaves it at the top of the box. See `NOTICE` and `docs/provenance.md`.
pub(in crate::model) fn label_inset(family: Family, cx: &Ctx<'_>, flip: (bool, bool)) -> Option<Inset> {
    let style = cx.style;
    let (w, h) = &cx.sides();
    let none = Len::ZERO;
    let inset = match family {
        Family::Cube if style.flag(Key::BoundedLbl) => {
            Inset { left: held(style, Key::Size, CUBE_SIZE, w), top: held(style, Key::Size, CUBE_SIZE, h), right: none.clone(), bottom: none }
        }
        Family::Folder if style.flag(Key::BoundedLbl) => {
            let base = held(style, Key::TabHeight, LABEL_TAB, h);
            if style.flag(Key::LabelInHeader) {
                let rest = w.minus(&held(style, Key::TabWidth, LABEL_TAB, w));
                let corner = if style.flag(Key::Rounded) { folder_corner(style, (w, h), &base) } else { none.clone() };
                let (left, right) = if style.text(Key::TabPosition) == Some("left") { (corner, rest) } else { (rest, corner) };
                Inset { left, top: none, right, bottom: h.minus(&base) }
            } else {
                Inset { left: none.clone(), top: base, right: none.clone(), bottom: none }
            }
        }
        Family::UmlFrame => Inset {
            left: none.clone(),
            top: none,
            right: w.minus(&held(style, Key::Width, FRAME_TAB.0, w)),
            bottom: h.minus(&held(style, Key::Height, FRAME_TAB.1, h)),
        },
        Family::Callout => Inset { left: none.clone(), top: none.clone(), right: none, bottom: held(style, Key::Size, CALLOUT_TAIL.0, h) },
        Family::Lifeline => Inset { left: none.clone(), top: none.clone(), right: none, bottom: h.minus(&lifeline_head(style, h)) },
        _ => return None,
    };
    Some(inset.oriented(cx.direction, flip))
}
