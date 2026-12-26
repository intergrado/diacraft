//! Where one thing of a page stands in the file, and what of the file holds it.

/// Where an element stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in super::super) struct Stand {
    /// The nearest expanded sub-process of the file that holds it, in `ProcessGraph::elements`.
    pub(in super::super) inside: Option<usize>,
    /// The pool it stands in, in `ProcessGraph::pools`, when no sub-process of the pool holds it.
    pub(in super::super) pool: Option<usize>,
    /// The lane it stands in, in `ProcessGraph::lanes`, when no sub-process of the lane holds it.
    pub(in super::super) lane: Option<usize>,
    /// How many sub-processes of the page hold it, one in another.
    pub(in super::super) depth: usize,
}

/// What of the file holds an element of a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(in super::super) enum Owner {
    /// What stands on the page itself: its own process, or the sub-process whose page it is.
    Page,
    /// The process of a pool, in `ProcessGraph::pools`.
    Pool(usize),
    /// An expanded sub-process, in `ProcessGraph::elements`.
    Inside(usize),
}

impl Stand {
    /// What of the file holds it. On the page of a sub-process the pools have no process of their own.
    pub(in super::super) fn owner(&self, is_embedded: bool) -> Owner {
        match (self.inside, self.pool) {
            (Some(sub_process), _) => Owner::Inside(sub_process),
            (None, Some(pool)) if !is_embedded => Owner::Pool(pool),
            (None, _) => Owner::Page,
        }
    }

    /// The same, in no pool when a sub-process between the two holds it or the pool is not in the file.
    pub(super) fn within(self, pools: &[Option<Stand>]) -> Stand {
        let frame = |pool: &usize| pools.get(*pool).copied().flatten();
        Stand { pool: self.pool.filter(|pool| frame(pool).is_some_and(|frame| frame.inside == self.inside)), ..self }
    }

    /// The same, in no lane when a sub-process or a pool between the two holds it or the lane is not in the file.
    pub(super) fn among(self, lanes: &[Option<Stand>]) -> Stand {
        let lane = |lane: &usize| lanes.get(*lane).copied().flatten();
        Stand { lane: self.lane.filter(|at| lane(at).is_some_and(|lane| (lane.inside, lane.pool) == (self.inside, self.pool))), ..self }
    }
}
