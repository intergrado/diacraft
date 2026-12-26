//! Direct links to pictures, as distinct from an object's preview, in a stencil or saved drawing.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Media, Shape, ShapeList, VsdxHeld};
use diacraft_opc::name::{fold, resolve};

use super::{Meter, Refusal};

const IMAGE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";

#[derive(Default)]
pub(super) struct PictureRows {
    source: Option<Arc<VsdxHeld>>,
    /// The relationships the reader kept, by part and id. Only a direct image relationship has a target here.
    rows: HashMap<String, HashMap<Arc<str>, Option<String>>>,
}

impl PictureRows {
    /// Compare each shape with its own children checked separately. Only a direct picture can lose a relationship id.
    pub(super) fn matches(&self, part: &str, held: &ShapeList, planned: &ShapeList, meter: &mut Meter, depth: usize) -> Result<bool, Refusal> {
        if depth > MAX_SHAPE_DEPTH || held.len() != planned.len() {
            return Ok(false);
        }
        for (before, after) in held.iter().zip(planned.iter()) {
            meter.charge(1)?;
            let mut copy = Shape::clone(before);
            if let Some(data) = &mut copy.foreign
                && data.is_picture()
                && let (Some(id), Some(media)) = (data.rel_id.as_deref(), &data.picture)
                && self.direct(Some(part), id, media)
            {
                let saved = Arc::make_mut(data);
                saved.rel_id = None;
                // A new bitmap relationship can supply a missing CompressionType. Only undo that addition if
                // the writer reproduces every saved attribute from the incoming picture.
                if saved.attr("CompressionType").is_some()
                    && let Some(incoming) = &after.foreign
                    && incoming.attr("CompressionType").is_none()
                    && let Some(media) = &incoming.picture
                    && saved.attrs == diacraft_vsdx::with_picture_compression(&incoming.attrs, media)
                {
                    saved.attrs = incoming.attrs.clone();
                }
            }
            copy.children = after.children.clone();
            if copy != **after
                || ((!before.children.is_empty() || !after.children.is_empty())
                    && !self.matches(part, &before.children, &after.children, meter, depth + 1)?)
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// A VSDX reader leaves out the ordinary row to a loaded picture. An object with a preview always keeps its row, even if the shape calls it a bitmap.
    pub(super) fn direct(&self, part: Option<&str>, id: &str, media: &Media) -> bool {
        let Some(part) = part else { return false };
        match self.rows.get(part).and_then(|by_id| by_id.get(id)) {
            None => true,
            Some(target) => target.as_deref().is_some_and(|name| name.eq_ignore_ascii_case(&media.part)),
        }
    }

    /// The rows for one file, built once per batch. Two rows of the same id leave the target uncertain.
    pub(super) fn index(&mut self, from: &Document, meter: &mut Meter) -> Result<(), Refusal> {
        let Some(held) = &from.vsdx else {
            self.source = None;
            self.rows.clear();
            return Ok(());
        };
        if self.source.as_ref().is_some_and(|current| Arc::ptr_eq(current, held)) {
            return Ok(());
        }
        self.rows.clear();
        meter.charge(held.rels.len())?;
        for row in &held.rels {
            meter.charge(row.source.len() / 32 + row.id.len() / 32 + row.target.len() / 32)?;
            let target = if !row.external && &*row.kind == IMAGE { resolve(&row.source, &row.target) } else { None };
            self.rows.entry(fold(&row.source)).or_default().entry(Arc::clone(&row.id)).and_modify(|t| *t = None).or_insert(target);
        }
        self.source = Some(Arc::clone(held));
        Ok(())
    }
}
