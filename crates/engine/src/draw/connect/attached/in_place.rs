//! The events of a drawing that is read from a file, attached where they stand.

use std::collections::{BTreeMap, HashSet};

use diacraft_doc::formula_glue::pin_record;
use diacraft_doc::{Document, ShapeRef, SheetRef};

use super::stand::{self, Stand};
use super::{pin_form, record};
use crate::calc_index::changes_between;
use crate::draw::pin_glue::PinGlue;
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::scan::find_named;
use crate::draw::settle::commit;
use crate::draw::{Problem, container};
use crate::solutions::process::graph::ElementKind;

/// An event that is glued: where it is, the glue, and where its pin is in the frame of its parent.
type Glued = (ShapeRef, PinGlue, P);

/// Attaches each event of `events`, as `(event, activity)`, to its activity on page `page`: one on a task or a collapsed sub-process by a record at the connection point nearest its middle, one on an
/// expanded sub-process as a member on the edge nearest it. No shape moves, so an event whose middle is off the outline stays where it is. A pair that is no event and activity is left alone. The page
/// is read once and written once, and worked out once.
pub(crate) fn attach_in_place(doc: &mut Document, page: u32, events: &[(u32, u32)]) -> Result<(), Problem> {
    if events.is_empty() {
        return Ok(());
    }
    let ids: HashSet<u32> = events.iter().flat_map(|(event, activity)| [*event, *activity]).collect();
    let places = find_named(doc, page, &ids)?;
    let (mut rows, mut glued, mut edges) = (BTreeMap::new(), Vec::<Glued>::new(), Vec::new());
    {
        let reader = Reader::new(doc);
        for (event, activity) in events {
            let (Some(at), Some(on)) = (places.get(event), places.get(activity)) else { continue };
            if !stand::is_event(&reader, at) {
                continue;
            }
            let kind = ElementKind::of(&reader, &SheetRef::Shape(on.clone()));
            let stand = Stand::read(&reader, at, on);
            let side = stand.outline.nearest(stand.inner, None).side;
            let pin = reader.pose(&SheetRef::Shape(at.clone())).pin;
            if kind.is_some_and(ElementKind::is_expanded) {
                edges.push((*event, *activity, side.edge()));
            } else if kind.is_some_and(ElementKind::takes_events)
                && let Some(glue) = pin_form::glue_at(&reader, (at, pin), (*activity, on), (stand.outline, side))
            {
                rows.insert(*event, Some(pin_record(*event, *activity, glue.index.saturating_add(1))));
                glued.push((at.clone(), glue, pin));
            }
        }
    }
    if !edges.is_empty() {
        container::join_edges(doc, page, &edges)?;
    }
    if rows.is_empty() {
        return Ok(());
    }
    let was = doc.clone();
    record::put_rows(doc, page, rows);
    for (at, glue, pin) in glued {
        pin_form::write(doc, page, &at, (&glue, pin), None)?;
    }
    commit(doc, page, &changes_between(&was, doc, page))
}
