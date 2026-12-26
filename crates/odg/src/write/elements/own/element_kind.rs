//! Which kind of element a shape is in the file.

use diacraft_doc::{Shape, ShapeType};

use super::super::groups::holds_text;

/// Whether the shape is a segment: a one-dimensional shape that is written as a line or a connector between its two ends. One that holds shapes of its own is written as a group, whose entry in DiaCraft's
/// document file keeps its ends.
pub(crate) fn is_segment(shape: &Shape) -> bool {
    !is_drawn_group(shape) && shape.sheet.cell("BeginX").is_some()
}

/// Whether the shape is a group of the file, a `draw:g`: one that says so, and one of any other type that holds shapes, whose type its entry in DiaCraft's document file keeps.
pub(crate) fn is_group(shape: &Shape) -> bool {
    shape.kind == ShapeType::Group || !shape.children.is_empty()
}

/// Whether the shape is a group with nothing in it: no shape, no figure and no words of its own. Its element is a `draw:g` that holds no shape, so nothing in the markup says where it is, and its entry in
/// DiaCraft's document file holds its frame. A group with no members that draws something is written as the shape it draws.
pub(crate) fn is_empty_group(shape: &Shape) -> bool {
    let draws = |section: &diacraft_doc::Section| section.name.as_str() == "Geometry" && !section.del;
    shape.kind == ShapeType::Group && shape.children.is_empty() && !holds_text(shape) && !shape.sheet.sections.iter().any(|s| draws(s))
}

/// Whether the shape is written as a `draw:g`: it holds shapes, or is a group with nothing in it.
pub(crate) fn is_drawn_group(shape: &Shape) -> bool {
    !shape.children.is_empty() || is_empty_group(shape)
}

/// Whether a group stands nowhere on the page by its markup: every shape inside it, at any depth, is a group with nothing in it. The look ends at the first shape that is none.
pub(crate) fn stands_nowhere(group: &Shape) -> bool {
    let mut stack: Vec<&Shape> = vec![group];
    while let Some(shape) = stack.pop() {
        if !is_drawn_group(shape) {
            return false;
        }
        stack.extend(shape.children.iter().map(|member| &**member));
    }
    true
}
