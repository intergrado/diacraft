//! The Size & Position window of a selected guide: a line guide shows its pin, the way it lies and the
//! Orientation list, and a guide point its place. What is typed or chosen moves the guide with `guide.move`.

use diacraft_engine::draw::MAX_COORD;
use diacraft_i18n::{n_, reason, tc, tl, tn};
use egui::Ui;
use serde_json::{Value, json};

use super::Place;
use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::edit::inch;
use crate::panes::fields::{Field, Target, Typed, label_column};
use crate::panes::measure::{angle_text, length_text, parse_angle, parse_length};
use crate::window::theme::{self, Tokens, size};

/// The choices of the Orientation list in the order it shows them, each with the word `guide.move` takes.
static ORIENTATIONS: [(&str, &str); 3] = [(n_!("Horizontal"), "horizontal"), (n_!("Vertical"), "vertical"), (n_!("Rotated"), "rotated")];

/// How near 0 or 90 degrees an angle typed or held must be to be one of them.
const NEAR_DEGREES: f64 = 1.0e-6;

/// The name of the list in `ui.elements`.
const ORIENTATION: &str = "pane.size.orientation";

impl DiacraftApp {
    /// The page on view and the line guide selected on it, if exactly one guide is selected; the caller has asked for a guide point first.
    pub(super) fn selected_line_here(&mut self) -> Option<(u32, u32)> {
        let page = self.current_page()?;
        let id = self.ui.edit.guide()?;
        (self.ui.edit.selection_page() == Some(page)).then_some((page, id))
    }

    /// X and Y of a line guide, which are its pin, its Angle and the Orientation list: no Width and no Height.
    pub(super) fn line_guide_fields(&mut self, ui: &mut Ui, t: &Tokens, page: u32, id: u32) {
        let (Some(p), Some(s)) = (self.guide_place(page, id), self.page_settings_now(page)) else {
            return self.quiet_fields(ui, t, tl!("Nothing is selected"));
        };
        let rel = |paper: f64, origin: f64| length_text(from_zero(paper, origin, s.drawing_scale), s.ruler_unit);
        let enabled = self.can("guide.move");
        let ids = [id];
        for (label, name, shown) in [
            ("X", "pane.size.x", rel(p.x, s.ruler_origin.0)),
            ("Y", "pane.size.y", rel(p.y, s.ruler_origin.1)),
            (tl!("Angle"), "pane.size.angle", angle_text(p.angle)),
        ] {
            let target = Some(Target { page, ids: &ids });
            self.pane_field(ui, t, Field { label, name, shown: Some(shown), enabled, why_not: None, target });
        }
        self.orientation_list(ui, t, page, id, orientation_of(p.angle));
    }

    /// A guide point selected: X and Y move it, and it has no size and no turn.
    pub(super) fn point_guide_fields(&mut self, ui: &mut Ui, t: &Tokens, page: u32, id: u32) {
        let (Some(p), Some(s)) = (self.guide_place(page, id), self.page_settings_now(page)) else {
            return self.quiet_fields(ui, t, tl!("Nothing is selected"));
        };
        let len = |paper: f64| length_text(paper / s.drawing_scale, s.ruler_unit);
        let rel = |paper: f64, origin: f64| length_text(from_zero(paper, origin, s.drawing_scale), s.ruler_unit);
        let enabled = self.can("guide.move");
        let why = tl!("A guide point has no size and no angle");
        let ids = [id];
        for (label, name, shown, live) in [
            ("X", "pane.size.x", rel(p.x, s.ruler_origin.0), true),
            ("Y", "pane.size.y", rel(p.y, s.ruler_origin.1), true),
            (tc!("ribbon", "Width"), "pane.size.width", len(p.width), false),
            (tc!("ribbon", "Height"), "pane.size.height", len(p.height), false),
            (tl!("Angle"), "pane.size.angle", angle_text(p.angle), false),
        ] {
            let target = Some(Target { page, ids: &ids });
            self.pane_field(ui, t, Field { label, name, shown: Some(shown), enabled: enabled && live, why_not: Some(why), target });
        }
    }

    /// Sends a value typed for a guide. → `false` when the field was not a guide's.
    pub(super) fn send_guide_typed(&mut self, typed: &Typed) -> bool {
        let [id] = typed.ids.as_slice() else { return false };
        let (id, page) = (*id, typed.page);
        let Some(snap) = self.session.snap_page(page) else { return false };
        let point = snap.points.iter().any(|g| g.id == id);
        if !point && !snap.guides.iter().any(|g| g.id == id) {
            return false;
        }
        let result = match typed.name.as_str() {
            "pane.size.angle" => self.commit_guide_angle(page, id, &typed.text),
            name => self.commit_guide_place(page, id, point, name == "pane.size.y", &typed.text),
        };
        self.finish_guide(page, id, &typed.name, result);
        true
    }

    /// The pin of the guide `id`, or its place for a point, with the angle it lies at, as `shape.placement` gives them.
    fn guide_place(&mut self, page: u32, id: u32) -> Option<Place> {
        self.placements(page, &[id]).and_then(|read| read.shapes.first().cloned())
    }

    /// The Orientation list, with `shown` marked: choosing another choice sends it.
    fn orientation_list(&mut self, ui: &mut Ui, t: &Tokens, page: u32, id: u32, shown: usize) {
        let enabled = self.can("guide.move");
        let word = |n: usize| ORIENTATIONS.get(n).map_or("", |&(text, _)| diacraft_i18n::text(text));
        let mut chosen = None;
        ui.horizontal(|ui| {
            label_column(ui, t, tl!("Orientation"), enabled);
            let width = (ui.available_width() - 6.0).clamp(60.0, 170.0);
            let combo = egui::ComboBox::from_id_salt(ORIENTATION)
                .selected_text(egui::RichText::new(word(shown)).font(theme::font(size::LABEL)).color(t.text))
                .width(width);
            let out = ui.add_enabled_ui(enabled, |ui| {
                combo.show_ui(ui, |ui| {
                    for n in 0..ORIENTATIONS.len() {
                        let resp = ui.selectable_label(n == shown, word(n));
                        self.note(format!("{ORIENTATION}.item.{n}"), resp.rect, true);
                        if resp.clicked() {
                            chosen = Some(n);
                        }
                    }
                })
            });
            let response = out.inner.response;
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, tl!("Orientation")));
            self.note(ORIENTATION, response.rect, enabled);
            self.note_shown(ORIENTATION, word(shown));
        });
        // The choice the list shows already does nothing.
        if let Some((_, orientation)) = chosen.filter(|n| *n != shown).and_then(|n| ORIENTATIONS.get(n)) {
            let result = self.send_orientation(page, id, orientation);
            self.finish_guide(page, id, ORIENTATION, result);
        }
        if let Some(refusal) = self.pane_field_refusal(ORIENTATION).map(str::to_owned) {
            ui.add(egui::Label::new(egui::RichText::new(refusal).font(theme::font(size::LABEL - 1.0)).color(t.notice_text)).wrap());
        }
    }

    /// X or Y typed: a line guide's pin, or a guide point's place.
    fn commit_guide_place(&mut self, page: u32, id: u32, point: bool, y: bool, text: &str) -> Result<Option<String>, String> {
        let gone = || tl!("The guide is not there any more: nothing was sent.").to_owned();
        let s = self.page_settings_now(page).ok_or_else(gone)?;
        let value = parse_length(text, s.ruler_unit)?;
        let origin = if y { s.ruler_origin.1 } else { s.ruler_origin.0 };
        let paper = (value + origin) * s.drawing_scale;
        if (paper / s.drawing_scale).abs() > MAX_COORD {
            // i18n: {size} is a length with its unit, as "1000 in".
            let words = tl!("That is too large: a place or a size is at most {size} on this page.");
            return Err(words.replace("{size}", &length_text(MAX_COORD, s.ruler_unit)));
        }
        let params = if point {
            let p = self.guide_place(page, id).ok_or_else(gone)?;
            let (x, y) = if y { (json!(p.x), inch(paper)) } else { (inch(paper), json!(p.y)) };
            json!({"id": id, "page": page, "x": x, "y": y})
        } else {
            let mut pin = serde_json::Map::new();
            pin.insert(if y { "y" } else { "x" }.to_owned(), inch(paper));
            json!({"id": id, "page": page, "pin": pin})
        };
        self.send_guide_move(&params)
    }

    /// Angle typed: our guides are level or upright, so 0 and 90 degrees are taken and what equals them.
    fn commit_guide_angle(&mut self, page: u32, id: u32, text: &str) -> Result<Option<String>, String> {
        let degrees = parse_angle(text)?.rem_euclid(360.0);
        let orientation = if near_degrees(degrees, 0.0) {
            "horizontal"
        } else if near_degrees(degrees, 90.0) {
            "vertical"
        } else {
            return Err(tl!("DiaCraft's guides are level or upright: type 0 or 90.").to_owned());
        };
        self.send_orientation(page, id, orientation)
    }

    fn send_orientation(&mut self, page: u32, id: u32, orientation: &str) -> Result<Option<String>, String> {
        self.send_guide_move(&json!({"id": id, "page": page, "orientation": orientation}))
    }

    /// `guide.move`, and the words to tell under the field: a lock that held an axis, or how many shapes were let go.
    fn send_guide_move(&mut self, params: &Value) -> Result<Option<String>, String> {
        let answer = self.execute("guide.move", params).map_err(|e| refusal_words(&e))?;
        if let Some(says) = answer.get("says").and_then(Value::as_str) {
            return Ok(Some(reason(says).into_owned()));
        }
        let released = answer.get("released").and_then(Value::as_u64).unwrap_or(0);
        Ok((released > 0).then(|| {
            tn!(released, "{n} shape held to the guide was let go where it stands.", "{n} shapes held to the guide were let go where they stand.")
        }))
    }

    /// What follows a value for a guide: words under its field, or the refusal forgotten.
    fn finish_guide(&mut self, page: u32, id: u32, name: &str, result: Result<Option<String>, String>) {
        match result {
            Ok(None) => self.field_accepted(),
            Ok(Some(words)) | Err(words) => self.field_refused(name, words, page, &[id]),
        }
    }
}

/// Where `paper` inches along a ruler reads from the ruler's zero, in drawing inches. `XRulerOrigin` and `YRulerOrigin` are held in drawing inches, as
/// the rulers and the status bar read them, so the scale comes first.
fn from_zero(paper: f64, origin: f64, scale: f64) -> f64 {
    paper / scale - origin
}

/// Whether `degrees`, from 0 up to 360, is the angle `to`.
fn near_degrees(degrees: f64, to: f64) -> bool {
    (degrees - to).abs() < NEAR_DEGREES || (degrees - to - 360.0).abs() < NEAR_DEGREES
}

/// The place in [`ORIENTATIONS`] of a guide at `degrees`: Horizontal at 0, Vertical at 90 and Rotated at any other angle.
fn orientation_of(degrees: f64) -> usize {
    if near_degrees(degrees, 0.0) {
        0
    } else if near_degrees(degrees, 90.0) {
        1
    } else {
        2
    }
}
