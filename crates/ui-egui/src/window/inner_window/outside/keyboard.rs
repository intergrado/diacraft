//! The keyboard shared by the program's window and the windows outside it: a pane outside keeps the plain keys, and the shortcuts are the program's.

use egui::{Context, Event, FocusDirection, Id, Key, Modifiers, Popup, ViewportCommand, ViewportId};

use super::frame::viewport_of;
use super::handed::KeysFrom;
use super::holder::Holder;
use crate::app::DiacraftApp;
use crate::commands::shortcuts::let_typed_text_win;
use crate::panes::Pane;
use crate::window::inner_window::Window;

impl DiacraftApp {
    /// Adds the keys that a window outside handed on to `events`, the input of the program's window.
    pub(crate) fn take_handed_keys(&mut self, ctx: &Context, events: &mut Vec<Event>) {
        let outside = &mut self.ui.panes.outside;
        outside.keys_from = outside.handed.take(events);
        self.synthetic_frame |= outside.keys_from.is_some_and(|from| from.by_request);
        if outside.handed.is_waiting() {
            ctx.request_repaint();
        }
    }

    /// The top of a frame of the program's window: a press in it takes the keyboard from the windows outside, and one in a window outside took it from here.
    pub(crate) fn share_the_keyboard(&mut self, ctx: &Context) {
        self.ui.panes.outside.hand = None;
        if self.ui.panes.floats.has_outside() || !self.ui.panes.outside.lets_go.is_empty() {
            self.note_the_press(ctx, None);
            self.let_go_when_told(ctx, None);
        }
    }

    /// The keys of the window outside that is drawn now, before anything in it reads them.
    pub(super) fn outside_keys(&mut self, ctx: &Context, window: Window) {
        let_typed_text_win(ctx);
        self.note_the_press(ctx, Some(window));
        self.let_go_when_told(ctx, Some(window));
        if let Some((_, id)) = self.ui.panes.outside.wants_keyboard.take_if(|(wanted, _)| *wanted == window) {
            ctx.memory_mut(|m| m.request_focus(id));
        }
        if let Window::Pane(pane) = window
            && self.ui.panes.news.asks_for(pane)
        {
            // The pane was opened by a key, and its title takes the keyboard: the desktop has to give it to the window too.
            ctx.send_viewport_cmd(ViewportCommand::Focus);
        }
        if self.is_modal_open() {
            // Every key is the dialog's, which is in the program's window, and no menu stays open under the cover.
            close_own_menus(ctx);
            self.hand_on_keys(ctx, window, Holder::Program);
            self.flush_edits(ctx);
            return;
        }
        // Escape calls off a master on its way from this window to the page, here and at once: egui ends the drag on the same key, and the master would be dropped where the pointer is.
        if self.tile_drag_key().is_some() && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.escape();
            ctx.request_repaint_of(ViewportId::ROOT);
        }
        let holder = Holder::of(ctx);
        if holder == Holder::TextBox {
            self.run_raw_clipboard_keys(ctx);
        }
        self.flush_edits(ctx);
        match window {
            Window::Shapes => self.prepare_shape_filter_keys(ctx),
            Window::Pane(Pane::ExternalData) => self.run_external_data_keys(ctx),
            _ => {}
        }
        if !self.run_pane_button_key(ctx) {
            self.hand_on_keys(ctx, window, holder);
        }
    }

    /// The end of the pass of the window outside `window`: notes who has the keyboard of the External Data window's grid.
    pub(super) fn end_outside_keys(&mut self, ctx: &Context, window: Window) {
        if window == Window::Pane(Pane::ExternalData) {
            self.external_data_focus_update(ctx);
        }
        if window == Window::Shapes {
            // The search box holds the keys of its own window alone.
            self.ui.stencils.filter_keys_held = false;
        }
    }

    /// Whether the window that is drawn now, or whose keys are read, is the one that `window` is in: its own when it stands outside the program's window.
    pub(crate) fn is_here(&self, window: Window) -> bool {
        self.ui.panes.outside.here() == Some(window).filter(|window| self.ui.panes.floats.is_outside(*window))
    }

    /// Has `window` let go of the keyboard in its next pass, when it stands outside the program's window.
    pub(crate) fn let_go_outside(&mut self, window: Window) {
        if self.ui.panes.floats.is_outside(window) && self.ui.panes.outside.here() != Some(window) {
            self.ui.panes.outside.lets_go.push(Some(window));
        }
    }

    /// Gives the keyboard to the control `id` of `window`: in the program's window, or in its own when it stands outside.
    pub(crate) fn give_keyboard_to(&mut self, ctx: &Context, window: Window, id: Id) {
        if self.ui.panes.floats.is_outside(window) {
            self.ui.panes.outside.wants_keyboard = Some((window, id));
            // What had it in this window lets go: the keys that the pane hands on would be its own.
            if let Some(focused) = ctx.memory(|m| m.focused()) {
                ctx.memory_mut(|m| m.surrender_focus(focused));
            }
            ctx.send_viewport_cmd_to(viewport_of(window), ViewportCommand::Focus);
            ctx.request_repaint();
        } else {
            ctx.memory_mut(|m| m.request_focus(id));
            self.bring_program_to_front(ctx);
        }
    }

    /// Brings the program's window to the front when the keys of this frame were pressed in a window outside.
    pub(crate) fn bring_program_to_front(&self, ctx: &Context) {
        if self.ui.panes.outside.keys_window().is_some() {
            ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Focus);
        }
    }

    /// Whether a text box has the keys of this frame: one in the window that is asked, or one in a pane outside the program's window that handed them on.
    pub(crate) fn a_box_has_the_keys(&self, ctx: &Context) -> bool {
        ctx.text_edit_focused() || self.ui.panes.outside.keys_from_a_box()
    }

    /// Whether a text box other than that of a shape's text has the keys of this frame.
    pub(crate) fn another_box_has_the_keys(&self, ctx: &Context) -> bool {
        self.shape_filter_keys_held()
            || self.ui.panes.outside.keys_from_a_box()
            || (ctx.text_edit_focused() && ctx.memory(|m| m.focused()) != self.text_box_field())
    }

    /// Hands the keys that are not the window's on to the program's window, which reads them in its next frame.
    fn hand_on_keys(&mut self, ctx: &Context, window: Window, holder: Holder) {
        let mut events = Vec::new();
        ctx.input_mut(|i| {
            i.events.retain(|event| {
                let goes = holder.hands_on(event);
                if goes {
                    events.push(event.clone());
                }
                !goes
            });
        });
        if events.is_empty() {
            return;
        }
        let focused = ctx.memory(|m| m.focused());
        if holder == Holder::Program {
            // egui has read Tab and the arrows as a way to a control of this window.
            ctx.memory_mut(|m| m.move_focus(FocusDirection::None));
        }
        let f6 = events.iter().any(|event| matches!(event, Event::Key { key: Key::F6, pressed: true, modifiers, .. } if modifiers.is_none()));
        if let Some(focused) = focused.filter(|_| f6) {
            ctx.memory_mut(|m| m.surrender_focus(focused));
        }
        let focused = focused.filter(|_| holder != Holder::Program);
        let from = KeysFrom { window, in_box: holder == Holder::TextBox, focused, by_request: self.synthetic_frame };
        self.ui.panes.outside.handed.hand(events, from);
        ctx.request_repaint_of(ViewportId::ROOT);
    }

    /// Notes a press in the window `here`: every other one is to let go of the keyboard.
    fn note_the_press(&mut self, ctx: &Context, here: Option<Window>) {
        if !ctx.input(|i| i.pointer.any_pressed()) {
            return;
        }
        let mut others: Vec<Option<Window>> = self.ui.panes.floats.outside().map(|(window, _)| Some(window)).collect();
        others.push(None);
        others.retain(|other| *other != here);
        self.ui.panes.outside.lets_go = others;
        ctx.request_repaint_of(ViewportId::ROOT);
    }

    /// Lets go of the keyboard in the window `here` and closes its menus, when another was pressed.
    fn let_go_when_told(&mut self, ctx: &Context, here: Option<Window>) {
        let told = &mut self.ui.panes.outside.lets_go;
        let before = told.len();
        told.retain(|window| *window != here);
        if told.len() == before {
            return;
        }
        if let Some(focused) = ctx.memory(|m| m.focused()) {
            ctx.memory_mut(|m| m.surrender_focus(focused));
        }
        close_own_menus(ctx);
    }
}

/// Closes the menus of the window whose pass runs. [`Popup::close_all`] closes those of every window, also of the one that was pressed.
pub(super) fn close_own_menus(ctx: &Context) {
    // A window has one menu open at most, so another that opens takes its place.
    let none = Id::unique("no_menu_of_this_window");
    Popup::open_id(ctx, none);
    Popup::close_id(ctx, none);
}
