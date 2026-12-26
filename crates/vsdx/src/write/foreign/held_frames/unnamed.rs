//! What the file says of an object frame whose own `ForeignData` names no row: the `ForeignData` that the save into the file wrote for it.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, MAX_SHAPE_DEPTH, Page, Shape};

use crate::write::from_model::picture_shown::shown;

/// The embedded objects of the drawing that the file reads as, by page and shape. A page is walked once, when a frame of it is first asked for.
pub(super) struct InTheFile<'d> {
    file: &'d Document,
    pages: Option<HashMap<u32, &'d Page>>,
    objects: HashMap<u32, HashMap<u32, &'d Arc<ForeignData>>>,
}

impl<'d> InTheFile<'d> {
    pub(super) fn new(file: &'d Document) -> InTheFile<'d> {
        InTheFile { file, pages: None, objects: HashMap::new() }
    }

    /// What the file says of the object with the `ID` of `shape` on the page `page`, when it shows the picture that `shape` shows in the drawing `doc`.
    pub(super) fn said_of(&mut self, doc: &Document, page: u32, shape: &Shape) -> Option<&'d Arc<ForeignData>> {
        let picture = shape.foreign.as_ref()?.picture.as_ref()?;
        let file = self.file;
        let held = *self.pages.get_or_insert_with(|| file.pages.iter().map(|page| (page.id, &**page)).collect()).get(&page)?;
        let said = *self.objects.entry(page).or_insert_with(|| objects_of(held)).get(&shape.id)?;
        (said.picture.as_ref()?.bytes == shown(doc, picture).bytes).then_some(said)
    }
}

/// The embedded objects of `page` that name a row, by the `ID` of the shape.
fn objects_of(page: &Page) -> HashMap<u32, &Arc<ForeignData>> {
    page.shapes
        .walk()
        .to_depth(MAX_SHAPE_DEPTH)
        .filter_map(|(shape, _)| {
            let foreign = shape.foreign.as_ref()?;
            (foreign.rel_id.is_some() && foreign.attr("ForeignType") == Some("Object")).then_some((shape.id, foreign))
        })
        .collect()
}
