//! **The bars and lists a drop fills**: Status bar, Tab bar, Menu bar, Drop-down menu, List box and Tree control are lists
//! (`User.msvStructureType` `List`), and a drop of one makes the items its spec names inside it (one Status bar item; three Upper tab items, Menu bar items, Menu items, List box items or Tree
//! control items), side by side or one under the next from its first corner, each a member of the list in that order, all in the drop's one undo step. A program's drop fills it too: the items
//! are the master's, not a dialog's.

use diacraft_doc::{CellAddr, Document, RowKey};

use crate::draw::sheet::{Write, apply};
use crate::draw::{Follow, Problem, drop_shape_from, shape_frame};
use crate::sheetview::Target;
use crate::stencil::builtin_stencil;

/// The lists a drop fills: the list master, the item master, how many, whether the items lie side by side, and the room before the first item (inches, the List box's header).
const LISTS: [(&str, &str, usize, bool, f64); 6] = [
    ("ui-dialogs.status-bar", "ui-dialogs.status-bar-item", 1, true, 0.0),
    ("ui-dialogs.tab-bar", "ui-dialogs.upper-tab-item", 3, true, 0.0),
    ("ui-toolbars.menu-bar", "ui-toolbars.menu-bar-item", 3, true, 0.0),
    ("ui-toolbars.drop-down-menu", "ui-toolbars.menu-item", 3, false, 0.0),
    ("ui-controls.list-box", "ui-controls.list-box-item", 3, false, 7.34 / 25.4),
    ("ui-controls.tree-control", "ui-controls.tree-control-item", 3, false, 0.0),
];

/// Whether a drop of the built-in master `id` makes more shapes than its own (a test that counts the shapes of one drop passes them over).
#[cfg_attr(
    not(any(test, feature = "test-support")),
    expect(dead_code, reason = "a test that counts a drop's shapes reads it through the hook registry and `test-support`")
)]
pub(super) fn fills_on_drop(id: &str) -> bool {
    LISTS.iter().any(|(list, ..)| *list == id)
}

/// Indents the second and third items of a dropped Tree control by a level (its items are indented by level), as its own rows are drawn.
fn indent(doc: &mut Document, page: u32, master: &str, items: &[u32]) -> Result<(), Problem> {
    if master != "ui-controls.tree-control" {
        return Ok(());
    }
    let writes: Vec<Write> = items
        .iter()
        .skip(1)
        .map(|item| Write {
            target: Target::Shape { id: *item, page: Some(page), master: None },
            addr: CellAddr::in_row("User", None, RowKey::name("Level"), "Value"),
            text: "1".to_owned(),
            force: false,
        })
        .collect();
    apply(doc, &writes, true).map(|_| ())
}

/// After the drop of the master `master` as the shape `id` of `page`: the items of a list that a drop fills, in words for the drop's answer; `None` for any other master. `above` is the
/// greatest `ID` of the page, which the new items' are above.
pub(super) fn on_drop(doc: &mut Document, page: u32, id: u32, master: &str, above: u32) -> Result<Option<String>, Problem> {
    let Some((_, item, count, across, lead)) = LISTS.iter().find(|(list, ..)| *list == master) else { return Ok(None) };
    let stencil = master.split('.').next().unwrap_or("");
    let masters = builtin_stencil(stencil).map(|s| s.masters()).unwrap_or_default();
    let spec = masters.iter().find(|m| m.id == *item).ok_or_else(|| Problem::failed(format!("no master {item}")))?;
    let own = masters.iter().find(|m| m.id == master).map_or(1.0, |m| m.height);
    let frame = shape_frame(doc, page, id).ok_or_else(|| Problem::failed(format!("page {page} has no shape {id}")))?;
    let (left, top) = (frame.pin_x - frame.width / 2.0, frame.pin_y + frame.height / 2.0);
    let mut made = Vec::with_capacity(*count);
    let mut next = above.max(id);
    // The room before the first item, in the list's own frame (a list dropped at another scale has its header at that scale).
    let mut offset = if own > 0.0 { lead * frame.height / own } else { 0.0 };
    for _ in 0..*count {
        // The item is dropped at the list's corner, at its master's size on this page, and moved to its place.
        let info = drop_shape_from(doc, page, spec, (left, top), next, Follow::Page, Some(stencil))?;
        next = next.max(info.id);
        let (w, h) = (info.width, info.height);
        let (x, y) = if *across { (left + offset + w / 2.0, frame.pin_y) } else { (left + w / 2.0, top - offset - h / 2.0) };
        crate::draw::move_shapes(doc, page, &[info.id], x - left, y - top)?;
        offset += if *across { w } else { h };
        made.push(info.id);
    }
    crate::draw::container::fill_list(doc, page, id, &made)?;
    indent(doc, page, master, &made)?;
    Ok(Some(filled_words(*count)))
}

/// What a drop says of the `count` items it put in the list.
fn filled_words(count: usize) -> String {
    crate::counted!(count, "filled the list with {n} item", "filled the list with {n} items")
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/hooks/wireframe_lists/tests.rs"]
mod tests;
