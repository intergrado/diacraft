//! The view of the save into a file: the rows the file has for its parts, and the rows the drawing holds.
//!
//! **A part has two names here.** The drawing calls a page or master by the part it was read from, and a copy by none. The file may call the same page otherwise: a copy has the part that a save gave
//! it, and a page that comes back may find its name taken. [`Leads::held_row`] and [`Leads::source`] are asked by the drawing's name, and [`Leads::row`] by the file's.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, Media, Shape};
use diacraft_opc::name::fold;

use super::{Lead, Leads, ObjectLead, R, Source, Sources};
use crate::write::from_model::held::plausible;
use crate::write::from_model::model::picture_type;
use crate::write::from_model::picture_shown::{picture_content_type, shown};
use crate::write::trees::parts::folder_of;
use crate::write::{NameWalk, Plan, WriteError};

impl Leads for Plan<'_> {
    fn sources(&mut self) -> &mut Sources {
        let (doc, base) = (self.doc, self.base);
        let (page_part, base_parts) = (&self.page_part, &self.base_page_parts);
        self.new_rows.sources.get_or_insert_with(|| {
            let mut sources = Sources::default();
            // The pages of the drawing that have a part in the file (their shapes are the ones a copy shares), then the pages the file was read as (a page taken out since).
            sources.add(doc.pages.iter().filter_map(|p| page_part.get(&p.id).map(|part| (&**p, part.as_str()))));
            sources.add(base.pages.iter().zip(base_parts).filter_map(|(p, part)| part.as_deref().map(|part| (&**p, part))));
            sources
        })
    }

    fn source(&mut self, part: &str) -> Option<Source> {
        match self.sources().says(part) {
            Some(true) => Some(Source::File),
            None if self.alive(part) => Some(Source::File),
            // The part is gone from the file, or another page has its name: the drawing holds the rows it had while it may come back.
            _ => self.holds_leads_of(part).then_some(Source::Drawing),
        }
    }

    fn held_row(&mut self, part: &str, id: &str) -> R<Option<Lead>> {
        self.lead_held(part, id)
    }

    fn row(&mut self, part: &str, id: &str) -> R<Option<Lead>> {
        if let Some(lead) = self.file_lead(part, id) {
            return Ok(Some(lead));
        }
        // An object that an undo gave back with its page: the file lacks the row, and the drawing holds it, under the name of the part where the two call the page alike.
        if self.sources().says(part) == Some(true) { self.lead_held(part, id) } else { Ok(None) }
    }

    fn doc(&self) -> &Document {
        self.doc
    }

    fn picture(&mut self, media: &Arc<Media>) -> R<Option<Lead>> {
        let ptr = Arc::as_ptr(media) as usize;
        if let Some(name) = self.new_rows.pictures.get(&ptr) {
            return Ok(Some(Lead::picture(name)));
        }
        // The part is the one the picture shows: a stand-in's for an SVG or WebP picture.
        let doc = self.doc;
        let media = shown(doc, media);
        // A part of the file that holds the picture under the picture's own name is that picture: its row leads there, and nothing is copied.
        let name = if plausible(&media.part) && self.alive(&media.part) && self.bytes_of(&media.part) == Some(&media.bytes[..]) {
            media.part.to_string()
        } else {
            let (extension, _) = picture_type(media);
            let dir = format!("{}media/", folder_of(&self.document_part));
            let mut walk = self.new_rows.walks.remove(extension).unwrap_or_else(|| NameWalk::new(&dir, "image", extension));
            let name = self.next_name(&mut walk);
            self.new_rows.walks.insert(extension, walk);
            let Some(name) = name else { return Err(WriteError::Limit("no part name was left for a picture")) };
            let ct = picture_content_type(media);
            // The bytes are the model's, shared with it, and the check of the file shares them too (`finish`).
            self.reserved.insert(fold(&name));
            self.set_shared_part(&name, Arc::clone(&media.bytes), Some(&ct));
            self.carried_blobs.push((name.clone(), Arc::clone(&media.bytes)));
            name
        };
        self.new_rows.pictures.insert(ptr, name.clone());
        Ok(Some(Lead::picture(&name)))
    }

    fn object(&mut self, shape: &Arc<Shape>) -> R<Option<ObjectLead>> {
        self.object_lead(shape)
    }

    fn held_ids(&mut self, own: Option<&str>) -> HashSet<String> {
        self.held_ids_of(own)
    }
}
