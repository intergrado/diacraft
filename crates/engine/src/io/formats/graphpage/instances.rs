//! The instances a page is made of: the master each comes from, brought into the drawing once, and the `ID` and the name each goes by.

mod unmade;

pub(crate) use unmade::Unmade;

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, Links, Shape, ShapeList};

use super::{Meter, NoMemory};
use crate::draw::{names, page_mut, page_stats};
use crate::stencil::{MasterSpec, Units, attach_members, drops_as_group, ensure_master_in, find_master};

/// What the model holds for a master, which a drawing has once.
const MASTER_BYTES: usize = 2_097_152;

/// What the next instance on a page takes from those before it. Asked of the page once, and kept, so that a shape costs the same however many the page holds.
pub(crate) struct Instances {
    units: Units,
    highest: u32,
    /// The names that an instance has alone.
    held: HashSet<String>,
}

impl Instances {
    /// For the page `page` as it is now.
    pub(crate) fn of(doc: &Document, page: u32) -> Result<Instances, NoMemory> {
        let (highest, _) = page_stats(doc, page).ok_or(NoMemory)?;
        Ok(Instances { units: Units::of_page(doc, page), highest, held: HashSet::new() })
    }

    pub(crate) fn next_id(&mut self) -> Result<u32, NoMemory> {
        self.highest = self.highest.checked_add(1).ok_or(NoMemory)?;
        Ok(self.highest)
    }

    /// Takes the `ID`s up to `highest` as given.
    pub(crate) fn took(&mut self, highest: u32) {
        self.highest = self.highest.max(highest);
    }

    pub(crate) fn units(&self) -> Units {
        self.units
    }

    /// Makes `shape` an instance of the master called `id` in the catalogue, with the name its drop would give it and no style link of its own.
    pub(crate) fn become_one(&mut self, doc: &mut Document, meter: &mut Meter, shape: &mut Shape, id: &str) -> Result<&'static MasterSpec, Unmade> {
        let master = find_master(id).ok_or(NoMemory)?;
        let before = doc.masters.len();
        shape.master = Some(ensure_master_in(doc, master, self.units).map_err(|error| Unmade::Master(error.into()))?);
        crate::draw::shapes::instance_links::leave_to_the_master(shape);
        if doc.masters.len() > before {
            meter.charge(MASTER_BYTES)?;
        }
        let base = names::base_name(master.name);
        let name = if self.held.contains(&base) { names::numbered(&base, shape.id) } else { base.as_str().into() };
        self.held.insert(base);
        names::set_name(shape, name);
        Ok(master)
    }

    /// `shape`, an instance of `master` that [`Instances::become_one`] made, with a member for each the master has, as a drop on the page `page` lists them; a shape of a master that is no
    /// group is given back as it is. It is put on the page for its members and taken off again, so a page that holds few shapes is the cheap one to call this on.
    pub(crate) fn with_members(&mut self, doc: &mut Document, page: u32, shape: Shape, master: &MasterSpec) -> Result<Arc<Shape>, Unmade> {
        if !drops_as_group(master, self.units) {
            return Ok(Arc::new(shape));
        }
        let (shape_id, of) = (shape.id, shape.master.ok_or(NoMemory)?);
        page_mut(doc, page).ok_or(NoMemory)?.push_shape(Arc::new(shape));
        if let Some(highest) = attach_members(doc, page, shape_id, of, shape_id).map_err(Unmade::Master)? {
            self.took(highest);
        }
        let held = page_mut(doc, page).ok_or(NoMemory)?;
        let mut all: Vec<Arc<Shape>> = held.shapes.iter().cloned().collect();
        let made = all.pop().ok_or(NoMemory)?;
        held.shapes = ShapeList::from_vec(all);
        Ok(made)
    }
}

/// Lets `shape`, a connector made as the connector tool makes one, take its look from its master: what the tool writes for a connector with no master would hide the master's arrowhead, its
/// see-through inside, whether it may be split, and its styles.
pub(crate) fn dress(shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    for name in ["EndArrow", "FillPattern", "ShapeSplittable"] {
        sheet.cells.remove(name);
    }
    sheet.links = Links::default();
}
