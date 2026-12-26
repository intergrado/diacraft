//! The kinds of the fields the items of a data graphic read, asked of the shapes of the drawing.

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, SectionKey, ShapeRef};

use super::{braced, field_named};
use crate::draw::data_graphic::definition::{Item, ItemType};
use crate::draw::data_graphic::page;
use crate::draw::shapedata::Kind;

/// What kind of field an item's field is, for the text of a Color by Value row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::draw::data_graphic) enum FieldKind {
    /// A number or a currency field.
    Number,
    /// Any other field.
    Other,
    /// No shape of the drawing holds the field, or the field is no label in braces.
    Unknown,
}

/// What kind of field each item of `items` reads, on the shapes of the drawing and in the order of the items: the first shape that holds a field of its label says. The character after
/// the field in the text of a colour item is the field's kind, `A` for a text field and `0` for a number field, in either method. An item that is no
/// Color by Value, or whose field is no label in braces, is of no known kind. The shapes are read once for all the items.
pub(in crate::draw::data_graphic) fn field_kinds(doc: &Document, items: &[Item]) -> Vec<FieldKind> {
    let mut kinds = vec![FieldKind::Unknown; items.len()];
    let colouring = items.iter().enumerate().filter(|(_, item)| item.kind == ItemType::ColorByValue);
    let mut wanted: Vec<(usize, &str)> = colouring.filter_map(|(at, item)| Some((at, braced(&item.field)?))).collect();
    for on_page in doc.pages.iter() {
        if wanted.is_empty() {
            break;
        }
        ask_page(doc, on_page.id, on_page.shapes.len(), &mut wanted, &mut kinds);
    }
    kinds
}

/// Asks the shapes of a page, of which `tops` are its own, in drawing order, what the fields still `wanted` are, until each is known or the shapes are all asked.
fn ask_page(doc: &Document, page_id: u32, tops: usize, wanted: &mut Vec<(usize, &str)>, kinds: &mut [FieldKind]) {
    let mut stack: Vec<ShapeRef> =
        (0..tops).rev().filter_map(|i| u32::try_from(i).ok()).map(|i| ShapeRef { owner: Owner::Page(page_id), path: vec![i] }).collect();
    let mut visits = 0_usize;
    while !wanted.is_empty()
        && let Some(at) = stack.pop()
    {
        visits += 1;
        if visits > MAX_SHAPES_PER_PAGE {
            break;
        }
        let Some(shape) = doc.shape(&at).filter(|s| !s.del) else { continue };
        let may_hold = shape.master.is_some() || shape.master_shape.is_some() || shape.sheet.section(&SectionKey::new("Property", None)).is_some();
        if may_hold && !page::is_member(doc, shape) {
            crate::tally::draw::kind_shape_read();
            if let Ok(listed) = crate::draw::shapedata::read_at(doc, &at) {
                wanted.retain(|&(item, label)| {
                    let Some(found) = field_named(&listed.fields, label) else { return true };
                    let number = found.known && matches!(found.kind, Kind::Number | Kind::Currency);
                    if let Some(kind) = kinds.get_mut(item) {
                        *kind = if number { FieldKind::Number } else { FieldKind::Other };
                    }
                    false
                });
            }
        }
        if at.path.len() < MAX_SHAPE_DEPTH {
            stack.extend((0..shape.children.len()).rev().filter_map(|i| u32::try_from(i).ok()).map(|i| at.child(i)));
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data_graphic/host/field_kinds/tests.rs"]
mod tests;
