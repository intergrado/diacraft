//! The containers of the gallery that are drawn by a design: which member holds the title, and at which side.

use diacraft_doc::{Shape, ShapeType, Value};

use super::word_of;
use crate::stencil::container::designs::{self, PART_ROW, TITLE_PART};
use crate::stencil::container::{HEADING_ROW, STYLE_ROW, Side};

/// The place of the title among the members of `shape`, and the side it is at. `None` for a shape that no design draws.
pub(super) fn title_of(shape: &Shape) -> Option<(u32, Side)> {
    if shape.kind != ShapeType::Group || shape.master.is_some() || designs::find(word_of(&shape.sheet, STYLE_ROW)?.trim()).is_none() {
        return None;
    }
    let place = shape.children.iter().position(|member| !member.del && word_of(&member.sheet, PART_ROW) == Some(TITLE_PART))?;
    let side = word_of(&shape.sheet, HEADING_ROW).and_then(|held| Value::from_text(held).number());
    Some((u32::try_from(place).ok()?, Side::from_number(side.unwrap_or(0.0))))
}
