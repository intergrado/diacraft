//! The toolbar as the title bar draws it: each button's picture, tip and pressed state as the ribbon gives them, and More Controls for those that find no room.

use diacraft_help::tables::Place;
use diacraft_i18n::{nc_, tl};
use egui::{Align2, CornerRadius, Popup, PopupCloseBehavior, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use serde_json::json;

use super::super::QAT_BUTTON;
use super::{Entry, element_of};
use crate::app::DiacraftApp;
use crate::commands::label::{COMMAND, command_label};
use crate::features::format::Pressed;
use crate::help::ScreenTips as _;
use crate::help::tips::{self, Spot};
use crate::ribbon::controls::{self, Cx};
use crate::ribbon::keytips::Target;
use crate::ribbon::spec::{Body, Ctl, Kind, Press};
use crate::window::icons;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, tip};

/// A button and the gap after it.
const STEP: f32 = QAT_BUTTON + 1.0;
/// The arrow beside Undo and the gap after it.
const ARROW_STEP: f32 = 15.0;
/// The last button and the room after it.
const CUSTOMISE: f32 = 20.0;

/// What a button shows now.
struct Face {
    name: String,
    enabled: bool,
    /// Whether it is pressed, for a button that can be.
    pressed: Option<bool>,
}

impl DiacraftApp {
    /// Draws the toolbar of the title bar, the first of the frame: none while it stands below the ribbon or is hidden. → where what follows it starts.
    pub(in crate::window::title_bar) fn title_bar_toolbar(&mut self, ui: &mut Ui, t: &Tokens, x: f32, bar: Rect, end: f32) -> f32 {
        self.ui.quick_access.covered.clear();
        self.ui.quick_access.area = None;
        let prefs = self.quick_access_prefs();
        if prefs.below || prefs.hidden {
            return x;
        }
        self.quick_access_bar(ui, t, x, bar, end)
    }

    /// Draws the toolbar from `x`, in the room up to `end`. → where what follows it starts.
    pub(super) fn quick_access_bar(&mut self, ui: &mut Ui, t: &Tokens, mut x: f32, bar: Rect, end: f32) -> f32 {
        let start = x;
        let entries = self.quick_access_entries();
        let shown = shown_count(&entries, end - x);
        for (at, entry) in entries.iter().enumerate().take(shown) {
            x = self.toolbar_button(ui, t, at, entry, x, bar);
        }
        if shown < entries.len() {
            x = self.more_button(ui, t, &entries, shown, x, bar);
        }
        let after = self.customise_button(ui, t, x, bar);
        self.ui.quick_access.area = Some(Rect::from_x_y_ranges(start..=after, bar.y_range()));
        after
    }

    fn entry_face(&self, entry: &Entry) -> Face {
        let ctl = controls::own_part(self, &entry.ctl);
        let history = self.session().history();
        let name = match entry.id {
            // Undo and Redo name the step they would take.
            "edit.undo" => history.and_then(|h| h.next_undo_label()).map_or_else(
                || tl!("Undo").to_owned(),
                // i18n: The tip of the Undo button: {step} is the name of the step it would take back.
                |step| tl!("Undo {step}").replace("{step}", command_label(step)),
            ),
            "edit.redo" => history.and_then(|h| h.next_redo_label()).map_or_else(
                || self.repeat_words_of_button(),
                // i18n: The tip of the Redo button: {step} is the name of the step it would take again.
                |step| tl!("Redo {step}").replace("{step}", command_label(step)),
            ),
            _ => ctl.caption().to_owned(),
        };
        let enabled = self.quick_access_enabled(entry);
        let pressed = if ctl.kind == Kind::Check {
            Some(self.check_state(&ctl))
        } else {
            (ctl.press != Press::None).then(|| self.ctl_pressed(&ctl) == Pressed::On)
        };
        Face { name, enabled, pressed }
    }

    /// The words of the button beside Undo while nothing is to be redone: what Repeat would do.
    fn repeat_words_of_button(&self) -> String {
        self.repeatable_step().map_or_else(
            // i18n: The button beside Undo when the last thing done cannot be done again. It is greyed.
            || tl!("Can't Repeat").to_owned(),
            // i18n: The tip of the button beside Undo when nothing is to be redone: {step} is the name of the step it would make again.
            |step| tl!("Repeat {step}").replace("{step}", command_label(&step)),
        )
    }

    /// What the button beside Undo runs: Redo while there is something to redo, else Repeat.
    fn redo_or_repeat(&self) -> &'static str {
        if self.session().history().is_some_and(|h| h.next_redo_label().is_some()) { "edit.redo" } else { "edit.repeat" }
    }

    /// What a press of the button does: what its control does on the same selection. Save, Undo and Redo keep their own ways.
    fn press_entry(&mut self, ctx: &egui::Context, entry: &Entry) {
        match entry.id {
            "file.save" => self.save(ctx),
            "edit.undo" => self.take_back(1),
            "edit.redo" => {
                let id = self.redo_or_repeat();
                if let Err(e) = self.execute(id, &json!({})) {
                    self.say_failure(&e);
                }
            }
            _ => {
                let ctl = controls::own_part(self, &entry.ctl);
                self.run_ribbon_command(ctx, &ctl);
            }
        }
    }

    fn toolbar_button(&mut self, ui: &mut Ui, t: &Tokens, at: usize, entry: &Entry, x: f32, bar: Rect) -> f32 {
        let face = self.entry_face(entry);
        let rect = Rect::from_min_size(pos2(x, bar.center().y - QAT_BUTTON / 2.0), Vec2::splat(QAT_BUTTON));
        let sense = if face.enabled { Sense::click() } else { Sense::hover() };
        let resp = ui.interact(rect, ui.scope_id().with(("qat", entry.id)), sense);
        match face.pressed {
            Some(on) => widgets::name_toggle(&resp, face.enabled, on, &face.name),
            None => widgets::name_button(&resp, face.enabled, &face.name),
        }
        let element = element_of(entry.id);
        ui.ctx().accesskit_node_builder(resp.id, |node| node.set_author_id(element.as_str()));
        widgets::paint_button_bg(ui, rect, &resp, face.enabled, face.pressed == Some(true), t, 4);
        paint_picture(ui, t, entry, &face, rect);
        self.note(element, rect, face.enabled);
        if entry.tab.is_some() {
            self.ui.quick_access.covered.push(rect);
        }
        // A click, or the button's KeyTip (`ribbon/keytips.rs`).
        let keyed = self.keytips_take(Target::Toolbar(at)) && face.enabled;
        let clicked = resp.clicked();
        self.entry_tip(&resp, entry, &face);
        if clicked || keyed {
            self.press_entry(ui.ctx(), entry);
        }
        let mut next = rect.right() + 1.0;
        if entry.id == "edit.undo" {
            next = self.undo_list_arrow(ui, t, next, bar);
        }
        next
    }

    /// The button's tip: its name and key, the description, and why it is off.
    fn entry_tip(&mut self, resp: &Response, entry: &Entry, face: &Face) {
        let Some(tab) = entry.tab else {
            // The button beside Undo tells of the command it runs now: Redo, or Repeat with its key and why it cannot.
            let command = if entry.id == "edit.redo" { Some(self.redo_or_repeat()) } else { entry.ctl.command };
            let places: Vec<Place> = command.map(|c| Place::Command(c.to_owned())).into_iter().collect();
            self.command_tip(resp, &face.name, command, &places, face.enabled);
            return;
        };
        let ctl = controls::own_part(self, &entry.ctl);
        let tip = controls::control_supertip(self, &resp.ctx, &ctl, &face.name, face.enabled);
        if let Some(link) = tips::supertip(resp, Spot::Pointer, false, &tip, || tips::topic_of(&controls::places_of(tab.label, &ctl))) {
            self.open_tip_link(link);
        }
    }

    /// The button after the last one that shows, and its menu of the rest in order.
    fn more_button(&mut self, ui: &mut Ui, t: &Tokens, entries: &[Entry], shown: usize, x: f32, bar: Rect) -> f32 {
        let rect = Rect::from_min_size(pos2(x, bar.center().y - QAT_BUTTON / 2.0), Vec2::splat(QAT_BUTTON));
        let resp = ui.interact(rect, ui.scope_id().with("qat_more"), Sense::click());
        // i18n: The button after the last button of the Quick Access Toolbar that fits: it lists the rest.
        let more = tl!("More Controls");
        widgets::name_button(&resp, true, more);
        widgets::paint_button_bg(ui, rect, &resp, true, Popup::is_id_open(ui.ctx(), Popup::default_response_id(&resp)), t, 4);
        icons::chevron(ui.painter(), rect.center() - vec2(3.0, 0.0), 2.5, t.top_bar_text);
        icons::chevron(ui.painter(), rect.center() + vec2(3.0, 0.0), 2.5, t.top_bar_text);
        self.note("qat.more", rect, true);
        self.ui.quick_access.covered.push(rect);
        self.keys_of_the_rest(ui, t, entries, shown, rect);
        resp.clone().screen_tip(tip(more, true));
        Popup::menu(&resp).close_behavior(PopupCloseBehavior::CloseOnClick).show(|ui| self.more_controls_rows(ui, *t, &entries[shown..]));
        rect.right() + 1.0
    }

    /// The buttons in More Controls keep their keys: a key runs the button, and Undo's opens its list under More Controls.
    fn keys_of_the_rest(&mut self, ui: &mut Ui, t: &Tokens, entries: &[Entry], shown: usize, under: Rect) {
        for (at, entry) in entries.iter().enumerate().skip(shown) {
            if self.keytips_take(Target::Toolbar(at)) && self.entry_face(entry).enabled {
                self.press_entry(ui.ctx(), entry);
            }
        }
        if entries[shown..].iter().any(|entry| entry.id == "edit.undo") {
            self.undo_list_without_arrow(ui, t, under);
        }
    }

    fn more_controls_rows(&mut self, ui: &mut Ui, t: Tokens, rest: &[Entry]) {
        let cx = Cx { t, tab: "ribbon" };
        for entry in rest {
            // A row of one press: no submenu, and no tick of its own.
            let mut ctl = Ctl { items: &[], body: Body::None, palette: None, kind: Kind::Button, ..controls::own_part(self, &entry.ctl) };
            if entry.id == "edit.redo" && self.redo_or_repeat() == "edit.repeat" {
                (ctl.command, ctl.label, ctl.context) = (Some("edit.repeat"), nc_!("command", "Repeat"), COMMAND);
            }
            controls::menu_row(self, ui, cx, &ctl);
        }
    }

    /// The last button, whose menu customizes the toolbar: it stays when every button is gone.
    fn customise_button(&mut self, ui: &mut Ui, t: &Tokens, x: f32, bar: Rect) -> f32 {
        let r = Rect::from_min_size(pos2(x, bar.center().y - 12.0), vec2(16.0, 24.0));
        let resp = ui.interact(r, ui.scope_id().with("qat_customise"), Sense::click());
        let customise = tl!("Customize Quick Access Toolbar");
        widgets::name_button(&resp, true, customise);
        let open = Popup::is_id_open(ui.ctx(), Popup::default_response_id(&resp));
        widgets::paint_button_bg(ui, r, &resp, true, open, t, 4);
        icons::chevron(ui.painter(), r.center(), 2.5, t.top_bar_text);
        self.note("qat.customize", r, true);
        self.ui.quick_access.covered.push(r);
        // No tip over the open menu.
        if !open {
            resp.clone().menu_tip(tip(customise, true));
        }
        self.quick_access_arrow_menu(&resp, *t);
        r.right() + 4.0
    }
}

/// The picture of the button's control; a command with none has the first letter of its name in a frame.
fn paint_picture(ui: &Ui, t: &Tokens, entry: &Entry, face: &Face, rect: Rect) {
    if let Some(icon) = entry.picture() {
        icons::paint(ui.painter(), rect.shrink(5.0), icon, t, face.enabled);
        return;
    }
    let colour = if face.enabled { t.top_bar_text } else { t.text_disabled };
    let frame = rect.shrink(5.0);
    ui.painter().rect_stroke(frame, CornerRadius::same(2), Stroke::new(1.0, colour), StrokeKind::Inside);
    let letter: String = face.name.chars().take(1).collect();
    ui.painter().text(frame.center(), Align2::CENTER_CENTER, letter, theme::font(size::BAR), colour);
}

/// How many of the first buttons fit in `room`; when not all do, the room of More Controls is kept.
fn shown_count(entries: &[Entry], room: f32) -> usize {
    let width = |entry: &Entry| if entry.id == "edit.undo" { STEP + ARROW_STEP } else { STEP };
    if entries.iter().map(width).sum::<f32>() + CUSTOMISE <= room {
        return entries.len();
    }
    let mut used = STEP + CUSTOMISE;
    entries
        .iter()
        .take_while(|entry| {
            used += width(entry);
            used <= room
        })
        .count()
}
