//! What a resize alone changes of a shape beside its frame, and what another rounding of its corners changes.
//!
//! The frame of an element stretches what the element draws. Two things of a shape do not follow it: the definition of a linear gradient, which is laid out for the box, and an outline of which a
//! part is no share of the size along its side, as the round ends of a stadium, whose radius is half the height whatever the width is. The arcs of rounded corners are drawn in the path too, and only
//! there does another program find them.

use std::sync::Arc;

use diacraft_doc::{Shape, Sheet, Value};

use super::{GeoEdit, cell_number, has_equations};
use crate::write::elements::geometry::flat::is_flat;
use crate::write::elements::geometry::outline_on;
use crate::write::elements::geometry::shown::stand_in;
use crate::write::markup::lengths::same;
use crate::write::styling;

/// How far apart two numbers of a path may be and be one place, in the view box of 21600 that both paths are made in (half a millionth of the shape's side).
const SAME_PLACE: f64 = 0.01;

/// **The definition a resize alone names**: the shape has a linear gradient of DiaCraft's to say, its cells are as they were, and its new box gives another name than its old one.
/// `None` otherwise, and while the cells are still the stand-in of a gradient the file holds: that one is the file's and is kept, and LibreOffice lays it out on the new box as DiaCraft does.
pub(super) fn box_restyle(old: &Shape, new: &Shape) -> Option<styling::fx::Fill> {
    let is = styling::fx::fill_of(&new.sheet).filter(styling::fx::Fill::is_gradient)?;
    let was = styling::fx::fill_of(&old.sheet)?;
    (was != is && styling::fx::fill_of_cells(&old.sheet) == styling::fx::fill_of_cells(&new.sheet)).then_some(())?;
    (!is_files_own(new)).then_some(is)
}

/// Whether the cells of `new` are still the stand-in of a gradient the file holds, as the reader made them: that gradient is the file's.
pub(crate) fn is_files_own(new: &Shape) -> bool {
    let held = new.ext.get().map_or(&[][..], |e| e.odf.held.as_slice());
    let stamp = diacraft_doc::fill_style_stamp(&new.sheet);
    diacraft_doc::held_fill_attr(held, "fill-gradient-name").is_some_and(|(value, _)| value.stamp == Some(stamp))
        || diacraft_doc::held_fill_attr(held, "fill").is_some_and(|(value, kind)| kind == "gradient" && value.stamp == Some(stamp))
}

/// Whether a resize or another rounding may leave the shape with another outline than the frame of its element stretches the file's path to: the size or the rounding is another, and the shape has no
/// equation and no modifier, by which an element works its outline out itself. A group draws by its members.
pub(crate) fn may_outgrow_its_path(old: &Shape, new: &Shape) -> bool {
    new.children.is_empty() && (is_resized(&old.sheet, &new.sheet) || is_rounded_anew(&old.sheet, &new.sheet)) && !has_equations(&new.sheet)
}

/// **The edit of the outline that a resize or another rounding alone makes** of a custom shape of the file (`None`: the frame stretches the outline to what the shape draws). The path that a save writes
/// for the shape as the file has it is held against the path for the shape as it is now, both in the view box, which the frame stretches: where they differ, the path of the file is no longer the
/// shape's. An outline that no path says stays as it is.
pub(crate) fn resized_outline(old: &Sheet, new: &Arc<Sheet>, steps: &mut u64) -> Option<GeoEdit> {
    let rows = |sheet: &Sheet| sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").map(|s| s.rows.len()).fold(0, usize::saturating_add);
    *steps = steps.saturating_add(rows(old) as u64).saturating_add(rows(new) as u64);
    let (was, now) = (path_of(old)?, path_of(new)?);
    (!is_one_path(&was, &now)).then(|| GeoEdit { sheet: Arc::clone(new), outline: true, modifiers: Vec::new() })
}

/// The path that a save writes for the shape, **by one way of writing whatever the shape is**: an ellipse has two texts, and the one is no change of the other. A flat shape has the outline that stands
/// for its rows.
fn path_of(sheet: &Sheet) -> Option<String> {
    match outline_on(sheet, None) {
        Ok(outline) => Some(outline.path),
        Err(_) => is_flat(sheet).then(|| stand_in(sheet).to_owned()),
    }
}

/// Whether the width or the height of a shape is another number in `new` than in `old`.
pub(crate) fn is_resized(old: &Sheet, new: &Sheet) -> bool {
    let number = |sheet: &Sheet, name: &str| sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number);
    ["Width", "Height"].into_iter().any(|name| number(old, name).zip(number(new, name)).is_some_and(|(was, now)| !same(was, now)))
}

/// Whether the corners of a shape are rounded by another radius in `new` than in `old`. (One of no radius has sharp ones.)
fn is_rounded_anew(old: &Sheet, new: &Sheet) -> bool {
    cell_number(old, "Rounding").zip(cell_number(new, "Rounding")).is_some_and(|(was, now)| !same(was, now))
}

/// Whether two texts of `draw:enhanced-path` have the same commands and draw to the same places ([`SAME_PLACE`]).
fn is_one_path(a: &str, b: &str) -> bool {
    let number = |token: &str| token.parse::<f64>().ok();
    let one = |(p, q): (&str, &str)| p == q || number(p).zip(number(q)).is_some_and(|(p, q)| (p - q).abs() <= SAME_PLACE);
    a.split_ascii_whitespace().count() == b.split_ascii_whitespace().count() && a.split_ascii_whitespace().zip(b.split_ascii_whitespace()).all(one)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/own/resized/tests.rs"]
mod tests;
