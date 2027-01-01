//! What a move that a person or a program asks for moves, before anything is written. The move writes by it, and the picture of a drag shows it.

use std::collections::{BTreeSet, HashSet};

use diacraft_doc::{Document, ShapeRef};

use crate::draw::guard_hold::{Guarded, hold_moves};
use crate::draw::move_lock::{Held, MoveLock, hold_named};
use crate::draw::route::P;
use crate::draw::{Problem, callouts, data_graphic, scan};

/// What a move of shapes moves: the shapes named, and after them what follows them.
pub(in crate::draw) struct MovePlan {
    /// Each shape with where it is and the distance it goes on the page, as far as its locks let it.
    pub(in crate::draw) paths: Vec<(u32, ShapeRef, P)>,
    /// How many of `paths`, from the first, are shapes named.
    pub(in crate::draw) named: usize,
    /// The locks that hold each of `paths`, in the same order, with the axes their guards hold.
    pub(in crate::draw) locks: Vec<MoveLock>,
    /// The shapes named that their locks held on an axis the move asked for.
    pub(in crate::draw) locked: Vec<Held>,
    /// The cells of the move that a `GUARD` keeps, of the shapes named and of those that follow.
    pub(in crate::draw) guarded: Guarded,
}

impl MovePlan {
    /// The plan of a move of the shapes `ids` of `page` by `d`. It is refused where a shape named is not there, and where one that follows stands on a locked layer.
    pub(in crate::draw) fn of(doc: &Document, page: u32, ids: &[u32], d: P) -> Result<MovePlan, Problem> {
        let ids: BTreeSet<u32> = ids.iter().copied().collect();
        // Found in one walk of the page, where a search for each walks the page from its top for each; the lowest `ID` missing is refused.
        let found = scan::Named::of(doc, page, ids.iter().copied())?;
        let mut paths: Vec<(u32, ShapeRef, P)> = Vec::with_capacity(ids.len());
        for id in ids {
            paths.push((id, found.require(id)?, d));
        }
        // A data graphic that stands below a shape moved with it follows by its formulas: it is not moved as well.
        data_graphic::drop_followers(doc, &mut paths);
        // A shape named goes no further than its move locks and guards let it, and what follows it goes where it went.
        let (mut locks, locked) = hold_named(doc, &mut paths);
        let mut guarded = hold_moves(doc, page, &mut paths, &mut locks);
        let follow = callouts::followers_held(doc, page, &paths, &HashSet::new())?;
        guarded.merge(follow.guarded);
        let named = paths.len();
        paths.extend(follow.shapes);
        locks.extend(follow.locks);
        Ok(MovePlan { paths, named, locks, locked, guarded })
    }
}
