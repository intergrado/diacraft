//! Which shapes of the file are groups, and which are connectors, by their element.

use diacraft_doc::Shape;

use super::Pair;
use super::classify_shape::is_outlined;
use crate::ext::tier3::Natives;
use crate::write::elements::own;

impl Pair<'_> {
    /// Whether the element of the shape is a group's, a `draw:g`. **A shape that says it is a group, lists no member and draws something is written as the plain shape it draws** ([`own::is_drawn_group`]).
    /// DiaCraft's data on the style of that element says the type, and the style of a `draw:g` holds no such data. Such a shape is edited as any plain one.
    pub(super) fn is_group(&self) -> bool {
        let shape = self.base.shape;
        own::is_drawn_group(shape) || (own::is_group(shape) && !self.in_file)
    }

    /// Whether the element of the shape is a connector's, a `draw:connector`, once the page is saved: the file's own, or a line that the save makes one ([`Pair::becomes_connector`]).
    pub(super) fn is_connector(&self) -> bool {
        is_held_as_connector(self.base.shape, self.natives.as_ref()) || self.becomes_connector()
    }

    /// Whether the save makes a `draw:connector` of the `draw:line` that the file has the shape as: the model glues an end of it to a shape, and a line has no attribute that names one.
    pub(super) fn becomes_connector(&self) -> bool {
        self.glue.iter().any(|end| matches!(end, Some(Some(_)))) && is_held_as_line(self.base.shape, self.natives.as_ref())
    }
}

/// Whether the file has `shape` as a `draw:connector`. The reader gives each a route, by which it is told; **a line that is glued and holds no route** is written as one too, and the data that takes the
/// route from it says so (`natives`).
pub(super) fn is_held_as_connector(shape: &Shape, natives: Option<&Natives>) -> bool {
    // (A route is a segment's: a shape with no ends, or a dimension line, holds the cell only where a person wrote it into its sheet, and its element stays what it is.)
    let routed = || shape.sheet.cell("ShapeRouteStyle").is_some() && !crate::read::is_dimension_line(&shape.sheet);
    own::is_segment(shape) && (routed() || natives.is_some_and(|natives| natives.connector))
}

/// Whether the file has `shape` as a `draw:line`: a shape with two ends that is no group, no connector, no dimension line and no outline that it draws (`natives`).
pub(super) fn is_held_as_line(shape: &Shape, natives: Option<&Natives>) -> bool {
    own::is_segment(shape)
        && !own::is_drawn_group(shape)
        && !is_held_as_connector(shape, natives)
        && !is_outlined(natives)
        && !crate::read::is_dimension_line(&shape.sheet)
}
