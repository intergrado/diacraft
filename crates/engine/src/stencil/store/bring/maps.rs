//! The styles, colours and pictures of a copy in the target drawing.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use diacraft_doc::{Links, MAX_SHAPE_DEPTH, Shape, ShapeList};

use super::meter::Meter;
use super::pictures::PictureMap;
use super::{Masters, Refusal, StyleMap, remap_sheet, without};

/// The styles, colours and pictures of a copy in the target drawing.
pub(super) struct Maps {
    pub(super) styles: StyleMap,
    pub(super) colours: HashMap<u32, u32>,
    /// Whether any colour number changes.
    pub(super) recolours: bool,
    pub(super) pictures: PictureMap,
}

impl Maps {
    /// The link as the copy has it.
    fn link(&self, link: Option<u32>) -> Option<u32> {
        match link {
            None => None,
            Some(0) => Some(0),
            Some(id) => self.styles.get(&id).copied().flatten(),
        }
    }

    pub(super) fn links(&self, links: Links) -> Links {
        Links { line: self.link(links.line), fill: self.link(links.fill), text: self.link(links.text) }
    }

    /// Whether the copy keeps every link and colour and has no pictures to bring.
    pub(super) fn is_identity(&self, roots: &BTreeSet<u32>) -> bool {
        self.pictures.is_empty() && !self.recolours && roots.iter().all(|r| self.link(Some(*r)) == Some(*r))
    }

    /// The shapes of `list` as the copy has them: each shape that a picture, a link, a colour or the loss of its master changes is a new `Arc`, every other is shared.
    pub(super) fn remap_list(&self, list: &ShapeList, meter: &mut Meter, depth: usize, masters: Masters) -> Result<Option<ShapeList>, Refusal> {
        if depth > MAX_SHAPE_DEPTH {
            return Ok(None);
        }
        let mut changed = false;
        let mut out: Vec<Arc<Shape>> = Vec::with_capacity(list.len());
        for shape in list.iter() {
            meter.charge(1)?;
            let sheet = remap_sheet(&shape.sheet, self.links(shape.sheet.links), self.recolours.then_some(&self.colours), meter)?;
            let children = if shape.children.is_empty() { None } else { self.remap_list(&shape.children, meter, depth + 1, masters)? };
            let loses_a_master = masters == Masters::TakenOut
                && (shape.master.is_some()
                    || shape.master_shape.is_some()
                    || shape.raw.get("Master").is_some()
                    || shape.raw.get("MasterShape").is_some());
            let picture = shape.foreign.as_ref().and_then(|f| self.pictures.get(&(Arc::as_ptr(f) as usize)));
            if Arc::ptr_eq(&sheet, &shape.sheet) && children.is_none() && !loses_a_master && picture.is_none() {
                out.push(Arc::clone(shape));
                continue;
            }
            changed = true;
            let mut copy = Shape::clone(shape);
            if masters == Masters::TakenOut {
                copy.master = None;
                copy.master_shape = None;
                copy.raw = without(&copy.raw, &["Master", "MasterShape"]);
            }
            if let Some(data) = picture {
                copy.foreign = Some(Arc::clone(data));
                copy.set_rel_source(None);
            }
            copy.sheet = sheet;
            if let Some(children) = children {
                copy.children = children;
            }
            out.push(Arc::new(copy));
        }
        Ok(changed.then(|| ShapeList::from_vec(out)))
    }
}
