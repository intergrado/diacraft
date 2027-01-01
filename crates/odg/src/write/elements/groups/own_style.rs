//! The automatic graphic style of its own that a group read from a file names, as the model writer writes it back with the group.

use diacraft_doc::{Shape, Sheet, Value};

use super::super::shapes::{AsRead, native_style_as};
use crate::read::values::names::Ns;
use crate::write::styling::stylemap::{GRAPHIC, Op, Val};
use crate::write::styling::{fx, held};

/// The cell of the shadow that the style says as `draw:shadow`.
const PATTERN: &str = "ShdwPattern";

/// Whether a group of the model was read with an automatic graphic style of its own (`draw:style-name`, held by the reader): the model writer writes that style back with the group, as
/// it writes a shape's, and the cells the style gives the group are the markup's.
///
/// **The one answer is [`AsRead::of_group`]'s**: the group names a style when its record is not `Ok(None)`, so a group whose name the writer refuses (a character XML
/// 1.0 does not allow) is a styled group, as the markup sees it (it refuses the save), and the document file and the markup never tell two groups apart.
pub(crate) fn names_a_style(shape: &Shape) -> bool {
    !matches!(AsRead::of_group(shape), Ok(None))
}

/// The cells of a group that its own style says (the model path: [`names_a_style`]): **the cells the reader reads back from the style the writer writes**, which are no data of DiaCraft's for
/// the group, and so no entry of the document file is made for them (`ext::docfile`). The same cells [`super::super::shapes`] writes natively for a shape of the file, but those a file's colour
/// or number spells back as they are (a cell with a formula, or a colour the file does not spell as the cell does, is carried beside the style, as an entry says), **and but the pattern of a shadow
/// that the style may say is hidden** ([`may_be_hidden`]).
pub(crate) fn style_cells(shape: &Shape) -> Vec<&'static str> {
    if !names_a_style(shape) {
        return Vec::new();
    }
    let (_, mut ops, mut names) = native_style_as(&shape.sheet, &[], true, true);
    held::graphic_ops_said(shape, false, &mut ops, &mut names);
    let carried = may_be_hidden(shape);
    names.retain(|name| {
        !(carried && *name == PATTERN) && shape.sheet.cells.get(*name).is_some_and(|cell| crate::ext::native::style_reproduced_read(name, cell))
    });
    names
}

/// The attributes of the group's own style, from its own cells, with **an inner shadow hidden, whatever gives its type**: `shown` is the sheet the shadow the group shows is
/// written from ([`crate::write::styling::shadow::shown`]).
pub(crate) fn style_ops(shape: &Shape, shown: &Sheet) -> Vec<Op> {
    let (_, mut ops, mut said) = native_style_as(&shape.sheet, &[], true, true);
    held::graphic_ops_said(shape, false, &mut ops, &mut said);
    if may_be_hidden(shape) && fx::inner_shadow(shown) && fx::shadow_on(shown) {
        for op in ops.iter_mut().filter(|op| op.prop == GRAPHIC && op.ns == Ns::Draw && op.local == "shadow") {
            op.val = Val::Text("hidden".to_owned());
        }
    }
    ops
}

/// Whether the group holds a shadow whose type is not the one that a visible shadow says (1), so that its page or its master may make it an inner one: the group has an entry of DiaCraft's document
/// file then, for its type or for its link to the master, and the entry carries the pattern, for the style may say another.
fn may_be_hidden(shape: &Shape) -> bool {
    let kind = shape.sheet.cell("ShapeShdwType");
    let says_outer = kind.and_then(|cell| cell.value.as_ref()).and_then(Value::number) == Some(1.0);
    let has_an_entry = kind.is_some() || shape.master.is_some() || shape.master_shape.is_some();
    fx::shadow_on(&shape.sheet) && !says_outer && has_an_entry
}
