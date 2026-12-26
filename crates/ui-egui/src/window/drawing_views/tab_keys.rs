//! The keys of a tab that has the keyboard: Left and Right go along the row, Delete closes it and Shift+F10 or the Menu key opens its menu. Enter shows it, as a press does.
//!
//! They are taken before the shortcuts and the drawing's keys, so that Delete closes the tab and removes no shape.

use egui::{Context, Id, Key, Modifiers, Popup};

use super::all_tabs::button_id;
use super::tabs::tab_id;
use crate::app::DiacraftApp;
use crate::edit::keyboard::keyboard_menu::MenuAgain;
use crate::state::drawings::Tab;

/// The keys of the row that a frame pressed.
struct Pressed {
    left: bool,
    right: bool,
    delete: bool,
    menu: bool,
}

impl DiacraftApp {
    /// Runs the keys of the row, once a frame: Escape during a drag of a tab, and the keys of a tab that has the keyboard.
    pub(crate) fn run_tab_row_keys(&mut self, ctx: &Context) {
        if self.tab_drag_escape(ctx) || self.is_modal_open() {
            return;
        }
        let Some(focused) = ctx.memory(|m| m.focused()) else { return };
        let tabs = self.all_tabs();
        if focused == button_id() {
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowLeft))
                && let Some(last) = tabs.last()
            {
                focus(ctx, tab_id(last.view));
            }
            return;
        }
        let Some(at) = tabs.iter().position(|tab| tab_id(tab.view) == focused) else { return };
        // With the tab's menu open the keys are the menu's.
        if Popup::is_id_open(ctx, focused.with("popup")) {
            return;
        }
        self.run_keys_of_tab(ctx, &tabs, at, pressed(ctx));
    }

    fn run_keys_of_tab(&mut self, ctx: &Context, tabs: &[Tab], at: usize, keys: Pressed) {
        let Some(tab) = tabs.get(at).copied() else { return };
        if keys.left
            && let Some(before) = at.checked_sub(1).and_then(|i| tabs.get(i))
        {
            focus(ctx, tab_id(before.view));
        }
        if keys.right {
            match tabs.get(at + 1) {
                Some(after) => focus(ctx, tab_id(after.view)),
                None if self.element("drawing-tabs.all").is_some() => focus(ctx, button_id()),
                None => {}
            }
        }
        if keys.delete {
            let next = tabs.get(at + 1).or_else(|| at.checked_sub(1).and_then(|i| tabs.get(i))).copied();
            self.close_window_of_person(ctx, tab.view);
            if let Some(next) = next.filter(|_| !self.is_modal_open()) {
                focus(ctx, tab_id(next.view));
            }
        }
        if keys.menu
            && let Some(at) = self.element(&format!("view-tab.{}", tab.view)).map(|element| element.rect.left_bottom())
        {
            self.drawings.tab_menu = Some(MenuAgain { widget: tab_id(tab.view), at, fresh: true, after: false });
            ctx.request_repaint();
        }
    }
}

/// Takes the keys of the row out of the frame.
fn pressed(ctx: &Context) -> Pressed {
    ctx.input_mut(|i| Pressed {
        left: i.consume_key(Modifiers::NONE, Key::ArrowLeft),
        right: i.consume_key(Modifiers::NONE, Key::ArrowRight),
        delete: i.consume_key(Modifiers::NONE, Key::Delete),
        menu: i.consume_key(Modifiers::SHIFT, Key::F10) || i.consume_key(Modifiers::NONE, Key::Menu),
    })
}

fn focus(ctx: &Context, id: Id) {
    ctx.memory_mut(|m| m.request_focus(id));
    ctx.request_repaint();
}
