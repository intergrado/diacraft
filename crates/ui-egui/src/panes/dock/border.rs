//! The borders between the spaces of a dock. A border is dragged with the pointer or a finger, or moved with the arrow keys while it has the keyboard; a double-click makes the spaces equal
//! again. The shares are kept with the person's settings (`kept.rs`).

use diacraft_i18n::{filled, tl};
use egui::{Context, EventFilter, Key, Modifiers, Pos2, Rect, Response, Sense, Stroke, Ui, pos2, vec2};
use serde_json::{Value, json};

use super::{LEAST_H, LEAST_W, Side, shares};
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::window::theme::Tokens;
use crate::window::widgets::is_double_click;

/// What one press of an arrow key moves a border by, in points.
const STEP: f32 = 16.0;
/// The height of the strip about a border that takes the pointer, in points.
const GRAB: f32 = 10.0;

/// The keys that stay with a border that has the keyboard, so that they move it and not the focus.
const KEYS: EventFilter = EventFilter { tab: false, horizontal_arrows: true, vertical_arrows: true, escape: false };

/// What a border keeps between frames.
#[derive(Default)]
pub(crate) struct DockBorders {
    /// How far past the border the pointer that drags it was pressed.
    grab: f32,
    /// The last pass in which a border held the keyboard.
    keys_pass: Option<u64>,
}

impl DiacraftApp {
    /// Whether a border of a dock holds the keyboard, so that the drawing's keys stand aside.
    pub(crate) fn dock_border_keys_held(&self, ctx: &Context) -> bool {
        self.ui.panes.borders.keys_pass.is_some_and(|pass| ctx.cumulative_pass_nr().saturating_sub(pass) <= 1)
    }

    /// The window state's share of each space of the dock at `side`: its part of the dock's length, and none for one that is folded.
    pub(crate) fn pane_shares(&self, side: Side) -> Value {
        let all: f32 = self.standing_at(side).map(|s| s.share).sum();
        let part = |share: f32| (f64::from(share / all) * 10_000.0).round() / 10_000.0;
        let spaces = self.ui.panes.spaces.iter().filter(|s| s.side == side);
        json!(spaces.map(|s| if self.is_folded_space(s) { 0.0 } else { part(s.share) }).collect::<Vec<_>>())
    }

    /// The border after space `at` of the dock at `side`, `along` it: its line, its drag, its keys and its double-click.
    pub(super) fn dock_border(&mut self, ui: &mut Ui, t: &Tokens, side: Side, at: usize, along: f32, lengths: &[f32]) {
        let area = ui.max_rect();
        let upright = side.is_upright();
        let rect = if upright {
            Rect::from_center_size(pos2(area.center().x, along), vec2(area.width(), GRAB))
        } else {
            Rect::from_center_size(pos2(along, area.center().y), vec2(GRAB, area.height()))
        };
        let resp = ui.interact(rect, ui.scope_id().with(("dock_border", at)), Sense::click_and_drag());
        self.name_border(ui, &resp, side, at);
        if resp.hovered() || resp.dragged() {
            ui.ctx().set_cursor_icon(if upright { egui::CursorIcon::ResizeVertical } else { egui::CursorIcon::ResizeHorizontal });
        }
        if resp.clicked() || resp.drag_started() {
            resp.request_focus();
        }
        let of = |p: Pos2| if upright { p.y } else { p.x };
        if resp.drag_started() {
            self.ui.panes.borders.grab = ui.input(|i| i.pointer.press_origin()).map_or(0.0, |p| of(p) - along);
        }
        let hot = resp.hovered() || resp.dragged() || resp.has_focus();
        let pen = if hot { Stroke::new(2.0, t.accent) } else { Stroke::new(1.0, t.separator) };
        if upright {
            ui.painter().hline(area.x_range(), along, pen);
        } else {
            ui.painter().vline(along, area.y_range(), pen);
        }
        self.note(if side == Side::Right { format!("panes.border.{at}") } else { format!("panes.{}.border.{at}", side.word()) }, rect, true);
        let keys = self.border_keys(ui, &resp, upright);
        let dragged = resp.interact_pointer_pos().filter(|_| resp.dragged()).map_or(0.0, |p| of(p) - self.ui.panes.borders.grab - along);
        // i18n: The tip of the line between two panes that are docked beside each other, which is dragged to make one larger and the other smaller.
        let resp = resp.screen_tip(tl!("Drag to resize. Double-click to make the panes equal."));
        if is_double_click(&resp) {
            self.share_out(side, std::iter::repeat(1.0));
            ui.ctx().request_repaint();
        } else if let Some(new) =
            Some(keys + dragged).filter(|by| *by != 0.0).and_then(|by| shares::moved(lengths, at, by, if upright { LEAST_H } else { LEAST_W }))
        {
            self.share_out(side, shares::shares_from(&new));
            ui.ctx().request_repaint();
        }
    }

    /// Gives the spaces that stand in the dock at `side` their `shares`, in their order.
    fn share_out(&mut self, side: Side, shares: impl IntoIterator<Item = f32>) {
        let crowded = self.ui.panes.docks.frame.crowded[side.index()];
        let standing = self.ui.panes.spaces.iter_mut().filter(|s| s.side == side && !s.hides && !crowded);
        for (space, share) in standing.zip(shares) {
            space.share = share;
        }
    }

    /// The points the arrow keys ask a border with the keyboard to move by.
    fn border_keys(&mut self, ui: &mut Ui, resp: &Response, upright: bool) -> f32 {
        if !resp.has_focus() {
            return 0.0;
        }
        self.ui.panes.borders.keys_pass = Some(ui.ctx().cumulative_pass_nr());
        ui.memory_mut(|m| m.set_focus_lock_filter(resp.id, KEYS));
        ui.input_mut(|i| {
            let [up, down, left, right] =
                [Key::ArrowUp, Key::ArrowDown, Key::ArrowLeft, Key::ArrowRight].map(|key| i.count_and_consume_key(Modifiers::NONE, key) as f32);
            (if upright { down - up } else { right - left }) * STEP
        })
    }

    /// Tells a screen reader what the border is between.
    fn name_border(&mut self, ui: &Ui, resp: &Response, side: Side, at: usize) {
        if !ui.ctx().has_accesskit_node(resp.id) {
            return;
        }
        let (above, below) = (self.title_of_space(side, at), self.title_of_space(side, at + 1));
        // i18n: The name of the line between two panes that are docked beside each other: {above} and {below} are their titles, the left one first where they stand side by side.
        let words = filled(tl!("Resize {above} and {below}"), &[("above", &above), ("below", &below)]);
        ui.ctx().accesskit_node_builder(resp.id, |node| {
            node.set_role(egui::accesskit::Role::Splitter);
            node.set_label(words);
        });
    }

    /// The title of the pane on top of the space `at` of those that stand in the dock at `side`.
    fn title_of_space(&mut self, side: Side, at: usize) -> String {
        let pane = self.standing_at(side).nth(at).and_then(|s| s.on_top());
        pane.map_or_else(String::new, |pane| self.pane_title(pane))
    }
}
