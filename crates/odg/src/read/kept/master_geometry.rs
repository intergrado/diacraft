//! The geometry of the masters' shapes, and the formulas of their frames, read ahead of the pages for the shapes whose data says that these are the master's
//! (item 5, and R31, item 4).
//!
//! The masters are read after the pages, and a shape's outline is not read when the master's stands for it, so the `Geometry` and the frame of the shapes that can be
//! named are read first. **A drawing with no such item pays nothing for it.** What a shape's item makes of the master's sections is kept by the master
//! shape and the text of the item, so that a thousand equal instances hold one geometry.

mod copied;
mod instance_member;
mod master_cell;
mod master_frame;
mod wanted;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{Master, Section, Shape};

use crate::error::OdgError;
use crate::ext::as_master::AsMaster;
use crate::ext::body::{Sc, peek_master};
use crate::ext::fingerprint::{Fp, master_geometry_fp};
use crate::ext::frame_as_master::FrameAsMaster;
use crate::read::elements::shapes::{MOST_SHARED, section_items};
use crate::read::styling::styles::OdfStyle;
use crate::read::{Reader, cost};
pub(in crate::read) use instance_member::InstanceMember;
pub(in crate::read) use master_frame::MasterFrame;
pub(crate) use wanted::Wanted;

/// The sections of an outline.
const GEOMETRY: &str = "Geometry";

/// The items the place of a thing kept here takes in its table, with the counts in front of it.
const PLACE: usize = 2;

/// The geometry of the masters' shapes that a shape's item can name, and what the items read so far made of it.
#[derive(Default)]
pub(crate) struct MasterGeometry {
    shapes: HashMap<Counterpart, Arc<MasterShape>>,
    /// By the master's shape and whether the shape has the size of the item: what each text gave, with nothing for [`Found::Resized`].
    made: HashMap<(Counterpart, bool), HashMap<String, Option<Sections>>>,
    made_count: usize,
    /// The master of the nearest group round the shapes being read that is an instance of one.
    above: Option<u32>,
    /// The `ID` of the one top-level shape of each master, for those with members that are wanted.
    tops: HashMap<u32, u32>,
    /// The members of the instances being read that were noted ([`MasterGeometry::note_member`]), and the most that were charged for.
    members: Vec<InstanceMember>,
    most_members: usize,
    /// How many members were noted when each instance being read began, innermost last.
    member_starts: Vec<usize>,
}

/// The `Geometry` sections of a master's shape with their stamp, and what its frame has.
struct MasterShape {
    stamp: Fp,
    sections: Vec<Arc<Section>>,
    frame: Arc<MasterFrame>,
}

/// What the item of a shape comes to that says that the formulas of its frame are the master's.
pub(in crate::read) enum FoundFrame {
    /// The master's shape is not in the file, or its formulas are not the ones the item was written for.
    Another,
    /// The item names a cell that has no formula of more than a number in the master.
    Unreadable,
    /// The formulas.
    Frame(Arc<MasterFrame>),
}

/// What a shape's item comes to.
pub(in crate::read) enum Found {
    /// The master's shape is not in the file, or its geometry is not the one the item was written for.
    Another,
    /// The item names a section the master's shape has not, or a value it has no place for.
    Unreadable,
    /// The shape has another size than the item's values belong to, and a cell of the sections has a formula and a saved value in the master. A cell that inherits both reads as the master's
    /// value, which is that of the master's size (`diacraft_doc::Resolved::holds_unsaved_formula`), and not as what the formula comes to on the shape.
    Resized,
    /// The sections the shape has.
    Sections(Sections),
}

/// The shape of a master that a shape stands for: the master, and the shape's `ID`, or none for the master's one top-level shape.
type Counterpart = (u32, Option<u32>);

/// The sections an item gives a shape, one list for every shape that says the same.
pub(in crate::read) type Sections = Arc<Vec<Arc<Section>>>;

impl MasterGeometry {
    /// Reads the geometry that the items of `styles` can name from the masters of DiaCraft's document file, whose root `file` is.
    pub(in crate::read) fn read(&mut self, r: &mut Reader, file: Option<&mut El>, styles: &[OdfStyle]) -> Result<(), OdgError> {
        let wanted = Wanted::of(styles);
        match file {
            Some(root) if !wanted.is_empty() => crate::ext::docfile::counted(r, |r| self.read_masters(r, root, &wanted)),
            _ => Ok(()),
        }
    }

    /// Reads the geometry that `wanted` names from the masters under `root`. The groups of the page are read already.
    pub(crate) fn read_masters(&mut self, r: &mut Reader, root: &mut El, wanted: &Wanted) -> Result<(), OdgError> {
        // A member's master is the one of a group of the page, whose entry names it.
        let named: usize = r.groups.masters().count();
        r.take_items(named.saturating_add(wanted.instances.len()))?;
        let mut masters: HashSet<u32> = if wanted.members.is_empty() { HashSet::new() } else { r.groups.masters().collect() };
        masters.extend(&wanted.instances);
        let sc = Sc::empty().enter(root);
        for node in &mut root.children {
            let Node::El(child) = node else { continue };
            r.take_items(1)?;
            // A master with no `id` is master 0, as the codec of the masters reads it: an attribute at its default is left out.
            let id = child.attr("id").map_or(Some(0), |text| text.parse::<u32>().ok());
            if !id.is_some_and(|id| masters.contains(&id)) || !sc.enter(child).is(child, "master") {
                continue;
            }
            if let Some(master) = peek_master(r, child)? {
                // The first master of an `ID` is the one the drawing's shapes find.
                masters.remove(&master.id);
                self.keep_shapes(r, &master, wanted)?;
            }
        }
        Ok(())
    }

    /// Keeps the shapes of `master` that are wanted, members at any depth, the first of an `ID` winning.
    fn keep_shapes(&mut self, r: &mut Reader, master: &Master, wanted: &Wanted) -> Result<(), OdgError> {
        r.take_items(master.shapes.len())?;
        let mut live = master.shapes.iter().filter(|shape| !shape.del);
        let only = live.next().filter(|_| live.next().is_none());
        if let Some(only) = only.filter(|_| wanted.instances.contains(&master.id)) {
            self.keep(r, (master.id, None), only)?;
        }
        if wanted.members.is_empty() {
            return Ok(());
        }
        if let Some(only) = only {
            r.take_items(PLACE)?;
            r.holds_for_later(PLACE);
            self.tops.insert(master.id, only.id);
        }
        let mut seen: HashSet<u32> = HashSet::new();
        let mut stack: Vec<(&Shape, usize)> = master.shapes.iter().rev().map(|shape| (&**shape, 1)).collect();
        while let Some((shape, depth)) = stack.pop() {
            r.take_items(1)?;
            if wanted.members.contains(&shape.id) && seen.insert(shape.id) {
                self.keep(r, (master.id, Some(shape.id)), shape)?;
            }
            if depth < diacraft_doc::MAX_SHAPE_DEPTH {
                stack.extend(shape.children.iter().rev().map(|child| (&**child, depth + 1)));
            }
        }
        Ok(())
    }

    /// Keeps the geometry of one shape and the formulas of its frame. The charge of what is kept pays for the passes that stamp them.
    fn keep(&mut self, r: &mut Reader, at: Counterpart, shape: &Shape) -> Result<(), OdgError> {
        if self.shapes.contains_key(&at) {
            return Ok(());
        }
        r.take_items(shape.sheet.sections.len())?;
        let sections: Vec<Arc<Section>> = shape.sheet.sections.iter().filter(|section| section.name.as_str() == GEOMETRY).cloned().collect();
        let held = sections.iter().map(|section| section_items(section)).fold(PLACE + cost::SECTION, usize::saturating_add);
        let frame = MasterFrame::of(shape);
        let held = held.saturating_add(frame.items());
        r.take_items(held)?;
        r.holds_for_later(held);
        self.shapes.insert(at, Arc::new(MasterShape { stamp: master_geometry_fp(shape), sections, frame: Arc::new(frame) }));
        Ok(())
    }

    /// Notes the master of a group whose members are read next, where it is an instance of one, and gives what [`MasterGeometry::leave`] puts back.
    pub(in crate::read) fn enter(&mut self, master: Option<u32>) -> Option<u32> {
        let above = self.above;
        self.above = master.or(above);
        if master.is_some() {
            self.member_starts.push(self.members.len());
        }
        above
    }

    /// Ends the members of a group.
    pub(in crate::read) fn leave(&mut self, above: Option<u32>) {
        self.above = above;
    }

    /// The shape of a master that a shape with this link stands for, among the members being read.
    fn counterpart(&self, link: (Option<u32>, Option<u32>)) -> Option<Counterpart> {
        match (link, self.above) {
            ((Some(master), _), _) => Some((master, None)),
            ((None, Some(shape)), Some(master)) => Some((master, Some(shape))),
            _ => None,
        }
    }

    /// What the item `item` for the frame of a shape with this link to a master and one of its shapes comes to, among the members being read.
    pub(in crate::read) fn frame(&self, link: (Option<u32>, Option<u32>), item: &FrameAsMaster) -> FoundFrame {
        let shape = self.counterpart(link).and_then(|at| self.shapes.get(&at));
        match shape.map(|shape| &shape.frame).filter(|frame| frame.stamp == item.stamp) {
            None => FoundFrame::Another,
            Some(frame) if item.named().is_within(frame.named()) => FoundFrame::Frame(Arc::clone(frame)),
            Some(_) => FoundFrame::Unreadable,
        }
    }

    /// Notes a member of the instance being read whose frame inherits formulas. The nearest group round it that is an instance takes it ([`MasterGeometry::take_members`]).
    pub(in crate::read) fn note_member(&mut self, r: &mut Reader, member: InstanceMember) -> Result<(), OdgError> {
        // The list is let go of with each instance, and held no longer than its members at once.
        if self.members.len() >= self.most_members {
            r.take_model_bytes(cost::slot(size_of::<InstanceMember>()))?;
            self.most_members = self.most_members.saturating_add(1);
        }
        self.members.push(member);
        Ok(())
    }

    /// The members noted of the instance of `master` that has been read now, and the `ID` of the master's top-level shape. The instances in it have taken their own.
    pub(in crate::read) fn take_members(&mut self, master: u32) -> (Vec<InstanceMember>, Option<u32>) {
        let start = self.member_starts.pop().unwrap_or(0).min(self.members.len());
        (self.members.split_off(start), self.tops.get(&master).copied())
    }

    /// What the item `item`, whose text is `text`, gives a shape with this link to a master and one of its shapes, among the members being read. `fits` says that the shape has the size the item's
    /// values belong to: at another, a cell with a formula has no value, and one the master has a value for leaves the outline to the markup ([`Found::Resized`]).
    pub(in crate::read) fn find(
        &mut self,
        r: &mut Reader,
        link: (Option<u32>, Option<u32>),
        (item, text): (&AsMaster, &str),
        fits: bool,
    ) -> Result<Found, OdgError> {
        let Some(at) = self.counterpart(link) else { return Ok(Found::Another) };
        let Some(shape) = self.shapes.get(&at).filter(|shape| shape.stamp == item.stamp) else { return Ok(Found::Another) };
        if let Some(made) = self.made.get(&(at, fits)).and_then(|made| made.get(text)) {
            r.take_items(made.as_ref().map_or(1, |made| made.len()))?;
            return Ok(made.as_ref().map_or(Found::Resized, |made| Found::Sections(Arc::clone(made))));
        }
        let Some(sections) = copied::sections(r, &shape.sections, item, fits)? else { return Ok(Found::Unreadable) };
        r.take_items(PLACE.saturating_add(sections.len()))?;
        let sections = (fits || !copied::follows_the_size(r, &shape.sections, item)?).then(|| Arc::new(sections));
        if self.made_count < MOST_SHARED {
            r.take_bytes(text.len())?;
            let own = sections.iter().flat_map(|made| made.iter()).map(|section| section_items(section)).fold(PLACE, usize::saturating_add);
            r.holds_for_later(own.saturating_add(cost::text(text.len()).div_ceil(crate::read::ITEM_BYTES)));
            self.made.entry((at, fits)).or_default().insert(text.to_owned(), sections.clone());
            self.made_count += 1;
        }
        Ok(sections.map_or(Found::Resized, Found::Sections))
    }
}
