//! The colors of BPMN in Color on a shape, an edge and a label: `#` and six hexadecimal digits, in any case.
//!
//! A value of another form, and an attribute of the namespace that no rule reads, is a setting of another program's that the drawing cannot use. So is the older form that some tools
//! write, with attributes of a namespace of their own.

use diacraft_container::xml::El;

use super::Reader;
use crate::names::{COLOR, Colored, FILL, Holder, LINE, Space, TEXT, color, is_foreign};
use crate::write::model::Look;

impl<'a> Reader<'a> {
    /// Puts the colors of `el`, an element of a diagram, into `look`. Its declarations are in scope.
    pub(super) fn colors(&mut self, el: &'a El, on: Colored, look: &mut Look) {
        for (name, value) in &el.attrs {
            let Some((prefix, local)) = name.split_once(':') else { continue };
            if self.names.space_of(prefix) != Space::Color || is_foreign(COLOR, Holder::Attribute { on, name: local, value }) {
                continue;
            }
            match local {
                FILL => look.fill = color(value),
                LINE => look.line = color(value),
                TEXT => look.text = color(value),
                _ => {}
            }
        }
    }
}
