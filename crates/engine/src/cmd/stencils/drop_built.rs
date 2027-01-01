//! The drop of a master that stands for a group a rule builds (`shape.drop`).

use serde_json::{Value, json};

use crate::error::{Result, bad};
use crate::stencil;
use crate::{Session, undo_label};

/// The drop of a master that stands for a group a rule builds (`shape.drop`): the group is placed at (`x`, `y`) paper inches on `page`, in one undo step, and
/// no shape of the master is placed → `{id, master: null, built, page, width, height}`.
pub(in crate::cmd) fn drop_built(s: &mut Session, group: &'static stencil::BuiltGroup, page: u32, (x, y): (f64, f64)) -> Result<Value> {
    const ID: &str = "shape.drop";
    if s.document().and_then(|doc| doc.page(page)).is_none() {
        return Err(bad(ID, format!("there is no page {page}")));
    }
    let (above, follow) = (s.id_floor(page), s.apply_theme_to_new_shapes());
    let k = s.document().map_or(1.0, |doc| crate::draw::units_per_inch(doc, page));
    let made = s.edit(undo_label::DROP_ON_PAGE, |doc| {
        let made = (group.build)(doc, page, (x * k, y * k), k, above).map_err(|p| p.into_engine(ID))?;
        crate::draw::layers::join_active(doc, page, made.id).map_err(|p| p.into_engine(ID))?;
        crate::draw::fit_page(doc, page, &[made.id]).map_err(|p| p.into_engine(ID))?;
        // The group takes the page's theme, or keeps its own look.
        crate::theme::new_shapes(doc, page, &[made.id], follow).map_err(|p| p.into_engine(ID))?;
        Ok(made)
    })?;
    s.note_id(page, made.highest);
    Ok(json!({ "id": made.id, "master": null, "built": group.id, "page": page, "width": made.width, "height": made.height }))
}
