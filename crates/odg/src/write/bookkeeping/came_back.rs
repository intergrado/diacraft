//! An object that a save into a file writes as a new shape: one that an undo brought back after a save took it out of the file, or a copy. Its
//! frame is written from the markup the shape keeps, and the entries that the markup names are put into the package, with the bytes the drawing holds and their manifest rows.
//!
//! **Which object came back is told by its place and by its names.** The drawing noted, when it was read, which shape said which names ([`diacraft_doc::package::NamedLeads`]). An object that the file
//! lacks and that says at its place what it said then is that object, and any other is a copy. **Nothing is written half**: an object with a name that leads to no entry of the drawing is neither.
//!
//! **An object that came back has its old names while the file has no others under them**, and else the next number of R22 (`Object 2` and `ObjectReplacements/Object 2`), in its element and in its
//! entries. **A copy has entries of its own**, always under the next number: no two frames of the file share an object, so what another program does to one leaves the other.

mod entries;
mod names;
mod package;
mod room;
mod sharers;

pub(crate) use sharers::with_entries_of_their_own;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::package::{ShapePlace, entry_names_of};
use diacraft_doc::{Document, Shape};

use entries::Entries;
use package::Package;

use crate::limits::Limits;
use crate::package::Opened;
use crate::package::picturetype::INLINE_PART;
use crate::write::changes::compare::{Diff, NewShape, PageDiff};
use crate::write::elements::picture_words::is_object;
use crate::write::splice::styles::backgrounds::{BackPlan, NewMaster};
use crate::write::{WriteError, WriteWork};

/// The words of the refusal of a new object with markup the file has no place for: nothing of it is written, rather than a part.
pub(crate) const WORDS_NOT_WHOLE: &str = "an embedded object or a table that is new to the file and holds markup the file has no place for (save the drawing as a .diacraft drawing, which holds it whole)";

/// The words of the refusal of a new object one of whose files the drawing does not hold.
const WORDS_LACKS_A_FILE: &str = "an embedded object or a table that is not in the file and that lacks one of its own files in the drawing (delete it, or save the drawing as a .diacraft drawing)";

/// What a save into a file knows of a new shape that is an object the drawing holds whole.
#[derive(Clone, Debug, Default)]
pub(crate) struct WholeObject {
    /// Whether it is a copy, and not the object that the drawing had at its place when it was read.
    pub copy: bool,
    /// The entry that holds the picture the frame shows, whatever its format: one that the file has still, or one that the save puts back with the object's own. `None` for an object with no
    /// picture, for one whose picture the file named and did not have, and for one whose picture the file held in its markup.
    pub picture: Option<String>,
}

/// The objects on the pages of `doc` that a save can write whole again, each by the `ID` of its page and its own: those that stand where they stood when the drawing was read, say the names they said
/// then, and have every entry they name in the drawing, but for a picture that the file named and did not have. **Whether the file holds one is not asked**: a save asks this of the shapes that its
/// file lacks.
pub fn objects_that_came_back(doc: &Document) -> HashSet<(u32, u32)> {
    let held = held_whole(doc);
    held.into_iter().filter(|(_, object)| !object.copy).map(|(place, _)| place).collect()
}

/// The objects on the pages of `doc` that a save can write whole, copies among them, each by the `ID` of its page and its own: the frames that lack nothing their file had.
pub fn objects_held_whole(doc: &Document) -> HashSet<(u32, u32)> {
    held_whole(doc).into_keys().collect()
}

fn held_whole(doc: &Document) -> HashMap<(u32, u32), WholeObject> {
    let entries = Entries::of(doc);
    let mut found = HashMap::new();
    for page in doc.pages.iter() {
        for (shape, _) in page.shapes.walk().filter(|(shape, _)| is_object(shape)) {
            if entries.named_by(shape).is_some() {
                found.insert((page.id, shape.id), WholeObject { copy: is_copy(doc, page.id, shape), picture: None });
            }
        }
    }
    found
}

/// Whether `shape`, on the page whose `ID` is `page`, says other names there than the drawing noted at its place when it was read.
fn is_copy(doc: &Document, page: u32, shape: &Shape) -> bool {
    let noted = doc.named_leads.entries().and_then(|noted| noted.at(ShapePlace { on_master: false, sheet: page, shape: shape.id }));
    !noted.is_some_and(|names| says(shape, names))
}

/// `shape`, on the page whose `ID` is `page`, without the ids in the children of its frame, when it is a copy: they are its original's. `None` for any other, and for a copy that has none.
pub(in crate::write) fn copy_without_ids(doc: &Document, page: u32, shape: &Shape, work: &mut WriteWork) -> Result<Option<Shape>, WriteError> {
    if !is_copy(doc, page, shape) {
        return Ok(None);
    }
    work.charge_steps(names::size_of_markup(shape))?;
    Ok(names::without_ids(shape))
}

/// The new shapes of `pages`, and then those of `masters`, the master pages that the save writes for the background pages, each with the place of its page in the drawing and whether a master page holds
/// it. **A shape of a master page is one of its page's again**: a background page that the file lacks is among `pages` too, and a master page made for another size holds the shapes of the first.
fn new_shapes<'p>(pages: &'p mut [PageDiff], masters: &'p mut [NewMaster]) -> impl Iterator<Item = ((usize, bool), &'p mut NewShape)> {
    let held = masters.iter_mut().filter_map(|master| master.contents.as_mut()).map(|page| (page, true));
    pages.iter_mut().map(|page| (page, false)).chain(held).flat_map(|(page, of_a_master)| {
        let at = page.page_at;
        page.new.iter_mut().map(move |n| ((at, of_a_master), n))
    })
}

/// The master pages that the save writes for the background pages, which nothing else holds while the save is planned.
fn masters_of(back: &mut Arc<BackPlan>) -> Result<&mut [NewMaster], WriteError> {
    let back = Arc::get_mut(back).ok_or(WriteError::Mismatch("the master pages of a save are in use before its objects are told"))?;
    Ok(&mut back.masters)
}

/// Tells each new shape of `diff` that is an object the drawing holds whole (`NewShape::object`), and takes the ids out of the markup of a copy, which are the first one's. → whether there is one. A
/// save with no new object walks nothing. An object that lacks a file is refused in words: nothing of it is written, rather than its picture alone. (In a master page made again of one that the file has,
/// such an object is its picture: the frame that names what is not there stays where it is.)
pub(crate) fn mark(doc: &Document, diff: &mut Diff, work: &mut WriteWork) -> Result<bool, WriteError> {
    let masters = masters_of(&mut diff.pages_plan.back)?;
    if work.model_path || !new_shapes(&mut diff.pages, masters).any(|(_, n)| is_object(&n.shape)) {
        return Ok(false);
    }
    work.charge_steps(doc.pages.iter().fold(doc.parts.len(), |sum, page| sum.saturating_add(page.shapes.len())))?;
    let held = held_whole(doc);
    let mut any = false;
    for ((at, of_a_master), n) in new_shapes(&mut diff.pages, masters).filter(|(_, n)| is_object(&n.shape)) {
        let Some(id) = doc.pages.get(at).map(|page| page.id) else { continue };
        let object = match held.get(&(id, n.shape.id)) {
            Some(object) => object,
            None if of_a_master => continue,
            None => return Err(WriteError::Unsupported(WORDS_LACKS_A_FILE)),
        };
        if object.copy {
            work.charge_steps(names::size_of_markup(&n.shape))?;
            n.shape = names::without_ids(&n.shape).map_or_else(|| Arc::clone(&n.shape), Arc::new);
        }
        n.object = Some(object.clone());
        any = true;
    }
    Ok(any)
}

/// Puts what the new objects of `diff` need of the package into what the save does to it (`Diff::followed`): the entries and the rows that the file lacks. A copy, and an object whose name the file has
/// given to another, is given the next number.
pub(crate) fn plan(
    (doc, baseline): (&Document, &Document),
    opened: &mut Opened<'_>,
    diff: &mut Diff,
    (limits, work): (&Limits, &mut WriteWork),
) -> Result<(), WriteError> {
    if !mark(doc, diff, work)? {
        return Ok(());
    }
    work.charge_steps(opened.archive.entries().len().saturating_add(baseline.parts.len()))?;
    let mut package = Package::of((doc, baseline), opened, &mut diff.followed, &limits.container);
    let masters = masters_of(&mut diff.pages_plan.back)?;
    for ((at, _), n) in new_shapes(&mut diff.pages, masters).filter(|(_, n)| n.object.is_some()) {
        package.put(at, n, work)?;
    }
    Ok(())
}

/// Whether `shape` says the names `noted`, which are in order and each once. **A picture that the file held in its markup has no entry**, and the name that stands for one says nothing: the note of a
/// flat drawing, which has no entries, does not hold it.
fn says(shape: &Shape, noted: &[Arc<str>]) -> bool {
    let Some(said) = entry_names_of(shape) else { return false };
    let mut names: Vec<&str> = said.into_iter().filter(|name| *name != INLINE_PART).collect();
    names.sort_unstable();
    names.dedup();
    names.into_iter().eq(noted.iter().map(|name| &**name).filter(|name| *name != INLINE_PART))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/bookkeeping/came_back/tests.rs"]
mod tests;
