//! The search box's phases.

use diacraft_i18n::tl;
use egui::{Align2, Rect, Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, vec2};
use serde_json::json;

use super::{Part, ShapeFilterBuffer};
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::window::icons;
use crate::window::inner_window::Window;
use crate::window::theme::{self, Tokens};
use crate::window::widgets::{self, paint_button_bg};

/// The search box's layout and flags for one frame.
pub(super) struct FilterState {
    pub(super) stop: bool,
    pub(super) has_query: bool,
    pub(super) r: Rect,
    pub(super) id: egui::Id,
    pub(super) magnifier: Rect,
    pub(super) arrow: Rect,
    pub(super) clear: Rect,
    pub(super) cross: bool,
    pub(super) text_rect: Rect,
}

impl DiacraftApp {
    /// The pane's keys (`keys.rs`), and the search box's: egui releases a text field's focus on Escape before drawing, so that frame is reserved before
    /// canvas shortcuts run.
    pub(crate) fn prepare_shape_filter_keys(&mut self, ctx: &egui::Context) {
        self.prepare_pane_keys(ctx);
        self.ui.stencils.filter_keys_held = false;
        // In a window outside the program's the box has its keys in the pass of that window.
        if let Some(id) = self.ui.stencils.filter_focus.filter(|_| self.is_here(Window::Shapes)) {
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
                ctx.memory_mut(|m| m.surrender_focus(id));
                self.ui.stencils.filter_focus = None;
                self.ui.stencils.filter_keys_held = true;
            } else {
                self.ui.stencils.filter_keys_held = ctx.memory(|m| m.has_focus(id));
            }
        }
    }

    /// Hands the keyboard to the drawing after a primary drag on it or a master dropped on it: the search box keeps its words and its results, but its field
    /// no longer takes the keys that act on the drawing (Ctrl+Z, Delete and the rest). A part of the pane that had the keyboard lets go of it; nothing else that
    /// has the focus is touched.
    pub(crate) fn give_keyboard_to_drawing(&mut self, ctx: &egui::Context) {
        if let Some(id) = self.ui.stencils.filter_focus.take()
            && ctx.memory(|m| m.has_focus(id))
        {
            ctx.memory_mut(|m| m.surrender_focus(id));
        }
        if let Some(id) = self.ui.stencils.pane.held_focus.take()
            && ctx.memory(|m| m.has_focus(id))
        {
            ctx.memory_mut(|m| m.surrender_focus(id));
        }
        self.ui.stencils.filter_keys_held = false;
        self.let_go_outside(Window::Shapes);
    }

    pub(crate) fn shape_filter_keys_held(&self) -> bool {
        self.ui.stencils.filter_keys_held
    }

    /// The words go in a child of the window's `Ui`, not in `ui.put`: `put` leaves the window's cursor at the bottom of the words' rectangle, two points above the box's own bottom
    /// edge, and what follows then begins there, over the edge. The words are centred between the box's top and bottom, as a field's are.
    pub(super) fn filter_field(&mut self, ui: &mut Ui, t: &Tokens, state: &FilterState, query: &mut String) -> egui::Response {
        let prompt = tl!("Search shapes");
        // A prompt that the box cuts is said whole in a tip.
        let cut =
            query.is_empty() && ui.painter().layout_no_wrap(prompt.to_owned(), theme::font(12.0), t.text_dim).size().x > state.text_rect.width();
        let mut buffer = ShapeFilterBuffer(query);
        let mut field = ui.new_child(egui::UiBuilder::new().max_rect(state.text_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
        let response = field.add(
            egui::TextEdit::singleline(&mut buffer)
                .id(state.id)
                .font(theme::font(12.0))
                .frame(egui::Frame::NONE)
                .margin(vec2(0.0, 2.0))
                .align(Align2::LEFT_CENTER)
                .desired_width(state.text_rect.width())
                .min_size(state.text_rect.size())
                .hint_text(prompt),
        );
        response.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, prompt));
        if cut {
            response.clone().screen_tip(prompt);
        }
        self.ui.stencils.filter_focus = response.has_focus().then_some(state.id);
        self.pane_focusable(ui, &response, Part::Search);
        if response.has_focus() {
            ui.painter().rect_stroke(state.r, 5.0, Stroke::new(1.5, t.accent), StrokeKind::Inside);
        }
        response
    }

    /// Enter in the box searches, and the box keeps the keyboard so that the words can be changed and searched again. → whether Enter was pressed, and whether the cross was pressed.
    pub(super) fn filter_enter_and_clear(&mut self, ui: &mut Ui, t: &Tokens, state: &FilterState, response: &egui::Response) -> (bool, bool) {
        let enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if enter {
            ui.memory_mut(|m| m.request_focus(state.id));
        }
        self.note("shapes.search", state.r, true);
        self.note("shapes.filter", state.text_rect, true);
        let cleared = state.cross && self.clear_filter(ui, t, state.id, state.clear);
        (enter, cleared)
    }

    /// What the arrow opens is not known: it is drawn, and does nothing. The magnifier searches or stops the search.
    pub(super) fn filter_search_controls(&mut self, ui: &Ui, t: &Tokens, state: &FilterState, enter: bool, query: &str) {
        let options = ui.interact(state.arrow, state.id.with("options"), Sense::hover());
        let words = tl!("Search options");
        widgets::name_button(&options, false, words);
        icons::chevron(ui.painter(), state.arrow.center(), 3.0, t.text_disabled);
        self.note("shapes.searchArrow", state.arrow, false);
        options.screen_tip(tl!("{name} (not available yet)").replace("{name}", words));
        let go = ui.interact(state.magnifier, state.id.with("go"), Sense::CLICK);
        let usable = state.stop || state.has_query;
        widgets::name_button(&go, usable, if state.stop { tl!("Stop search") } else { tl!("Start search") });
        paint_button_bg(ui, state.magnifier, &go, usable, false, t, 4);
        if state.stop {
            super::paint_cross(ui, state.magnifier.center(), 4.0, t.text);
        } else {
            icons::paint(
                ui.painter(),
                Rect::from_center_size(state.magnifier.center(), vec2(14.0, 14.0)),
                icons::Icon::of(icons::Base::Magnifier),
                t,
                state.has_query,
            );
        }
        self.note("shapes.search.button", state.magnifier, usable);
        let tip = if state.stop { tl!("Stop search") } else { tl!("Search every stencil for these words (Enter)") };
        let pressed = go.screen_tip(tip).clicked() && usable;
        if query != self.ui.stencils.filter.as_str()
            && let Err(e) = self.execute("window.shapeFilter", &json!({"query": query}))
        {
            self.say_failure(&e);
        }
        if state.stop && pressed {
            // Stop search takes the results away, shows the title list and the stencil as they were, and the box is empty after it.
            match self.execute("shapes.search", &json!({"text": ""})) {
                Ok(_) => self.ui.stencils.filter.clear(),
                Err(e) => self.say_failure(&e),
            }
        } else if (enter || pressed) && !self.ui.stencils.filter.trim().is_empty() {
            let words = self.ui.stencils.filter.clone();
            if let Err(e) = self.execute("shapes.search", &json!({"text": words})) {
                self.say_failure(&e);
            }
        }
    }
}
