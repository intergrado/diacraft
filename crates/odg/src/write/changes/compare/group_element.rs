//! Which shapes of the file are groups, and which are connectors, by their element.

use super::Pair;
use crate::write::elements::own;

impl Pair<'_> {
    /// Whether the element of the shape is a group's, a `draw:g`. **A shape that says it is a group, lists no member and draws something is written as the plain shape it draws** ([`own::is_drawn_group`]).
    /// DiaCraft's data on the style of that element says the type, and the style of a `draw:g` holds no such data. Such a shape is edited as any plain one.
    pub(super) fn is_group(&self) -> bool {
        let shape = self.base.shape;
        own::is_drawn_group(shape) || (own::is_group(shape) && !self.in_file)
    }

    /// Whether the element of the shape is a connector's, a `draw:connector`. The reader gives each a route, by which it is told; **a line that is glued and holds no route** is written as one too, and the
    /// data that takes the route from it says so.
    pub(super) fn is_connector(&self) -> bool {
        let shape = self.base.shape;
        !own::is_drawn_group(shape)
            && (shape.sheet.cell("ShapeRouteStyle").is_some() || self.natives.as_ref().is_some_and(|natives| natives.connector))
    }
}
