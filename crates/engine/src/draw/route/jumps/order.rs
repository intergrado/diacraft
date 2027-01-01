//! A change of the drawing order moves the line jumps at once, and the routes a rebuild works out are put on their connectors.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use diacraft_calc::Changes;
use diacraft_doc::{Document, Owner, SectionKey, ShapeRef, SheetRef};

use super::{MAX_JUMP_ROWS, MAX_PARTICIPANTS, MAX_TOTAL_POINTS, MAX_WORK, Pass, Rewrite, Settings, Walk, crosses, overlap, participants, spend};
use crate::draw::Problem;
use crate::draw::connectors::write_route;
use crate::draw::read::Reader;

impl Pass<'_, '_> {
    /// The routes to write for the connectors whose place against one they cross is not the place they had in `before`.
    fn turned(&self, before: &Document) -> Result<Vec<Rewrite>, Problem> {
        let mut rows_left = MAX_JUMP_ROWS;
        let Some(parts) = participants(self.doc, self.reader, self.page, &mut rows_left, &mut |_, _| true) else { return self.past(None) };
        let was = places_of(before, self.page);
        // The parts stand in the order they have now. Walked from the top, those seen that were below `me` before are the ones `me` changed places with.
        let mut above: BTreeMap<usize, usize> = BTreeMap::new();
        let mut turned: BTreeSet<usize> = BTreeSet::new();
        let mut work = MAX_WORK;
        for (i, me) in parts.iter().enumerate().rev() {
            let Some(&place) = was.get(&me.id) else { continue };
            for &j in above.range(..place).map(|(_, j)| j) {
                if !spend(&mut work, 1) {
                    return self.past(None);
                }
                let Some(other) = parts.get(j) else { continue };
                if (turned.contains(&i) && turned.contains(&j)) || !overlap(me.bbox, other.bbox) {
                    continue;
                }
                match crosses(&me.points, &other.points, &mut work) {
                    Some(true) => turned.extend([i, j]),
                    Some(false) => {}
                    None => return self.past(None),
                }
            }
            above.insert(place, i);
        }
        let held = turned.iter().filter_map(|&i| parts.get(i));
        if turned.len() > MAX_PARTICIPANTS || held.clone().map(|p| p.points.len()).sum::<usize>() > MAX_TOTAL_POINTS {
            return self.past(Some(&held.map(|p| p.id).collect()));
        }
        self.routes(&parts, &parts, &turned, &mut work)?.map_or_else(|| self.past(None), Ok)
    }
}

/// The place of each shape of page `page` in its drawing order, the members of the groups counted.
fn places_of(doc: &Document, page: u32) -> HashMap<u32, usize> {
    let mut places = HashMap::new();
    let Some(mut walk) = Walk::of_page(doc, page) else { return places };
    while let Some(shape) = walk.advance() {
        places.insert(shape.id, walk.place());
    }
    places
}

/// Writes `writes` on the connectors of page `page`. → the connectors written.
pub(super) fn write(doc: &mut Document, page: u32, writes: Vec<Rewrite>) -> Result<Vec<ShapeRef>, Problem> {
    let mut rewritten: Vec<ShapeRef> = Vec::with_capacity(writes.len());
    for (path, rows, inherited) in writes {
        write_route(doc, page, &path, rows, &inherited)?;
        crate::tally::draw::jump_route_written();
        rewritten.push(ShapeRef { owner: Owner::Page(page), path });
    }
    Ok(rewritten)
}

/// Works out what reads the routes of `rewritten`. The rows are written after the recalculation of the edit that moved the connectors, so what reads a route that was given a
/// hop, or lost one (a shape tied to it by `POINTALONGPATH`, a text that shows its length), is worked out now, and nothing else is (`Changes::only_if_read`). A recalculation
/// that runs out of its budget is no refusal of the edit, whose jumps are made: what reads the routes holds what it held, so the result is let go.
pub(super) fn work_out(doc: &mut Document, page: u32, rewritten: &[ShapeRef]) {
    if !rewritten.is_empty() {
        let _ = crate::draw::settle::recalculate_written(doc, page, rewritten, Vec::new());
    }
}

/// [`work_out`] within the `steps` of the evaluator left, which are taken off.
pub(super) fn work_out_within(doc: &mut Document, page: u32, rewritten: &[ShapeRef], steps: &mut u64) {
    if rewritten.is_empty() {
        return;
    }
    let sections = rewritten.iter().map(|at| (SheetRef::Shape(at.clone()), SectionKey::new("Geometry", Some(0)))).collect();
    let changes = Changes { sections, only_if_read: true, ..Changes::default() };
    // As `work_out`: a recalculation past the steps is no refusal, and what reads the routes holds what it held.
    let _ = crate::draw::settle::commit_within(doc, page, &changes, steps);
}

/// Makes the jumps again after the drawing order of page `page` was changed from that of `before`, on a page whose `LineJumpCode` goes by the order (4 and 5): the jumps of
/// each connector whose place against a connector it crosses is now the other one. A connector that only moved in the list keeps its rows, and so does one that only crosses
/// such a connector, which a file may have saved with no jump. Corners stay as they are.
pub(crate) fn refresh_order(doc: &mut Document, before: &Document, page: u32) -> Result<(), Problem> {
    let writes = {
        let reader = Reader::new(doc);
        let settings = Settings::of_page(&reader, page);
        if !matches!(settings.code, 4 | 5) {
            return Ok(());
        }
        Pass { doc, reader: &reader, page, settings }.turned(before)?
    };
    let rewritten = write(doc, page, writes)?;
    work_out(doc, page, &rewritten);
    Ok(())
}
