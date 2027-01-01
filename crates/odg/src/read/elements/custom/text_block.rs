//! The text block of a custom shape: the first rectangle of `draw:text-areas` and `draw:text-rotate-angle`.

use std::sync::Arc;

use super::{Axis, Ctx, Custom, Q, Space, formula_cell};
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::styling::words::Area;
use crate::read::values::{cells, units};

/// The first rectangle of `draw:text-areas`: its formulas, and how wide it is and where its left and right sides are across the frame, in inches.
pub(crate) struct TextArea {
    pub area: Arc<Area>,
    pub width: f64,
    pub left: f64,
    pub right: f64,
    /// How high it is, and where its bottom and top are up the frame, in inches.
    pub height: f64,
    pub bottom: f64,
    pub top: f64,
}

/// `draw:text-areas`' first rectangle and `draw:text-rotate-angle`.
pub(super) fn text_block(
    r: &mut Reader,
    ctx: &mut Ctx<'_>,
    space: Space,
    areas: Option<&str>,
    angle: Option<&str>,
    out: &mut Custom,
) -> Result<(), OdgError> {
    if let Some(areas) = areas {
        let tokens: Vec<&str> = areas.split_ascii_whitespace().collect();
        if let [l, t, rr, b, ..] = tokens.as_slice() {
            let mut side = |axis, token: &str| space.far_literal(Some(axis), token).unwrap_or_else(|| ctx.param(token));
            let (l, t, rr, b) = (side(Axis::X, l), side(Axis::Y, t), side(Axis::X, rr), side(Axis::Y, b));
            ctx.charge(r)?;
            if let Some(code) = [&l, &t, &rr, &b].iter().find_map(|q| q.err) {
                r.warn("text_areas_unreadable", || format!("a custom shape's text area is the error {code}; the text block is left to the frame"));
            } else {
                rectangle(r, space, [&l, &t, &rr, &b], out)?;
            }
        }
    }
    if let Some(deg) = angle.and_then(units::angle_degrees).filter(|d| d.is_finite()) {
        out.text_turn = deg;
    }
    Ok(())
}

/// The four cells of the rectangle with the sides `l`, `t`, `rr` and `b` in the view box, and its sides across the frame.
fn rectangle(r: &mut Reader, space: Space, [l, t, rr, b]: [&Q; 4], out: &mut Custom) -> Result<(), OdgError> {
    let vb = space.vb;
    let n = |v: f64| cells::number(v).text().to_owned();
    let (vw, vh, left, top) = (space.extent_text(Axis::X), space.extent_text(Axis::Y), n(vb.left), n(vb.top));
    let (wide, high) = (space.extent(Axis::X), space.extent(Axis::Y));
    let text = |q: &Q| q.text();
    let height = format!("Height*(({})-({}))/{vh}", text(b), text(t));
    let pin_y = format!("Height*(1-((({})+({}))/2-{top})/{vh})", text(t), text(b));
    let up = |q: &Q| format!("Height*(1-(({})-{top})/{vh})", text(q));
    let area = Area {
        width: format!("Width*(({})-({}))/{vw}", text(rr), text(l)),
        left: format!("Width*(({})-{left})/{vw}", text(l)),
        middle: format!("Width*((({})+({}))/2-{left})/{vw}", text(l), text(rr)),
        right: format!("Width*(({})-{left})/{vw}", text(rr)),
        height: height.clone(),
        top: up(t),
        upright_middle: pin_y.clone(),
        bottom: up(b),
    };
    let value = |a: &Q, z: &Q, size: f64, extent: f64| size * (z.v - a.v) / extent;
    let width = value(l, rr, space.w, wide);
    let cells_out = [
        ("TxtWidth", &area.width, width, space.u.width),
        ("TxtHeight", &height, value(t, b, space.h, high), space.u.height),
        ("TxtPinX", &area.middle, space.w * ((l.v + rr.v) / 2.0 - vb.left) / wide, space.u.width),
        ("TxtPinY", &pin_y, space.h * (1.0 - ((t.v + b.v) / 2.0 - vb.top) / high), space.u.height),
    ];
    r.take_cells(cells_out.len())?;
    for (name, formula, v, unit) in cells_out {
        out.text_block.push((name, formula_cell(&mut r.forms, formula, v, unit)));
    }
    let side = |q: &Q| space.w * (q.v - vb.left) / wide;
    let level = |q: &Q| space.h * (1.0 - (q.v - vb.top) / high);
    out.area = Some(TextArea {
        width,
        left: side(l),
        right: side(rr),
        height: value(t, b, space.h, high),
        bottom: level(b),
        top: level(t),
        area: Arc::new(area),
    });
    Ok(())
}
