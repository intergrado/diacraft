//! The rows of the `Control` section (a formula spells it `Controls.`) of a custom shape's editable handles, and the formulas of the modifiers they drive.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{Cell, Row, Section};

use super::ctx::Ctx;
use super::q::Q;
use super::space::Space;
use super::{Axis, formula_cell, named_row, plain_number};
use crate::error::OdgError;
use crate::read::values::cells::{self};
use crate::read::values::names::{Attrs, Names, Ns};
use crate::read::values::units;
use crate::read::{Reader, cost};

/// What a handle's position component is.
enum Comp {
    /// `$n`: driven by the modifier.
    Modifier(u32),
    /// A number or a view-box keyword.
    Constant(Q),
    /// Anything else: not editable.
    Formula,
}

/// A modifier a handle drives: the formula its `User` row gets.
pub(super) type Driven = BTreeMap<u32, String>;

fn component(text: &str, space: &Space, axis: Axis) -> Comp {
    let text = text.trim();
    if let Some(n) = text.strip_prefix('$') {
        return n.parse::<u32>().map_or(Comp::Formula, Comp::Modifier);
    }
    if let Some(far) = space.far_literal(Some(axis), text) {
        return Comp::Constant(far);
    }
    let constant = |v: f64| Comp::Constant(Q::num(v));
    let vb = &space.vb;
    match text {
        "left" => constant(vb.left),
        "top" => constant(vb.top),
        "right" => Comp::Constant(space.far_side(Axis::X)),
        "bottom" => Comp::Constant(space.far_side(Axis::Y)),
        "width" => constant(vb.width),
        "height" => constant(vb.height),
        _ => plain_number(text).map_or(Comp::Formula, constant),
    }
}

/// The rows of the `Control` section (a formula spells it `Controls.`) of the editable handles, and the formulas of the modifiers they drive.
pub(super) fn handles<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    eg: &'t El,
    ctx: &mut Ctx<'_>,
    space: Space,
) -> Result<(Option<Section>, Driven), OdgError> {
    let mut section = Section::new(crate::sections::CONTROL, None);
    let mut driven = Driven::new();
    // `Row_<k>` names the handle by its place among the shape's handles, from 1 (so a row's name does not change with which handles before
    // it are editable).
    let mut k = 0usize;
    for child in eg.elements() {
        let mark = names.enter(child);
        if names.is(child, Ns::Draw, "handle") {
            let attrs = names.attrs(child);
            r.saw_attrs(attrs.len());
            k += 1;
            if section.rows.len() >= diacraft_doc::MAX_ROWS_PER_SECTION {
                names.leave(mark);
                return Err(OdgError::TooComplex { what: "handles in one shape", max: diacraft_doc::MAX_ROWS_PER_SECTION as u64 });
            }
            let editable = read_handle(r, &attrs, ctx, space, k, &mut driven)?;
            match editable {
                Some(handle_row) => section.rows.push(handle_row),
                None => r.keep("handle"),
            }
        }
        names.leave(mark);
    }
    Ok(((!section.rows.is_empty()).then_some(section), driven))
}

/// The cell of a handle's position on `axis` when the view-box value is `q`: `Width*<share>` or `Height*<share>`, every digit of the share (the formula of the modifier it
/// drives, `X/Width*<VW>` or `(1-Y/Height)*<VH>`, gives the value back from it, and the y share is measured as that formula measures it: from the bottom of the frame). A share
/// that is not a finite number, or a value that is not, leaves the cell the number it was. On a way that stretches it is `Width*<v>/User.ODFViewWidth` or
/// `Height*(1-<v>/User.ODFViewHeight)`, which a drag keeps.
fn handle_cell(r: &mut Reader, space: Space, axis: Axis, q: &Q) -> Cell {
    let (size, unit) = (space.size(axis), space.unit(axis));
    let k = space.share(axis, q.v);
    if space.row(axis).is_some() {
        let written = q.e.clone().unwrap_or_else(|| cells::number(q.v).text().to_owned());
        let part = space.share_text(axis, &written);
        let formula = if axis == Axis::X { format!("Width*{part}") } else { format!("Height*({part})") };
        return formula_cell(&mut r.forms, &formula, k * size, unit);
    }
    if k.is_finite() && (k * size).is_finite() {
        cells::share_exact(&mut r.forms, Space::word(axis), k, size, unit)
    } else {
        cells::length(k * size, unit)
    }
}

/// One handle: its `Control` row when it is Cartesian with a position of `$n`s, numbers and keywords, and has no range, mirror or switch.
fn read_handle(
    r: &mut Reader,
    attrs: &Attrs<'_>,
    ctx: &mut Ctx<'_>,
    space: Space,
    k: usize,
    driven: &mut Driven,
) -> Result<Option<Arc<Row>>, OdgError> {
    let polar = attrs.peek(Ns::Draw, "handle-polar").is_some();
    let switched = attrs.peek(Ns::Draw, "handle-switched").and_then(units::boolean).unwrap_or(false)
        || attrs.peek(Ns::Draw, "handle-mirror-horizontal").and_then(units::boolean).unwrap_or(false)
        || attrs.peek(Ns::Draw, "handle-mirror-vertical").and_then(units::boolean).unwrap_or(false);
    let pair = attrs.peek(Ns::Draw, "handle-position");
    let (px, py) = match (attrs.peek(Ns::Draw, "handle-position-x"), attrs.peek(Ns::Draw, "handle-position-y"), pair) {
        (Some(x), Some(y), _) => (x, y),
        (_, _, Some(both)) => {
            let mut it = both.split_ascii_whitespace();
            match (it.next(), it.next()) {
                (Some(x), Some(y)) => (x, y),
                _ => return Ok(None),
            }
        }
        _ => return Ok(None),
    };
    // Polar, ranged, mirrored and switched handles are kept and not editable. A range is any `draw:handle-range-*` or
    // `draw:handle-radius-range-*` attribute.
    let ranged = attrs.iter().any(|a| a.ns == Ns::Draw && (a.local.starts_with("handle-range-") || a.local.starts_with("handle-radius-range-")));
    if polar || switched || ranged {
        return Ok(None);
    }
    let (cx, cy) = (component(ctx.place(px), &space, Axis::X), component(ctx.place(py), &space, Axis::Y));
    let value = |ctx: &Ctx<'_>, c: &Comp| match c {
        Comp::Modifier(n) => Some(Q::num(ctx.mods.get(*n as usize).copied().unwrap_or(0.0))),
        Comp::Constant(q) => Some(q.clone()),
        Comp::Formula => None,
    };
    let (Some(vx), Some(vy)) = (value(ctx, &cx), value(ctx, &cy)) else { return Ok(None) };
    let name = format!("Row_{k}");
    let (x, y) = (space.w * space.share(Axis::X, vx.v), space.h * space.share(Axis::Y, vy.v));
    // The position is a share of the frame, so that a resize of the shape moves the handle with it and the modifier it drives, which reads the share back, stays what the
    // file says (`$n` is a value of the view box, which the frame maps).
    let (x_cell, y_cell) = (handle_cell(r, space, Axis::X, &vx), handle_cell(r, space, Axis::Y, &vy));
    let n = |v: f64| cells::number(v).text().to_owned();
    if let Comp::Modifier(m) = cx {
        let origin = if space.vb.left == 0.0 { String::new() } else { format!("+{}", n(space.vb.left)) };
        driven.entry(m).or_insert_with(|| format!("Controls.{name}.X/Width*{}{origin}", space.extent_text(Axis::X)));
        ctx.named_mods.insert(m);
    }
    if let Comp::Modifier(m) = cy {
        let origin = if space.vb.top == 0.0 { String::new() } else { format!("+{}", n(space.vb.top)) };
        driven.entry(m).or_insert_with(|| format!("(1-Controls.{name}.Y/Height)*{}{origin}", space.extent_text(Axis::Y)));
        ctx.named_mods.insert(m);
    }
    let cells_out = vec![
        ("X", x_cell),
        ("Y", y_cell),
        ("XDyn", r.forms.cell(&format!("Controls.{name}.X"), x, space.u.width)),
        ("YDyn", r.forms.cell(&format!("Controls.{name}.Y"), y, space.u.height)),
    ];
    r.take_items(cost::ROW)?;
    r.take_cells(cells_out.len())?;
    Ok(Some(named_row(&name, cells_out)))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/read/elements/custom/handles/tests.rs"]
mod tests;
