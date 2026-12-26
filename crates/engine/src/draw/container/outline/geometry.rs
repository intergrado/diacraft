//! Writing the outline of a container: every command that draws one anew ends here.

use std::sync::Arc;

use diacraft_doc::{Owner, Section, ShapeRef};

use super::super::lane_mark;
use crate::draw::{Problem, shape_mut};
use crate::stencil::container::Side;
use crate::stencil::theme_call::fill_the_body;

/// Puts `outline` in place of the `Geometry` sections of the container at a place of a page, where the first of them was. A lane of a BPMN pool gets its multi-instance mark
/// after it, for the title it has on `title` (its side and its depth) and the size it is drawn in.
pub(super) fn put(
    doc: &mut diacraft_doc::Document,
    (page, path): (u32, &[u32]),
    outline: Vec<Section>,
    title: (Side, f64),
    size: (f64, f64),
) -> Result<(), Problem> {
    let mark = lane_mark::of(doc, &ShapeRef { owner: Owner::Page(page), path: path.to_vec() }, outline.len(), title, size);
    let shape = shape_mut(doc, page, path).ok_or_else(|| Problem::failed("a shape went away"))?;
    let mut counted = shape.counted_sheet();
    let place = counted.sheet.sections.iter().position(|s| s.name.as_str() == "Geometry").unwrap_or(counted.sheet.sections.len());
    counted.retain_sections(|s| s.name.as_str() != "Geometry");
    let place = place.min(counted.sheet.sections.len());
    let fill = counted.sheet.cell("FillForegnd").cloned();
    for (n, mut section) in outline.into_iter().enumerate() {
        if let Some(fill) = &fill {
            fill_the_body(&mut section, fill);
        }
        counted.insert_section(place + n, Arc::new(section));
    }
    lane_mark::set(&mut counted, mark);
    Ok(())
}
