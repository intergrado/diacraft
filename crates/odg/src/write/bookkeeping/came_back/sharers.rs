//! Entries of its own for each object of a drawing that is written whole: a copy of an object names in the model the entries of the one it was copied from,
//! and no two frames of the file made share one, nor the picture that stands for it. The bytes are the drawing's, shared.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Part, RawAttrs, Shape, ShapeList, SharedVec};

use super::entries::{Entries, Named, picture_of_entry};
use super::names::{ids_of, new_name, number_of, numbers_said, objects_said_by, renamed, size_of_markup, without_ids};
use crate::write::elements::picture_words::is_object;
use crate::write::{WriteError, WriteWork};

/// The walk of the objects of a drawing, and what it makes.
struct Sharers<'d> {
    held: Entries<'d>,
    /// The entries, and the folders of entries, that a frame before this one named.
    taken: HashSet<String>,
    /// The ids that the markup of a frame before this one has.
    ids: HashSet<String>,
    /// The highest number of an object in use.
    largest: u64,
    /// The entries that the copies are given.
    parts: Vec<Arc<Part>>,
    /// The names the folders of the copies had, each with the new one.
    folders: Vec<(String, String)>,
}

impl<'d> Sharers<'d> {
    fn of(doc: &'d Document) -> Sharers<'d> {
        let held = Entries::of(doc);
        let names = held.names.iter().copied().chain(held.picture_names());
        let largest = names.filter_map(number_of).chain(numbers_said(doc)).max().unwrap_or(0);
        Sharers { held, taken: HashSet::new(), ids: HashSet::new(), largest, parts: Vec::new(), folders: Vec::new() }
    }

    /// `list` with entries of its own for each copy in it; `None` when none is changed.
    fn shapes(&mut self, list: &ShapeList, depth: usize, work: &mut WriteWork) -> Result<Option<ShapeList>, WriteError> {
        if depth > MAX_SHAPE_DEPTH {
            return Ok(None);
        }
        work.charge_steps(list.len())?;
        let mut changed: Vec<(usize, Arc<Shape>)> = Vec::new();
        for (at, shape) in list.iter().enumerate() {
            let new = if is_object(shape) {
                self.object(shape, work)?
            } else if shape.children.is_empty() {
                None
            } else {
                self.shapes(&shape.children, depth.saturating_add(1), work)?.map(|children| Shape { children, ..Shape::clone(shape) })
            };
            changed.extend(new.map(|new| (at, Arc::new(new))));
        }
        if changed.is_empty() {
            return Ok(None);
        }
        let mut all: Vec<Arc<Shape>> = list.iter().cloned().collect();
        for (at, shape) in changed {
            if let Some(slot) = all.get_mut(at) {
                *slot = shape;
            }
        }
        Ok(Some(ShapeList::from_vec(all)))
    }

    /// `shape`, the frame of an object, with entries of its own when a frame before it names one of its object's, and without the ids a frame before it has; `None` when it stays as it is. **One that
    /// lacks a file stays as it is**: what it names leads to nothing, for the first and for the copy.
    fn object(&mut self, shape: &Shape, work: &mut WriteWork) -> Result<Option<Shape>, WriteError> {
        let Some(named) = self.held.named_by(shape) else { return Ok(None) };
        work.charge_steps(size_of_markup(shape))?;
        let objects = objects_said_by(shape);
        let own: Vec<&Named<'_>> = named.iter().filter(|found| objects.contains(&found.name)).collect();
        let mut new_names: HashMap<String, String> = HashMap::new();
        for found in &own {
            if !self.taken.insert(found.name.clone()) {
                self.largest = self.largest.saturating_add(1);
                new_names.insert(found.name.clone(), format!("Object {}", self.largest));
            }
        }
        for found in own.iter().filter(|found| new_names.contains_key(&found.name)) {
            for part in &found.entries {
                work.charge_steps(1)?;
                let name = new_name(&part.name, &new_names).unwrap_or_else(|| part.name.to_string());
                self.parts.push(Arc::new(Part { name: Arc::from(name), ..Part::clone(part) }));
            }
        }
        self.folders.extend(new_names.iter().map(|(was, new)| (was.clone(), new.clone())));
        // The picture that stands for the copy goes by the number of its object, as in a save into the file.
        let number = own.iter().rev().find_map(|found| new_names.get(&found.name)).cloned();
        if let (Some(number), Some(picture)) = (number, picture_of_entry(shape)) {
            let folder = picture.part.rfind('/').and_then(|at| picture.part.get(..=at)).unwrap_or_default();
            new_names.insert(picture.part.to_string(), format!("{folder}{number}"));
        }
        let has_ids_of_another = self.takes_ids(shape);
        let named_anew = (!new_names.is_empty()).then(|| renamed(shape, &new_names));
        let without = if has_ids_of_another { without_ids(named_anew.as_ref().unwrap_or(shape)) } else { None };
        Ok(without.or(named_anew))
    }

    /// Takes the ids in the markup of `shape`. → whether a frame before it has one of them.
    fn takes_ids(&mut self, shape: &Shape) -> bool {
        let mut ids: Vec<&str> = Vec::new();
        for placed in shape.ext.get().into_iter().flat_map(|data| data.odf.kept.kept.iter()) {
            ids_of(&placed.node, &mut ids);
        }
        if ids.iter().any(|id| self.ids.contains(*id)) {
            return true;
        }
        self.ids.extend(ids.into_iter().map(str::to_owned));
        false
    }

    /// The manifest rows of the folders the copies are given, as those of the folders they were copied from.
    fn rows(&self, rows: &[(Arc<str>, RawAttrs)]) -> Vec<(Arc<str>, RawAttrs)> {
        let mut out = Vec::new();
        for (was, new) in &self.folders {
            for (path, attrs) in rows.iter().filter(|(path, _)| path.ends_with('/')) {
                if let Some(rest) = path.strip_prefix(was.as_str()).filter(|rest| rest.starts_with('/')) {
                    out.push((Arc::from(format!("{new}{rest}")), attrs.clone()));
                }
            }
        }
        out
    }
}

/// `doc` with entries of its own for each object that a frame before it shows too, or `None` when no two frames share one. A drawing with no object costs a look at each shape.
pub(crate) fn with_entries_of_their_own(doc: &Document, work: &mut WriteWork) -> Result<Option<Document>, WriteError> {
    let mut sharers = Sharers::of(doc);
    let mut pages: Vec<(usize, ShapeList)> = Vec::new();
    for (at, page) in doc.pages.iter().enumerate() {
        pages.extend(sharers.shapes(&page.shapes, 0, work)?.map(|shapes| (at, shapes)));
    }
    if pages.is_empty() {
        return Ok(None);
    }
    let mut out = doc.clone();
    for (at, shapes) in pages {
        if let Some(page) = out.pages.get_mut(at) {
            Arc::make_mut(page).shapes = shapes;
        }
    }
    let rows = doc.ext.get().map(|data| sharers.rows(&data.odf.manifest_rows)).unwrap_or_default();
    if !rows.is_empty() {
        out.ext.make_mut().odf.manifest_rows.extend(rows);
    }
    if !sharers.parts.is_empty() {
        out.parts = SharedVec::from_vec(doc.parts.iter().cloned().chain(sharers.parts).collect());
    }
    Ok(Some(out))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/bookkeeping/came_back/sharers/tests.rs"]
mod tests;
