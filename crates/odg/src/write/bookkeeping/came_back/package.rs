//! The package of the file, into which a save puts what its new objects need.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_container::Limits;
use diacraft_doc::package::entry_names_of;
use diacraft_doc::{Document, RawAttrs, Shape, local_name};

use super::super::follow::Followed;
use super::entries::{Entries, Named, picture_of_entry};
use super::names::{new_name, number_of, numbered, numbers_said, objects_said_by, renamed, size_of_markup};
use super::room::Room;
use crate::package::Opened;
use crate::unshown::spellings;
use crate::write::changes::compare::NewShape;
use crate::write::{WriteError, WriteWork};

/// The words of the refusal of an object whose names are taken and that says them where the save does not write them anew.
const TAKEN: &str = "an object that came back while the file has another of its name (save the drawing as a .diacraft drawing, which holds both)";

/// The package of the file, with what the save puts into it.
pub(super) struct Package<'a, 'o, 'd> {
    held: Entries<'d>,
    /// The manifest's rows as the drawing holds them, with the folders' among them.
    rows: &'d [(Arc<str>, RawAttrs)],
    /// The entries of the file, as the drawing read from it holds them.
    before: Entries<'d>,
    /// The place of each entry of the file, by its name.
    at: HashMap<String, usize>,
    opened: &'a mut Opened<'o>,
    /// The entries the save puts in.
    added: HashMap<String, Arc<[u8]>>,
    /// The highest number of an object in use.
    largest: u64,
    room: Room,
    followed: &'a mut Followed,
    /// What each object was given, by the place of its page and its `ID`.
    given: HashMap<(usize, u32), Given>,
}

/// What an object was given in the package.
struct Given {
    /// The names its entries have, by those they had.
    names: HashMap<String, String>,
    /// The entry of its picture.
    picture: Option<String>,
}

/// What a package has under a name.
#[derive(Clone, Copy, PartialEq, Eq)]
enum There {
    Nothing,
    /// The very bytes asked about.
    Same,
    Other,
}

impl<'a, 'o, 'd> Package<'a, 'o, 'd> {
    pub(super) fn of(
        (doc, baseline): (&'d Document, &'d Document),
        opened: &'a mut Opened<'o>,
        followed: &'a mut Followed,
        limits: &Limits,
    ) -> Package<'a, 'o, 'd> {
        let room = Room::of(opened, followed, limits);
        let at: HashMap<String, usize> = opened.archive.entries().iter().enumerate().map(|(at, entry)| (entry.name.clone(), at)).collect();
        let added: HashMap<String, Arc<[u8]>> = followed.add.iter().map(|(name, bytes, _)| (name.clone(), Arc::clone(bytes))).collect();
        let held = Entries::of(doc);
        let shapes = doc.pages.iter().flat_map(|page| page.shapes.walk());
        let shown = shapes.filter_map(|(shape, _)| picture_of_entry(shape)).map(|picture| &*picture.part);
        let names = at.keys().map(String::as_str).chain(held.names.iter().copied()).chain(shown);
        let largest = names.filter_map(number_of).chain(numbers_said(doc)).max().unwrap_or(0);
        let rows = doc.ext.get().map(|data| data.odf.manifest_rows.as_slice()).unwrap_or_default();
        Package { held, rows, before: Entries::of(baseline), at, opened, added, largest, room, followed, given: HashMap::new() }
    }

    /// Puts in what the object `n` of the page at `page` needs, under the names it may have. **A second frame of the one object** (a master page made for another size holds the shapes of the first
    /// again) says the names of the first.
    pub(super) fn put(&mut self, page: usize, n: &mut NewShape, work: &mut WriteWork) -> Result<(), WriteError> {
        let place = (page, n.shape.id);
        if let Some(given) = self.given.get(&place) {
            if !given.names.is_empty() {
                work.charge_steps(size_of_markup(&n.shape))?;
                n.shape = Arc::new(renamed(&n.shape, &given.names));
            }
            if let Some(object) = n.object.as_mut() {
                object.picture.clone_from(&given.picture);
            }
            return Ok(());
        }
        let named = self.held.named_by(&n.shape).ok_or(WriteError::Mismatch("an object that is written without its entries"))?;
        let copy = n.object.as_ref().is_some_and(|object| object.copy);
        let new_names = if copy { self.names_of_a_copy(&n.shape, &named) } else { self.new_names(&n.shape, &named, work)? };
        if !new_names.is_empty() {
            work.charge_steps(size_of_markup(&n.shape))?;
            let shape = renamed(&n.shape, &new_names);
            // What the shape says beside the children of its frame and its picture is not written anew.
            let still_said = |name: &str| spellings(name).iter().any(|name| new_name(name, &new_names).is_some());
            // (What a copy says there leads to what the first one says.)
            if !copy && entry_names_of(&shape).is_none_or(|names| names.into_iter().any(still_said)) {
                return Err(WriteError::Unsupported(TAKEN));
            }
            n.shape = Arc::new(shape);
        }
        for found in &named {
            for part in &found.entries {
                let name = new_name(&part.name, &new_names).unwrap_or_else(|| part.name.to_string());
                // A folder's own entry holds nothing: the entries in it make the folder, and its row says what it is.
                if name.ends_with('/') {
                    self.put_row_of_folder(name, &part.media_type);
                } else {
                    self.put_entry(name, (&part.bytes, &part.media_type), work)?;
                }
            }
            if let Some(picture) = found.picture {
                let name = new_name(&found.name, &new_names).unwrap_or_else(|| found.name.clone());
                self.put_entry(name, (&picture.bytes, &picture.content_type), work)?;
            }
            self.put_rows_of_folder(&found.name, &new_names);
        }
        let picture = picture_of_entry(&n.shape).cloned();
        if let (Some(picture), Some(object)) = (picture, n.object.as_mut()) {
            self.put_entry(picture.part.to_string(), (&picture.bytes, &picture.content_type), work)?;
            object.picture = Some(picture.part.to_string());
        }
        let picture = n.object.as_ref().and_then(|object| object.picture.clone());
        self.given.insert(place, Given { names: new_names, picture });
        Ok(())
    }

    /// Puts in the entry `name` with its manifest row, where the package has none of that name.
    fn put_entry(&mut self, name: String, (bytes, media): (&Arc<[u8]>, &str), work: &mut WriteWork) -> Result<(), WriteError> {
        if self.there(&name, bytes, work)? != There::Nothing {
            return Ok(());
        }
        self.room.take(bytes.len() as u64)?;
        work.hold((bytes.len() as u64).saturating_mul(2), "bytes of memory a save holds for the objects it puts into a package")?;
        self.added.insert(name.clone(), Arc::clone(bytes));
        self.followed.add.push((name, Arc::clone(bytes), media.to_owned()));
        Ok(())
    }

    /// The names that the entries of a copy are to have, by the names they had: every one is new. The object takes the next number, and the picture that stands for it has that number in the folder
    /// it was in. What else the frame names, such as the preview of a table, has its own name with a number.
    fn names_of_a_copy(&mut self, shape: &Shape, named: &[Named<'d>]) -> HashMap<String, String> {
        let objects = objects_said_by(shape);
        let mut out: HashMap<String, String> = HashMap::new();
        for found in named.iter().filter(|found| objects.contains(&found.name)) {
            self.largest = self.largest.saturating_add(1);
            out.insert(found.name.clone(), format!("Object {}", self.largest));
        }
        let mut number = (!out.is_empty()).then_some(self.largest);
        let pictures = named.iter().map(|found| found.name.as_str()).filter(|name| !objects.iter().any(|object| object == name));
        for name in pictures.chain(picture_of_entry(shape).map(|picture| &*picture.part)) {
            let folder = name.rfind('/').and_then(|at| name.get(..=at)).unwrap_or_default();
            // (The picture of a table may be numbered as an object's is.)
            if number.is_none() && number_of(name).is_some() {
                self.largest = self.largest.saturating_add(1);
                number = Some(self.largest);
            }
            let of_the_object = number.map(|number| format!("{folder}Object {number}")).filter(|new| !out.values().any(|taken| taken == new));
            let new = of_the_object.unwrap_or_else(|| self.free_name(name));
            out.insert(name.to_owned(), new);
        }
        out
    }

    /// The names that the entries of an object that came back are to have, by the names they had: none for those that keep theirs. An object and the picture that stands for it go by one number.
    fn new_names(&mut self, shape: &Shape, named: &[Named<'d>], work: &mut WriteWork) -> Result<HashMap<String, String>, WriteError> {
        let mut taken: Vec<&str> = Vec::new();
        for found in named {
            for part in &found.entries {
                if !part.name.ends_with('/') && self.there(&part.name, &part.bytes, work)? == There::Other {
                    taken.push(&found.name);
                    break;
                }
            }
            if let Some(picture) = found.picture
                && self.there(&found.name, &picture.bytes, work)? == There::Other
            {
                taken.push(&found.name);
            }
        }
        let shown = picture_of_entry(shape);
        if let Some(picture) = shown
            && self.there(&picture.part, &picture.bytes, work)? == There::Other
        {
            taken.push(&picture.part);
        }
        let mut numbers: HashMap<u64, u64> = HashMap::new();
        let mut out = HashMap::new();
        for name in taken {
            match numbered(name) {
                Some((_, number, "")) => {
                    numbers.entry(number).or_insert_with(|| {
                        self.largest = self.largest.saturating_add(1);
                        self.largest
                    });
                }
                _ => {
                    out.insert(name.to_owned(), self.free_name(name));
                }
            }
        }
        for name in named.iter().map(|found| found.name.as_str()).chain(shown.map(|picture| &*picture.part)) {
            if let Some((folder, number, "")) = numbered(name)
                && let Some(new) = numbers.get(&number)
            {
                out.insert(name.to_owned(), format!("{folder}Object {new}"));
            }
        }
        Ok(out)
    }

    /// A name that no entry of the package and none that the save puts in has, made of `name` and a number before its ending.
    fn free_name(&self, name: &str) -> String {
        let folder = name.rfind('/').map_or(0, |at| at.saturating_add(1));
        let ending = name.rfind('.').filter(|at| *at > folder).unwrap_or(name.len());
        let (stem, ending) = name.split_at(ending);
        // One of the numbers up to one more than there are names is free.
        let most = [self.at.len(), self.added.len(), self.held.parts.len(), 2].into_iter().fold(0usize, usize::saturating_add);
        let with = |number: usize| format!("{stem} {number}{ending}");
        let is_free = |name: &String| !self.at.contains_key(name) && !self.added.contains_key(name) && !self.held.parts.contains_key(name.as_str());
        (2..=most).map(with).find(is_free).unwrap_or_else(|| with(most))
    }

    /// What the package has under `name`, against `bytes`. An entry that the drawing of the file holds only as the picture of a frame is read from the package.
    fn there(&mut self, name: &str, bytes: &Arc<[u8]>, work: &mut WriteWork) -> Result<There, WriteError> {
        let same = |found: &[u8]| if *found == **bytes { There::Same } else { There::Other };
        if let Some(added) = self.added.get(name) {
            return Ok(same(added));
        }
        let Some(&at) = self.at.get(name) else { return Ok(There::Nothing) };
        if let Some(part) = self.before.parts.get(name) {
            return Ok(same(&part.bytes));
        }
        let found = self.opened.archive.inflate(at, &mut work.package).map_err(WriteError::Package)?;
        Ok(same(&found))
    }

    /// The rows of the folder `name` and of the folders in it, with the media types they had, where the manifest has none of them.
    fn put_rows_of_folder(&mut self, name: &str, new_names: &HashMap<String, String>) {
        let rows = self.rows;
        for (path, attrs) in rows.iter().filter(|(path, _)| path.ends_with('/')) {
            let folder = path.trim_end_matches('/');
            if folder != name && !folder.strip_prefix(name).is_some_and(|rest| rest.starts_with('/')) {
                continue;
            }
            let row = format!("{}/", new_name(folder, new_names).unwrap_or_else(|| folder.to_owned()));
            let media = attrs.iter().find(|(name, _)| local_name(name) == "media-type").map_or("", |(_, value)| value);
            self.put_row_of_folder(row, media);
        }
    }

    fn put_row_of_folder(&mut self, row: String, media: &str) {
        if self.opened.manifest.entry(&row).is_none() && !self.followed.rows_new.iter().any(|(known, _)| *known == row) {
            self.followed.rows_new.push((row, media.to_owned()));
        }
    }
}
