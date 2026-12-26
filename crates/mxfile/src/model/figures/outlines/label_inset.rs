//! The part of a shape's box that draw.io lays its label out in (S-R42 of).

use super::figures::{callout, cube, folder, held, lifeline, uml_frame};
use super::{Ctx, Family, Inset};
use crate::model::figures::lengths::Len;
use crate::style::Key;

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
            Inset { left: held(style, Key::Size, cube::SIZE, w), top: held(style, Key::Size, cube::SIZE, h), right: none.clone(), bottom: none }
        }
        Family::Folder if style.flag(Key::BoundedLbl) => {
            let base = held(style, Key::TabHeight, LABEL_TAB, h);
            if style.flag(Key::LabelInHeader) {
                let rest = w.minus(&held(style, Key::TabWidth, LABEL_TAB, w));
                let corner = if style.flag(Key::Rounded) { folder::corner(style, (w, h), &base) } else { none.clone() };
                let (left, right) = if style.text(Key::TabPosition) == Some("left") { (corner, rest) } else { (rest, corner) };
                Inset { left, top: none, right, bottom: h.minus(&base) }
            } else {
                Inset { left: none.clone(), top: base, right: none.clone(), bottom: none }
            }
        }
        Family::UmlFrame => Inset {
            left: none.clone(),
            top: none,
            right: w.minus(&held(style, Key::Width, uml_frame::TAB.0, w)),
            bottom: h.minus(&held(style, Key::Height, uml_frame::TAB.1, h)),
        },
        Family::Callout => Inset { left: none.clone(), top: none.clone(), right: none, bottom: held(style, Key::Size, callout::TAIL.0, h) },
        Family::Lifeline => Inset { left: none.clone(), top: none.clone(), right: none, bottom: h.minus(&lifeline::head(style, h)) },
        _ => return None,
    };
    Some(inset.oriented(cx.direction, flip))
}
