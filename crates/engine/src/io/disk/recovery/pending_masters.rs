//! The changes of master windows in a recovery copy: each window's shapes go into a master of their own at the end of the copy.
//!
//! Nobody answered whether the master and its instances are to follow the window, so both stay as they were. The new master is a copy of the one the window is of, called
//! `<name> (recovered)`, with a free `ID` and a `UniqueID` of its own. A window that cannot be written this way is left out, and the log says so.

use std::sync::Arc;

use diacraft_doc::Document;

use crate::draw::{Problem, page_stats};
use crate::master_window::{UpdateCaps, WINDOW_PAGE, apply, plan, title_of};
use crate::stencil::master_add;

/// A master window with changes, as a copy of its owner takes it.
pub(crate) struct PendingWindow {
    /// The `ID` of its master in the owner.
    pub master: u32,
    pub doc: Arc<Document>,
}

/// `owner` with a master added at its end for each of `windows`, and the names of those masters in their order.
pub(super) fn with_pending(owner: &Document, windows: &[PendingWindow]) -> (Document, Vec<String>) {
    let mut made = owner.clone();
    let mut names = Vec::new();
    for window in windows {
        // Each is tried on a copy, so that one that is refused leaves nothing of itself.
        let mut tried = made.clone();
        match add(&mut tried, window) {
            Ok(name) => {
                made = tried;
                names.push(name);
            }
            Err(why) => log::warn!("the changes of a master window are in no recovery copy: {}", why.message),
        }
    }
    (made, names)
}

/// Adds the master that holds what `window` holds. → its name.
fn add(doc: &mut Document, window: &PendingWindow) -> Result<String, Problem> {
    // The page of the window is named for the master as it was when the window opened.
    let of = doc.master(window.master).map(|master| title_of(master)).or_else(|| window.doc.page(WINDOW_PAGE).map(|page| page.name.to_string()));
    let name = crate::cmd::free_master_name(doc, &format!("{} (recovered)", of.as_deref().unwrap_or("Master")));
    let master = master_add::copy_beside(doc, window.master, &name)?;
    let id = master_add::add(doc, master, None)?;
    // A new master has no instance, so nothing on a page follows it.
    let ids = |page: u32| page_stats(doc, page).unwrap_or((0, 0));
    let update = plan(doc, &window.doc, id, &UpdateCaps::default(), &ids)?;
    apply(doc, update)?;
    Ok(name)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/disk/recovery/pending_masters/tests.rs"]
mod tests;
