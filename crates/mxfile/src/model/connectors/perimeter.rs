//! The perimeter of a shape (S-R63): the outline that its style's `perimeter` names, and the frame a shape's own
//! places are carried to the page through.
//!
//! **The word of `perimeter` alone names the outline**, as in draw.io: never the word of `shape=`. A name draw.io does not know, `none` and no key give no line, and an end there is
//! at the middle of the shape. It is measured in the shape's own box, in px from its top-left corner with y down, as the box is built, and carried to the page by [`Xf`]: mirrored
//! within the box (a flip of the shape's own, the outline of a group being mirrored when it is built) and then turned about the box's centre, as draw.io draws it (S-R20). An end is
//! worked out in the box and carried out, so a turned or mirrored shape needs no special case. [`meet`] says where on an outline an end lies, on the line to the middle or level and
//! upright, and [`Rim`] does so in the box grown by the perimeter spacings.
//!
//! The ends on the outlines are adapted from draw.io's perimeter functions (`src/main/webapp/mxgraph/src/view/mxPerimeter.js` and `src/main/webapp/js/grapheditor/Shapes.js`,
//! commit `2b09b3e228467cb4b74c2318ad364d5542ec76fb`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd and draw.io AG): see `NOTICE` and `docs/provenance.md`.

mod backbone;
mod callout;
mod corners;
mod ellipse;
mod flatten;
mod loop_end;
mod meet;
mod nearest;
mod outline;
mod polygon_point;
mod rectangle;
mod rhombus;
mod rim;
mod triangle;
mod xf;

pub(in crate::model) use loop_end::loop_end;
use meet::{crossing, meet, on_line};
pub(in crate::model) use outline::Outline;
pub(in crate::model) use rim::Rim;
pub(in crate::model) use xf::Xf;

use crate::model::figures::outlines::{Ctx, Family, Seg, Spot, label_inset, paths};
use crate::read::geom::{PX_PER_IN, Pt};
use crate::style::{Direction, Key, Style};
use backbone::backbone;
use callout::tail_outline;
use corners::{hexagon, old_hexagon, parallelogram, step, trapezoid};
use flatten::polygon;

/// The head of a `lifeline` with no `size`, in px.
const HEAD: f64 = 40.0;

/// The outline of a shape of `family` with `style` in a box of `w` by `h` px; `flip` mirrors it (a group's outline is built mirrored, a shape's mirror is its cell's).
pub(in crate::model) fn outline(family: Family, style: &Style, w: f64, h: f64, flip: (bool, bool)) -> Outline {
    let poly = |corners: Vec<Pt>| Outline::Poly(mirrored(corners, w, h, flip));
    match style.text(Key::Perimeter).unwrap_or_default() {
        // The convex outline of all a shape paints and the painted figure of a person are not built: the box.
        "rectanglePerimeter" | "outlinePerimeter" | "mermaidPersonPerimeter" => Outline::Rect,
        "orthogonalPerimeter" => Outline::Bar,
        "ellipsePerimeter" => Outline::Ellipse { rx: w * 0.5, ry: h * 0.5 },
        "rhombusPerimeter" => Outline::Rhombus,
        "trianglePerimeter" => Outline::Triangle(mirrored_direction(style.direction(), flip)),
        "hexagonPerimeter" => poly(old_hexagon(style, w, h)),
        "hexagonPerimeter2" => poly(hexagon(style, w, h)),
        "parallelogramPerimeter" => poly(parallelogram(style, w, h)),
        "trapezoidPerimeter" => poly(trapezoid(style, w, h)),
        "stepPerimeter" => poly(step(style, w, h)),
        "cloudPerimeter" => cloud(family, style, w, h, flip),
        "calloutPerimeter" => callout(family, style, w, h, flip),
        "lifelinePerimeter" => stem(family, style, w, h, flip),
        "backbonePerimeter" => backbone(style),
        _ => Outline::Middle,
    }
}

/// The corners of an outline mirrored within its box.
fn mirrored(corners: Vec<Pt>, w: f64, h: f64, flip: (bool, bool)) -> Vec<Pt> {
    if flip == (false, false) {
        return corners;
    }
    corners.into_iter().map(|p| Pt { x: if flip.0 { w - p.x } else { p.x }, y: if flip.1 { h - p.y } else { p.y } }).collect()
}

/// The side a direction names after the flips.
fn mirrored_direction(direction: Direction, flip: (bool, bool)) -> Direction {
    match direction {
        Direction::East if flip.0 => Direction::West,
        Direction::West if flip.0 => Direction::East,
        Direction::North if flip.1 => Direction::South,
        Direction::South if flip.1 => Direction::North,
        other => other,
    }
}

/// The painted cloud of a shape that is one, and the ellipse of its box for any other shape with `cloudPerimeter`.
fn cloud(family: Family, style: &Style, w: f64, h: f64, flip: (bool, bool)) -> Outline {
    let painted = (family == Family::Cloud).then(|| first_path(family, style, w, h, flip));
    match painted {
        Some(Outline::Poly(corners)) => Outline::Cloud(corners),
        _ => Outline::Ellipse { rx: w * 0.5, ry: h * 0.5 },
    }
}

/// The body of a callout, where its label is, with the tail for an end in line with it. The box for a shape that is no callout.
fn callout(family: Family, style: &Style, w: f64, h: f64, flip: (bool, bool)) -> Outline {
    if family != Family::Callout {
        return Outline::Rect;
    }
    let Some(inset) = label_inset(family, &built_from(style, w, h), flip) else { return Outline::Rect };
    let [left, top, right, bottom] = inset.values(w / PX_PER_IN, h / PX_PER_IN).map(|side| side * PX_PER_IN);
    let upright = matches!(style.direction(), Direction::North | Direction::South);
    let flipped = if upright { flip.0 } else { flip.1 };
    let tail = if flipped { Vec::new() } else { tail_outline(style, w, h) };
    Outline::Part { x: left, y: top, w: (w - left - right).max(0.0), h: (h - top - bottom).max(0.0), tail }
}

/// The stem of a lifeline, which a message leaves level: for a shape that is one, the line its figure paints; for any other, from the head's foot to the foot of the box.
fn stem(family: Family, style: &Style, w: f64, h: f64, flip: (bool, bool)) -> Outline {
    if family != Family::Lifeline {
        let head = style.num(Key::Size).unwrap_or(HEAD).max(0.0);
        let foot = if style.flag(Key::LifelineMirror) { h - head } else { h };
        return Outline::Stem { from: Pt { x: w * 0.5, y: head }, to: Pt { x: w * 0.5, y: foot.max(head) } };
    }
    match paths(family, &built_from(style, w, h), flip).last().map(|path| path.segs.as_slice()) {
        Some([Seg::MoveAt(from), Seg::LineAt(to)]) => Outline::Stem { from: placed(from, w, h), to: placed(to, w, h) },
        _ => Outline::Rect,
    }
}

/// What the outline of a shape of `style` in a box of `w` by `h` px is built from.
fn built_from(style: &Style, w: f64, h: f64) -> Ctx<'_> {
    Ctx::of(style, (w, h), style.direction())
}

/// Where a point of lengths is in a box of `w` by `h` px, in px.
fn placed(p: &Spot, w: f64, h: f64) -> Pt {
    let (x, y) = p.at(w / PX_PER_IN, h / PX_PER_IN);
    Pt { x: x * PX_PER_IN, y: y * PX_PER_IN }
}

/// The first path the outline module builds for a shape of `family`, as a polygon.
fn first_path(family: Family, style: &Style, w: f64, h: f64, flip: (bool, bool)) -> Outline {
    let first = paths(family, &built_from(style, w, h), flip).into_iter().next();
    first.map_or(Outline::Rect, |path| polygon(&path.segs, w, h))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/connectors/perimeter/tests.rs"]
mod tests;
