//! The scenes a session keeps: shared with the thread that is editing for the time of an edit.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use diacraft_doc::Document;
use diacraft_route::Work;

use super::{Caps, Kept, Notices, SYNC_STEPS, lock};
use crate::draw::route_scene::Cut;

/// About the most bytes the scenes of a session hold in all, by [`Scene::held_bytes`](super::Scene::held_bytes): checked after each use, past it the page used longest ago is let go. A scene at the caps is about
/// 40 MiB (a page of 10,000 shapes and 10,000 connectors, about 10), so two or three big pages are kept and a drawing of many pages keeps the ones in use.
pub(crate) const MAX_KEPT_BYTES: u64 = 64 * 1024 * 1024;

/// The scenes a session keeps: shared with the thread that is editing for the time of an edit.
#[derive(Debug)]
pub(crate) struct KeptScenes(pub(super) Arc<Mutex<Kept>>);

impl KeptScenes {
    /// Scenes that are let go past `cap` bytes.
    pub(crate) fn with_cap(cap: u64) -> KeptScenes {
        KeptScenes(Arc::new(Mutex::new(Kept { scenes: BTreeMap::new(), tick: 0, cap, caps: Caps::default(), notices: Notices::default() })))
    }

    /// What the scenes are charged, as accounted ([`Scene::held_bytes`](super::Scene::held_bytes)).
    pub(crate) fn held_bytes(&self) -> u64 {
        lock(&self.0).held()
    }

    /// Lets every scene go: the drawing they were made for is replaced, and nothing that was said of its pages holds for the next one.
    pub(crate) fn clear(&self) {
        let mut kept = lock(&self.0);
        kept.scenes.clear();
        kept.notices = Notices::default();
    }

    /// What the edits met that no answer has said yet, by page: it is said from now on.
    pub(crate) fn take_notices(&self) -> Vec<(u32, Cut)> {
        lock(&self.0).notices.take()
    }

    /// The command that met what no answer said yet failed: it is met again by the next edit that reads its page. The scenes are put right with `doc` ([`KeptScenes::sync`]).
    pub(crate) fn restore(&self, doc: &Document) {
        lock(&self.0).notices.discard();
        self.sync(doc);
    }

    /// Puts every scene right with `doc`, the document the session has now, and reports nothing of what that moved: the edit that used them did not become the drawing, or another
    /// document was put back (an undo, a redo, a command that failed). A scene of the document it has seen costs a compare of pointers.
    pub(crate) fn sync(&self, doc: &Document) {
        let mut kept = lock(&self.0);
        let Kept { scenes, notices, .. } = &mut *kept;
        scenes.retain(|page, _| doc.page(*page).is_some());
        notices.keep_pages(|page| doc.page(page).is_some());
        for (page, entry) in scenes {
            // What the put right reports is the edit's own business and this is not an edit; work that runs out leaves a scene that is read whole next time.
            let synced = entry.scene.put_right(doc, *page, &mut Work::new(SYNC_STEPS));
            entry.scene.take_pending();
            // A scene put right in part would report, at the next edit, what came before it too: that edit's landings are not told.
            entry.scene.pending_cut = synced.incomplete;
            // A page within the caps again forgets what was said of it, so that passing them again is said again.
            if !synced.incomplete && !entry.scene.cut.any() {
                notices.read_whole(*page);
            }
        }
    }
}

impl Default for KeptScenes {
    fn default() -> KeptScenes {
        KeptScenes::with_cap(MAX_KEPT_BYTES)
    }
}
