//! The sample that a drop of a line pattern shows. The dashes of a pattern's master have no weight, so that they take the weight of the line that wears the pattern. A dropped sample of
//! a pattern of dashes and dots is a group, whose dashes are drawn at the weight that its group holds.

use diacraft_doc::{Cell, CellAddr, Document, ShapeRef};

use crate::draw::{Problem, require_shape, shape_mut};
use crate::stencil::MasterSpec;

/// The member of a line pattern's master that holds its dashes.
const DASHES: &str = "Dashes";

/// Writes on the member of the new shape `id` of `page` that holds the dashes of `spec` the weight that the master's group holds. A shape of one piece, a pattern of dots and every other master
/// are left as they are.
pub(super) fn weigh(doc: &mut Document, page: u32, id: u32, spec: &MasterSpec) -> Result<(), Problem> {
    if !spec.id.starts_with("line-patterns.") {
        return Ok(());
    }
    let at = require_shape(doc, page, id)?;
    let Some((member, weight)) = dashes(doc, &at) else { return Ok(()) };
    let shape = shape_mut(doc, page, &at.child(member).path).ok_or_else(|| Problem::failed("the new shape went away"))?;
    shape.counted_sheet().set_cell(&CellAddr::direct("LineWeight"), weight).map_err(|e| Problem::failed(e.to_string()))?;
    Ok(())
}

/// The place of the dashes among the members of the shape at `at`, and the weight of the group of its master.
fn dashes(doc: &Document, at: &ShapeRef) -> Option<(u32, Cell)> {
    let shape = doc.shape(at)?;
    let group = doc.master(shape.master?)?.shapes.get(0)?;
    let held = group.children.iter().find(|member| member.name_u.as_deref() == Some(DASHES))?;
    let member = shape.children.iter().position(|child| child.master_shape == Some(held.id))?;
    Some((u32::try_from(member).ok()?, group.sheet.cell("LineWeight")?.clone()))
}
