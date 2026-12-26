//! **The outlines of the shapes that a file holds**, as the writer is to be given them for the file.
//!
//! A file says in a few words that an outline is the master's, with the values it has on the shape, and draws it as a path. The writer makes both from the copy of the shape. A shape that holds no
//! outline of its own, or one with a cell that has no value, says neither. So the copy of such a shape has each of those outlines with the values it shows, its cells inherited, once the shape's size,
//! its outline, its group or its master's outline is not as the file has it, and in every later save. An outline of which a cell comes to no value is merged with the master's, formulas and all, and
//! the file holds it whole. Any other shape keeps what it holds, and the file its words. **With no file to save into, every shape is written new**: one that was read from a file holds the outlines
//! that are its master's as another new shape's copy does.

use super::as_master::{GEOMETRY, by_number, says_nothing};
use super::{Flattener, MAX_SECTIONS, deletions, own_markup};
use crate::io::formats::odgfile::flatten::empty_groups::is_kept_in_an_entry;
use crate::io::formats::odgfile::flatten::{PageBasis, Work};
use crate::io::formats::odgfile::held_numbers::OfFile;
use diacraft_doc::{
    Document, FormulaSlot, MAX_SHAPE_DEPTH, Master, Row, RowKey, Section, Shape, ShapeList, ShapeRef, Sheet, SheetRef, Value, owner_places_after,
};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// The cells of a shape that its outline is written by, in the element and in the words of the file.
const FRAME: [&str; 6] = ["Width", "Height", "Rounding", "Angle", "FlipX", "FlipY"];

/// Where a shape of a copy stands.
pub(in crate::io::formats::odgfile::flatten) struct Place {
    /// The shape of the model that it is a copy of.
    pub at: ShapeRef,
    /// The group it is in.
    pub round: Option<u32>,
    /// Whether a group round it is not as the file has it.
    pub redrawn: bool,
    /// Whether the shape of the page that it is, or is in, was edited since the file was read or saved.
    pub edited: bool,
}

/// The shapes of the masters whose outlines are not as the file has them, by the `ID` of the master and the shape's.
pub(in crate::io::formats::odgfile::flatten) type ChangedMasters = HashSet<(u32, u32)>;

impl Flattener<'_, '_, '_> {
    /// `copy`, the shape at `place` as the writer is to be given it, with the outlines that it and its members are to hold for the file; `None` when all of them hold those already. `file` is the
    /// page as the file has it.
    pub(in crate::io::formats::odgfile::flatten) fn outlines_for_the_file(
        &self,
        copy: &Arc<Shape>,
        place: &Place,
        file: &OfFile<'_>,
        work: &mut Work,
    ) -> Result<Option<Arc<Shape>>, String> {
        if copy.del || place.at.path.len() > MAX_SHAPE_DEPTH {
            return Ok(None);
        }
        let held = file.get(&copy.id);
        // (A new shape was flattened, and its steps are counted.)
        if held.is_some() || self.page_held.holds(copy) {
            work.tick(1)?;
        }
        let redrawn = place.redrawn || held.is_none_or(|(was, round)| *round != place.round || is_redrawn(was, copy));
        if copy.has_members() {
            return self.members_for_the_file(copy, place, redrawn, file, work);
        }
        // The outlines of a group ride in its entry of DiaCraft's document file, as it holds them.
        if is_kept_in_an_entry(copy, self.page_held) {
            return Ok(None);
        }
        let stands = match (self.page_held, held) {
            (PageBasis::Model, _) => !self.page_held.holds(copy),
            // A shape that the file does not hold is a new one, and has what it is to be given.
            (PageBasis::Index(_), None) => true,
            (PageBasis::Index(_), Some((was, _))) => {
                let same = !redrawn && !self.is_of_a_changed_master(&place.at, work) && same_outlines(was, copy, work)?;
                same && !(place.edited && self.leaves_one_to_other_cells(copy, &place.at, work)?)
            }
        };
        if stands {
            return Ok(None);
        }
        self.with_outlines(copy, &SheetRef::Shape(place.at.clone()), held.map(|(was, _)| *was), work)
    }

    /// [`Flattener::outlines_for_the_file`] for the members of the group `copy`.
    fn members_for_the_file(
        &self,
        copy: &Arc<Shape>,
        place: &Place,
        redrawn: bool,
        file: &OfFile<'_>,
        work: &mut Work,
    ) -> Result<Option<Arc<Shape>>, String> {
        let Some(model) = self.look.res.shape(&place.at) else { return Ok(None) };
        // The copy may hold a shape for each member that the group leaves to its master, which is none of the model's.
        let places: HashMap<u32, usize> = if model.children.len() == copy.children.len() {
            HashMap::new()
        } else {
            model.children.iter().enumerate().map(|(at, member)| (member.id, at)).collect()
        };
        let mut made: Vec<(usize, Arc<Shape>)> = Vec::new();
        for (slot, member) in copy.children.iter().enumerate() {
            let same_place = model.children.get(slot).is_some_and(|own| own.id == member.id).then_some(slot);
            let Some(at) = same_place.or_else(|| places.get(&member.id).copied()) else { continue };
            let at = place.at.child(u32::try_from(at).map_err(|_| "a group has too many members".to_owned())?);
            let of_member = Place { at, round: Some(copy.id), redrawn, edited: place.edited };
            made.extend(self.outlines_for_the_file(member, &of_member, file, work)?.map(|member| (slot, member)));
        }
        if made.is_empty() {
            return Ok(None);
        }
        // The first member that changes needs a copy of the group and of its list of members. Its sheet stays shared.
        work.charge(0, (copy.children.len() as u64).saturating_mul(8).saturating_add(size_of::<Shape>() as u64))?;
        let mut group = Shape::clone(copy);
        for (slot, member) in made {
            if let Some(held) = group.children.get_mut(slot) {
                *held = member;
            }
        }
        Ok(Some(Arc::new(group)))
    }

    /// Whether the outline of the master's shape that the shape at `at` stands for is not as the file has it.
    fn is_of_a_changed_master(&self, at: &ShapeRef, work: &Work) -> bool {
        if work.changed_masters.is_empty() {
            return false;
        }
        let Some(step) = self.look.res.master_step(at).ok().flatten() else { return false };
        self.look.res.shape(&step.shape).is_some_and(|theirs| work.changed_masters.contains(&(step.master, theirs.id)))
    }

    /// Whether the shape `copy` at `at` leaves an outline to its master that is worked out from more than the shape's own width and height, as a mark is that the data of its group shows or hides: the
    /// shape holds no value of it, so that nothing of the shape says when another is shown.
    fn leaves_one_to_other_cells(&self, copy: &Shape, at: &ShapeRef, work: &mut Work) -> Result<bool, String> {
        let Some(master) = self.counterpart(&SheetRef::Shape(at.clone())) else { return Ok(false) };
        // (Every section is a step for each shape, also one whose answer another shape asked for.)
        work.tick((copy.sheet.sections.len() as u64).saturating_add(master.sheet.sections.len() as u64))?;
        let own = by_number(&copy.sheet);
        for section in master.sheet.sections.iter().filter(|section| section.name.as_str() == GEOMETRY && !own.contains_key(&section.ix)) {
            if work.is_drawn_by_other_cells(section)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// `copy`, a copy of the shape at `at`, with each outline that it leaves open ([`is_left_open`]) as the copy of a new shape holds it, or merged with the master's where one of its cells is the shape's
    /// own or comes to no value. `was` is the shape as the file has it. `None` when it stands for no shape of a master, and when nothing changes.
    fn with_outlines(&self, copy: &Arc<Shape>, at: &SheetRef, was: Option<&Shape>, work: &mut Work) -> Result<Option<Arc<Shape>>, String> {
        let Some(master) = self.counterpart(at) else { return Ok(None) };
        // (A shape of more sections than a save writes of a new one is as the file gave it.)
        let Some(Ok(keys)) = self.look.res.effective_sections_within(at, GEOMETRY, MAX_SECTIONS) else { return Ok(None) };
        let (own, theirs, in_file) = (by_number(&copy.sheet), by_number(&master.sheet), was.map(|was| by_number(&was.sheet)));
        let mut made: Vec<Arc<Section>> = Vec::new();
        let mut merged: Vec<Arc<Section>> = Vec::new();
        for key in keys {
            work.tick(1)?;
            // (A number that two sections have says neither of them.)
            let held = match own.get(&key.ix) {
                Some(None) => continue,
                held => held.copied().flatten(),
            };
            let theirs = theirs.get(&key.ix).copied().flatten();
            let was = in_file.as_ref().map(|in_file| in_file.get(&key.ix).copied().flatten());
            if !is_left_open(held, theirs, was, work)? {
                continue;
            }
            let of_master = match theirs {
                Some(theirs) => self.of_master(at, &key, held, theirs, work)?,
                None => None,
            };
            match (of_master, held) {
                (Some(section), Some(held)) if Arc::ptr_eq(&section, held) => {}
                (Some(section), held) => {
                    if held.is_none() {
                        work.of_masters.leaves(self.page, copy.id, key.ix);
                    }
                    made.push(section);
                }
                (None, held) => {
                    made.push(Arc::new(self.merged_section(at, &key, work)?));
                    merged.extend(held.cloned());
                }
            }
        }
        if made.is_empty() {
            return Ok(None);
        }
        let mut made = Sheet { sections: made, ..Sheet::default() };
        // What the shape holds of its own of an outline that is merged: the rows it deletes, and the elements that no field reads.
        let own = Shape { sheet: Arc::new(Sheet { sections: merged, ..Sheet::default() }), ..Shape::default() };
        deletions::keep(&own, &HashSet::new(), &mut made, work)?;
        own_markup(&own, &HashSet::new(), &mut made, work)?;
        let mut sheet = Sheet::clone(&copy.sheet);
        for section in made.sections {
            let slot = sheet.sections.iter_mut().find(|held| held.name.as_str() == GEOMETRY && held.ix == section.ix);
            match slot {
                Some(slot) => *slot = section,
                None => sheet.sections.push(section),
            }
        }
        sheet.take_places_of(&copy.sheet);
        let passthrough = owner_places_after(&copy.passthrough, &copy.sheet, &sheet);
        let shape = Shape { sheet: Arc::new(sheet), passthrough, ..Shape::clone(copy) };
        let bytes = work.price(&shape);
        work.charge(0, bytes)?;
        Ok(Some(Arc::new(shape)))
    }
}

/// The shapes of the masters of `doc` whose outlines are others than in `was`, the drawing as its file has it: a step for each shape of a master that changed, and for each row looked at.
pub(in crate::io::formats::odgfile::flatten) fn changed_masters(
    doc: &Document,
    was: Option<&Document>,
    work: &mut Work,
) -> Result<ChangedMasters, String> {
    let mut changed = ChangedMasters::new();
    let Some(was) = was else { return Ok(changed) };
    let before: HashMap<u32, &Arc<Master>> = was.masters.iter().map(|master| (master.id, master)).collect();
    for master in doc.masters.iter() {
        let Some(old) = before.get(&master.id).filter(|old| !Arc::ptr_eq(old, master)) else { continue };
        let old: HashMap<u32, &Arc<Shape>> = shapes_of(&old.shapes).into_iter().map(|shape| (shape.id, shape)).collect();
        for shape in shapes_of(&master.shapes) {
            work.tick(1)?;
            let same = match old.get(&shape.id) {
                Some(old) => same_outlines(old, shape, work)?,
                None => false,
            };
            if !same {
                changed.insert((master.id, shape.id));
            }
        }
    }
    Ok(changed)
}

/// Whether the shape `now` is written with another frame, or stands for another shape of a master, than `was`.
fn is_redrawn(was: &Shape, now: &Shape) -> bool {
    (was.master, was.master_shape) != (now.master, now.master_shape)
        || !Arc::ptr_eq(&was.sheet, &now.sheet) && FRAME.into_iter().any(|name| value(was, name) != value(now, name))
}

fn value<'s>(shape: &'s Shape, name: &str) -> Option<&'s Value> {
    shape.sheet.cell(name)?.value.as_ref()
}

/// Whether two shapes hold the same outlines. A step for each row of one that is not the very one of the other.
fn same_outlines(was: &Shape, now: &Shape, work: &mut Work) -> Result<bool, String> {
    if Arc::ptr_eq(&was.sheet, &now.sheet) {
        return Ok(true);
    }
    let of = |shape: &Shape| -> Vec<Arc<Section>> { shape.sheet.sections.iter().filter(|s| s.name.as_str() == GEOMETRY).cloned().collect() };
    let (was, now) = (of(was), of(now));
    for (was, now) in was.iter().zip(&now).filter(|(was, now)| !Arc::ptr_eq(was, now)) {
        work.tick(now.rows.len() as u64)?;
        if was != now {
            return Ok(false);
        }
    }
    Ok(was.len() == now.len())
}

/// Whether what the shape holds of an outline, `held`, does not say all that it shows: it holds none, a cell inherits its formula, or it holds a part of its master's `theirs`. `was` is what the file has of
/// it, where there is a file to ask: with none, what a shape holds is all that it has.
fn is_left_open(
    held: Option<&Arc<Section>>,
    theirs: Option<&Arc<Section>>,
    was: Option<Option<&Arc<Section>>>,
    work: &mut Work,
) -> Result<bool, String> {
    let Some(held) = held else { return Ok(true) };
    if has_inherited(held, work)? {
        return Ok(true);
    }
    match was {
        Some(was) => is_a_part(held, theirs, was, work),
        None => Ok(false),
    }
}

/// Whether a cell of the section inherits its formula. A step for each row.
fn has_inherited(section: &Section, work: &mut Work) -> Result<bool, String> {
    work.tick(section.rows.len() as u64)?;
    let mut cells = section.cells.values().chain(section.rows.iter().flat_map(|row| row.cells.values()));
    Ok(cells.any(|cell| cell.formula == FormulaSlot::Inherit))
}

/// Whether the shape holds a part of the outline alone, as the one cell that a person typed over the master's section `theirs`, and shows the rest from there. `was` is the outline as the file has it:
/// one that the file has as short is all that the shape has. A step for each row.
fn is_a_part(own: &Section, theirs: Option<&Arc<Section>>, was: Option<&Arc<Section>>, work: &mut Work) -> Result<bool, String> {
    let Some(theirs) = theirs.filter(|theirs| !own.del && !theirs.del) else { return Ok(false) };
    let rows = own.rows.len().saturating_add(theirs.rows.len()).saturating_add(was.map_or(0, |was| was.rows.len()));
    work.tick(rows as u64)?;
    let size = |section: &Section| section.rows.iter().map(|row| row.cells.len()).fold(section.rows.len(), usize::saturating_add);
    if was.is_some_and(|was| size(was) <= size(own)) {
        return Ok(false);
    }
    let rows: HashMap<RowKey, &Arc<Row>> = own.rows.iter().filter_map(|row| Some((row.key(GEOMETRY)?, row))).collect();
    Ok(theirs.rows.iter().filter(|row| !row.del).any(|row| match row.key(GEOMETRY).and_then(|key| rows.get(&key)) {
        Some(held) => !held.del && row.cells.iter().any(|(name, cell)| !says_nothing(cell) && !held.cells.contains_key(name)),
        None => true,
    }))
}

/// The shapes of a master at every depth that the model allows.
fn shapes_of(top: &ShapeList) -> Vec<&Arc<Shape>> {
    let mut found: Vec<&Arc<Shape>> = Vec::new();
    let mut lists = vec![(top, 1)];
    while let Some((list, depth)) = lists.pop() {
        for shape in list.iter() {
            found.push(shape);
            if !shape.children.is_empty() && depth < MAX_SHAPE_DEPTH {
                lists.push((&shape.children, depth.saturating_add(1)));
            }
        }
    }
    found
}

#[cfg(test)]
#[path = "../../../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/flatten/flattener/changed_outlines/tests.rs"]
mod tests;
