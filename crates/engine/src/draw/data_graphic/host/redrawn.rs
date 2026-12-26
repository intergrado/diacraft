//! The data graphic of shapes drawn again as the drawing holds its definition, for an edit of the shapes themselves: Change Shape, which gives a shape another frame and
//! other members, and an edit that gives a shape a field or takes one from it ([`late_fields`]).

pub(in crate::draw) mod late_fields;

use std::collections::HashMap;

use diacraft_doc::{Document, Shape, ShapeRef};

use super::super::colour::{self, Kept};
use super::super::definition::{self, Definition};
use super::super::page::{self, Definitions};
use super::{Job, draw, old_members, places_of};
use crate::draw::Problem;
use crate::draw::shapedata::{Field, read_at};

/// The shapes of one call that have one definition.
struct Alike {
    /// The definition's master.
    master: u32,
    definition: Definition,
    hosts: Vec<u32>,
}

/// The data the shapes had when their items were drawn, by the `ID` of each shape that has other fields now: it tells which item each member draws.
pub(in crate::draw) type Had = HashMap<u32, Vec<Field>>;

/// Whether the shape names a data graphic that the drawing holds, so that it can be drawn again. One that names a graphic the drawing has not stays as it is.
pub(in crate::draw) fn is_known(doc: &Document, shape: &Shape) -> bool {
    page::is_host(shape) && Definitions::of(doc.masters.iter()).named_by(shape).is_some_and(|master| definition::read(master).is_some())
}

/// The drawing with each cell of the shape at `at` that its data graphic wrote as it was before it: what a swap reads of the shape, so that the colour of its value does not travel as a
/// format of the shape's own. `None` for a shape with no data graphic of the drawing's.
pub(in crate::draw) fn without_its_cells(doc: &Document, page_id: u32, at: &ShapeRef) -> Result<Option<Document>, Problem> {
    if !doc.shape(at).is_some_and(|shape| is_known(doc, shape)) {
        return Ok(None);
    }
    let mut bare = doc.clone();
    colour::restore(&mut bare, page_id, at, Kept::All)?;
    Ok(Some(bare))
}

/// Draws again the data graphic of each of the shapes `ids` of a page that names one of the drawing's, with the members it holds now, drawn for the data `had` gives and else for those it has.
/// Any other shape stays as it is. New ids are above `above`. → the highest id given, 0 where nothing was drawn.
pub(in crate::draw) fn draw_again(doc: &mut Document, page_id: u32, ids: &[u32], had: &Had, above: u32) -> Result<u32, Problem> {
    let mut highest = 0;
    for Alike { definition, hosts, .. } in by_definition(doc, page_id, ids)? {
        crate::tally::draw::graphic_drawn_again(hosts.len());
        let mut jobs = Vec::with_capacity(hosts.len());
        for (host, at) in hosts.iter().zip(places_of(doc, page_id, &hosts)?) {
            let old = match had.get(host) {
                Some(listed) => old_members(doc, &at, &definition, listed)?,
                None => old_members(doc, &at, &definition, &read_at(doc, &at)?.fields)?,
            };
            jobs.push(Job { host: *host, old });
        }
        highest = highest.max(draw(doc, page_id, &jobs, &definition, &definition, above)?);
    }
    Ok(highest)
}

/// The shapes among `ids` that name a data graphic of the drawing's, by the graphic they name, in the order met.
fn by_definition(doc: &Document, page_id: u32, ids: &[u32]) -> Result<Vec<Alike>, Problem> {
    let known = Definitions::of(doc.masters.iter());
    let mut found: Vec<Alike> = Vec::new();
    for (id, at) in ids.iter().zip(places_of(doc, page_id, ids)?) {
        let Some(master) = doc.shape(&at).and_then(|shape| known.named_by(shape)) else { continue };
        if let Some(held) = found.iter_mut().find(|d| d.master == master.id) {
            held.hosts.push(*id);
        } else if let Some(definition) = definition::read(master) {
            found.push(Alike { master: master.id, definition, hosts: vec![*id] });
        }
    }
    Ok(found)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data_graphic/host/redrawn/tests.rs"]
mod tests;
