//! The entries of an OpenDocument package that a drawing holds, and those that a shape of it names.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::package::entry_names_of;
use diacraft_doc::{Document, Format, Media, Part, Shape};

use crate::unshown::spellings;
use crate::write::bookkeeping::objects::{entries_of, structural};
use crate::write::elements::shapes::picture_text::linked;
use crate::write::model::shapes_as_read::entry_name_ok;

/// The entries of an OpenDocument package that a drawing holds.
pub(super) struct Entries<'d> {
    /// Their names, sorted.
    pub(super) names: Vec<&'d str>,
    pub(super) parts: HashMap<&'d str, &'d Part>,
    /// The pictures that shapes show, by their entries: the drawing holds the bytes of each with its shapes, and not as an entry.
    pictures: HashMap<&'d str, &'d Arc<Media>>,
}

/// An entry, or a folder of entries, that a shape names.
pub(super) struct Named<'d> {
    /// The name, with no slash at its end.
    pub(super) name: String,
    pub(super) entries: Vec<&'d Part>,
    /// The picture of the name, when a shape beside this one shows it (a picture in the cell of a table, and in a frame of the page).
    pub(super) picture: Option<&'d Arc<Media>>,
}

impl<'d> Entries<'d> {
    pub(super) fn of(doc: &'d Document) -> Entries<'d> {
        let parts: HashMap<&str, &Part> = doc.parts.iter().filter(|part| part.format == Format::Odf).map(|part| (&*part.name, &**part)).collect();
        let mut names: Vec<&str> = parts.keys().copied().collect();
        names.sort_unstable();
        let shapes = doc.pages.iter().flat_map(|page| page.shapes.walk());
        let pictures = shapes.filter_map(|(shape, _)| picture_of_entry(shape)).map(|picture| (&*picture.part, picture)).collect();
        Entries { names, parts, pictures }
    }

    /// The entries of the pictures that shapes show.
    pub(super) fn picture_names(&self) -> impl Iterator<Item = &'d str> {
        self.pictures.keys().copied()
    }

    /// What `shape` names in the package, but for the picture it shows, whose bytes the shape itself holds; `None` when one of the names leads to no entry of the drawing, or when the frame had
    /// an image that the drawing holds no picture of. **A picture that the file named for the object and did not have** is no such loss: its frame names it again.
    pub(super) fn named_by(&self, shape: &Shape) -> Option<Vec<Named<'d>>> {
        let shown = picture_of(shape).map(|picture| &*picture.part);
        let not_held = linked::not_held(shape);
        if shape.foreign.is_some() && shown.is_none() && not_held.is_none() {
            return None;
        }
        let mut out: Vec<Named<'d>> = Vec::new();
        for said in entry_names_of(shape)? {
            let both = spellings(said);
            if both.iter().any(|name| structural(name) || Some(name.as_str()) == shown || out.iter().any(|known| known.name == *name)) {
                continue;
            }
            // The first of the two names that the package holds is the one the reader takes.
            let found = both.into_iter().find_map(|name| {
                let found = entries_of(&name, true, &self.names);
                let entries: Vec<&'d Part> = found.into_iter().filter_map(|entry| self.parts.get(entry).copied()).collect();
                let picture = if entries.is_empty() { self.pictures.get(name.as_str()).copied() } else { None };
                (picture.is_some() || !entries.is_empty()).then_some(Named { name, entries, picture })
            });
            match found {
                Some(found) => out.push(found),
                None if Some(said) == not_held => {}
                None => return None,
            }
        }
        Some(out)
    }
}

/// The picture that `shape` shows and that an entry of its own holds: not one that the file held in its markup, nor one that is a part of the package itself.
pub(super) fn picture_of_entry(shape: &Shape) -> Option<&Arc<Media>> {
    picture_of(shape).filter(|picture| entry_name_ok(&picture.part) && !structural(&picture.part))
}

fn picture_of(shape: &Shape) -> Option<&Arc<Media>> {
    shape.foreign.as_deref().and_then(|foreign| foreign.picture.as_ref())
}
