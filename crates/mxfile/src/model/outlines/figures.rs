//! The outlines of the shapes draw.io draws itself, adapted from its source (Apache License 2.0): each item says from what, and `NOTICE` and `docs/provenance.md` with it.
//!
//! The cloud, the arrows and the curly bracket are shares of the box, as draw.io's own parameters are. The module, the folder, the cube, the frame, the callout and the lifeline have
//! measures that draw.io keeps in px when the shape is resized: those are lengths ([`lengths`](super::super::lengths)).

use super::{Path, Seg, Spot};
use crate::geom::clamp_px;
use crate::model::lengths::Len;
use crate::style::{Corners, Key, Radius, Style};

/// A measure in px that the key `key` of a shape gives: the style's number, or `default` when it gives none.
pub(super) fn px_of(style: &Style, key: Key, default: f64) -> f64 {
    clamp_px(style.num(key).unwrap_or(default))
}

/// A measure in px that the key `key` of a shape gives, at least nothing and at most the side `side`.
pub(super) fn held(style: &Style, key: Key, default: f64, side: &Len) -> Len {
    Len::px(px_of(style, key, default).max(0.0)).min(side)
}

/// A line from the pen to a point.
fn line_to(x: &Len, y: &Len) -> Seg {
    Seg::LineAt(Spot::new(x, y))
}

/// An arc of a circle from the pen to `to` through `via`.
fn arc_to(via: (&Len, &Len), to: (&Len, &Len)) -> Seg {
    Seg::CornerAt { via: Spot::new(via.0, via.1), to: Spot::new(to.0, to.1) }
}

/// How far in from each side the middle of a corner's arc of the radius `r` is.
fn arc_middle(r: &Len) -> Len {
    r.times(1.0 - std::f64::consts::FRAC_1_SQRT_2)
}

/// Lines through `points`.
fn through(points: &[(&Len, &Len)]) -> Vec<Seg> {
    points.iter().enumerate().map(|(i, (x, y))| if i == 0 { Seg::MoveAt(Spot::new(x, y)) } else { Seg::LineAt(Spot::new(x, y)) }).collect()
}

/// A box as wide as the frame, from `top` down to `bottom`, whose corners are arcs of the radius `r`.
fn round_box(w: &Len, (top, bottom): (&Len, &Len), r: &Len) -> Vec<Seg> {
    let zero = &Len::ZERO;
    let off = &arc_middle(r);
    let (right, high, low) = (&w.minus(r), &top.plus(r), &bottom.minus(r));
    let (far, near, deep) = (&w.minus(off), &top.plus(off), &bottom.minus(off));
    vec![
        Seg::MoveAt(Spot::new(zero, high)),
        arc_to((off, near), (r, top)),
        line_to(right, top),
        arc_to((far, near), (w, high)),
        line_to(w, low),
        arc_to((far, deep), (right, bottom)),
        line_to(r, bottom),
        arc_to((off, deep), (zero, low)),
        line_to(zero, high),
    ]
}

/// What a `module`'s `jettyWidth` and `jettyHeight` are when the style says nothing, in px.
const JETTY: (f64, f64) = (20.0, 10.0);

/// The paths of a `module` in a frame of `w` by `h`: its body, half a jetty in from the left side, with the outer halves of its two jetties; and the inner halves, with no fill. The
/// jetties are `jettyWidth` by `jettyHeight` px at any size of the box. As in draw.io, their height is held in a box too low for them and their width is not held.
///
/// Adapted from draw.io's `ModuleShape.prototype.redrawPath` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd): the same
/// points, as lengths in the box. See `NOTICE` and `docs/provenance.md`.
pub(super) fn module(style: &Style, (w, h): &(Len, Len)) -> Vec<Path> {
    let width = px_of(style, Key::JettyWidth, JETTY.0);
    let (x0, x1) = (Len::px(width / 2.0), Len::px(width));
    let dy = Len::px(px_of(style, Key::JettyHeight, JETTY.1));
    let low = h.minus(&dy);
    let top = dy.min(&low);
    let second = top.plus(&dy.times(2.0)).min(&low);
    let (top_end, second_end) = (top.plus(&dy), second.plus(&dy));
    let zero = &Len::ZERO;
    let body = through(&[
        (&x0, zero),
        (w, zero),
        (w, h),
        (&x0, h),
        (&x0, &second_end),
        (zero, &second_end),
        (zero, &second),
        (&x0, &second),
        (&x0, &top_end),
        (zero, &top_end),
        (zero, &top),
        (&x0, &top),
        (&x0, zero),
    ]);
    let mut inner = through(&[(&x0, &top), (&x1, &top), (&x1, &top_end), (&x0, &top_end)]);
    inner.extend(through(&[(&x0, &second), (&x1, &second), (&x1, &second_end), (&x0, &second_end)]));
    vec![Path::new(true, true, body), Path::new(false, true, inner)]
}

/// What a `folder`'s `tabWidth` and `tabHeight` are when the style says nothing, in px.
const TAB: (f64, f64) = (60.0, 20.0);

/// What a `folder`'s `arcSize` is when the style says nothing: a share of the shorter side (not a percentage, as a rectangle's is), or px with `absoluteArcSize`.
const FOLDER_ARC: f64 = 0.1;

/// A `folder`'s `arcSize`, at least nothing.
fn folder_arc(style: &Style) -> f64 {
    px_of(style, Key::ArcSize, FOLDER_ARC).max(0.0)
}

/// The radius of the corners of a `folder`'s body in a frame of `w` by `h` with a tab `base` high, held to half the width and half the body.
pub(super) fn folder_corner(style: &Style, (w, h): (&Len, &Len), base: &Len) -> Len {
    let size = folder_arc(style);
    let corner = if style.flag(Key::AbsoluteArcSize) { Len::px(size) } else { w.times(size).min(&h.times(size)) };
    corner.min(&w.times(0.5)).min(&h.minus(base).times(0.5))
}

/// The paths of a `folder` in a frame of `w` by `h`: the tab and the body in one section, and the triangle of `folderSymbol=triangle`, with no fill. The tab is `tabWidth` by
/// `tabHeight` px at any size of the box, held in it as draw.io holds it: with room for a corner of the body at each end, rounded or not. `rounded=1` rounds the body's corners alone.
///
/// The rows are the same at every size of the box: only the style says whether a corner is an arc.
///
/// Adapted from draw.io's `FolderShape.prototype.paintVertexShape` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd): the
/// same points, as lengths in the box. draw.io leaves the tab open along the body's top, whose line is drawn there; here it is closed, so that each of the two is a ring of the fill. See
/// `NOTICE` and `docs/provenance.md`.
pub(super) fn folder(style: &Style, (w, h): &(Len, Len)) -> Vec<Path> {
    let zero = &Len::ZERO;
    let base = held(style, Key::TabHeight, TAB.1, h);
    let corner = folder_corner(style, (w, h), &base);
    let tab = held(style, Key::TabWidth, TAB.0, w).max(&corner).min(&w.minus(&corner));
    let round = style.flag(Key::Rounded) && folder_arc(style) > 0.0;
    let r = if round { corner } else { Len::ZERO };
    let (from, to) = if style.text(Key::TabPosition) == Some("left") { (r.clone(), tab) } else { (w.minus(&tab), w.minus(&r)) };
    let mut segs = through(&[(&from, &base), (&from, zero), (&to, zero), (&to, &base), (&from, &base)]);
    if round {
        segs.extend(round_box(w, (&base, h), &r));
    } else {
        segs.extend(through(&[(zero, &base), (w, &base), (w, h), (zero, h), (zero, &base)]));
    }
    let mut paths = vec![Path::new(true, true, segs)];
    if style.text(Key::FolderSymbol) == Some("triangle") {
        let [left, middle, right] = [30.0, 20.0, 10.0].map(|px| w.minus(&Len::px(px)));
        let (foot, tip) = (base.plus(&Len::px(20.0)), base.plus(&Len::px(10.0)));
        paths.push(Path::new(false, true, through(&[(&left, &foot), (&middle, &tip), (&right, &foot), (&left, &foot)])));
    }
    paths
}

/// What a `cube`'s `size` is when the style says nothing: its depth in px.
pub(super) const CUBE_SIZE: f64 = 20.0;

/// The paths of a `cube` in a frame of `w` by `h`: its outline, whose depth of `size` px goes to the top left, and the three edges that meet at the front's corner, with no fill. The
/// depth is held to the shorter side. draw.io shades the top and the left side by `darkOpacity` and `darkOpacity2`: a shape here has one fill, so they are kept for the save alone.
///
/// Adapted from draw.io's `CubeShape.prototype.paintVertexShape` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd): the
/// same points, as lengths in the box. See `NOTICE` and `docs/provenance.md`.
pub(super) fn cube(style: &Style, (w, h): &(Len, Len)) -> Vec<Path> {
    let zero = &Len::ZERO;
    let s = &held(style, Key::Size, CUBE_SIZE, w).min(h);
    let outline = through(&[(zero, zero), (&w.minus(s), zero), (w, s), (w, h), (s, h), (zero, &h.minus(s)), (zero, zero)]);
    let mut edges = through(&[(s, h), (s, s), (zero, zero)]);
    edges.extend(through(&[(s, s), (w, s)]));
    vec![Path::new(true, true, outline), Path::new(false, true, edges)]
}

/// What the `width` and the `height` of a `umlFrame`'s tab are when the style says nothing, in px.
pub(super) const FRAME_TAB: (f64, f64) = (60.0, 30.0);

/// How much of a `umlFrame`'s tab its cut corner takes, across and up, in px: the least the tab is.
const FRAME_CUT: (f64, f64) = (10.0, 15.0);

/// The paths of a `umlFrame` in a frame of `w` by `h`: its tab, `width` by `height` px with the bottom right corner cut, and the line of the rest of the box, with no fill, so that what
/// the frame holds shows. `body_filled` adds the body, filled and with no line: draw.io fills it with `swimlaneFillColor`, and a shape here has one fill. It goes round the tab,
/// since two fills of one shape that lie over each other leave a hole.
///
/// Adapted from draw.io's `UmlFrame.prototype.paintBackground` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd): the same
/// points, as lengths in the box. See `NOTICE` and `docs/provenance.md`.
pub(super) fn uml_frame(style: &Style, (w, h): &(Len, Len), body_filled: bool) -> Vec<Path> {
    let zero = &Len::ZERO;
    let wide = &Len::px(px_of(style, Key::Width, FRAME_TAB.0).max(FRAME_CUT.0)).min(w);
    let high = &Len::px(px_of(style, Key::Height, FRAME_TAB.1).max(FRAME_CUT.1)).min(h);
    let (across, up) = (&wide.minus(&Len::px(FRAME_CUT.0)).max(zero), &high.minus(&Len::px(FRAME_CUT.1)).max(zero));
    let tab = through(&[(zero, zero), (wide, zero), (wide, up), (across, high), (zero, high), (zero, zero)]);
    let rest = through(&[(wide, zero), (w, zero), (w, h), (zero, h), (zero, high)]);
    let mut paths = Vec::new();
    if body_filled {
        let body = through(&[(wide, zero), (w, zero), (w, h), (zero, h), (zero, high), (across, high), (wide, up), (wide, zero)]);
        paths.push(Path::new(true, false, body));
    }
    paths.extend([Path::new(true, true, tab), Path::new(false, true, rest)]);
    paths
}

/// What a `callout`'s `size` and `base` are when the style says nothing, in px: how high its tail is, and how wide at its root.
pub(super) const CALLOUT_TAIL: (f64, f64) = (30.0, 20.0);

/// What a `callout`'s `position` and `position2` are when the style says nothing: the shares of the width where the root of its tail begins and where its tip is.
const CALLOUT_PLACE: f64 = 0.5;

/// The outline of a `callout` in a frame of `w` by `h`: its body, and on the bottom of it the tail, `size` px high, whose root begins at `position` of the width and is `base` px wide,
/// and whose tip is at `position2` of the width on the bottom of the box. `rounded=1` rounds the four corners of the body, each held to half the sides that meet there, and never the
/// tip; draw.io softens the two bends at the root too, which are left sharp here.
///
/// The rows are the same at every size of the box: only the style says whether a corner is an arc.
///
/// Adapted from draw.io's `CalloutShape.prototype.redrawPath` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd): the same
/// points, as lengths in the box. See `NOTICE` and `docs/provenance.md`.
pub(super) fn callout(style: &Style, (w, h): &(Len, Len)) -> Path {
    let zero = &Len::ZERO;
    let body = &h.minus(&held(style, Key::Size, CALLOUT_TAIL.0, h));
    let from = &w.times(share_of(style, Key::Position, CALLOUT_PLACE));
    let to = &from.plus(&held(style, Key::Base, CALLOUT_TAIL.1, w)).min(w);
    let tip = &w.times(share_of(style, Key::Position2, CALLOUT_PLACE));
    let Some(Radius::Px(radius)) = style.corner(Corners::Polygon).filter(|corner| *corner != Radius::Px(0.0)) else {
        return Path::new(true, true, through(&[(zero, zero), (w, zero), (w, body), (to, body), (tip, h), (from, body), (zero, body), (zero, zero)]));
    };
    let r = &Len::px(clamp_px(radius)).min(&w.times(0.5)).min(&body.times(0.5));
    // The corners beside the tail have half of what is left of the bottom.
    let (right, left) = (&r.min(&w.minus(to).times(0.5)), &r.min(&from.times(0.5)));
    let [off, off_right, off_left] = &[r, right, left].map(arc_middle);
    Path::new(
        true,
        true,
        vec![
            Seg::MoveAt(Spot::new(zero, r)),
            arc_to((off, off), (r, zero)),
            line_to(&w.minus(r), zero),
            arc_to((&w.minus(off), off), (w, r)),
            line_to(w, &body.minus(right)),
            arc_to((&w.minus(off_right), &body.minus(off_right)), (&w.minus(right), body)),
            line_to(to, body),
            line_to(tip, h),
            line_to(from, body),
            line_to(left, body),
            arc_to((off_left, &body.minus(off_left)), (zero, &body.minus(left))),
            line_to(zero, r),
        ],
    )
}

/// What a `umlLifeline`'s `size` is when the style says nothing: how high its head is, in px.
const LIFELINE_HEAD: f64 = 40.0;

/// How high the head of a `umlLifeline` is in a frame `h` high: `size` px, held to the frame, or to half of it with `lifelineMirror=1`, so that the head and the foot never lie over
/// each other.
pub(super) fn lifeline_head(style: &Style, h: &Len) -> Len {
    let most = if style.flag(Key::LifelineMirror) { h.times(0.5) } else { h.clone() };
    held(style, Key::Size, LIFELINE_HEAD, &most)
}

/// The one `participant` of a `umlLifeline` that is drawn as its head in place of a box.
const ACTOR: &str = "umlActor";

/// Whether the head of a `umlLifeline` is drawn as the style says: draw.io draws any of its shapes there, and this one a box and the actor.
pub(in crate::model) fn lifeline_head_is_drawn(style: &Style) -> bool {
    style.text(Key::Participant).is_none_or(|participant| participant == ACTOR)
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
    let size = &lifeline_head(style, h);
    let foot = &h.minus(size);
    let head = |top: &Len, bottom: &Len| -> Vec<Path> {
        if style.text(Key::Participant) == Some(ACTOR) {
            return actor(w, top, size);
        }
        let corner = style.corner(Corners::Box).map(|radius| match radius {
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

/// What a `curlyBracket`'s `size` is when the style says nothing: the stem's share of the width from the left.
const BRACKET_SIZE: f64 = 0.5;

/// The line of a `curlyBracket` opening east, from its top right corner: along the top to the stem at `size` of the width (a share, held to 0 to 1, which `fixedSize`
/// does not make px), down to the middle, out to the point on the left side and back over itself, down, and along the bottom. It never takes the fill, and the
/// `Rounding` of a polygon rounds its four bends (the fold at the point has no corner to round).
///
/// Adapted from draw.io's `CurlyBracketShape.prototype.redrawPath` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings
/// Ltd): the same points, as shares of the box. See `NOTICE` and `docs/provenance.md`.
pub(super) fn curly_bracket(style: &Style) -> Path {
    let stem = share_of(style, Key::Size, BRACKET_SIZE);
    let points = [(1.0, 0.0), (stem, 0.0), (stem, 0.5), (0.0, 0.5), (stem, 0.5), (stem, 1.0), (1.0, 1.0)];
    let segs = points.iter().enumerate().map(|(i, p)| if i == 0 { Seg::Move(p.0, p.1) } else { Seg::Line(p.0, p.1) }).collect();
    Path::new(false, true, segs)
}

/// A share that the key `key` of a shape gives: the style's number, or `default` when it gives none, held to 0 to 1 as draw.io holds it.
fn share_of(style: &Style, key: Key, default: f64) -> f64 {
    style.num(key).unwrap_or(default).clamp(0.0, 1.0)
}

/// What the arrows' `arrowWidth` is when the style says nothing: the shaft's share of the height.
const ARROW_WIDTH: f64 = 0.3;

/// What the arrows' `arrowSize` is when the style says nothing: a head's share of the width.
const ARROW_SIZE: f64 = 0.2;

/// The top and the bottom of an arrow's shaft, centred, and the length of a head, as shares of the box: `arrowWidth` of the height and `arrowSize` of the width.
fn arrow_measures(style: &Style) -> (f64, f64, f64) {
    let width = share_of(style, Key::ArrowWidth, ARROW_WIDTH);
    let top = (1.0 - width) / 2.0;
    (top, top + width, share_of(style, Key::ArrowSize, ARROW_SIZE))
}

/// The corners of a `singleArrow` pointing east, from the shaft's top-left corner.
///
/// Adapted from draw.io's `SingleArrowShape.prototype.redrawPath` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings
/// Ltd): the same corners, as shares of the box. See `NOTICE` and `docs/provenance.md`.
pub(super) fn single_arrow(style: &Style) -> [(f64, f64); 7] {
    let (top, bottom, head) = arrow_measures(style);
    let neck = 1.0 - head;
    [(0.0, top), (neck, top), (neck, 0.0), (1.0, 0.5), (neck, 1.0), (neck, bottom), (0.0, bottom)]
}

/// The corners of a `doubleArrow` lying east and west, from its west point.
///
/// Adapted from draw.io's `DoubleArrowShape.prototype.redrawPath` (`src/main/webapp/js/grapheditor/Shapes.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings
/// Ltd): the same corners, as shares of the box. See `NOTICE` and `docs/provenance.md`.
pub(super) fn double_arrow(style: &Style) -> [(f64, f64); 10] {
    let (top, bottom, head) = arrow_measures(style);
    let neck = 1.0 - head;
    [(0.0, 0.5), (head, 0.0), (head, top), (neck, top), (neck, 0.0), (1.0, 0.5), (neck, 1.0), (neck, bottom), (head, bottom), (head, 1.0)]
}

/// The curves of a `cloud`, each its control point from the pen, its control point into its end and its end, from the start [`CLOUD_START`] back to it.
///
/// Adapted from draw.io's `mxCloud.redrawPath` (`src/main/webapp/mxgraph/src/shape/mxCloud.js`, Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd and
/// draw.io AG): the same points, written as shares of the box. See `NOTICE` and `docs/provenance.md`.
const CLOUD_CURVES: [[(f64, f64); 3]; 6] = [
    [(0.05, 0.25), (0.0, 0.5), (0.16, 0.55)],
    [(0.0, 0.66), (0.18, 0.9), (0.31, 0.8)],
    [(0.4, 1.0), (0.7, 1.0), (0.8, 0.8)],
    [(1.0, 0.8), (1.0, 0.6), (0.875, 0.5)],
    [(1.0, 0.3), (0.8, 0.1), (0.625, 0.2)],
    [(0.5, 0.05), (0.3, 0.05), (0.25, 0.25)],
];

/// Where a `cloud`'s outline begins and ends.
const CLOUD_START: (f64, f64) = (0.25, 0.25);

/// The outline of a `cloud`: one filled path of six cubic curves, which a resize stretches with the box as draw.io does.
pub(super) fn cloud() -> Path {
    let mut segs = Vec::with_capacity(CLOUD_CURVES.len() + 1);
    segs.push(Seg::Move(CLOUD_START.0, CLOUD_START.1));
    segs.extend(CLOUD_CURVES.iter().map(|&[c1, c2, to]| Seg::Cubic { c1, c2, to }));
    Path::new(true, true, segs)
}
