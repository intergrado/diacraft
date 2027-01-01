//! The new pictures of a save that came from the file it goes into: a copy of one, and one that an undo brought back. A picture that the file had can go back
//! into it, whatever the file is like.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, Media};

use super::{PictureBook, PictureType};
use crate::limits::Limits;
use crate::package::Opened;
use crate::write::model::shapes_as_read::entry_name_ok;
use crate::write::{WriteError, WriteWork};

/// Where the picture of an entry of the file is now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place {
    /// In the file, under its name.
    There,
    /// In the drawing alone: a save took it out of the file, which has nothing under its name.
    Gone,
}

/// The new pictures that came from the file, by the names of their entries.
#[derive(Debug, Default)]
pub(super) struct OfTheFile {
    places: HashMap<Arc<str>, Place>,
}

impl OfTheFile {
    /// Those of `pictures` whose entry the manifest of the file named when `doc` was read. A picture that the file has other bytes under the name of is none of the file's. The bytes of an entry are
    /// looked at when `compared` says that a frame may name it.
    pub(super) fn of<'d>(
        (doc, opened): (&Document, &mut Opened<'_>),
        pictures: impl Iterator<Item = &'d Arc<Media>>,
        compared: bool,
        work: &mut WriteWork,
    ) -> Result<OfTheFile, WriteError> {
        let mut out = OfTheFile::default();
        let Some(data) = doc.ext.get() else { return Ok(out) };
        let rows: std::collections::HashSet<&str> = data.odf.manifest_rows.iter().map(|(name, _)| &**name).collect();
        work.charge_steps(rows.len())?;
        for media in pictures {
            if !rows.contains(&*media.part) || !entry_name_ok(&media.part) || out.places.contains_key(&media.part) {
                continue;
            }
            let place = match opened.archive.position(&media.part) {
                None => Place::Gone,
                Some(at) if !compared || *opened.archive.inflate(at, &mut work.package).map_err(WriteError::Package)? == *media.bytes => Place::There,
                Some(_) => continue,
            };
            out.places.insert(Arc::clone(&media.part), place);
        }
        Ok(out)
    }

    pub(super) fn place_of(&self, media: &Media) -> Option<Place> {
        self.places.get(&media.part).copied()
    }

    /// The name of the entry of `media`, which came from the file.
    pub(super) fn name_of(&self, media: &Media) -> Option<&str> {
        self.places.get_key_value(&media.part).map(|(name, _)| &**name)
    }
}

impl PictureBook {
    /// Whether the file had an entry of `media`, a picture that a new frame shows, when the drawing was read.
    pub(crate) fn is_of_the_file(&self, media: &Media) -> bool {
        self.of_the_file.place_of(media).is_some()
    }

    /// The entry of `media`, a picture of the file that its frame holds beside the one it shows. It has the name it was read from while nothing has that, and else a name of the writer's own. In a file
    /// that takes no new name, the name that something has is the file's own entry of it.
    pub(crate) fn add_beside(&mut self, media: &Media, ty: PictureType<'_>, limits: &Limits, work: &mut WriteWork) -> Result<String, WriteError> {
        let own = Some(&*media.part).filter(|name| entry_name_ok(name));
        if self.no_new.is_some() && own.is_none_or(|name| self.taken.contains(&name.to_ascii_lowercase())) {
            return Ok(media.part.to_string());
        }
        let before = self.entries.len();
        let name = self.add_as(&media.bytes, ty, own, limits, work)?.to_owned();
        if let Some(added) = self.entries.get_mut(before) {
            added.back = true;
        }
        Ok(name)
    }
}
