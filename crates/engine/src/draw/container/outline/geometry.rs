//! Writing the outline of a container: every command that draws one anew ends here.

use std::sync::Arc;

use diacraft_doc::{Owner, Section, ShapeRef};

use super::super::lane_mark;
use crate::draw::{Problem, shape_mut};
use crate::stencil::container::Side;
use crate::stencil::plain;
use crate::stencil::theme_call::{fill_the_body, holds_a_colour_of_a_person, is_open_body};

/// Puts `outline` in place of the `Geometry` sections of the container at a place of a page, where the first of them was. A lane of a BPMN pool gets its multi-instance mark
/// after it, for the title it has on `title` (its side and its depth) and the size it is drawn in. A body that a person's colour filled stays filled in the outline drawn
/// anew, which the colour alone does not say for white, and the bar of the heading takes no fill then, so the box paints heading and body in one.
pub(super) fn put(
    doc: &mut diacraft_doc::Document,
    (page, path): (u32, &[u32]),
    mut outline: Vec<Section>,
    title: (Side, f64),
    size: (f64, f64),
) -> Result<(), Problem> {
    let mark = lane_mark::of(doc, &ShapeRef { owner: Owner::Page(page), path: path.to_vec() }, outline.len(), title, size);
    let shape = shape_mut(doc, page, path).ok_or_else(|| Problem::failed("a shape went away"))?;
    let mut counted = shape.counted_sheet();
    let place = counted.sheet.sections.iter().position(|s| s.name.as_str() == "Geometry").unwrap_or(counted.sheet.sections.len());
    let fill = counted.sheet.cell("FillForegnd").cloned();
    let by_a_person = holds_a_colour_of_a_person(counted.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").map(|s| &**s));
    counted.retain_sections(|s| s.name.as_str() != "Geometry");
    let place = place.min(counted.sheet.sections.len());
    let bar = outline.first().is_some_and(|section| plain_number(section, "NoLine") == Some(1.0));
    let body =
        if bar { outline.iter().skip(1).position(|section| section.cells.get("NoFill").is_some_and(is_open_body)).map(|at| at + 1) } else { None };
    for section in &mut outline {
        if by_a_person && section.cells.get("NoFill").is_some_and(is_open_body) {
            section.cells.put("NoFill", plain(0.0));
        } else if let Some(fill) = &fill {
            fill_the_body(section, fill);
        }
    }
    let filled_body = body.is_some_and(|at| outline.get(at).and_then(|section| number(section, "NoFill")) == Some(0.0));
    if filled_body
        && bar
        && let Some(heading) = outline.first_mut()
    {
        heading.cells.put("NoFill", plain(1.0));
    }
    for (n, section) in outline.into_iter().enumerate() {
        counted.insert_section(place + n, Arc::new(section));
    }
    lane_mark::set(&mut counted, mark);
    Ok(())
}

/// The number a cell of `section` holds by a plain value, with no formula.
fn plain_number(section: &Section, name: &str) -> Option<f64> {
    let cell = section.cells.get(name)?;
    if cell.formula.text().is_some() {
        return None;
    }
    cell.value.as_ref()?.number()
}

/// The number a cell of `section` holds, formula or not.
fn number(section: &Section, name: &str) -> Option<f64> {
    section.cells.get(name)?.value.as_ref()?.number()
}
