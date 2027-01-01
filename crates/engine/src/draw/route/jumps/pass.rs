//! One rebuild of the line jumps of a page: which connectors it reaches, and the routes it writes.

use std::collections::{BTreeSet, HashMap, HashSet};

use diacraft_doc::{Document, SectionKey, ShapeRef, SheetRef};

use super::drawn::is_legs_and_jumps;
use super::near::Nearby;
use super::{
    MAX_JUMP_ROWS, MAX_PARTICIPANTS, MAX_TOTAL_POINTS, MAX_WORK, Part, Rewrite, Settings, current_rows, holds_a_jump, is_plain, local, old_routes,
    participants, path_of, route_row_count, rows_are_plain, same_rows, spend,
};
use crate::draw::Problem;
use crate::draw::connectors::{inherited_rows, route_section_rows};
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::rows;
use crate::draw::worked::Worked;

/// What one rebuild of the jumps of a page reads.
pub(super) struct Pass<'a, 'r> {
    pub(super) doc: &'a Document,
    pub(super) reader: &'a Reader<'r>,
    pub(super) page: u32,
    pub(super) settings: Settings,
}

/// The answer past what jumps are made for, told the connectors reached where they are known.
type PastAnswer<'f> = dyn Fn(Option<&HashSet<u32>>) -> Result<Vec<Rewrite>, Problem> + 'f;

impl Pass<'_, '_> {
    pub(super) fn writes(&self, before: &Document, rerouted: &[u32], all: bool) -> Result<Vec<Rewrite>, Problem> {
        // More connectors changed than a rebuild reaches: none is read for it.
        if rerouted.len() > MAX_PARTICIPANTS {
            return self.past(None);
        }
        let Some(mut nearby) = Nearby::of_page(self.doc, self.reader, self.page) else { return self.past(None) };
        let mut rows_left = MAX_JUMP_ROWS;
        // With the page's code at 0 only a connector with a code of its own (2, always) can carry a jump, and none does at an edit that changes
        // none: nothing to rebuild unless the page's cells were just changed. One such connector, wherever it is, has the others looked at.
        if !all && self.settings.code == 0 {
            if !nearby.may_hold_a_code() {
                return Ok(Vec::new());
            }
            if nearby.read_all(&mut rows_left).is_none() {
                return self.past(None);
            }
            if !nearby.parts().iter().any(|part| part.code != 0) {
                return Ok(Vec::new());
            }
        }
        let old = if all {
            None
        } else {
            let Some(old) = old_routes(before, self.page, rerouted, &mut rows_left) else { return self.past(None) };
            Some(old)
        };
        let mut work = MAX_WORK;
        self.around(nearby, (rerouted, old), rows_left, &mut work, &|only| self.past(only))
    }

    /// The routes to write for every connector of the page, the crossing pairs tested taken off `work`, which the caller shares among pages.
    pub(super) fn every(&self, work: &mut u64) -> Result<Vec<Rewrite>, Problem> {
        let Some(nearby) = Nearby::of_page(self.doc, self.reader, self.page) else { return self.past(None) };
        self.around(nearby, (&[], None), MAX_JUMP_ROWS, work, &|only| self.past(only))
    }

    /// The routes to write after the connectors `changed.0` came to have the routes they have, in place of the routes `changed.1` they had (with none, every connector is made again), reading
    /// within `rows_left` the connectors near these and near those written, the crossing pairs tested taken off `work`. `past` gives the answer where that is more than jumps are made for, told the connectors reached where they are known.
    pub(super) fn around(
        &self,
        mut nearby: Nearby<'_, '_>,
        changed: (&[u32], Option<Vec<Vec<P>>>),
        mut rows_left: usize,
        work: &mut u64,
        past: &PastAnswer<'_>,
    ) -> Result<Vec<Rewrite>, Problem> {
        let Some((met, affected)) = nearby.reached(changed.0, changed.1, &mut rows_left, work) else { return past(None) };
        let held: Vec<&Part> = met.iter().filter_map(|&i| nearby.parts().get(i)).collect();
        if met.len() > MAX_PARTICIPANTS || held.iter().map(|p| p.points.len()).sum::<usize>() > MAX_TOTAL_POINTS {
            return past(Some(&held.iter().map(|p| p.id).collect()));
        }
        if nearby.read_around(&affected, &mut rows_left).is_none() {
            return past(None);
        }
        self.routes(nearby.parts(), nearby.parts(), &affected, work)?.map_or_else(|| past(None), Ok)
    }

    /// Past what jumps are made for: takes the jumps off the connectors that hold one (those of `only`, or all of them), since one left where no line crosses
    /// any more would stay, and says it.
    pub(super) fn past(&self, only: Option<&HashSet<u32>>) -> Result<Vec<Rewrite>, Problem> {
        if self.settings.code != 0 {
            crate::draw::EditRoutes::note_no_jumps(self.page);
        }
        let mut rows_left = MAX_JUMP_ROWS;
        let mut looked = HashMap::new();
        let mut jumped = |id: u32, at: &ShapeRef| only.is_none_or(|o| o.contains(&id)) && holds_a_jump(self.doc, at, &mut looked);
        let parts = participants(self.doc, self.reader, self.page, &mut rows_left, &mut jumped).unwrap_or_default();
        let mut work = MAX_WORK;
        Ok(self.routes(&parts, &[], &(0..parts.len()).collect(), &mut work)?.unwrap_or_default())
    }

    /// The routes to write for the connectors `affected` of `parts`, with their jumps over the connectors of `over`. `None` when the budget of `work` is spent.
    pub(super) fn routes(&self, parts: &[Part], over: &[Part], affected: &BTreeSet<usize>, work: &mut u64) -> Result<Option<Vec<Rewrite>>, Problem> {
        let mut writes: Vec<Rewrite> = Vec::new();
        let others: Vec<&Part> = over.iter().collect();
        // A connector on a locked layer takes no jump and loses none: its route is rows of its own, which a locked shape does not have written.
        // It still crosses the others, which carry a jump over it as the page's code gives them one.
        let mut locks = crate::draw::layers::Locks::default();
        let worked = Worked::new(self.doc);
        for &i in affected {
            let Some(me) = parts.get(i) else { continue };
            if let Some(shape) = self.doc.shape(&me.at)
                && locks.of(&worked, self.page, shape, || SheetRef::Shape(me.at.clone()))?.is_some()
            {
                continue;
            }
            let Some(path) = path_of(me, &others, &self.settings, work) else { return Ok(None) };
            // A connector is rewritten only when its route changes: a hop is made, taken away or moved. One that has no hop and needs none keeps the
            // rows it has, though they are not the rows this writes. For a connector the command did not route, which the rebuild reached because its
            // legs cross the old or the new route of one that was, they are a route a file made, or a point on a leg, which a rebuild takes out:
            // rewriting them changes a connector nobody touched, and a save of the drawing writes its path again. For one the command routed they are
            // the router's rows, which are the router's numbers: the rows this works out are worked out from the points they give, snapped and
            // rounded again, and a unit in the ninth place from the router's, so that a page of right angles that cross nothing would be written
            // again after the router, and again by every rebuild after that (32 of 48 routes, and more at the second rebuild).
            if is_plain(&path) {
                // The look at the rows is charged to the budget of the rebuild, before it is made.
                if !spend(work, route_row_count(self.doc, &me.at)) {
                    return Ok(None);
                }
                if current_rows(self.doc, &me.at).as_deref().is_some_and(rows_are_plain) {
                    continue;
                }
            }
            // A path that is more than legs and jumps, a bend drawn as an arc or a polyline, is no route a rebuild may lay straight.
            if !self.holds_jumps_alone(me, work) {
                continue;
            }
            let segs = local(&path, &me.pose);
            let inherited = inherited_rows(self.reader, &me.at);
            let rows = rows::rows(&segs, me.follow_width);
            let wanted = route_section_rows(rows.clone(), &inherited);
            if !current_rows(self.doc, &me.at).is_some_and(|held| same_rows(&held, &wanted)) {
                writes.push((me.at.path.clone(), rows, inherited));
            }
        }
        Ok(Some(writes))
    }

    /// Whether the rows of `me` are straight legs and line jumps and nothing else, the look at them charged to `work`: rows past the budget are held to be more.
    fn holds_jumps_alone(&self, me: &Part, work: &mut u64) -> bool {
        if current_rows(self.doc, &me.at).as_deref().is_some_and(rows_are_plain) {
            return true;
        }
        let (sheet, section) = (SheetRef::Shape(me.at.clone()), SectionKey::new("Geometry", Some(0)));
        let Some(rows) = self.reader.resolver().effective_rows(&sheet, &section) else { return true };
        spend(work, rows.len()) && is_legs_and_jumps(self.reader, &sheet, &section, &rows)
    }
}
