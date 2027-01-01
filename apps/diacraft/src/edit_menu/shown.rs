//! The Edit menu while a panel is up: put into the bar that stands, and taken out again when dropped.
//!
//! A panel is asked for from a thread of its own, and the menus are the main thread's, so each change is made there.

use std::cell::RefCell;
use std::sync::Arc;

use craft_window::native_menu::{NativeBar, Options};
use dispatch2::run_on_main;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSApplication, NSMenuItem};
use objc2_foundation::NSString;

use super::{edit_bar, rows, title};

thread_local! {
    /// The Edit menu's item, made for the first panel and kept for the next ones, with the bar it came from: its items live as long as it does. The main
    /// thread's alone.
    static EDIT: RefCell<Option<(NativeBar, Retained<NSMenuItem>)>> = const { RefCell::new(None) };
}

/// Whether this one put the menu into the bar, and so takes it out.
pub(super) struct Shown(bool);

impl Shown {
    pub(super) fn begin() -> Shown {
        Shown(run_on_main(add))
    }
}

impl Drop for Shown {
    fn drop(&mut self) {
        if self.0 {
            run_on_main(remove);
        }
    }
}

/// Puts the Edit menu into the bar. `false`: there is no bar, the library gave no menu, or the menu is there already.
fn add(mtm: MainThreadMarker) -> bool {
    let program = NSApplication::sharedApplication(mtm);
    let Some(main) = program.mainMenu() else { return false };
    EDIT.with_borrow_mut(|edit| {
        if edit.is_none() {
            *edit = made(&program);
        }
        let Some((_, item)) = edit else { return false };
        if main.indexOfItem(item) >= 0 {
            return false;
        }
        name(item);
        main.addItem(item);
        true
    })
}

fn remove(mtm: MainThreadMarker) {
    let Some(main) = NSApplication::sharedApplication(mtm).mainMenu() else { return };
    EDIT.with_borrow(|edit| {
        if let Some((_, item)) = edit
            && main.indexOfItem(item) >= 0
        {
            main.removeItem(item);
        }
    });
}

/// The menu's item, from a bar of its own that the library makes the main one for a moment: the bar that was there is put back.
fn made(program: &NSApplication) -> Option<(NativeBar, Retained<NSMenuItem>)> {
    let before = program.mainMenu();
    let bar = NativeBar::install(&edit_bar(), Options::default().window_list(false), Arc::new(|| {}))?;
    let item = program.mainMenu().and_then(|own| {
        let item = own.itemAtIndex(0)?;
        own.removeItem(&item);
        Some(item)
    });
    program.setMainMenu(before.as_deref());
    item.map(|item| (bar, item))
}

/// Writes the words of the window's language on the menu and its items, which may be in another since the last panel.
fn name(item: &NSMenuItem) {
    item.setTitle(&NSString::from_str(title()));
    let Some(menu) = item.submenu() else { return };
    menu.setTitle(&NSString::from_str(title()));
    for (at, row) in (0..).zip(rows()) {
        if let Some((_, words)) = row
            && let Some(entry) = menu.itemAtIndex(at)
        {
            entry.setTitle(&NSString::from_str(words));
        }
    }
}
