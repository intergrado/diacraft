//! The units the markup of the file gives the first members of groups, by which the reader measures the groups ([`super::groups`]).
//!
//! **A drawing does not always say them.** A shape holds what its element was read with. A save may have written the shape as another element since, in the unit of the page, and a side typed in
//! another unit leaves the element in its own. The file says what it holds, and each save reads it again. An entry planned from the drawing alone would differ from the one the file reads as, and
//! every save would write the file again.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Page, Shape};

use super::Unit;
use super::groups::{first_member, markup_units, written_unit};
use crate::index::{PageShapes, ShapeIndex};
use crate::write::elements::own;
use crate::write::{PageDiff, Structure, WriteError, WriteWork};

/// The first members of groups whose markup has other units than the drawing says, by the `ID` of the page and of the shape. Each has the two pairs that its element may be written in, which are one
/// for an element of the file.
#[derive(Clone, Debug, Default)]
pub(crate) struct Members(HashMap<(u32, u32), [Sides; 2]>);

/// The units that the markup gives the `Width` and the `Height` of a shape.
pub(crate) type Sides = (Unit, Unit);

impl Members {
    /// What the markup may give the sides of `member`, a shape of the page numbered `page`, on which a new length is written in `write`.
    pub(super) fn markup(&self, page: u32, member: &Shape, write: &Unit) -> [Sides; 2] {
        self.0.get(&(page, member.id)).cloned().unwrap_or_else(|| {
            let sides = markup_units(member, write);
            [sides.clone(), sides]
        })
    }

    /// Those of `doc`, which is saved into the file that reads as `base`. `matched` says which page of the file each page of `doc` is, `held` and `fresh` which element of it each shape of the two is,
    /// and `pages` which shapes the save writes anew. The model writer writes each element in the unit it was read in, as the drawing says, so it has none. Every shape looked at is a step.
    pub(crate) fn of(
        (doc, base): (&Document, &Document),
        (matched, held, fresh): (&Structure, &ShapeIndex, &ShapeIndex),
        pages: &[PageDiff],
        work: &mut WriteWork,
    ) -> Result<Members, WriteError> {
        let mut out = Members::default();
        if work.model_path {
            return Ok(out);
        }
        let changed: HashMap<usize, &PageDiff> = pages.iter().map(|diff| (diff.page_at, diff)).collect();
        for (at, page) in doc.pages.iter().enumerate() {
            let firsts = first_members(page, work)?;
            if firsts.is_empty() {
                continue;
            }
            let new = changed.get(&at).map_or(&[][..], |diff| &diff.new);
            work.charge_steps(new.len())?;
            let new: HashSet<u32> = new.iter().map(|new| new.shape.id).collect();
            let (new, old): (Vec<&Shape>, Vec<&Shape>) = firsts.into_iter().partition(|first| new.contains(&first.id));
            out.written_anew(page, &new);
            let place = matched.matched.get(at).copied().flatten();
            let of_file = place.and_then(|place| Some((base.pages.get(place)?, held.page(place)?, fresh.page(place)?)));
            if let Some((was, held, fresh)) = of_file {
                out.of_the_file(page, &old, (was, held, fresh), work)?;
            }
        }
        Ok(out)
    }

    /// Those among `new`, which the save writes anew: in the unit of the page, or in the one they were read in where the new element has a place for it.
    fn written_anew(&mut self, page: &Page, new: &[&Shape]) {
        let write = written_unit(&page.sheet);
        let of_page = (write.clone(), write.clone());
        for shape in new {
            let read = markup_units(shape, &write);
            if read != of_page {
                self.0.insert((page.id, shape.id), [read, of_page.clone()]);
            }
        }
    }

    /// Those among `old`, whose elements the file holds: `was` is the page as the file reads.
    fn of_the_file(
        &mut self,
        page: &Page,
        old: &[&Shape],
        (was, held, fresh): (&Page, &PageShapes, &PageShapes),
        work: &mut WriteWork,
    ) -> Result<(), WriteError> {
        let (write, write_was) = (written_unit(&page.sheet), written_unit(&was.sheet));
        let asked: HashMap<u32, &Shape> = old.iter().filter_map(|first| Some((held.ordinal(first.id)?, *first))).collect();
        let mut pending: Vec<&Arc<Shape>> = if asked.is_empty() { Vec::new() } else { was.shapes.iter().collect() };
        while let Some(shape) = pending.pop() {
            work.charge_steps(1)?;
            pending.extend(shape.children.iter());
            let Some(now) = fresh.ordinal(shape.id).and_then(|ordinal| asked.get(&ordinal)) else { continue };
            let sides = markup_units(shape, &write_was);
            if sides != markup_units(now, &write) {
                self.0.insert((page.id, now.id), [sides.clone(), sides]);
            }
        }
        Ok(())
    }
}

/// The shape that each group of `page` is measured by, once for each: a group with no member that stands anywhere has none.
fn first_members<'a>(page: &'a Page, work: &mut WriteWork) -> Result<Vec<&'a Shape>, WriteError> {
    let mut out: HashMap<u32, &'a Shape> = HashMap::new();
    let mut pending: Vec<&'a Arc<Shape>> = page.shapes.iter().filter(|shape| own::is_drawn_group(shape)).collect();
    while let Some(group) = pending.pop() {
        work.charge_steps(1_usize.saturating_add(group.children.len()))?;
        let first = first_member(group);
        if first.id != group.id {
            out.insert(first.id, first);
        }
        pending.extend(group.children.iter().filter(|member| own::is_drawn_group(member)));
    }
    Ok(out.into_values().collect())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/units/members/tests.rs"]
mod tests;
