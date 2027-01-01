//! **A Windows metafile in the form of the file it is written in** (of `docs/commands/file.md`).
//!
//! A `.wmf` file says how large its picture is in a record of 22 bytes before the metafile. A VSDX file holds the metafile without the record and says the size in the attributes `MappingMode`, `ExtentX` and
//! `ExtentY`: other programs show a crossed box for one with the record. An `.odg` holds a `.wmf` file.
//!
//! * **It is the file's and not the drawing's**: [`for_vsdx`] and [`for_odg`] change the copy that is written, and [`Originals`] puts the pictures of the drawing back on one that becomes what the file
//!   reads as.
//! * A page or a master that no edit touched is written as the file holds it.
//! * A metafile whose records set no window is written as it is: the record is then all that says where it draws. So is the picture that stands for an object which the file holds already.

mod compared;
mod made;
mod originals;

pub(crate) use originals::Originals;

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, Owner, RawAttrs, Shape, ShapeList};

use super::hold::{put_on_master, put_on_page, rewrite_list, rewrite_shapes};
use super::untouched::{is_the_same, is_the_same_page};
use crate::draw::pictures::placeable::{self, Extents};
use compared::Compared;
use made::Made;

/// The attributes that say the size of a metafile, with the mapping mode that makes the extents hundredths of a millimetre.
const SIZE: [&str; 3] = ["MappingMode", "ExtentX", "ExtentY"];
const ANISOTROPIC: &str = "8";

/// The drawing with each Windows metafile as a VSDX file holds one, and the pictures that were changed. `None` when there is none. `file` is the drawing as its file reads, for a save into that file.
pub(crate) fn for_vsdx(doc: &Document, file: Option<&Document>) -> Option<(Document, Originals)> {
    let mut originals = Originals::default();
    let (mut made, mut compared, mut steps, mut out) = (Made::default(), Compared::default(), 0, None);
    let mut rewritten = |owner: Owner, list: &ShapeList, held: Option<&ShapeList>| {
        let held = held.map(objects_of).unwrap_or_default();
        let mut change = |shape: &Shape| {
            let foreign = shape.foreign.as_ref()?;
            let picture = foreign.picture.as_ref()?;
            let there = held.get(&shape.id).and_then(|there| there.picture.as_ref());
            if there.is_some_and(|there| compared.are_the_same(&there.bytes, &picture.bytes)) {
                return None;
            }
            let (written, extents) =
                made.of(picture, |bytes| placeable::without_record(bytes).map(|(bytes, extents)| (Arc::from(bytes), extents)))?;
            originals.keep((owner, shape.id), foreign, &written.bytes);
            let attrs = if foreign.is_object() { foreign.attrs.clone() } else { sized(&foreign.attrs, extents) };
            let own = ForeignData { attrs, picture: Some(written), ..ForeignData::clone(foreign) };
            Some(Shape { foreign: Some(Arc::new(own)), ..Shape::clone(shape) })
        };
        rewrite_list(list, &mut change, &mut steps).ok().flatten()
    };
    for (at, page) in doc.pages.iter().enumerate() {
        let held = file.and_then(|file| file.page(page.id));
        if !held.is_some_and(|held| is_the_same_page(page, held))
            && let Some(shapes) = rewritten(Owner::Page(page.id), &page.shapes, held.map(|held| &held.shapes))
        {
            put_on_page(doc, &mut out, at, shapes);
        }
    }
    for (at, master) in doc.masters.iter().enumerate() {
        let held = file.and_then(|file| file.master(master.id));
        if !held.is_some_and(|held| is_the_same(master, held))
            && let Some(shapes) = rewritten(Owner::Master(master.id), &master.shapes, held.map(|held| &held.shapes))
        {
            put_on_master(doc, &mut out, at, shapes);
        }
    }
    out.map(|out| (out, originals))
}

/// The drawing with each metafile that says its size in attributes as a `.wmf` file holds one, for an `.odg`. `None` when there is none.
///
/// One metafile that several shapes show has one record, with the size that the first of them says: the frame of a shape says how large it is drawn.
pub(crate) fn for_odg(doc: &Document) -> Option<Document> {
    let mut made = Made::default();
    let mut change = |shape: &Shape| {
        let foreign = shape.foreign.as_ref()?;
        let extents = placeable::stated_extents(foreign)?;
        let (whole, _) = made.of(foreign.picture.as_ref()?, |bytes| Some((placeable::with_record(bytes, extents)?.into(), extents)))?;
        let own = ForeignData { picture: Some(whole), ..ForeignData::clone(foreign) };
        Some(Shape { foreign: Some(Arc::new(own)), ..Shape::clone(shape) })
    };
    rewrite_shapes(doc, true, &mut change, &mut 0).ok().flatten()
}

/// `attrs` as those of an enhanced metafile of this size, which is what a VSDX file calls either kind.
fn sized(attrs: &RawAttrs, [width, height]: Extents) -> RawAttrs {
    let rest = attrs.iter().filter(|(name, _)| *name != "ForeignType" && !SIZE.contains(name)).map(|(name, value)| (name, value.to_owned()));
    let size = SIZE.into_iter().zip([ANISOTROPIC.to_owned(), width.to_string(), height.to_string()]);
    RawAttrs::from_pairs([("ForeignType", "EnhMetaFile".to_owned())].into_iter().chain(size).chain(rest))
}

/// The objects of a page or a master as the file holds them, by the `ID` of the shape that shows each.
fn objects_of(list: &ShapeList) -> HashMap<u32, &Arc<ForeignData>> {
    list.walk().filter_map(|(shape, _)| Some((shape.id, shape.foreign.as_ref().filter(|foreign| foreign.is_object())?))).collect()
}
