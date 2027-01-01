//! The events attached to an activity go where it goes when it is copied, cut, deleted or put in a container, as the members of a container do.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::event_glue::EventGlue;
use diacraft_doc::formula_glue::pin_point;
use diacraft_doc::{Connect, Document, Shape, ShapeRef, SheetRef};

use super::{handle, pin_form, record, stand};
use crate::draw::Problem;
use crate::draw::read::Reader;
use crate::draw::scan::find_named;

/// `ids` and, after them, the events attached to them ([`events_along`]).
pub(crate) fn with_events(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<u32>, Problem> {
    let mut all = ids.to_vec();
    all.extend(events_along(doc, page, ids)?);
    Ok(all)
}

/// The events of page `page` that are attached by their pins or handles to one of the shapes `ids` or to a shape inside one, and are neither among them nor inside one, in the order of their records. An event in
/// a group goes along with an activity of the same group alone. The page's `Connect` rows are read once.
pub(crate) fn events_along(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<u32>, Problem> {
    let records = record::on_page(doc, page);
    if records.is_empty() || ids.is_empty() {
        return Ok(Vec::new());
    }
    let named: HashSet<u32> = ids.iter().copied().collect();
    let places = find_named(doc, page, &records.iter().flat_map(|record| [record.event, record.glue.to]).collect())?;
    let reader = Reader::new(doc);
    let goes = |at: &ShapeRef| stand::is_among(doc, at, &named);
    let parent = |at: &ShapeRef| at.path.split_last().map(|(_, above)| above.to_vec());
    let is_beside = |at: &ShapeRef, on: &ShapeRef| at.path.len() == 1 || parent(at) == parent(on);
    let along = |record: &record::Record| {
        let (at, on) = (places.get(&record.event)?, places.get(&record.glue.to)?);
        let goes_along = goes(on) && !goes(at) && is_beside(at, on);
        (goes_along && record.glue.holds(doc.shape(at)?) && stand::is_pair(&reader, at, on)).then_some(record.event)
    };
    Ok(records.iter().filter_map(along).collect())
}

/// Makes the events that stay on page `page` attached to nothing where the shapes `gone`, which are to be taken out, are their activities: each stays where it is, and no cell of its glue names a shape
/// that is gone. Their rows go with those shapes.
pub(crate) fn let_go(doc: &mut Document, page: u32, gone: &BTreeSet<u32>) -> Result<(), Problem> {
    let left: Vec<record::Record> =
        record::on_page(doc, page).into_iter().filter(|record| gone.contains(&record.glue.to) && !gone.contains(&record.event)).collect();
    let places = find_named(doc, page, &left.iter().map(|record| record.event).collect())?;
    for record in left {
        let Some(at) = places.get(&record.event) else { continue };
        if doc.shape(at).is_some_and(|event| record.glue.holds(event)) && stand::is_event(&Reader::new(doc), at) {
            record::let_go_of(doc, page, at, &record.glue);
        }
    }
    Ok(())
}

/// Takes the glue out of the cells of the shapes that a copy holds without the shapes they are glued to, and the rows of it out of `rows`, the rows of the copy: an event glued to an activity, and any
/// other shape whose pin is glued to a point, which would stay at the point of the shape that was not copied. `shapes` are the shapes the copy is of, each with where it is in `doc`, and `copied` are the
/// `ID`s of those shapes and of all that is inside them.
pub(crate) fn free_copied<'c>(
    doc: &Document,
    shapes: impl Iterator<Item = (&'c ShapeRef, &'c mut Arc<Shape>)>,
    rows: &mut Vec<Connect>,
    copied: &HashSet<u32>,
) {
    let glued = |row: &Connect| Some((row.from_sheet, EventGlue::of_connect(row)?));
    let by_handle: HashMap<u32, EventGlue> =
        rows.iter().filter_map(glued).filter(|(_, glue)| !glue.is_by_pin() && !copied.contains(&glue.to)).collect();
    let reader = Reader::new(doc);
    let mut freed: HashSet<u32> = HashSet::new();
    for (at, shape) in shapes {
        if let Some((to, _)) = pin_point(shape).filter(|(to, _)| !copied.contains(to)) {
            pin_form::let_go(Arc::make_mut(shape), to);
            freed.insert(shape.id);
        }
        if by_handle.get(&shape.id).is_some_and(|glue| glue.holds(shape)) && stand::is_event(&reader, at) {
            let inherits = reader.resolver().inherits(&SheetRef::Shape(at.clone()), &handle::addr("X"));
            handle::free(&mut Arc::make_mut(shape).counted_sheet(), inherits);
            freed.insert(shape.id);
        }
    }
    if !freed.is_empty() {
        rows.retain(|row| !freed.contains(&row.from_sheet) || copied.contains(&row.to_sheet) || EventGlue::of_connect(row).is_none());
    }
}
