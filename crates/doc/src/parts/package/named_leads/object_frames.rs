//! The frames of objects in a drawing read from an OpenDocument file: an embedded document, a chart, a table or the like, whose element the shape keeps as markup.

use crate::held::odf::TableMark;
use crate::parts::shape::{Shape, ShapeType};
use crate::sheet::raw::{RawNode, local_name};

/// The local names of the elements that make a frame an object. **The local name decides, and no namespace**: a drawing keeps an element's name as written and may have lost the declaration that bound
/// its prefix.
pub const OBJECT_ELEMENTS: [&str; 6] = ["object", "object-ole", "applet", "plugin", "floating-frame", "table"];

/// Whether `shape` is a frame round an object: its element is among the children the shape keeps of its file.
pub fn is_object_frame(shape: &Shape) -> bool {
    let is_object = |node: &RawNode| matches!(node, RawNode::Element(element) if OBJECT_ELEMENTS.contains(&local_name(&element.name)));
    shape.ext.get().is_some_and(|data| data.odf.kept.kept.iter().any(|placed| is_object(&placed.node)))
}

/// Whether `shape` stands for such a frame in the drawing: a `Foreign` shape round an object, or the group of a table, which keeps the frame's table and picture.
pub(super) fn stands_for_an_object(shape: &Shape) -> bool {
    let table = || shape.ext.get().is_some_and(|data| TableMark::of(&data.odf).is_some());
    is_object_frame(shape) && (shape.kind == ShapeType::Foreign || table())
}
