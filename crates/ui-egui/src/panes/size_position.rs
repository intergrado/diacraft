//! The Size & Position window (its title holds the shape's name).
//!
//! It shows the engine's `shape.placement` for the selection, read once for each revision and selection, each length in the unit of
//! its cell at the drawing's scale from the ruler's zero; a field takes units and arithmetic (`measure.rs`), and with several shapes selected
//! shows the primary shape's values. A typed value is one command and one undo step (Auto Size's `fit_page` runs inside it, as for a drag) for the shapes the field
//! showed when it took the focus (`fields.rs`); each `commit_` function names its command. Up to [`MAX_SHAPES`] are sent, and with more the
//! fields are quiet; a place or a size past `draw::MAX_COORD` is refused in words. A field the command would refuse is quiet, with the reason:
//! Width and Height with a line among other shapes (a group is sized as one shape), an end glued to a shape, and the length of
//! a line glued at both ends. **Shapes with two ends alone**, one or several, show Begin, End, Length, Angle and Height (`line_fields.rs`);
//! a Height that is held is live all the same, and the value goes back with the reason in the status bar. A selected guide point
//! and a selected guide show their fields (`guide_fields.rs`).

mod guide_fields;
mod line_fields;
mod pin_grid;
mod placements;

pub(crate) use placements::PlacementCache;

pub(super) use placements::Placements;

use std::sync::Arc;

use diacraft_engine::draw::MAX_COORD;
use diacraft_engine::undo_label;
use diacraft_i18n::{reason, tc, tl, tn};
use diacraft_units::{Measure, Unit};
use egui::Ui;
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::canvas::page_drawing::PageSettings;
use crate::commands::refusal::refusal_words;
use crate::edit::inch;
use crate::edit::scene::Kind;
use crate::panes::fields::{Field, Target, Typed};
use crate::panes::measure::{angle_text, length_text, parse_angle, read_length};
use crate::window::theme::{self, Tokens, size};
use crate::work;

/// How many shapes one engine command takes (`cmd/params.rs`, `MAX_IDS`): a selection of more is not sent in part, its fields are quiet.
pub(crate) const MAX_SHAPES: usize = diacraft_engine::doc::MAX_SHAPES_PER_PAGE;

/// The nine places of the pin on the box, in the order the grid draws them, with the words `shape.pin` takes (`at`) and `shape.placement` answers (`pin_at`).
const PIN_PLACES: [(&str, f64, f64); 9] = [
    ("top-left", 0.0, 1.0),
    ("top-center", 0.5, 1.0),
    ("top-right", 1.0, 1.0),
    ("middle-left", 0.0, 0.5),
    ("center", 0.5, 0.5),
    ("middle-right", 1.0, 0.5),
    ("bottom-left", 0.0, 0.0),
    ("bottom-center", 0.5, 0.0),
    ("bottom-right", 1.0, 0.0),
];

/// One end of a line, as `shape.placement` gives it.
#[derive(Clone, Debug)]
struct End {
    x: f64,
    y: f64,
    /// The shape the end is glued to, if it is.
    glued_to: Option<u32>,
}

/// The unit that each length of a shape shows in and is read in (`docs/commands/shapes.md`): that of its cell.
#[derive(Clone, Copy, Debug)]
struct Units {
    x: Unit,
    y: Unit,
    width: Unit,
    height: Unit,
    begin: (Unit, Unit),
    end: (Unit, Unit),
}

/// One shape of the answer of `shape.placement`: paper inches, degrees.
#[derive(Clone, Debug)]
struct Place {
    id: u32,
    /// The shape's name, it (`Name`, else `NameU`, else `Sheet.<id>`): the pane's title.
    name: String,
    one_d: bool,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    angle: f64,
    pin_at: Option<String>,
    begin: Option<End>,
    end: Option<End>,
    length: Option<f64>,
    /// How wide a wide arrow is, or how far apart the lines of a pair are.
    across: Option<f64>,
    /// Whether it has a height or a width of its own that a value typed can change, even one that is held.
    takes_height: bool,
    units: Units,
}

/// What a shape can do, as the scene says: all the window needs of it besides what `shape.placement` answers. A few flags, so that nothing of the scene's
/// outlines is copied.
#[derive(Clone, Copy, Debug)]
struct Caps {
    /// It can be moved by itself (a connector glued at both ends cannot).
    moves: bool,
    /// It can be turned: a 2-D shape or a group, a member of turned and flipped groups too, or a line.
    turns: bool,
}

/// What the window shows of the selection, read once for a frame.
struct Selected {
    page: u32,
    ids: Vec<u32>,
    /// The primary shape: the one with the thicker frame.
    primary: u32,
    /// What each shape can do, and what `shape.placement` says of it: the two lists are in the order of `ids`.
    caps: Vec<Caps>,
    read: Arc<Placements>,
    settings: PageSettings,
}

/// What the selection comes to for the window.
enum Pick {
    /// Nothing selected.
    Nothing,
    /// A guide point, with its page.
    Point(u32, u32),
    /// A line guide, with its page.
    Guide(u32, u32),
    /// Several guides selected: how many.
    Guides(usize),
    /// Shapes and guides selected together: how many of each.
    Mixed(usize, usize),
    /// More shapes than one command takes.
    TooMany(usize),
    Some(Box<Selected>),
}

impl Selected {
    /// Whether every shape selected has two ends: the window then shows the boxes of the ends, for one of them or for several.
    fn lines(&self) -> bool {
        !self.read.shapes.is_empty() && self.read.shapes.iter().all(|place| place.one_d)
    }

    /// The place of the primary shape, the one with the thicker frame.
    fn primary(&self) -> Option<&Place> {
        self.read.shapes.iter().find(|place| place.id == self.primary)
    }

    /// The units of the boxes: those of the primary shape.
    fn units(&self) -> Units {
        let page = self.settings.ruler_unit;
        let of_the_page = Units { x: page, y: page, width: page, height: page, begin: (page, page), end: (page, page) };
        self.primary().map_or(of_the_page, |place| place.units)
    }
}

impl DiacraftApp {
    /// The shapes `wanted` of `page`: what each can do, what `shape.placement` says of them, and the page's settings. `None` when the engine does not answer
    /// for them (a shape that has gone).
    fn selected_for(&mut self, page: u32, wanted: &[u32]) -> Option<Selected> {
        self.ensure_scene(page);
        let (caps, thicker): (Vec<(u32, Caps)>, Option<u32>) = {
            let scene = self.ui.edit.scene()?;
            let thicker = self.selected_items(scene).first().map(|item| item.id).filter(|id| wanted.contains(id));
            let caps: Vec<(u32, Caps)> = wanted
                .iter()
                .filter_map(|id| {
                    let item = scene.get(*id)?;
                    Some((*id, Caps { moves: item.moves_by_itself(), turns: item.resizable() || item.kind == Kind::Connector }))
                })
                .collect();
            (caps, thicker)
        };
        work::count(|w| w.caps_built += caps.len());
        // A value that was typed for shapes that are selected no more is still theirs: the first of them stands for the primary one.
        let primary = thicker.or_else(|| caps.first().map(|(id, _)| *id))?;
        let ids: Vec<u32> = caps.iter().map(|(id, _)| *id).collect();
        let read = self.placements(page, &ids)?;
        if read.shapes.len() != ids.len() {
            return None;
        }
        let settings = self.page_settings_now(page)?;
        Some(Selected { page, ids, primary, caps: caps.into_iter().map(|(_, c)| c).collect(), read, settings })
    }

    /// What is selected on the page on view, for the window to show: **nothing when the selection is of another page** (`selection_on_view`; a field drawn for
    /// the page on view's shape of the same `ID` would show its values and take a value typed for it).
    fn size_position_selection(&mut self) -> Pick {
        if let Some((shapes, guides)) = self.selected_mixed_here() {
            return Pick::Mixed(shapes, guides);
        }
        let Some((page, wanted)) = self.selection_here() else {
            if let Some(count) = self.selected_guides_here() {
                return Pick::Guides(count);
            }
            if let Some((page, id)) = self.selected_point_here() {
                return Pick::Point(page, id);
            }
            return self.selected_line_here().map_or(Pick::Nothing, |(page, id)| Pick::Guide(page, id));
        };
        let count = wanted.len();
        if count > MAX_SHAPES {
            return Pick::TooMany(count);
        }
        match self.selected_for(page, &wanted) {
            Some(sel) => Pick::Some(Box::new(sel)),
            None => Pick::Nothing,
        }
    }

    /// `shape.placement` for `ids`, asked again only when the drawing, the page or the shapes are not those of the last answer.
    fn placements(&mut self, page: u32, ids: &[u32]) -> Option<Arc<Placements>> {
        let key = (self.ui.generation, self.session.revision(), page, ids.to_vec());
        if self.ui.panes.size.key.as_ref() != Some(&key) {
            work::count(|w| w.placement_queries += 1);
            let answer = self.session.execute("shape.placement", &json!({"ids": ids, "page": page})).ok();
            self.ui.panes.size.read = answer.as_ref().and_then(Placements::read).map(Arc::new);
            self.ui.panes.size.key = Some(key);
        }
        self.ui.panes.size.read.clone()
    }

    /// The title: "Size & Position" and, with one shape selected, its name as `shape.placement` gives it.
    pub(super) fn size_position_title(&mut self) -> String {
        if self.selected_mixed_here().is_some() {
            return tc!("ribbon", "Size & Position").to_owned();
        }
        let here = match self.selection_here() {
            Some(shapes) => Some(shapes),
            None => self.selected_point_here().or_else(|| self.selected_line_here()).map(|(page, id)| (page, vec![id])),
        };
        let name = match here.as_ref().map(|(page, ids)| (*page, ids.as_slice())) {
            Some((page, [only])) => {
                self.placements(page, &[*only]).and_then(|read| read.shapes.first().map(|p| p.name.clone())).filter(|n| !n.is_empty())
            }
            _ => None,
        };
        match name {
            // i18n: The title of the pane when one shape is selected. {name} is the shape's name.
            Some(name) => tl!("Size & Position - {name}").replace("{name}", &diacraft_engine::shown(&name, 40)),
            None => tc!("ribbon", "Size & Position").to_owned(),
        }
    }

    pub(super) fn size_position_body(&mut self, ui: &mut Ui, t: &Tokens) {
        let words = |ui: &mut Ui, text: &str| {
            ui.add(egui::Label::new(egui::RichText::new(text).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
            ui.add_space(6.0);
        };
        match self.size_position_selection() {
            Pick::Nothing => {
                words(ui, tl!("Select a shape to see its size and position."));
                self.quiet_fields(ui, t, tl!("Nothing is selected"));
            }
            Pick::Point(page, id) => self.point_guide_fields(ui, t, page, id),
            Pick::Guide(page, id) => self.line_guide_fields(ui, t, page, id),
            Pick::Mixed(shapes, guides) => {
                // i18n: {what} is a whole clause without a full stop, as "1 shape and 2 guides are selected".
                let both = tl!("{what}. Select them one kind at a time to see a size and a position.");
                words(ui, &both.replace("{what}", &crate::edit::mixed_words(shapes, guides)));
                self.quiet_fields(ui, t, tl!("Shapes and guides are selected together"));
            }
            Pick::Guides(count) => {
                let several = tn!(
                    count as u64,
                    "{n} guide is selected. A guide is moved by dragging it on the drawing.",
                    "{n} guides are selected. A guide is moved by dragging it on the drawing."
                );
                words(ui, &several);
                self.quiet_fields(ui, t, tl!("A guide is moved by dragging it on the drawing"));
            }
            Pick::TooMany(count) => {
                let why = tn!(
                    count as u64,
                    "{n} shape is selected: a command takes at most {most}, so the fields are not used. Select fewer shapes.",
                    "{n} shapes are selected: a command takes at most {most}, so the fields are not used. Select fewer shapes."
                )
                .replace("{most}", &MAX_SHAPES.to_string());
                words(ui, &why);
                self.quiet_fields(ui, t, &why);
            }
            Pick::Some(sel) => {
                if sel.lines() {
                    self.line_fields(ui, t, &sel)
                } else {
                    self.box_fields(ui, t, &sel)
                }
            }
        }
    }

    /// The fields drawn with nothing to show: blank and quiet.
    fn quiet_fields(&mut self, ui: &mut Ui, t: &Tokens, why: &str) {
        let (width, height) = (tc!("ribbon", "Width"), tc!("ribbon", "Height"));
        for (label, name) in
            [("X", "pane.size.x"), ("Y", "pane.size.y"), (width, "pane.size.width"), (height, "pane.size.height"), (tl!("Angle"), "pane.size.angle")]
        {
            self.pane_field(ui, t, Field { label, name, shown: None, enabled: false, why_not: Some(why), target: None });
        }
    }

    fn can(&self, command: &str) -> bool {
        self.command_enabled(command).is_ok()
    }

    /// X, Y, Width, Height, Angle and Pin Pos of a 2-D shape, or of several.
    fn box_fields(&mut self, ui: &mut Ui, t: &Tokens, sel: &Selected) {
        let s = &sel.settings;
        let units = sel.units();
        let Some(place) = sel.primary() else { return };
        let places = &sel.read.shapes;
        let len = |paper: f64, unit: Unit| length_text(paper / s.drawing_scale, unit);
        let rel = |paper: f64, origin: f64, unit: Unit| length_text((paper - origin) / s.drawing_scale, unit);
        let moves = sel.caps.iter().any(|c| c.moves) && self.can("shape.place");
        // The engine refuses the whole of a size that names a line; a group is sized as one shape.
        let sizes = places.iter().all(|p| !p.one_d) && self.can("shape.size");
        let turns = sel.caps.iter().any(|c| c.turns) && self.can("shape.rotate");
        let no_size = tl!("A line is sized by its ends: a size typed here is for 2-D shapes and groups");
        let target = Some(Target { page: sel.page, ids: &sel.ids });
        let no_move = tl!("These shapes cannot be moved by themselves");
        self.pane_field(
            ui,
            t,
            Field {
                label: "X",
                name: "pane.size.x",
                shown: Some(rel(place.x, s.ruler_origin.0, units.x)),
                enabled: moves,
                why_not: Some(no_move),
                target,
            },
        );
        self.pane_field(
            ui,
            t,
            Field {
                label: "Y",
                name: "pane.size.y",
                shown: Some(rel(place.y, s.ruler_origin.1, units.y)),
                enabled: moves,
                why_not: Some(no_move),
                target,
            },
        );
        let (width, height) = (tc!("ribbon", "Width"), tc!("ribbon", "Height"));
        self.pane_field(
            ui,
            t,
            Field {
                label: width,
                name: "pane.size.width",
                shown: Some(len(place.width, units.width)),
                enabled: sizes,
                why_not: Some(no_size),
                target,
            },
        );
        self.pane_field(
            ui,
            t,
            Field {
                label: height,
                name: "pane.size.height",
                shown: Some(len(place.height, units.height)),
                enabled: sizes,
                why_not: Some(no_size),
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
                why_not: Some(tl!("These shapes cannot be turned")),
                target,
            },
        );
        ui.add_space(8.0);
        self.pin_grid(ui, t, sel);
    }

    /// Sends a value typed in a field of this pane to the shapes it showed (`fields.rs`).
    pub(super) fn send_size_typed(&mut self, typed: Typed) {
        if self.send_guide_typed(&typed) {
            return;
        }
        let Typed { name, text, page, ids } = typed;
        let Some(sel) = self.selected_for(page, &ids) else {
            self.field_refused(&name, tl!("The shapes are not there any more: nothing was sent.").to_owned(), page, &ids);
            return;
        };
        let result = match name.as_str() {
            "pane.size.x" => self.commit_position(&sel, false, &text),
            "pane.size.y" => self.commit_position(&sel, true, &text),
            "pane.size.width" => self.commit_size(&sel, false, &text),
            "pane.size.height" => self.commit_size(&sel, true, &text),
            "pane.size.angle" => self.commit_angle(&sel, &text),
            "pane.size.length" => self.commit_length(&sel, &text),
            _ => self.commit_end(&sel, &name, &text),
        };
        self.finish_commit(&sel, &name, result);
    }

    /// What follows a typed value: a refusal is told under its field, a success keeps the outlines painted until the picture shows the change. A success that
    /// left some shapes as they were (`Ok(Some(words))`: `shape.place` says how many it could not place) tells its words the way a refusal is told.
    fn finish_commit(&mut self, sel: &Selected, name: &str, result: Result<Option<String>, String>) {
        match result {
            Ok(note) => {
                self.keep_preview(sel.page, &sel.ids);
                match note {
                    Some(words) => self.field_refused(name, words, sel.page, &sel.ids),
                    None => self.field_accepted(),
                }
            }
            Err(words) => self.field_refused(name, words, sel.page, &sel.ids),
        }
    }

    /// The words for a typed number that is past what the engine takes.
    fn too_big(sel: &Selected) -> String {
        // i18n: {size} is a length with its unit, as "1000 in".
        let words = tl!("That is too large: a place or a size is at most {size} on this page.");
        words.replace("{size}", &length_text(MAX_COORD, sel.settings.ruler_unit))
    }

    /// X or Y: `shape.place` puts the pin of every shape selected at the place typed, shapes at different places and any number of them, in the one command
    /// and the one undo step. A shape with nothing to move (a connector glued at both ends) is skipped by the engine, and
    /// one it could not place (its pin through its groups is not a number, or a write would go past the page's reach) is counted in the answer: the words say how many.
    fn commit_position(&mut self, sel: &Selected, y: bool, text: &str) -> Result<Option<String>, String> {
        let s = &sel.settings;
        let units = sel.units();
        let (value, unit) = read_length(text, if y { units.y } else { units.x })?;
        let origin = if y { s.ruler_origin.1 } else { s.ruler_origin.0 };
        let target = value * s.drawing_scale + origin;
        if (target / s.drawing_scale).abs() > MAX_COORD {
            return Err(Self::too_big(sel));
        }
        let mut params = json!({"ids": sel.ids, "page": sel.page});
        if let Some(object) = params.as_object_mut() {
            object.insert(if y { "y" } else { "x" }.to_owned(), inch(target));
            object.extend(unit_param(unit));
        }
        let answer = self.execute("shape.place", &params).map_err(|e| refusal_words(&e))?;
        let unplaced = answer.get("unplaced").and_then(Value::as_u64).unwrap_or(0);
        let past = (unplaced > 0).then(|| {
            tn!(
                unplaced,
                "{n} shape could not be placed: its place is past what the page holds, so it was left where it is.",
                "{n} shapes could not be placed: their places are past what the page holds, so they were left where they are."
            )
        });
        // A shape its move locks held: the engine's words, told under the field as a refusal is.
        let locked = answer.get("says").and_then(Value::as_str).map(|says| reason(says).into_owned());
        Ok(match (locked, past) {
            (Some(locked), Some(past)) => Some(format!("{locked}. {past}")),
            (locked, past) => locked.or(past),
        })
    }

    /// Width or Height: `shape.size` for every shape selected, each keeping its pin. Shapes with two ends take a height about
    /// their own ends, and the words of one that took none are told under the field.
    fn commit_size(&mut self, sel: &Selected, height: bool, text: &str) -> Result<Option<String>, String> {
        let s = &sel.settings;
        let units = sel.units();
        let (value, unit) = read_length(text, if height { units.height } else { units.width })?;
        if value > MAX_COORD {
            return Err(Self::too_big(sel));
        }
        let paper = value * s.drawing_scale;
        if paper <= 0.0 {
            return Err("A size must be more than nothing.".to_owned());
        }
        let key = if height { "height" } else { "width" };
        let mut params = json!({"ids": sel.ids, "page": sel.page});
        if let Some(object) = params.as_object_mut() {
            object.insert(key.to_owned(), inch(paper));
            object.extend(unit_param(unit));
        }
        let answer = self.execute("shape.size", &params).map_err(|e| refusal_words(&e))?;
        Ok(sel.lines().then(|| said(&answer)).flatten())
    }

    /// Angle: the shapes that can be turned are turned to it by `shape.rotate {angle}`, a line too (ROTATE-1D-1), each about its own ends.
    /// The step takes the name of the kind of the shapes turned, one or several.
    fn commit_angle(&mut self, sel: &Selected, text: &str) -> Result<Option<String>, String> {
        let degrees = parse_angle(text)?;
        let ids: Vec<u32> = sel.ids.iter().zip(&sel.caps).filter(|(_, c)| c.turns).map(|(id, _)| *id).collect();
        if ids.is_empty() {
            return Err("These shapes cannot be turned.".to_owned());
        }
        // The step is named for the kind of the shapes turned, one line or several: the engine's own name is for a turn by the handle or a key.
        let turned: std::collections::HashSet<u32> = ids.iter().copied().collect();
        let label = undo_label::size_position(sel.read.shapes.iter().filter(|place| turned.contains(&place.id)).map(|place| place.one_d));
        let params = json!({"ids": ids, "angle": crate::edit::geom::normal_degrees(degrees), "page": sel.page, "label": label});
        let answer = self.typed_in_the_pane(|app| app.execute("shape.rotate", &params));
        answer.map(|_| None).map_err(|e| refusal_words(&e))
    }
}

/// The parameter that gives the cell of a length the unit it was typed in. None for a number with no unit, whose cell keeps its own, and for a time.
fn unit_param(typed: Option<Unit>) -> Option<(String, Value)> {
    typed.filter(|unit| unit.measure() == Measure::Length).map(|unit| ("unit".to_owned(), json!(unit.code())))
}

/// The words a command's answer says of the shapes it passed over, in the window's language.
fn said(answer: &Value) -> Option<String> {
    answer.get("says").and_then(Value::as_str).map(|says| reason(says).into_owned())
}

/// Which of the nine places a shape's pin is at, as the answer's `pin_at` says: the index into `PIN_PLACES`. `None` for a point of its own and for a line.
fn pin_place(place: &Place) -> Option<usize> {
    let at = place.pin_at.as_deref()?;
    PIN_PLACES.iter().position(|(word, _, _)| *word == at)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/panes/size_position/tests.rs"]
mod tests;
