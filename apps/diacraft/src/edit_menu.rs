//! An Edit menu for the system's file panels on a Mac: without one, Command+C, V, X, A and Z do nothing in a panel's name box or search box.
//!
//! The items are the system's own, so they act on the panel that has the keyboard, and the menu is in the bar only while a panel is up.

#[cfg(target_os = "macos")]
mod shown;

use craft_window::native_menu::{Bar, Menu, MenuKind, Node, Platform};
use diacraft_i18n::tc;

/// Runs `run`, which shows a panel of the system, with an Edit menu in the bar; elsewhere than on a Mac it is `run` alone.
pub fn with_edit_menu<T>(run: impl FnOnce() -> T) -> T {
    // The menu goes when this is dropped, also when `run` unwinds.
    #[cfg(target_os = "macos")]
    let _shown = shown::Shown::begin();
    run()
}

/// The bar that holds the Edit menu alone, in the window's language.
pub fn edit_bar() -> Bar {
    let nodes = rows()
        .into_iter()
        .map(|row| match row {
            Some((kind, words)) => Node::Platform { kind, title: words.to_owned() },
            None => Node::Separator,
        })
        .collect();
    Bar::new(vec![Menu::new(title(), MenuKind::Plain, nodes)], 0, 0)
}

/// The menu's title.
fn title() -> &'static str {
    tc!("command", "Edit")
}

/// The rows of the menu in order, each with its words; `None` is a line.
fn rows() -> [Option<(Platform, &'static str)>; 8] {
    [
        Some((Platform::Undo, tc!("command", "Undo"))),
        Some((Platform::Redo, tc!("command", "Redo"))),
        None,
        Some((Platform::Cut, tc!("command", "Cut"))),
        Some((Platform::Copy, tc!("command", "Copy"))),
        Some((Platform::Paste, tc!("command", "Paste"))),
        None,
        Some((Platform::SelectAll, tc!("command", "Select All"))),
    ]
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft/src/edit_menu/tests.rs"]
mod tests;
