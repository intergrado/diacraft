//! What a document that is not active keeps besides its state.

use crate::calc_index::KeptIndex;
use crate::draw::page_index::KeptPageIndex;
use crate::draw::route_scene::KeptScenes;
use crate::session::Session;

/// What a document that is not active keeps besides its state.
pub(super) struct Caches {
    pub(super) calc_index: KeptIndex,
    pub(super) route_scenes: KeptScenes,
    pub(super) page_index: KeptPageIndex,
}

impl Caches {
    /// Empty caches. The page index holds on the budget that is current, so a session makes them under its own.
    pub(super) fn fresh() -> Caches {
        Caches { calc_index: KeptIndex::default(), route_scenes: KeptScenes::default(), page_index: KeptPageIndex::default() }
    }

    /// What the session's hold on the process's ledger counts of them: the readers of the cells and the routing scenes.
    pub(super) fn held_bytes(&self) -> u64 {
        self.calc_index.held_bytes().saturating_add(self.route_scenes.held_bytes())
    }
}

impl Session {
    /// Puts empty caches in the place of those of the active document and of each parked one. The session's hold is as it was until it is published.
    pub(in crate::session) fn let_go_of_caches(&mut self) {
        // The page indexes made here hold on this session's budget.
        let _budget = self.budget.enter();
        drop(self.swap_caches(Caches::fresh()));
        for caches in self.side.slots.iter_mut().filter_map(|slot| slot.caches.as_mut()) {
            *caches = Caches::fresh();
        }
    }
}
