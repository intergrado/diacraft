//! The pictures a master takes to another drawing. A preview of an embedded object cannot stand in for that object.

mod rows;

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, Master};
use diacraft_opc::name::fold;

use super::Refusal;
use super::meter::Meter;
use crate::draw::pictures::Pictures;
use rows::PictureRows;

/// One index for all the masters of the same stencil, one pool of pictures for the drawing.
#[derive(Default)]
pub(super) struct PictureCopy {
    target: Option<Pictures>,
    incoming: PictureRows,
    saved: PictureRows,
}

/// The copy of each shape's picture data, by the source's allocation.
pub(super) type PictureMap = HashMap<usize, Arc<ForeignData>>;

impl PictureCopy {
    /// The master keeps its picture attributes. The drawing gives the bytes a name and its writer gives the master a relationship.
    pub(super) fn plan(
        &mut self,
        doc: &Document,
        from: &Document,
        master: &Master,
        pictures: &[Arc<ForeignData>],
        meter: &mut Meter,
    ) -> Result<PictureMap, Refusal> {
        let mut mapped = PictureMap::new();
        if pictures.is_empty() {
            return Ok(mapped);
        }
        self.incoming.index(from, meter)?;
        let part = master.part_name.as_deref().map(fold);
        for data in pictures {
            let media = data.picture.as_ref().ok_or(Refusal::Pictures(1))?;
            if let Some(id) = data.rel_id.as_deref()
                && !self.incoming.direct(part.as_deref(), id, media)
            {
                return Err(Refusal::Pictures(1));
            }
            let target = match &mut self.target {
                Some(target) => target,
                None => self.target.insert(Pictures::of(doc).map_err(|why| Refusal::Picture(why.message))?),
            };
            let picture = target.take_stencil_picture(media).map_err(|why| Refusal::Picture(why.message))?;
            let given = ForeignData { rel_id: None, picture: Some(picture), ..ForeignData::clone(data) };
            mapped.insert(Arc::as_ptr(data) as usize, Arc::new(given));
        }
        Ok(mapped)
    }

    /// A VSDX save gives the master a relationship to each picture. Its local id is no part of the master's identity.
    pub(super) fn same_shapes(&mut self, doc: &Document, held: &Master, planned: &Master, meter: &mut Meter) -> Result<bool, Refusal> {
        if held.shapes == planned.shapes {
            return Ok(true);
        }
        let Some(part) = held.part_name.as_deref().filter(|_| self.target.is_some()) else { return Ok(false) };
        self.saved.index(doc, meter)?;
        self.saved.matches(&fold(part), &held.shapes, &planned.shapes, meter, 1)
    }
}
