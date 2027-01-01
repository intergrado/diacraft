//! The part of a shape's box that draw.io lays its label out in (S-R42 of).

use super::figures::{boxes, callout, cube, folder, held, lifeline, uml_frame};
use super::{Ctx, Family, Inset, own, size_share};
use crate::model::figures::lengths::Len;
use crate::style::{Key, Style};

/// What `tabWidth` and `tabHeight` count for in the place of a `folder`'s label when the style says nothing, in px: not what the tab is drawn with then.
const LABEL_TAB: f64 = 15.0;

/// The depth of a `cylinder3`'s lid when the style says no `size`, in px.
const LID: f64 = 15.0;

/// What the `size` of a `cylinder` counts for in the place of its label when the style says nothing, a share of the height, and the most px that it keeps free.
const OLD_LID: f64 = 0.15;
const OLD_LID_MOST: f64 = 40.0;

/// The label of a cylinder with `boundedLbl=1` is under its lid: of a `cylinder3` it keeps two depths of the lid, `size` px, free at the top and three tenths of one at the foot; of the older
/// `cylinder` it keeps twice `size` of the height at the top, at most 40 px, and nothing at the foot. Neither keeps more than the box is high.
fn under_the_lid(style: &Style, h: &Len) -> Inset {
    if style.text(Key::Shape) == Some("cylinder") {
        let share = style.num(Key::Size).unwrap_or(OLD_LID).clamp(0.0, 1.0);
        let top = Len::px(OLD_LID_MOST).min(&(h * (2.0 * share))).min(h);
        return Inset { left: Len::ZERO, top, right: Len::ZERO, bottom: Len::ZERO };
    }
    let depth = held(style, Key::Size, LID, h);
    Inset { left: Len::ZERO, top: (&depth * 2.0).min(h), right: Len::ZERO, bottom: &depth * 0.3 }
}

/// Where draw.io lays out the label of a shape of `family`, turned and mirrored as [`paths`](super::paths) turns the outline; `None` for the whole box. With `boundedLbl=1` the label of a `cube` is
/// on its front, that of a `folder` in its body, or in its tab with `labelInHeader=1`, that of a cylinder under its lid and that of a `document` above its wave. That of a `umlFrame` is always
/// in its tab, that of a `callout` in its body, that of a `umlLifeline` in its head, and that of a `process` between its bars.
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
        Family::Cylinder | Family::OldCylinder if style.flag(Key::BoundedLbl) => under_the_lid(style, h),
        Family::Document if style.flag(Key::BoundedLbl) => {
            let wave = size_share(style, 0.3, 30.0, cx.frame().1, 1.0);
            Inset { left: none.clone(), top: none.clone(), right: none, bottom: h * wave }
        }
        Family::Process => boxes::process2_label(cx)?,
        Family::UmlFrame => Inset {
            left: none.clone(),
            top: none,
            right: w.minus(&held(style, Key::Width, uml_frame::TAB.0, w)),
            bottom: h.minus(&held(style, Key::Height, uml_frame::TAB.1, h)),
        },
        Family::Callout => Inset { left: none.clone(), top: none.clone(), right: none, bottom: held(style, Key::Size, callout::TAIL.0, h) },
        Family::Lifeline => Inset { left: none.clone(), top: none.clone(), right: none, bottom: h.minus(&lifeline::head(style, h)) },
        Family::Own(at) => (own::at(at)?.label)(cx)?,
        _ => return None,
    };
    Some(inset.oriented(cx.direction, flip))
}
