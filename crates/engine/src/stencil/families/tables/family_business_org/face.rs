//! The face of a position's words: the group's own and its `name` member's ask the page's theme for it themselves, each on its own sheet.
//!
//! A card is a group and follows no style (of `docs/commands/themes.md`), and a member follows the `Theme` style only where a command linked it. So a face left to the styles
//! would be the theme's on one of the two and the drawing's own on the other. Asked for the same way on both, it is one face however the card came to the page.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Shape, Sheet, Value};

use super::spec::{Look, Org};
use crate::stencil::hooks::org::band;
use crate::stencil::put;

/// Has the words of the position `shape` ask the page's theme for their face: the group's (the title, and the one line of a Staff) and the `name` member's, which the band holds. Nothing for a master that is
/// no position, and nothing for a Compact card, whose two words are members that follow the theme alike.
pub(super) fn ask_the_theme(org: &Org, shape: &mut Shape) {
    if !org.kind.is_position() || org.look == Look::Compact {
        return;
    }
    themed_face(Arc::make_mut(&mut shape.sheet));
    let Some(held) = band(org.look, org.kind).and_then(|at| shape.children.get_mut(at)) else { return };
    if let Some(name) = Arc::make_mut(held).children.get_mut(0) {
        themed_face(Arc::make_mut(&mut Arc::make_mut(name).sheet));
    }
}

/// Gives a sheet the numbers of the `Theme` style that say which theme it reads (the page's), and `THEMEVAL()` for the `Font` of each of its character rows. It holds the theme's marker, as a style's themed
/// cells do: with no theme it reads the root style's face, as a row with no `Font` does. The Asian and the complex face stay the styles': no theme answers them.
fn themed_face(sheet: &mut Sheet) {
    for (name, value) in crate::theme::selection_numbers() {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
    }
    for held in sheet.sections.iter_mut().filter(|section| section.name.as_str() == "Character") {
        for row in Arc::make_mut(held).rows.iter_mut() {
            put(&mut Arc::make_mut(row).cells, "Font", Cell::with_formula("THEMEVAL()", Some(Value::from_text("Themed"))));
        }
    }
}
