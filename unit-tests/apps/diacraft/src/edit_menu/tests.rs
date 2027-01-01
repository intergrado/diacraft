//! What a panel's menu holds, and what `with_edit_menu` gives back.

use craft_window::native_menu::{MenuKind, Node, Platform};

use super::*;

// On a Mac the menu is put into the bar by the main thread, which a test runner's thread does not have: the test program `mac_edit_menu` holds it there.
#[test]
#[cfg(not(target_os = "macos"))]
fn what_run_gives_comes_back() {
    assert_eq!(with_edit_menu(|| 7), 7);
    assert_eq!(with_edit_menu(|| Some("plan.diacraft".to_owned())), Some("plan.diacraft".to_owned()));
}

#[test]
fn the_menu_holds_the_systems_own_items_in_order() {
    let bar = edit_bar();
    assert_eq!(bar.menus.len(), 1);
    let menu = &bar.menus[0];
    assert_eq!((menu.title.as_str(), menu.kind), ("Edit", MenuKind::Plain));
    let rows: Vec<Option<(Platform, &str)>> = menu
        .children
        .iter()
        .map(|node| match node {
            Node::Platform { kind, title } => Some((*kind, title.as_str())),
            Node::Separator => None,
            other => panic!("not an item of the system's: {other:?}"),
        })
        .collect();
    assert_eq!(
        rows,
        [
            Some((Platform::Undo, "Undo")),
            Some((Platform::Redo, "Redo")),
            None,
            Some((Platform::Cut, "Cut")),
            Some((Platform::Copy, "Copy")),
            Some((Platform::Paste, "Paste")),
            None,
            Some((Platform::SelectAll, "Select All")),
        ]
    );
}
