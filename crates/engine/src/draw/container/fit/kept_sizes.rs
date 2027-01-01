//! The containers of an opened file that keep the size the file gives them: the setting None for one that a shape in it stands out of.

use std::collections::BTreeSet;

use diacraft_doc::{Document, ShapeType};

use super::super::lists::Role;
use super::super::membership::{Graph, beneath};
use super::super::page::{Page, Rect};
use super::super::settings::{Resize, Settings, put_resize, resize_places};
use super::{asks_room, stands_out};
use crate::draw::Problem;

/// How many boxes a shape is held against for a step of the command's budget.
const BOXES_PER_STEP: usize = 64;

/// Gives each plain container of the page `page` that a shape in it stands out of the Automatic Resize None: for the reader of a file that has no such setting, as the last thing before the drawing is
/// the person's. A container grows to hold its members by the setting it has with none of its own, and this file drew the shape outside the box. Whose container a shape is in is told as a move
/// tells it, also of a shape the file ties to none. Every other container, and what a part of a swimlane structure says, stays as it is.
pub(crate) fn keep_sizes(doc: &mut Document, page: u32) -> Result<(), Problem> {
    let places = {
        let p = Page::read(doc, page)?;
        if p.containers.is_empty() {
            return Ok(());
        }
        resize_places(&p, to_keep(&p)?)?
    };
    for (at, plain) in places {
        put_resize(doc, page, at, plain, Resize::None)?;
    }
    Ok(())
}

/// The plain containers of the page that grow to hold their members and that a shape in them stands out of.
fn to_keep(page: &Page<'_>) -> Result<BTreeSet<u32>, Problem> {
    let mut keep = BTreeSet::new();
    let mut boxes: Vec<(u32, Rect)> = Vec::new();
    for id in &page.containers {
        let candidate = page.candidate(*id)?;
        if candidate.role != Role::Other || !candidate.takes || Settings::read(page, *id)?.resize != Resize::Expand {
            continue;
        }
        if stands_out(page, *id)? {
            keep.insert(*id);
        } else if let Some(own) = candidate.rect {
            boxes.push((*id, own));
        }
    }
    if boxes.is_empty() {
        return Ok(keep);
    }
    let shapes = page.doc.page(page.id).into_iter().flat_map(|held| held.shapes.iter());
    let mut graph = Graph::new();
    for shape in shapes.filter(|shape| shape.kind != ShapeType::Guide) {
        page.work.charge(boxes.len() / BOXES_PER_STEP + 1)?;
        let Some(own) = page.bounds(shape.id)? else { continue };
        // Only a shape with its middle in a box that does not hold it whole can stand out of the container it is in.
        let over: Vec<u32> =
            boxes.iter().filter(|(id, rect)| *id != shape.id && rect.contains(own.centre()) && !rect.holds(&own)).map(|(id, _)| *id).collect();
        if over.is_empty() || !asks_room(page, shape.id) || !page.containers_of(shape.id)?.is_empty() {
            continue;
        }
        if let Some(id) = beneath(page, &mut graph, shape.id, Some(&[]))?.takes.filter(|id| over.contains(id)) {
            keep.insert(id);
        }
    }
    Ok(keep)
}
