//! The words of the Separator of UML Activity: a line up the page has no width that they could stand in, so their block is as wide as they are, and it stands on a white ground over the line.

use diacraft_doc::{Cell, CellAddr, Shape, Value};

use super::Words;
use crate::stencil::build::put_shape_cell as put;

/// The master.
pub(super) const ID: &str = "uml-activity.separator";

/// `TextBkgnd` of a white ground: the number of the colour in the table and 1.
const WHITE: &str = "2";

/// The block of the words: in the middle of the line, as wide as they are and as high as the line.
pub(super) fn words() -> Words {
    Words::centred(("Width*0.5".to_owned(), "Height*0.5".to_owned()), ("TEXTWIDTH(TheText)".to_owned(), "Height*1".to_owned()))
}

/// Puts the words of the Separator on a white ground; any other master, by its `id`, is left alone.
pub(super) fn give_a_ground(shape: &mut Shape, id: &str) {
    if id == ID {
        put(shape, &CellAddr::direct("TextBkgnd"), Cell::constant(Value::from_text(WHITE)));
    }
}
