//! The pictures as the drawing has them, for a drawing that becomes what the written file reads as.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, Media, Owner, Shape, ShapeList};

use super::super::hold::{put_on_master, put_on_page, rewrite_list};
use super::compared::Compared;

/// The pictures of the drawing that a save wrote in another form, by the page or the master and the `ID` of the shape that shows each.
#[derive(Debug, Default)]
pub(crate) struct Originals {
    pictures: HashMap<(Owner, u32), Original>,
}

/// A picture of the drawing, and the metafile that was written for it.
#[derive(Debug)]
struct Original {
    foreign: Arc<ForeignData>,
    written: Arc<[u8]>,
}

impl Originals {
    /// The shape `id` of `owner` shows `foreign`, for which `written` was written.
    pub(super) fn keep(&mut self, (owner, id): (Owner, u32), foreign: &Arc<ForeignData>, written: &Arc<[u8]>) {
        self.pictures.insert((owner, id), Original { foreign: Arc::clone(foreign), written: Arc::clone(written) });
    }

    /// `read`, what the written file reads as, with the pictures of the drawing that was saved: the drawing in the window keeps each as it was. `None` when the save changed none.
    pub(crate) fn put_back(&self, read: &Document) -> Option<Document> {
        if self.pictures.is_empty() {
            return None;
        }
        let (mut compared, mut steps, mut out) = (Compared::default(), 0, None);
        let mut rewritten = |owner: Owner, list: &ShapeList| {
            let mut change = |shape: &Shape| {
                let Original { foreign: original, written } = self.pictures.get(&(owner, shape.id))?;
                let (foreign, picture) = (shape.foreign.as_ref()?, original.picture.as_ref()?);
                let there = foreign.picture.as_ref()?;
                // (Another shape of the same `ID` shows another picture.)
                if !compared.are_the_same(written, &there.bytes) {
                    return None;
                }
                let media = Media { bytes: Arc::clone(&picture.bytes), ..Media::clone(there) };
                let own = ForeignData { attrs: original.attrs.clone(), picture: Some(Arc::new(media)), ..ForeignData::clone(foreign) };
                Some(Shape { foreign: Some(Arc::new(own)), ..Shape::clone(shape) })
            };
            rewrite_list(list, &mut change, &mut steps).ok().flatten()
        };
        for (at, page) in read.pages.iter().enumerate() {
            if let Some(shapes) = rewritten(Owner::Page(page.id), &page.shapes) {
                put_on_page(read, &mut out, at, shapes);
            }
        }
        for (at, master) in read.masters.iter().enumerate() {
            if let Some(shapes) = rewritten(Owner::Master(master.id), &master.shapes) {
                put_on_master(read, &mut out, at, shapes);
            }
        }
        out
    }
}
