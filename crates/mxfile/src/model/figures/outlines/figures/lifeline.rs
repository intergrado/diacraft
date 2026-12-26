//! The outline of a `umlLifeline`: a head with a stem down to the foot of the box.

use super::super::{Ctx, Path, Seg, Spot};
use super::round_box::round_box;
use super::{held, through};
use crate::model::figures::lengths::Len;
use crate::read::geom::{PX_PER_IN, clamp_px};
use crate::style::{Colour, Corners, Key, Radius, Spec, Style, Value, colour};

/// What a `umlLifeline`'s `size` is when the style says nothing: how high its head is, in px.
const HEAD: f64 = 40.0;

/// The one `participant` of a `umlLifeline` that is drawn as its head in place of a box.
const ACTOR: &str = "umlActor";

/// How high the head of a `umlLifeline` is in a frame `h` high: `size` px, held to the frame, or to half of it with `lifelineMirror=1`, so that the head and the foot never lie over
/// each other.
pub(in crate::model::figures::outlines) fn head(style: &Style, h: &Len) -> Len {
    let most = if style.flag(Key::LifelineMirror) { h.times(0.5) } else { h.clone() };
    held(style, Key::Size, HEAD, &most)
}

/// Whether the head of a `umlLifeline` is drawn as the style says: draw.io draws any of its shapes there, and this one a box and the actor.
pub(in crate::model) fn head_is_drawn(style: &Style) -> bool {
    style.text(Key::Participant).is_none_or(|participant| participant == ACTOR)
}

/// Whether draw.io draws the stem of the lifeline of `cx` otherwise than its head's line `line` (`None` for no line), which is the one it has here: dashed, as it is unless
/// `lifelineDashed=0` when the head is not, or in a `lifelineColor` of its own. A stem of no length is not drawn at all.
pub(in crate::model) fn stem_is_plain(cx: &Ctx<'_>, line: Option<Colour>) -> bool {
    let style = cx.style;
    let (_, high) = cx.frame();
    let high = high / PX_PER_IN;
    let heads = if style.flag(Key::LifelineMirror) { 2.0 } else { 1.0 };
    if high - heads * head(style, &Len::HEIGHT).value(0.0, high) <= 1.0e-9 {
        return false;
    }
    let own = match style.get(Key::LifelineColor) {
        Some(Value::Colour(Spec::Colour(own))) => Some(own),
        Some(Value::Colour(Spec::Default)) => Some(colour::default_colour(Key::LifelineColor)),
        // The keywords that name another of the cell's colours, or its parent's, are the head's line here.
        _ => line,
    };
    own != line || line.is_some() && style.flag(Key::LifelineDashed) && !style.flag(Key::Dashed)
}

/// The paths of a `umlLifeline` in a frame of `w` by `h`: its head, a box (with the corners of a rectangle for `rounded=1`) or the actor of `participant=umlActor`; the same at its foot
/// with `lifelineMirror=1`; and last its stem, with no fill. draw.io draws the stem dashed, unless `lifelineDashed=0`, and in `lifelineColor`: a shape here has one line for all of
/// it, so the stem has the head's, and the two are kept for the save alone. So is the copy of the label at a mirrored foot not drawn: a shape has one text.
///
/// The rows are the same at every size of the box: only the style says which there are.
///
/// Adapted from draw.io's `UmlLifeline.prototype.paintBackground` and `UmlActorShape.prototype.paintBackground` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0,
/// Copyright (c) 2006-2015, JGraph Holdings Ltd): the same points, as lengths in the box. See `NOTICE` and `docs/provenance.md`.
pub(super) fn lifeline(style: &Style, (w, h): &(Len, Len)) -> Vec<Path> {
    let zero = &Len::ZERO;
    let size = &head(style, h);
    let foot = &h.minus(size);
    let head = |top: &Len, bottom: &Len| -> Vec<Path> {
        if style.text(Key::Participant) == Some(ACTOR) {
            return actor(w, top, size);
        }
        // Corners of no radius are no arcs.
        let rounded = style.corner(Corners::Box).filter(|radius| !matches!(radius, Radius::Percent(r) | Radius::Px(r) if *r <= 0.0));
        let corner = rounded.map(|radius| match radius {
            Radius::Percent(p) => w.times(p / 100.0).min(&size.times(p / 100.0)),
            Radius::Px(px) => Len::px(clamp_px(px)).min(&w.times(0.5)).min(&size.times(0.5)),
        });
        let segs = match corner {
            Some(r) => round_box(w, (top, bottom), &r),
            None => through(&[(zero, top), (w, top), (w, bottom), (zero, bottom), (zero, top)]),
        };
        vec![Path::new(true, true, segs)]
    };
    let mut paths = head(zero, size);
    let mirrored = style.flag(Key::LifelineMirror);
    if mirrored {
        paths.extend(head(foot, h));
    }
    let middle = &w.times(0.5);
    paths.push(Path::new(false, true, through(&[(middle, size), (middle, if mirrored { foot } else { h })])));
    paths
}

/// The stick figure of draw.io's `umlActor`, as wide as a frame of the width `w` and `size` high from `top` down: its face, and its body, arms and legs, with no fill.
fn actor(w: &Len, top: &Len, size: &Len) -> Vec<Path> {
    let zero = &Len::ZERO;
    let down = |share: f64| top.plus(&size.times(share));
    let (middle, face, neck, arms, hip, feet) = (&w.times(0.5), &down(0.125), &down(0.25), &down(1.0 / 3.0), &down(2.0 / 3.0), &down(1.0));
    let circle = Seg::EllipseAt { centre: Spot::new(middle, face), a: Spot::new(&w.times(0.75), face), b: Spot::new(middle, top) };
    let strokes = [
        [(middle, neck), (middle, hip)],
        [(middle, arms), (zero, arms)],
        [(middle, arms), (w, arms)],
        [(middle, hip), (zero, feet)],
        [(middle, hip), (w, feet)],
    ];
    let body = strokes.iter().flat_map(|stroke| through(stroke)).collect();
    vec![Path::new(true, true, vec![circle]), Path::new(false, true, body)]
}
