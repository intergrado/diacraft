//! What is drawn in a window that stands outside: the pane in an outline, the edges that size it, and a cover while a dialog of the program is open.

use diacraft_i18n::tl;
use egui::os::OperatingSystem;
use egui::{Area, Context, Id, Order, Rect, Response, Sense, Stroke, StrokeKind, Ui, UiBuilder, ViewportCommand, ViewportId};

use super::desk::Desk;
use super::frame::title_of;
use super::keyboard::close_own_menus;
use crate::app::{DiacraftApp, handed_to_os};
use crate::window::inner_window::frame::handle;
use crate::window::inner_window::{Edges, Window};
use crate::window::theme::Tokens;
use crate::window::widgets;

impl DiacraftApp {
    /// Draws the window outside whose pass runs: `content` draws the pane.
    pub(super) fn outside_pass(&mut self, ui: &mut Ui, t: &Tokens, window: Window, content: &mut dyn FnMut(&mut DiacraftApp, &mut Ui, Rect)) {
        let ctx = ui.ctx().clone();
        self.run_probe(crate::Stage::Panel("pane_window"));
        ctx.accesskit_node_builder(egui::accesskit_root_id(), |node| node.set_label(title_of(window)));
        // A close sent to both windows belongs to the program. Alt+F4 or the taskbar can close the pane on its own.
        if ctx.input(|i| i.viewport().close_requested()) && !ctx.input_for(ViewportId::ROOT, |i| i.viewport().close_requested()) {
            self.close_window_outside(window);
            ctx.request_repaint_of(ViewportId::ROOT);
            return;
        }
        self.follow_the_place(&ctx, window);
        if self.follow_the_move(&ctx, window) {
            ctx.request_repaint_of(ViewportId::ROOT);
            return;
        }
        self.outside_keys(&ctx, window);
        let rect = ctx.content_rect();
        ui.painter().rect(rect, 0.0, t.panel_fill, Stroke::new(1.0, t.separator), StrokeKind::Inside);
        let mut child = ui.new_child(UiBuilder::new().max_rect(rect));
        child.set_clip_rect(rect);
        content(self, &mut child, rect);
        if sized_by_the_system(ui, rect) {
            self.ui.panes.outside.sizing = Some(window);
        }
        self.cover_outside(&ctx, t, rect);
        self.end_outside_keys(&ctx, window);
        self.note_the_hand(&ctx, window);
        self.note_strips(&ctx);
    }

    /// A title outside: a double-click docks the window, and a drag has the system move it.
    pub(in crate::window::inner_window) fn title_outside(&mut self, ui: &Ui, response: &Response, window: Window) {
        if widgets::is_double_click(response) {
            self.dock_window(window);
            ui.ctx().request_repaint_of(ViewportId::ROOT);
            return;
        }
        // A window that is not in front yet cannot be moved on X11: the drag goes on, and the system takes it once the press has brought the window to the front.
        if response.dragged() && ui.input(|i| i.viewport().focused) != Some(false) {
            self.note_the_move(ui.ctx(), window);
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
            handed_to_os(ui.ctx());
        }
    }

    /// Tells the system where the window is to stand, once, and from then on notes where and how large the system has it.
    fn follow_the_place(&mut self, ctx: &Context, window: Window) {
        let Some(mut stand) = self.ui.panes.floats.stand(window) else { return };
        stand.unit = Desk::unit_of(ctx);
        if !stand.told {
            stand = stand.now_told();
            // A window that opens anew has no menu open and nothing with the keyboard, whatever egui remembers of the one before.
            close_own_menus(ctx);
            if let Some(focused) = ctx.memory(|m| m.focused()) {
                ctx.memory_mut(|m| m.surrender_focus(focused));
            }
            if let Some(corner) = stand.corner {
                ctx.send_viewport_cmd(ViewportCommand::OuterPosition((corner.to_vec2() / stand.unit).to_pos2()));
                ctx.request_repaint();
            }
        } else {
            stand.follow(Desk::of(ctx).map(|desk| desk.corner));
            let size = ctx.content_rect().size();
            // A Mac sizes the window with no word of the press.
            let by_hand = self.ui.panes.outside.sizing == Some(window) || ctx.os() == OperatingSystem::Mac;
            let other = |height: f32| (size.y - height).abs() > 0.5;
            if let (Window::Pane(pane), true) = (window, by_hand && other(stand.size.y) && other(stand.asked.y)) {
                self.ui.panes.docks.choose_fit(pane, false);
            }
            stand.size = size;
        }
        self.ui.panes.floats.put_stand(window, stand);
    }

    /// Closes the pane in `window` as its close button does.
    fn close_window_outside(&mut self, window: Window) {
        match window {
            Window::Pane(pane) => self.execute_or_say("window.pane", &serde_json::json!({ "pane": pane.word(), "shown": false })),
            // The arrow of its heading, which leaves the strip in the program's window.
            Window::Shapes => {
                self.ui.shapes_collapsed = true;
                self.ui.panes.floats.dock(window);
            }
        }
    }

    /// Covers the window while a question or a dialog of the program is open, as the program's own window is covered: nothing in it takes a press or the keyboard, and a press brings
    /// the program's window to the front.
    fn cover_outside(&self, ctx: &Context, t: &Tokens, rect: Rect) {
        if !self.is_modal_open() {
            return;
        }
        let dims = self.a_dialog_is_up();
        let cover = Area::new(Id::unique("pane_window_cover")).order(Order::Foreground).fixed_pos(rect.min).constrain(false).show(ctx, |ui| {
            let (_, response) = ui.allocate_exact_size(rect.size(), Sense::click_and_drag());
            // i18n: What a screen reader says of a pane in a window of its own while a dialog of the program is open. A press on it shows the dialog.
            widgets::name_button(&response, true, tl!("Go to the open dialog"));
            if dims {
                ui.painter().rect_filled(rect, 0.0, t.scrim);
            }
            response
        });
        ctx.memory_mut(|m| m.set_modal_layer(cover.response.layer_id));
        if cover.inner.clicked() {
            ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Focus);
        }
    }
}

/// Lets a press on an edge or a corner of the window size it, as the desktop's own frame would. A Mac sizes a window without a frame by itself. → whether an edge was pressed.
fn sized_by_the_system(ui: &Ui, rect: Rect) -> bool {
    let mut pressed = false;
    if ui.ctx().os() == OperatingSystem::Mac {
        return pressed;
    }
    for (n, edges) in Edges::ALL.into_iter().enumerate() {
        let response = ui.interact(handle(rect, edges), ui.scope_id().with(("outside_edge", n)), Sense::drag());
        if response.hovered() || response.dragged() {
            ui.ctx().set_cursor_icon(edges.cursor());
        }
        // On the press itself: the desktop sizes a window only while the button is still down.
        if response.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_pressed()) {
            ui.ctx().send_viewport_cmd(ViewportCommand::BeginResize(edges.direction()));
            handed_to_os(ui.ctx());
            pressed = true;
        }
    }
    pressed
}
