//! What the scenes of a session left unread and what the answers have said of it: by page and not in the scene, so that a scene that is let go and read again for
//! the same drawing does not say it again.

use std::collections::BTreeMap;

use crate::draw::route_scene::{Cut, Scene};

/// By page: what an answer has said, and what an edit met that no answer has said yet.
#[derive(Debug, Default)]
pub(super) struct Notices {
    said: BTreeMap<u32, Cut>,
    owed: BTreeMap<u32, Cut>,
}

impl Notices {
    /// Takes what the scene of `page` has to say: nothing that an answer said or that one is owed. A page read whole forgets what was said of it.
    pub(super) fn met(&mut self, page: u32, scene: &mut Scene) {
        if !scene.cut.any() {
            self.read_whole(page);
            return;
        }
        scene.notified = self.owed.get(&page).or_else(|| self.said.get(&page)).copied().unwrap_or_default();
        if let Some(cut) = scene.take_notice() {
            self.owed.insert(page, cut);
        }
    }

    /// Page `page` is within the caps: a page that passes them again says it again.
    pub(super) fn read_whole(&mut self, page: u32) {
        self.said.remove(&page);
        self.owed.remove(&page);
    }

    /// Forgets the pages that `holds` says are gone.
    pub(super) fn keep_pages(&mut self, holds: impl Fn(u32) -> bool) {
        self.said.retain(|page, _| holds(*page));
        self.owed.retain(|page, _| holds(*page));
    }

    /// Forgets what no answer said: the command that met it failed.
    pub(super) fn discard(&mut self) {
        self.owed.clear();
    }

    /// What an answer says now: what was owed, by page; it is said from now on.
    pub(super) fn take(&mut self) -> Vec<(u32, Cut)> {
        let owed = std::mem::take(&mut self.owed);
        self.said.extend(owed.iter().map(|(page, cut)| (*page, *cut)));
        owed.into_iter().collect()
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/route/route_scene/kept/notices/tests.rs"]
mod tests;
