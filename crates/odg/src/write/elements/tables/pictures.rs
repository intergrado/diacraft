//! The pictures beside a table of the file, which other programs show in its place: they go when a save writes other words into a cell, and are back once an undo gave the table all the words it was
//! opened with.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::Document;

use crate::table::edit::TableEdit;
use crate::write::changes::compare::PageDiff;
use crate::write::elements::frame::Editor;
use crate::write::elements::shapes::picture_text::other_images;
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::{ChildKind, Kid, ScanPage, ScanShape};
use crate::write::splice::shapes::named::shapes_of;
use crate::write::{WriteError, WriteWork};

impl Editor<'_, '_> {
    /// Takes out each `draw:image` of the frame: it shows the words the table had. The entries it names go unless something else names them.
    pub(super) fn take_out_pictures(&mut self, frame: &ScanShape, place: (u32, u32)) {
        let images = self.places_of(frame, ChildKind::Image);
        for (lead, end) in &images {
            self.splicer.remove(*lead, *end);
        }
        if !images.is_empty() {
            self.unpictured.push(place);
        }
    }

    /// Writes the images that the table's shape, the one with the `ID` `id` on the page of `diff`, keeps of its file before and after the table of the frame, which an earlier save took out. A frame
    /// that has an image stays as it is.
    pub(super) fn put_pictures_back(&mut self, frame: &ScanShape, (page, diff): (&ScanPage, &PageDiff), id: u32) -> Result<(), WriteError> {
        let Some(model) = self.doc.pages.get(diff.page_at) else { return Ok(()) };
        self.work.charge_steps(model.shapes.len())?;
        let table = self.places_of(frame, ChildKind::Object).first().copied();
        let (Some((lead, end)), true) = (table, self.places_of(frame, ChildKind::Image).is_empty()) else { return Ok(()) };
        let Some(shape) = shapes_of(model).find(|shape| shape.id == id) else { return Ok(()) };
        let pfx = Pfx::of(&mut self.scopes, page.scope, self.work);
        let images = other_images::beside_table(self, shape, (page, &pfx))?;
        for (at, text) in [(lead, images.0), (end, images.1)] {
            if !text.is_empty() {
                self.splicer.insert(at, text);
            }
        }
        Ok(())
    }

    /// Where the children of the frame that are `what` stand.
    fn places_of(&self, frame: &ScanShape, what: ChildKind) -> Vec<(usize, usize)> {
        let place = |kid: &Kid| match *kid {
            Kid::Child { what: is, lead, end, .. } if is == what => Some((lead, end)),
            _ => None,
        };
        self.kids_of(frame).iter().filter_map(place).collect()
    }
}

/// Whether the save puts a picture back beside a table of the page `diff`, which is in its file already ([`Editor::put_pictures_back`]): the picture has an entry of the package again.
pub(in crate::write) fn come_back(doc: &Document, diff: &PageDiff, work: &mut WriteWork) -> Result<bool, WriteError> {
    let edits = Arc::clone(&work.tables);
    let tables: HashSet<u32> =
        diff.tables.iter().filter(|table| edits.get(&table.key).is_some_and(TableEdit::puts_words_back)).map(|table| table.key.1).collect();
    let (Some(model), false) = (doc.pages.get(diff.page_at), tables.is_empty()) else { return Ok(false) };
    work.charge_steps(model.shapes.len())?;
    let mut again = shapes_of(model).filter(|shape| tables.contains(&shape.id));
    Ok(again.any(|shape| other_images::images_beside_table(shape).next().is_some()))
}
