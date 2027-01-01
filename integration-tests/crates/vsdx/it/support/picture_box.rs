//! The four cells of a picture's box, which a save adds to a shape with a picture that states none: what a test takes off the shapes it read before it compares them with those that were saved.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Shape, ShapeList, Value};

/// Each cell, with the size of the shape that its number is, if it is one.
const BOX: [(&str, Option<&str>); 4] = [("ImgOffsetX", None), ("ImgOffsetY", None), ("ImgWidth", Some("Width")), ("ImgHeight", Some("Height"))];

/// `read`, the shapes a written file reads as, without the cells of a picture's box that the shape of its `ID` in `held` lacks. Each one that is taken off is asked to say what DiaCraft
/// draws with: 0 for an offset and the size of the shape for a length.
#[track_caller]
pub(crate) fn without_the_added_box(read: &ShapeList, held: &ShapeList) -> ShapeList {
    let mut shapes = Vec::new();
    for shape in read.iter() {
        let Some(was) = held.iter().find(|was| was.id == shape.id) else {
            shapes.push(Arc::clone(shape));
            continue;
        };
        let mut own = Shape::clone(shape);
        own.children = without_the_added_box(&shape.children, &was.children);
        let added: Vec<_> = BOX.iter().filter(|(name, _)| own.foreign.is_some() && was.sheet.cell(name).is_none()).collect();
        for (name, size) in added {
            let Some(said) = own.sheet.cell(name).and_then(number) else { continue };
            let wanted = size.and_then(|size| own.sheet.cell(size)).and_then(number).unwrap_or(0.0);
            assert_eq!(said, wanted, "{name} of shape {}", shape.id);
            own.counted_sheet().remove_cell(&CellAddr::direct(name));
        }
        shapes.push(Arc::new(own));
    }
    ShapeList::from_vec(shapes)
}

fn number(cell: &Cell) -> Option<f64> {
    cell.value.as_ref().and_then(Value::number)
}
