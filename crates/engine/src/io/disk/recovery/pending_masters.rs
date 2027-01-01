//! The changes of master windows in a recovery copy: each window's shapes go into a master of their own at the end of the copy.
//!
//! Nobody answered whether the master and its instances are to follow the window, so both stay as they were. The new master is a copy of the one the window is of, called
//! `<name> (recovered)`, with a free `ID` and a `UniqueID` of its own. A window that cannot be written this way is left out, and the log says so.

use std::sync::Arc;

use diacraft_doc::{Document, MasterMark};

use crate::draw::{Problem, page_stats};
use crate::master_window::{UpdateCaps, WINDOW_PAGE, apply, plan, title_of};
use crate::stencil::master_add;

/// A master window with changes, as a copy of its owner takes it.
pub(crate) struct PendingWindow {
    /// The `ID` of its master in the owner.
    pub master: u32,
    /// Which master it is.
    pub mark: MasterMark,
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
    // The window's master, while the owner holds it. Another that has its number by now is not it, and nothing of that one goes into the copy.
    let held = doc.master(window.master).filter(|master| master.mark.same(&window.mark));
    let replaced = held.is_none() && doc.master(window.master).is_some();
    // The page of the window is named for the master as it was when the window opened.
    let of = held.map(|master| title_of(master)).or_else(|| window.doc.page(WINDOW_PAGE).map(|page| page.name.to_string()));
    let name = crate::cmd::free_master_name(doc, &format!("{} (recovered)", recovered_base(of.as_deref())));
    let master = if replaced {
        let mut blank = master_add::blank(doc, &format!("{name}|{}", window.master))?;
        blank.name = Some(Arc::from(name.as_str()));
        blank.name_u = blank.name.clone();
        blank
    } else {
        master_add::copy_beside(doc, window.master, &name)?
    };
    let id = master_add::add(doc, master, None)?;
    // A new master has no instance, so nothing on a page follows it.
    let ids = |page: u32| page_stats(doc, page).unwrap_or((0, 0));
    let update = plan(doc, &window.doc, id, &UpdateCaps::default(), &ids)?;
    apply(doc, update)?;
    Ok(name)
}

/// Where the `(recovered)` ending of `name` starts, with the number `free_master_name` puts after it.
fn recovered_ending(name: &str) -> Option<usize> {
    const ENDING: &str = " (recovered)";
    let start_of = |end: usize| {
        let start = end.checked_sub(ENDING.len())?;
        name.get(start..end)?.eq_ignore_ascii_case(ENDING).then_some(start)
    };
    if let Some(start) = start_of(name.len()) {
        return Some(start);
    }
    let (stem, number) = name.rsplit_once('.')?;
    if number.is_empty() || !number.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    start_of(stem.len())
}

/// `of` without every `(recovered)` ending and the number behind it, or "Master" when nothing or only `(recovered)` is left.
fn recovered_base(of: Option<&str>) -> &str {
    let mut base = of.unwrap_or("Master");
    while let Some(start) = recovered_ending(base) {
        base = &base[..start];
    }
    if base.is_empty() || base.trim().eq_ignore_ascii_case("(recovered)") { "Master" } else { base }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/disk/recovery/pending_masters/tests.rs"]
mod tests;
