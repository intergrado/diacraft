//! The line jumps after shapes came to stand somewhere else with the routes they have: a paste, a duplicate, a drop of a group, a group and an ungroup.

use std::collections::HashSet;

use diacraft_doc::{Document, Owner, ShapeRef, SheetRef};

use super::near::Nearby;
use super::order::{work_out, write};
use super::walk::Walk;
use super::{MAX_JUMP_ROWS, MAX_PARTICIPANTS, MAX_WORK, Pass, Rewrite, Settings};
use crate::draw::Problem;
use crate::draw::read::Reader;
use crate::draw::scan;

impl Pass<'_, '_> {
    /// The routes to write now that the connectors `moved` stand where they are: theirs, and those of the connectors that cross them. No route on the page changed, so past what jumps are made
    /// for only those of `copied` lose theirs: a copy may hold a jump over a line that was not copied, and every other jump is where it was.
    fn carried(&self, moved: &HashSet<u32>, copied: &HashSet<u32>) -> Result<Vec<Rewrite>, Problem> {
        let past = || self.past(Some(copied));
        if moved.len() > MAX_PARTICIPANTS {
            return past();
        }
        let Some(nearby) = Nearby::of_page(self.doc, self.reader, self.page) else { return past() };
        let ids: Vec<u32> = moved.iter().copied().collect();
        let mut work = MAX_WORK;
        self.around(nearby, (ids.as_slice(), Some(Vec::new())), MAX_JUMP_ROWS, &mut work, &|_| past())
    }
}

/// Makes the line jumps again where the shapes `ids`, copies just put on page `page`, have connectors among them or inside them: theirs, and those of the connectors they cross.
pub(crate) fn refresh_arrived(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    refresh_carried(doc, page, ids, true)
}

/// Makes the line jumps again where the shapes `ids` of page `page`, which came into a group or out of one, have connectors among them or inside them: theirs, and those of the connectors they
/// cross.
pub(crate) fn refresh_regrouped(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    refresh_carried(doc, page, ids, false)
}

fn refresh_carried(doc: &mut Document, page: u32, ids: &[u32], copies: bool) -> Result<(), Problem> {
    let writes = {
        let reader = Reader::new(doc);
        let moved = connectors_among(doc, &reader, page, ids)?;
        if moved.is_empty() {
            return Ok(());
        }
        let none = HashSet::new();
        Pass { doc, reader: &reader, page, settings: Settings::of_page(&reader, page) }.carried(&moved, if copies { &moved } else { &none })?
    };
    let rewritten = write(doc, page, writes)?;
    work_out(doc, page, &rewritten);
    Ok(())
}

/// The `ID`s of the shapes among `ids` and inside them that may take part in the jumps: a connector DiaCraft made, or a shape glued at an end. What costs little is asked first, and nothing of
/// the rest of the page, so that shapes with no connector among them cost a look each.
fn connectors_among(doc: &Document, reader: &Reader<'_>, page: u32, ids: &[u32]) -> Result<HashSet<u32>, Problem> {
    let mut found: HashSet<u32> = HashSet::new();
    let mut others: HashSet<u32> = HashSet::new();
    let mut walk = Walk::of_shapes(doc, page, places(doc, page, ids)?);
    while let Some(shape) = walk.advance() {
        if walk.may_be_routed(shape) && reader.is_routed(&SheetRef::Shape(walk.at())) {
            found.insert(shape.id);
        } else {
            others.insert(shape.id);
        }
    }
    let glue = doc.page(page).into_iter().flat_map(|page| page.connects.iter());
    found.extend(glue.filter(|c| c.is_an_end() && others.contains(&c.from_sheet)).map(|c| c.from_sheet));
    Ok(found)
}

/// Where the shapes `ids` of page `page` are. Those of the page's list are looked for from its top, where a copy and a new group stand.
fn places(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<ShapeRef>, Problem> {
    let mut wanted: HashSet<u32> = ids.iter().copied().collect();
    let mut found: Vec<ShapeRef> = Vec::with_capacity(wanted.len());
    let Some(list) = doc.page(page).map(|page| &page.shapes) else { return Ok(found) };
    for place in (0..list.len()).rev() {
        if wanted.is_empty() {
            return Ok(found);
        }
        let Some((shape, at)) = list.get(place).zip(u32::try_from(place).ok()) else { continue };
        if !shape.del && wanted.remove(&shape.id) {
            found.push(ShapeRef { owner: Owner::Page(page), path: vec![at] });
        }
    }
    found.extend(scan::find_named(doc, page, &wanted)?.into_values());
    Ok(found)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/route/jumps/carried/tests.rs"]
mod tests;
