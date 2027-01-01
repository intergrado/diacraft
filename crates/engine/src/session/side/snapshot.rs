//! What a command's snapshot keeps of the side documents, and how a command that fails puts them back.
//!
//! The snapshot holds a copy of every parked document's state (reference counts, as the active state's copy is) and says which document was active. A command
//! that fails or panics gets every document back as it was, the active one included. The snapshot's own state follows the document that is active while the
//! command runs, so the edit's accounting of what the snapshot holds is always of the document being edited.

use super::{Caches, DocId, Side, SideInfo, Slot};
use crate::session::{Session, Snapshot, State};

/// The side documents of a command's snapshot.
#[derive(Clone)]
pub(in crate::session) struct SideSnapshot {
    /// The document that was active when the command began.
    start: DocId,
    /// The document whose state the snapshot's own `state` is.
    focus: DocId,
    /// The drawing first, then the side documents. The focus has no state here: the snapshot holds it.
    recs: Vec<Rec>,
}

#[derive(Clone)]
struct Rec {
    id: DocId,
    info: SideInfo,
    state: Option<State>,
}

impl SideSnapshot {
    /// The snapshot of a session with no side document that one is added to while the command runs.
    fn lone_drawing() -> SideSnapshot {
        SideSnapshot { start: DocId::Drawing, focus: DocId::Drawing, recs: vec![Rec { id: DocId::Drawing, info: SideInfo::default(), state: None }] }
    }

    fn rec_mut(&mut self, id: &DocId) -> Option<&mut Rec> {
        self.recs.iter_mut().find(|rec| &rec.id == id)
    }
}

impl Side {
    /// What a command that is about to run keeps of the side documents. `None` with no side document, which costs the command nothing.
    pub(in crate::session) fn snapshot(&self) -> Option<SideSnapshot> {
        if self.slots.is_empty() {
            return None;
        }
        let recs = self.slots.iter().map(|slot| Rec { id: slot.id.clone(), info: slot.info.clone(), state: slot.state.clone() }).collect();
        Some(SideSnapshot { start: self.active.clone(), focus: self.active.clone(), recs })
    }
}

impl Snapshot {
    /// The state the document `id` had when the command began.
    pub(in crate::session) fn state_of(&self, id: &DocId) -> Option<&State> {
        match &self.side {
            None => self.state.as_ref().filter(|_| id == &DocId::Drawing),
            Some(side) if &side.focus == id => self.state.as_ref(),
            Some(side) => side.recs.iter().find(|rec| &rec.id == id).and_then(|rec| rec.state.as_ref()),
        }
    }

    /// The command's active document is now `to`: the snapshot's own state becomes the state `to` had when the command began, if it had one.
    pub(in crate::session) fn refocus(&mut self, to: &DocId) {
        let side = self.side.get_or_insert_with(SideSnapshot::lone_drawing);
        if &side.focus == to {
            return;
        }
        let incoming = side.rec_mut(to).and_then(|rec| rec.state.take());
        let outgoing = std::mem::replace(&mut self.state, incoming);
        let focus = side.focus.clone();
        if let Some(rec) = side.rec_mut(&focus) {
            rec.state = outgoing;
        }
        side.focus = to.clone();
    }
}

impl Session {
    /// Puts the side documents back as `snap` has them, with `focus_state` the state of the snapshot's focus. Each document keeps the caches it has, and one that the command
    /// closed gets empty ones. The document that was active when the command began is active again.
    pub(in crate::session) fn restore_side(&mut self, focus_state: Option<State>, snap: SideSnapshot) {
        // The caches that are made here hold on this session's budget.
        let _budget = self.budget.enter();
        let SideSnapshot { start, focus, recs } = snap;
        let mut caches: Vec<(DocId, Caches)> =
            std::mem::take(&mut self.side.slots).into_iter().filter_map(|slot| slot.caches.map(|caches| (slot.id, caches))).collect();
        caches.push((self.side.active.clone(), self.swap_caches(Caches::fresh())));
        let mut focus_state = focus_state;
        let mut slots = Vec::with_capacity(recs.len());
        for rec in recs {
            let state = if rec.id == focus { focus_state.take() } else { rec.state };
            let own = match caches.iter().position(|(id, _)| id == &rec.id) {
                Some(at) => caches.swap_remove(at).1,
                None => Caches::fresh(),
            };
            if rec.id == start {
                self.state = state;
                drop(self.swap_caches(own));
                slots.push(Slot { id: rec.id, info: rec.info, state: None, caches: None });
            } else {
                slots.push(Slot { id: rec.id, info: rec.info, state, caches: Some(own) });
            }
        }
        // Only the drawing: no side document is left.
        self.side.slots = if slots.len() > 1 { slots } else { Vec::new() };
        self.side.active = start;
        self.reads.clear();
    }

    /// Puts back a session whose snapshot had no side document: those the command made are gone and the drawing is active.
    pub(in crate::session) fn restore_idle_side(&mut self) {
        if self.side.is_idle() && self.side.active == DocId::Drawing {
            return;
        }
        // The session's own caches belong to the document that was active, which is not the drawing unless it was.
        let was_drawing = self.side.active == DocId::Drawing;
        self.side.clear();
        if !was_drawing {
            self.calc_index.clear();
            self.route_scenes.clear();
            self.page_index.clear();
        }
        self.reads.clear();
    }
}
