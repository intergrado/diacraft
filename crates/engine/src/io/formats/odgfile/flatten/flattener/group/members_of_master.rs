//! The members that an instance of a group leaves to its master (item 5): the page shows them, so the file gets an element for each, and the drawing keeps none.

use super::super::super::entry::Entry;
use super::super::super::{PageBasis, Work};
use super::super::look_of_the_link::Looks;
use super::Flattener;
use diacraft_doc::{Member, Owner, Shape, ShapeList, ShapeRef, ShapeType};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// One member of a group in the copy the writer is given.
pub(super) enum Slot {
    /// A member the group holds, by its place among them (a deleted-member marker is one).
    Own(usize),
    /// The shape of the master that stands for a member the group leaves out.
    OfMaster(ShapeRef),
}

impl Flattener<'_, '_, '_> {
    /// The members of the group `shape` at `at` in the order the page shows them: those it holds, and those it leaves to its master. **A flat file has no entry to say which members the group leaves out**, so it gets
    /// none of these; nor does a group of the file that has its element for one already, which the writer finds in the index.
    pub(super) fn members_shown(&self, shape: &Shape, at: &ShapeRef, work: &mut Work) -> Result<Vec<Slot>, String> {
        let own = shape.children.len();
        if work.flat_file || (shape.master.is_none() && shape.master_shape.is_none()) {
            return Ok((0..own).map(Slot::Own).collect());
        }
        let members = self.look.res.effective_members(at).unwrap_or_default();
        work.tick(members.len() as u64)?;
        let mut order = Vec::new();
        order.try_reserve(own.max(members.len())).map_err(|_| "there is not enough memory to save the new shapes".to_owned())?;
        let mut next = 0usize;
        for member in members {
            match member {
                Member::Local(at) => {
                    let place = at.path.last().and_then(|place| usize::try_from(*place).ok()).unwrap_or(next);
                    order.extend((next..=place).map(Slot::Own));
                    next = next.max(place.saturating_add(1));
                }
                Member::Omitted(of) => {
                    let in_the_file = self.look.res.shape(&of).is_none_or(|master| self.has_an_element(shape.id, master.id));
                    if !in_the_file {
                        order.push(Slot::OfMaster(of));
                    }
                }
            }
        }
        order.extend((next..own).map(Slot::Own));
        Ok(order)
    }

    /// Whether the file has an element for the member of the group `group` that stands for the shape `of` of its master.
    fn has_an_element(&self, group: u32, of: u32) -> bool {
        matches!(self.page_held, PageBasis::Index(page) if page.has_the_member_of_master(group, of))
    }

    /// The copy of the shape of the master at `of` for a member that a group of the page leaves to it: **the shape as its master shows it**, which is what the page shows, with an `ID` that is none of the page's. It
    /// stands for the master's shape as a member the group holds does, and a group in it is named after its `ID`, so that its data has a key.
    pub(super) fn member_of_master(&self, of: &ShapeRef, work: &mut Work) -> Result<Entry, String> {
        let gone = || "a master of the drawing went away".to_owned();
        let master = Arc::clone(self.look.res.shape(of).ok_or_else(gone)?);
        let price = work.price(&master);
        work.charge(0, price)?;
        let (glued, group_names) = (HashMap::new(), HashMap::new());
        let one = Flattener {
            look: self.look,
            draw: self.draw,
            page: self.page,
            pos: self.pos,
            glued: &glued,
            masters: self.masters,
            theme: self.theme,
            themed_page: self.themed_page,
            group_names: &group_names,
            // The shapes of a master are none of the page's, whatever their numbers are.
            page_held: PageBasis::Model,
            members: None,
            from_vsdx: false,
        };
        // (A look is noted under the number of its shape, and a shape of the page may have the number that the master's has.)
        let of_the_page = std::mem::take(&mut work.looks);
        let made = one.shape_at(&master, of.clone(), false, work);
        let of_the_master = std::mem::replace(&mut work.looks, of_the_page);
        let mut entry = made?;
        let mut copy = self.numbered(&entry.flat, &of_the_master, work)?;
        copy.master = None;
        copy.master_shape = Some(master.id);
        work.from_master.push((self.page, copy.id));
        entry.flat = Arc::new(copy);
        Ok(entry)
    }

    /// `shape` with `ID`s that are none of the page's, on itself and on all that is in it, and with the looks that `looks` holds for them.
    fn numbered(&self, shape: &Shape, looks: &Looks, work: &mut Work) -> Result<Shape, String> {
        work.tick(1)?;
        let mut copy = Shape::clone(shape);
        copy.id = self.free_number(work)?;
        work.looks.note_as(self.page, (looks, shape.id), copy.id);
        if copy.kind == ShapeType::Group || copy.has_members() {
            let name: Arc<str> = Arc::from(format!("Group_{}", copy.id));
            (copy.name, copy.name_u) = (Some(Arc::clone(&name)), Some(name));
        }
        for at in 0..copy.children.len() {
            if let Some(slot) = copy.children.get_mut(at) {
                *slot = Arc::new(self.numbered(slot, looks, work)?);
            }
        }
        Ok(copy)
    }

    /// The next number, from the last there is, that no shape of the page or of the file's page has.
    fn free_number(&self, work: &mut Work) -> Result<u32, String> {
        if work.high_numbers.as_ref().is_none_or(|(page, _)| *page != self.page) {
            work.high_numbers = Some((self.page, self.high_numbers(work)?));
        }
        loop {
            work.tick(1)?;
            let id = u32::MAX.checked_sub(work.numbers_of_master).ok_or_else(|| "a page has too many shapes".to_owned())?;
            work.numbers_of_master = work.numbers_of_master.saturating_add(1);
            let in_the_file = matches!(self.page_held, PageBasis::Index(page) if page.ordinal(id).is_some());
            if !in_the_file && work.high_numbers.as_ref().is_none_or(|(_, taken)| !taken.contains(&id)) {
                return Ok(id);
            }
        }
    }

    /// The numbers of the shapes of the page that are in the upper half of what a number may be, each shape a step.
    fn high_numbers(&self, work: &mut Work) -> Result<HashSet<u32>, String> {
        let mut out = HashSet::new();
        let mut stack: Vec<&ShapeList> = self.look.res.shapes(Owner::Page(self.page)).into_iter().collect();
        while let Some(list) = stack.pop() {
            for shape in list.iter() {
                work.tick(1)?;
                if shape.id > u32::MAX / 2 {
                    out.insert(shape.id);
                }
                if !shape.children.is_empty() {
                    stack.push(&shape.children);
                }
            }
        }
        Ok(out)
    }
}
