//! What the frame does of what a finger asked: it moves and zooms the page, adds the masters and answers the taps and the hold, each by the command or the
//! way a mouse uses.

use egui::output::{IMEOutput, IMESurroundingText};
use egui::{Context, IMEPurpose, Id, ImeChangeCause, PointerButton, Pos2, Rect};

use super::Act;
use crate::app::DiacraftApp;
use crate::canvas::view::View;
use crate::edit::{Cx, TapDo};
use crate::stencils::MasterInfo;

/// How near, in paper inches, a shape's pin is to a point for the point to be taken.
const SAME_PIN: f64 = 1.0e-6;

impl DiacraftApp {
    /// The part that changes the view, run while the frame still works it out: pans, pinches, the list's scroll and a master added at the page's middle.
    pub(crate) fn touch_view(&mut self, page: u32, area: Rect, view: &mut View) {
        let mut later = std::collections::VecDeque::new();
        while let Some(act) = self.ui.touch.acts.pop_front() {
            match act {
                Act::Pan(by) => view.pan_by(by),
                Act::Pinch { from, to, factor } => {
                    view.zoom_about(area, from, view.zoom * f64::from(factor));
                    view.pan_by(to - from);
                }
                Act::ScrollTiles(offset) => self.ui.stencils.pane.gallery_jump = Some(offset.max(0.0)),
                Act::AddAtMiddle(key) => self.add_at_middle(page, &key, area, view),
                other => later.push_back(other),
            }
        }
        self.ui.touch.acts = later;
    }

    /// The part that answers on the drawing: taps, the hold, the second finger's taps and the strip's down arrow.
    pub(crate) fn touch_act(&mut self, ctx: &Context, cx: &Cx) {
        while let Some(act) = self.ui.touch.acts.pop_front() {
            // A finger on the drawing is a press of the pointer, which ends the shape walk's focus (`edit/keyboard/shape_focus.rs`).
            if matches!(act, Act::Tap(_) | Act::Hold(_) | Act::HeldTap { .. }) {
                self.ui.edit.focus_walk.end();
            }
            match act {
                Act::Tap(at) => self.tapped(ctx, cx, at),
                Act::Hold(at) => self.held(ctx, cx, at),
                Act::HeldTap { held, at } => self.held_and_tapped(ctx, cx, held, at),
                Act::DropAt { key, at } => self.drop_under_finger(ctx, cx, &key, at),
                Act::StripMenu => self.ask_drawing_menu(ctx, cx.page),
                Act::Pan(_) | Act::Pinch { .. } | Act::ScrollTiles(_) | Act::AddAtMiddle(_) => {}
            }
        }
    }

    /// The master of the tile with the key `key`, in the stencil on view.
    fn master_of_tile(&mut self, key: &str) -> Option<MasterInfo> {
        let stencils = self.stencil_list();
        let stencil = stencils.get(self.current_stencil_index())?;
        stencil.masters.iter().find(|m| m.key() == key).cloned()
    }

    /// A tap on a master: its pin in the middle of the page, one undo step; where a shape's pin is there already, where a paste would go next. The
    /// view goes there, at the same zoom, when the place is not in view.
    fn add_at_middle(&mut self, page: u32, key: &str, area: Rect, view: &mut View) {
        if self.command_enabled("shape.drop").is_err() || self.ui.shape_data.ask.is_some() {
            return;
        }
        let (Some(master), Some(settings)) = (self.master_of_tile(key), self.page_settings_now(page)) else { return };
        let centre = self.free_middle(page, (settings.size.0 / 2.0, settings.size.1 / 2.0));
        if !self.drop_by_finger(page, &master, centre, None) {
            return;
        }
        if !area.contains(view.to_screen(area, centre)) {
            view.center_on(centre);
        }
    }

    /// The first point from `middle`, a paste's step at a time, on which no shape's pin lies.
    fn free_middle(&mut self, page: u32, middle: (f64, f64)) -> (f64, f64) {
        self.ensure_scene(page);
        let Some(doc) = self.session.document() else { return middle };
        let step = diacraft_engine::draw::paste_step_on_paper(doc, page);
        let pins: Vec<(f64, f64)> = self.ui.edit.scene().filter(|s| s.page == page).map_or_else(Vec::new, |s| s.pins().collect());
        let mut at = middle;
        // Each step leaves at most one pin behind.
        for _ in 0..pins.len() {
            if !pins.iter().any(|p| (p.0 - at.0).abs() < SAME_PIN && (p.1 - at.1).abs() < SAME_PIN) {
                break;
            }
            at = (at.0 + step, at.1 - step);
        }
        at
    }

    /// A tap on the page. Over a text being edited it ends the edit, and on an empty place that is all.
    fn tapped(&mut self, ctx: &Context, cx: &Cx, at: Pos2) {
        if self.ui.edit.editing_text() {
            self.commit_pending_text();
            if self.finger_hit(cx, at).is_none() {
                return;
            }
        }
        self.give_keyboard_to_drawing(ctx);
        let what = self.finger_tap(cx, at);
        if let TapDo::Click(place) = what {
            self.ui.touch.click(place, PointerButton::Primary);
            return;
        }
        egui::Popup::close_all(ctx);
        match what {
            TapDo::Select(ids) => {
                self.mini_close();
                self.select(&ids);
            }
            TapDo::Strip => self.mini_open_for_finger(ctx, cx),
            TapDo::Text(id) => self.edit_text_by_finger(cx.page, id),
            TapDo::Click(_) => {}
        }
    }

    /// The text of shape `id` is edited as F2 does it; a shape that may not be edited keeps the toolbar, and the status bar says why.
    fn edit_text_by_finger(&mut self, page: u32, id: u32) {
        self.select(&[id]);
        self.start_text(page, id);
        if self.ui.edit.editing_text() {
            self.mini_close();
        }
    }

    /// A finger held and lifted: the strip of shapes of an AutoConnect arrow, else what a right click there opens.
    fn held(&mut self, ctx: &Context, cx: &Cx, at: Pos2) {
        if let Some((arrow, _)) = self.finger_arrow(cx, at) {
            self.auto_open_for_finger(ctx, cx.page, arrow);
            return;
        }
        let press = self.finger_menu_press(cx, at);
        self.ui.touch.click(press, PointerButton::Secondary);
    }

    /// Another finger tapped a shape while one rested on a shape: the resting one is the first selected, the tapped one is added or taken out.
    fn held_and_tapped(&mut self, ctx: &Context, cx: &Cx, held: Pos2, at: Pos2) {
        let (Some(first), Some(other)) = (self.finger_hit(cx, held), self.finger_hit(cx, at)) else { return };
        let mut ids = self.selection().to_vec();
        if ids.first() != Some(&first) {
            ids = vec![first];
        }
        if other != first {
            match ids.iter().position(|id| *id == other) {
                Some(at) => {
                    ids.remove(at);
                }
                None => ids.push(other),
            }
        }
        egui::Popup::close_all(ctx);
        self.mini_close();
        self.select(&ids);
    }

    /// Another finger tapped the page while one rested on a master: a drop there, with the snaps and rules of a drop.
    fn drop_under_finger(&mut self, ctx: &Context, cx: &Cx, key: &str, at: Pos2) {
        if self.command_enabled("shape.drop").is_err() || self.ui.shape_data.ask.is_some() {
            return;
        }
        let Some(master) = self.master_of_tile(key) else { return };
        if self.drop_by_finger(cx.page, &master, cx.page_at(at), Some(cx)) {
            self.give_keyboard_to_drawing(ctx);
        }
    }
}

/// Asks for the input method in the first frame of a box a finger opened. That frame is egui's sizing pass, in which no text field asks for one, and a
/// browser takes a phone's keyboard away in a frame that asks for none.
pub(crate) fn hold_keyboard(ctx: &Context, field: Id, rect: Rect) {
    ctx.output_mut(|output| {
        output.ime = Some(IMEOutput {
            owner: field,
            context_generation: 0,
            purpose: IMEPurpose::Normal,
            rect,
            cursor_rect: rect,
            should_interrupt_composition: false,
            reset_request: None,
            change_cause: ImeChangeCause::Other,
            surrounding_text: IMESurroundingText::Unavailable,
        });
    });
}
