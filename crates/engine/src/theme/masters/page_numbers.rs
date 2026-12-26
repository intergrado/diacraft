//! A group that follows the `Theme` style for a part of its look says itself that it reads the page's theme (`docs/commands/themes.md`).
//!
//! The style says so for a shape by 65534 in the cells that select a theme. A shape has them by one of its three links, and a group that is linked for what its members read of it alone may have them by
//! none: it would then select no theme, and its line would be black under each. So the group holds the numbers itself.

use diacraft_doc::{Cell, CellAddr, Document, Owner, Shape, ShapeRef, SheetRef, Value};

use crate::draw::Problem;
use crate::draw::worked::Worked;
use crate::formatting::draws_own_figure;
use crate::theme::style::{FOLLOWS_PAGE, page_cells};

/// Has those of `groups` that draw nothing themselves, and link the style `theme` for a part of their look, read the theme of their page. A group that holds one of the cells already says itself what it
/// reads, and stays.
pub(in crate::theme) fn read_the_page(doc: &mut Document, groups: Vec<ShapeRef>, theme: u32) -> Result<(), Problem> {
    let open: Vec<ShapeRef> = {
        let worked = Worked::new(doc);
        groups
            .into_iter()
            .filter(|group| doc.shape(group).is_some_and(|shape| is_open(shape, group, theme)) && !draws_own_figure(&worked, group))
            .collect()
    };
    for group in open {
        let mut sheet = doc.counted_mut(&SheetRef::Shape(group)).ok_or_else(|| Problem::failed("a shape that the theme reaches is not there"))?;
        for name in page_cells() {
            sheet.set_cell(&CellAddr::direct(name), Cell::constant(Value::from_text(FOLLOWS_PAGE)))?;
        }
    }
    Ok(())
}

/// Whether the shape at `at` links the style `theme` for a part of its look and holds none of the cells that select a theme.
fn is_open(shape: &Shape, at: &ShapeRef, theme: u32) -> bool {
    let links = [shape.sheet.links.line, shape.sheet.links.fill, shape.sheet.links.text];
    let themed = links.iter().filter(|link| **link == Some(theme)).count();
    // The cells are of the family of the line. A group of the page in another one has them by that link, and is left with it: with numbers of its own it would read the page where the group round it is
    // locked with those of its theme.
    let has_them = matches!(at.owner, Owner::Page(_)) && at.path.len() > 1 && shape.sheet.links.line == Some(theme);
    (1..links.len()).contains(&themed) && !has_them && page_cells().all(|name| shape.sheet.cell(name).is_none())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/theme/masters/page_numbers/tests.rs"]
mod tests;
