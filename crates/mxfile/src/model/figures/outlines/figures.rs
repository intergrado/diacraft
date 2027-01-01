//! The outlines of the shapes draw.io draws itself, adapted from its source (Apache License 2.0): each item says from what, and `NOTICE` and `docs/provenance.md` with it. The walls,
//! doors and stairs of its floor plans ([`floor`]) are not adapted: they are built from the spec's table alone.
//!
//! The cloud, the arrows and the curly bracket are shares of the box, as draw.io's own parameters are. The module, the folder, the cube, the frame, the callout and the lifeline have
//! measures that draw.io keeps in px when the shape is resized: those are lengths ([`lengths`](crate::model::figures::lengths)).

pub(super) mod analysis;
mod arrows;
pub(super) mod boxes;
mod bracket;
pub(super) mod callout;
mod cloud;
pub(super) mod cube;
pub(super) mod ellipses;
pub(super) mod floor;
pub(super) mod flow;
pub(super) mod folder;
pub(super) mod iso;
pub(super) mod lane;
pub(super) mod lifeline;
pub(super) mod marks;
pub(super) mod mockup;
mod module;
mod pen;
mod round_box;
pub(super) mod uml;
pub(super) mod uml_frame;
pub(super) mod uml_state;

use super::{Ctx, Family, Path, Seg, Spot, own};
use crate::model::figures::lengths::Len;
use crate::read::geom::clamp_px;
use crate::style::{Key, Style};

/// The paths of a shape of `family` that draw.io draws itself, in its frame, before the direction and the flips turn them; none for any other family.
pub(super) fn paths(family: Family, cx: &Ctx<'_>) -> Vec<Path> {
    let style = cx.style;
    match family {
        Family::Cloud => vec![cloud::cloud()],
        Family::SingleArrow => vec![Path::polygon(&arrows::single(style))],
        Family::DoubleArrow => vec![Path::polygon(&arrows::double(style))],
        Family::CurlyBracket => vec![bracket::curly(style)],
        Family::Module => module::module(style, &cx.sides()),
        Family::Folder => folder::folder(style, &cx.sides()),
        Family::Cube => cube::cube(style, &cx.sides()),
        Family::UmlFrame => uml_frame::frame(style, &cx.sides(), cx.body_filled),
        Family::Callout => vec![callout::callout(style, &cx.sides())],
        Family::Lifeline => lifeline::lifeline(style, &cx.sides()),
        Family::Own(at) => own::at(at).map(|own| (own.paths)(cx)).unwrap_or_default(),
        Family::Floor(floor) => floor.paths(cx),
        Family::Mockup(mockup) => mockup.paths(cx),
        _ => Vec::new(),
    }
}

/// A measure in px that the key `key` of a shape gives: the style's number, or `default` when it gives none.
fn px_of(style: &Style, key: Key, default: f64) -> f64 {
    clamp_px(style.num(key).unwrap_or(default))
}

/// The width of the shape's line in px, `strokeWidth`: some outlines leave room for it.
fn stroke(style: &Style) -> f64 {
    px_of(style, Key::StrokeWidth, 1.0).max(0.0)
}

/// A measure in px that the key `key` of a shape gives, at least nothing and at most the side `side`.
pub(super) fn held(style: &Style, key: Key, default: f64, side: &Len) -> Len {
    Len::px(px_of(style, key, default).max(0.0)).min(side)
}

/// A share that the key `key` of a shape gives: the style's number, or `default` when it gives none, held to 0 to 1 as draw.io holds it.
fn share_of(style: &Style, key: Key, default: f64) -> f64 {
    style.num(key).unwrap_or(default).clamp(0.0, 1.0)
}

/// A line from the pen to a point.
fn line_to(x: &Len, y: &Len) -> Seg {
    Seg::LineAt(Spot::new(x, y))
}

/// Lines through `points`.
fn through(points: &[(&Len, &Len)]) -> Vec<Seg> {
    points.iter().enumerate().map(|(i, (x, y))| if i == 0 { Seg::MoveAt(Spot::new(x, y)) } else { line_to(x, y) }).collect()
}
