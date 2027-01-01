//! The boxes of the shapes with two ends (`docs/commands/shapes.md`): Begin X, Begin Y, End X, End Y, Length, Angle and
//! Height, for one line or several. Several show the values of the first chosen, the primary one, and a value typed goes to every one, in one step.

use diacraft_engine::draw::MAX_COORD;
use diacraft_i18n::{tc, tl};
use diacraft_units::Unit;
use egui::Ui;
use serde_json::{Map, Value, json};

use super::{End, Place, Selected, said, unit_param};
use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::edit::inch;
use crate::panes::fields::{Field, Target};
use crate::panes::measure::{angle_text, length_text, read_length};
use crate::window::theme::Tokens;

impl DiacraftApp {
    /// The boxes of one line or of several, with the values of the first chosen.
    pub(super) fn line_fields(&mut self, ui: &mut Ui, t: &Tokens, sel: &Selected) {
        let Some(place) = sel.primary() else { return };
        self.end_fields(ui, t, sel, place);
        self.length_and_angle_fields(ui, t, sel, place);
        self.height_field(ui, t, sel, place);
    }

    /// Begin X, Begin Y, End X and End Y. An end is quiet where every line's is glued.
    fn end_fields(&mut self, ui: &mut Ui, t: &Tokens, sel: &Selected, place: &Place) {
        let s = &sel.settings;
        let units = place.units;
        let rel = |paper: f64, origin: f64, unit: Unit| length_text((paper - origin) / s.drawing_scale, unit);
        let set_end = self.can("shape.set_end");
        let begin_free = set_end && !sel.read.shapes.iter().all(|p| glued(&p.begin));
        let end_free = set_end && !sel.read.shapes.iter().all(|p| glued(&p.end));
        // i18n: {id} is the number of the shape that the begin of the line is glued to.
        let at_begin = tl!("The begin is glued to shape {id} and follows it: move that shape, or take the glue off first");
        // i18n: {id} is the number of the shape that the end of the line is glued to.
        let at_end = tl!("The end is glued to shape {id} and follows it: move that shape, or take the glue off first");
        let (begin, end) = (place.begin.as_ref(), place.end.as_ref());
        let rows: [(&str, &str, Option<String>, bool, String); 4] = [
            (
                tl!("Begin X"),
                "pane.size.begin_x",
                begin.map(|e| rel(e.x, s.ruler_origin.0, units.begin.0)),
                begin_free,
                glued_words(&place.begin, at_begin),
            ),
            (
                tl!("Begin Y"),
                "pane.size.begin_y",
                begin.map(|e| rel(e.y, s.ruler_origin.1, units.begin.1)),
                begin_free,
                glued_words(&place.begin, at_begin),
            ),
            (tl!("End X"), "pane.size.end_x", end.map(|e| rel(e.x, s.ruler_origin.0, units.end.0)), end_free, glued_words(&place.end, at_end)),
            (tl!("End Y"), "pane.size.end_y", end.map(|e| rel(e.y, s.ruler_origin.1, units.end.1)), end_free, glued_words(&place.end, at_end)),
        ];
        let target = Some(Target { page: sel.page, ids: &sel.ids });
        for (label, name, shown, enabled, why) in rows {
            self.pane_field(ui, t, Field { label, name, shown, enabled, why_not: Some(&why), target });
        }
    }

    /// Length and Angle, quiet where every line is glued at both ends.
    fn length_and_angle_fields(&mut self, ui: &mut Ui, t: &Tokens, sel: &Selected, place: &Place) {
        let s = &sel.settings;
        let held = sel.read.shapes.iter().all(|p| glued(&p.begin) && glued(&p.end));
        let set_length = self.can("shape.set_length") && !held;
        let turns = self.can("shape.rotate") && !held;
        let target = Some(Target { page: sel.page, ids: &sel.ids });
        self.pane_field(
            ui,
            t,
            Field {
                label: tl!("Length"),
                name: "pane.size.length",
                shown: place.length.map(|l| length_text(l / s.drawing_scale, place.units.width)),
                enabled: set_length,
                why_not: Some(tl!("Both ends are glued to shapes, which set the length")),
                target,
            },
        );
        self.pane_field(
            ui,
            t,
            Field {
                label: tl!("Angle"),
                name: "pane.size.angle",
                shown: Some(angle_text(place.angle)),
                enabled: turns,
                why_not: Some(tl!("A line with both ends glued has nothing to turn")),
                target,
            },
        );
    }

    /// Height: how high a shape with two ends is, or how wide a wide arrow or a pair of lines is. Quiet where no line selected has one, live
    /// where one is held, so that the value goes back with the reason.
    fn height_field(&mut self, ui: &mut Ui, t: &Tokens, sel: &Selected, place: &Place) {
        let s = &sel.settings;
        let takes = sel.read.shapes.iter().any(|p| p.takes_height);
        let shown = Some(length_text(place.across.unwrap_or(place.height) / s.drawing_scale, place.units.height));
        let enabled = takes && self.can("shape.size");
        let why_not = (!takes).then(|| tl!("A connector and a straight line have no height of their own"));
        let target = Some(Target { page: sel.page, ids: &sel.ids });
        self.pane_field(ui, t, Field { label: tc!("ribbon", "Height"), name: "pane.size.height", shown, enabled, why_not, target });
    }

    /// An end of one line, or that end of several, by `shape.set_end`: the coordinate typed, the other one kept.
    pub(super) fn commit_end(&mut self, sel: &Selected, name: &str, text: &str) -> Result<Option<String>, String> {
        let s = &sel.settings;
        let units = sel.units();
        let (end, is_y, shows_in) = match name {
            "pane.size.begin_x" => ("begin", false, units.begin.0),
            "pane.size.begin_y" => ("begin", true, units.begin.1),
            "pane.size.end_x" => ("end", false, units.end.0),
            _ => ("end", true, units.end.1),
        };
        let (value, unit) = read_length(text, shows_in)?;
        let origin = if is_y { s.ruler_origin.1 } else { s.ruler_origin.0 };
        let paper = value * s.drawing_scale + origin;
        if (paper / s.drawing_scale).abs() > MAX_COORD {
            return Err(Self::too_big(sel));
        }
        let mut params = line_params(sel);
        params.insert("end".to_owned(), json!(end));
        params.insert(if is_y { "y" } else { "x" }.to_owned(), inch(paper));
        params.extend(unit_param(unit));
        self.run_line_command("shape.set_end", params)
    }

    /// The length of one line, or of several, by `shape.set_length`: each about its own begin.
    pub(super) fn commit_length(&mut self, sel: &Selected, text: &str) -> Result<Option<String>, String> {
        let s = &sel.settings;
        let (value, unit) = read_length(text, sel.units().width)?;
        if value > MAX_COORD {
            return Err(Self::too_big(sel));
        }
        let paper = value * s.drawing_scale;
        if paper <= 0.0 {
            return Err("A length must be more than nothing.".to_owned());
        }
        let mut params = line_params(sel);
        params.insert("length".to_owned(), inch(paper));
        params.extend(unit_param(unit));
        self.run_line_command("shape.set_length", params)
    }

    /// Runs a command on lines: the words of the lines it passed over are told as a refusal is.
    fn run_line_command(&mut self, command: &str, params: Map<String, Value>) -> Result<Option<String>, String> {
        let answer = self.execute(command, &Value::Object(params)).map_err(|e| refusal_words(&e))?;
        Ok(said(&answer))
    }
}

/// The page and the line or lines a command on the lines of `sel` names: `id` for one, `ids` for several.
fn line_params(sel: &Selected) -> Map<String, Value> {
    let mut params = Map::new();
    params.insert("page".to_owned(), json!(sel.page));
    match sel.read.shapes.as_slice() {
        [only] => params.insert("id".to_owned(), json!(only.id)),
        _ => params.insert("ids".to_owned(), json!(sel.ids)),
    };
    params
}

/// Whether an end is glued to a shape.
fn glued(end: &Option<End>) -> bool {
    end.as_ref().is_some_and(|e| e.glued_to.is_some())
}

/// Why an end of a line cannot be set: the shape it is glued to, told as `held` says, or nothing to say which.
fn glued_words(end: &Option<End>, held: &str) -> String {
    match end.as_ref().and_then(|e| e.glued_to) {
        Some(id) => held.replace("{id}", &id.to_string()),
        None => tl!("This line's end cannot be set now").to_owned(),
    }
}
