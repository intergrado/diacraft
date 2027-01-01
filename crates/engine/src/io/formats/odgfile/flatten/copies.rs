//! The shapes that a save writes a second time: a background page of the file is written once more for each other size of the pages that show it.

use diacraft_doc::{Document, Page, Shape, SharedVec};
use diacraft_odg::{LeftSections, OfCopies, ShapeIndex, WriteOptions};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use super::{Flattened, Look, flatten_model};

/// Gives the writer the shapes that the copies of the background pages of the file are made of ([`for_copies`]). `before` is what the saves before this one flattened.
pub(crate) fn give_copies(options: &mut WriteOptions, doc: &Document, (index, before): (&ShapeIndex, &Flattened), room: u64, look: Look) {
    let (of_copies, left) = for_copies(doc, index, before, room, look);
    if !left.is_empty() {
        options.left_sections = Arc::new(options.left_sections.union(&left).copied().collect());
    }
    options.of_copies = of_copies;
}

/// The shapes that the copies of the background pages of the file are made of, and the outlines of them that are their masters'. **The element that the file has of a shape stays, and the shape is handed
/// on with what it leaves to its master; a copy is a new element**, so the shape is as in a save with no file. Only what the file holds and stands for a shape of a master, or has its look from a style
/// sheet (the theme's), is given, and only on a page that one of another size shows. Past the memory `room` there are none, and the copies are made of the shapes of the drawing.
fn for_copies(doc: &Document, index: &ShapeIndex, before: &Flattened, room: u64, look: Look) -> (OfCopies, LeftSections) {
    let size = |page: &Page| ["PageWidth", "PageHeight"].map(|name| page.sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number()));
    // The first size of the pages that show each background page, and whether they have more than one.
    let mut shown: HashMap<u32, ([Option<f64>; 2], bool)> = HashMap::new();
    for page in doc.pages.iter() {
        if let Some(back) = page.back_page {
            let own = size(page);
            shown.entry(back).and_modify(|(first, more)| *more |= *first != own).or_insert((own, false));
        }
    }
    let is_copied = |page: &Page| page.background && shown.get(&page.id).is_some_and(|(first, more)| *more || *first != size(page));
    let of_the_file = |at: usize, page: &Page| {
        let shapes = page.shapes.walk().map(|(shape, _)| shape);
        let leaves_its_look = |shape: &Shape| {
            let links = shape.sheet.links;
            let has_sheet = [links.line, links.fill, links.text].into_iter().flatten().any(|id| id != 0);
            shape.master.is_some() || shape.master_shape.is_some() || has_sheet
        };
        let held = shapes.filter(|shape| leaves_its_look(shape) && shape.children.is_empty() && shape.foreign.is_none());
        held.filter(|shape| index.ordinal(at, shape.id).is_some()).map(|shape| (page.id, shape.id)).collect::<Vec<_>>()
    };
    let (mut pages, mut wanted): (Vec<Arc<Page>>, HashSet<(u32, u32)>) = Default::default();
    for (at, page) in doc.pages.iter().enumerate().filter(|(at, page)| is_copied(page) && !index.is_of_another_kind(*at, true)) {
        let of_the_file = of_the_file(at, page);
        if !of_the_file.is_empty() {
            pages.push(Arc::clone(page));
            wanted.extend(of_the_file);
        }
    }
    if pages.is_empty() {
        return Default::default();
    }
    let alone = Document { pages: SharedVec::from_vec(pages), ..doc.clone() };
    let Ok(flat) = flatten_model(&alone, before, room, look) else { return Default::default() };
    let made = flat.doc.as_ref().unwrap_or(&alone);
    let shapes = made.pages.iter().flat_map(|page| page.shapes.walk().map(|(shape, _)| ((page.id, shape.id), Arc::clone(shape))));
    (Arc::new(shapes.filter(|(id, _)| wanted.contains(id)).collect()), flat.left_sections)
}
