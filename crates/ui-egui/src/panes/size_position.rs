//! The Size & Position window (its title holds the shape's name).
//!
//! It shows the engine's `shape.placement` for the selection, read once for each revision and selection, in the page's unit at the
//! drawing's scale from the ruler's zero; a field takes units and arithmetic (`measure.rs`), and shows nothing where several shapes differ.
//! A typed value is one command and one undo step (Auto Size's `fit_page` runs inside it, as for a drag) for the shapes the field
//! showed when it took the focus (`fields.rs`); each `commit_` function names its command. Up to [`MAX_SHAPES`] are sent, and with more the
//! fields are quiet; a place or a size past `draw::MAX_COORD` is refused in words. A field the command would refuse is quiet, with the reason:
//! Width and Height with a line selected (a group is sized as one shape), Pin Pos with a line, an end glued to a shape, and the
//! length of a line glued at both ends. A selected guide point and a selected guide show their fields (`guide_fields.rs`).

mod agree;
mod guide_fields;
mod pin_grid;
mod placements;

pub(crate) use placements::PlacementCache;

pub(super) use placements::Placements;

use std::sync::Arc;

use agree::Agree;

use diacraft_engine::draw::MAX_COORD;
use diacraft_i18n::{reason, tc, tl, tn};
use egui::Ui;
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::canvas::page_drawing::PageSettings;
use crate::commands::refusal::refusal_words;
use crate::edit::inch;
use crate::edit::scene::Kind;
use crate::panes::fields::{Field, Target, Typed};
use crate::panes::measure::{angle_text, length_text, parse_angle, parse_length};
use crate::window::theme::{self, Tokens, size};
use crate::work;

/// How many shapes one engine command takes (`cmd/params.rs`, `MAX_IDS`): a selection of more is not sent in part, its fields are quiet.
pub(crate) const MAX_SHAPES: usize = diacraft_engine::draw::MAX_SHAPES_NAMED;

/// Two lengths this near, in paper inches, are the same: what separates "the shapes agree" from "they differ".
const SAME: f64 = 1.0e-6;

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
}

/// What a shape can do, as the scene says: all the window needs of it besides what `shape.placement` answers. A few flags, so that nothing of the scene's
/// outlines is copied.
#[derive(Clone, Copy, Debug)]
struct Caps {
    /// It can be moved by itself (a connector glued at both ends cannot).
    moves: bool,
    /// It can be turned: a 2-D shape or a group that is not in a turned or flipped group, or a line.
    turns: bool,
}

/// What the window shows of the selection, read once for a frame.
struct Selected {
    page: u32,
    ids: Vec<u32>,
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

impl DiacraftApp {
    /// The shapes `wanted` of `page`: what each can do, what `shape.placement` says of them, and the page's settings. `None` when the engine does not answer
    /// for them (a shape that has gone).
    fn selected_for(&mut self, page: u32, wanted: &[u32]) -> Option<Selected> {
        self.ensure_scene(page);
        let caps: Vec<(u32, Caps)> = {
            let scene = self.ui.edit.scene()?;
            wanted
                .iter()
                .filter_map(|id| {
                    let item = scene.get(*id)?;
                    Some((*id, Caps { moves: item.moves_by_itself(), turns: item.resizable() || item.kind == Kind::Connector }))
                })
                .collect()
        };
        work::count(|w| w.caps_built += caps.len());
        if caps.is_empty() {
            return None;
        }
        let ids: Vec<u32> = caps.iter().map(|(id, _)| *id).collect();
        let read = self.placements(page, &ids)?;
        if read.shapes.len() != ids.len() {
            return None;
        }
        let settings = self.page_settings_now(page)?;
        Some(Selected { page, ids, caps: caps.into_iter().map(|(_, c)| c).collect(), read, settings })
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
                let one_d = matches!(sel.read.shapes.as_slice(), [only] if only.one_d);
                if one_d { self.line_fields(ui, t, &sel) } else { self.box_fields(ui, t, &sel) }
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
        let unit = s.ruler_unit;
        let places = &sel.read.shapes;
        let len = |paper: f64| length_text(paper / s.drawing_scale, unit);
        let rel = |paper: f64, origin: f64| length_text((paper - origin) / s.drawing_scale, unit);
        let xs = agree(places.iter().map(|p| p.x));
        let ys = agree(places.iter().map(|p| p.y));
        let ws = agree(places.iter().map(|p| p.width));
        let hs = agree(places.iter().map(|p| p.height));
        let angles = agree(places.iter().map(|p| p.angle));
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
            Field { label: "X", name: "pane.size.x", shown: xs.shown(|v| rel(*v, s.ruler_origin.0)), enabled: moves, why_not: Some(no_move), target },
        );
        self.pane_field(
            ui,
            t,
            Field { label: "Y", name: "pane.size.y", shown: ys.shown(|v| rel(*v, s.ruler_origin.1)), enabled: moves, why_not: Some(no_move), target },
        );
        let (width, height) = (tc!("ribbon", "Width"), tc!("ribbon", "Height"));
        self.pane_field(
            ui,
            t,
            Field { label: width, name: "pane.size.width", shown: ws.shown(|v| len(*v)), enabled: sizes, why_not: Some(no_size), target },
        );
        self.pane_field(
            ui,
            t,
            Field { label: height, name: "pane.size.height", shown: hs.shown(|v| len(*v)), enabled: sizes, why_not: Some(no_size), target },
        );
        self.pane_field(
            ui,
            t,
            Field {
                label: tl!("Angle"),
                name: "pane.size.angle",
                shown: angles.shown(|v| angle_text(*v)),
                enabled: turns,
                why_not: Some(tl!("These shapes cannot be turned")),
                target,
            },
        );
        ui.add_space(8.0);
        self.pin_grid(ui, t, sel);
    }

    /// Begin X, Begin Y, End X, End Y, Length and Angle of a line or a connector, and Width of one that is drawn as a wide arrow or a pair of lines.
    fn line_fields(&mut self, ui: &mut Ui, t: &Tokens, sel: &Selected) {
        let Some(place) = sel.read.shapes.first() else { return };
        let s = &sel.settings;
        let unit = s.ruler_unit;
        let rel = |paper: f64, origin: f64| length_text((paper - origin) / s.drawing_scale, unit);
        let set_end = self.can("shape.set_end");
        let glued = |e: &Option<End>| e.as_ref().is_some_and(|e| e.glued_to.is_some());
        let both_glued = glued(&place.begin) && glued(&place.end);
        let set_length = self.can("shape.set_length") && !both_glued;
        let turns = self.can("shape.rotate") && !both_glued;
        let target = Some(Target { page: sel.page, ids: &sel.ids });
        // i18n: {id} is the number of the shape that the begin of the line is glued to.
        let at_begin = tl!("The begin is glued to shape {id} and follows it: move that shape, or take the glue off first");
        // i18n: {id} is the number of the shape that the end of the line is glued to.
        let at_end = tl!("The end is glued to shape {id} and follows it: move that shape, or take the glue off first");
        let rows: [(&str, &str, Option<String>, bool, String); 4] = [
            (
                tl!("Begin X"),
                "pane.size.begin_x",
                place.begin.as_ref().map(|e| rel(e.x, s.ruler_origin.0)),
                set_end && !glued(&place.begin),
                glued_words(&place.begin, at_begin),
            ),
            (
                tl!("Begin Y"),
                "pane.size.begin_y",
                place.begin.as_ref().map(|e| rel(e.y, s.ruler_origin.1)),
                set_end && !glued(&place.begin),
                glued_words(&place.begin, at_begin),
            ),
            (
                tl!("End X"),
                "pane.size.end_x",
                place.end.as_ref().map(|e| rel(e.x, s.ruler_origin.0)),
                set_end && !glued(&place.end),
                glued_words(&place.end, at_end),
            ),
            (
                tl!("End Y"),
                "pane.size.end_y",
                place.end.as_ref().map(|e| rel(e.y, s.ruler_origin.1)),
                set_end && !glued(&place.end),
                glued_words(&place.end, at_end),
            ),
        ];
        for (label, name, shown, enabled, why) in rows {
            self.pane_field(ui, t, Field { label, name, shown, enabled, why_not: Some(&why), target });
        }
        self.pane_field(
            ui,
            t,
            Field {
                label: tl!("Length"),
                name: "pane.size.length",
                shown: place.length.map(|l| length_text(l / s.drawing_scale, unit)),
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
        if let Some(across) = place.across {
            let shown = Some(length_text(across / s.drawing_scale, unit));
            let enabled = self.can("shape.size");
            self.pane_field(ui, t, Field { label: tc!("ribbon", "Width"), name: "pane.size.across", shown, enabled, why_not: None, target });
        }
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
            "pane.size.width" => self.commit_size(&sel, false, &text).map(|()| None),
            // The width of an arrow lies across it, as the height of a shape does.
            "pane.size.height" | "pane.size.across" => self.commit_size(&sel, true, &text).map(|()| None),
            "pane.size.angle" => self.commit_angle(&sel, &text).map(|()| None),
            "pane.size.length" => self.commit_length(&sel, &text).map(|()| None),
            _ => self.commit_end(&sel, &name, &text).map(|()| None),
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

    /// X or Y: `shape.place` puts the pin of every shape selected at the place typed, shapes at different places and any number of them (up to
    /// `MAX_SHAPES_NAMED`) in the one command and the one undo step. A shape with nothing to move (a connector glued at both ends) is skipped by the engine, and
    /// one it could not place (its pin through its groups is not a number, or a write would go past the page's reach) is counted in the answer: the words say how many.
    fn commit_position(&mut self, sel: &Selected, y: bool, text: &str) -> Result<Option<String>, String> {
        let s = &sel.settings;
        let value = parse_length(text, s.ruler_unit)?;
        let origin = if y { s.ruler_origin.1 } else { s.ruler_origin.0 };
        let target = value * s.drawing_scale + origin;
        if (target / s.drawing_scale).abs() > MAX_COORD {
            return Err(Self::too_big(sel));
        }
        let mut params = json!({"ids": sel.ids, "page": sel.page});
        if let Some(object) = params.as_object_mut() {
            object.insert(if y { "y" } else { "x" }.to_owned(), inch(target));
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

    /// Width or Height: `shape.size` for every shape selected, each keeping its pin.
    fn commit_size(&mut self, sel: &Selected, height: bool, text: &str) -> Result<(), String> {
        let s = &sel.settings;
        let value = parse_length(text, s.ruler_unit)?;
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
        }
        self.execute("shape.size", &params).map(|_| ()).map_err(|e| refusal_words(&e))
    }

    /// Angle: the shapes that can be turned are turned to it by `shape.rotate {angle}`, a line too (ROTATE-1D-1).
    fn commit_angle(&mut self, sel: &Selected, text: &str) -> Result<(), String> {
        let degrees = parse_angle(text)?;
        let ids: Vec<u32> = sel.ids.iter().zip(&sel.caps).filter(|(_, c)| c.turns).map(|(id, _)| *id).collect();
        if ids.is_empty() {
            return Err("These shapes cannot be turned.".to_owned());
        }
        let params = json!({"ids": ids, "angle": crate::edit::geom::normal_degrees(degrees), "page": sel.page});
        self.execute("shape.rotate", &params).map(|_| ()).map_err(|e| refusal_words(&e))
    }

    /// An end of a line, by `shape.set_end`: the coordinate typed, the other one kept.
    fn commit_end(&mut self, sel: &Selected, name: &str, text: &str) -> Result<(), String> {
        let s = &sel.settings;
        let Some(place) = sel.read.shapes.first() else { return Ok(()) };
        let value = parse_length(text, s.ruler_unit)?;
        let (end, is_y) = match name {
            "pane.size.begin_x" => ("begin", false),
            "pane.size.begin_y" => ("begin", true),
            "pane.size.end_x" => ("end", false),
            _ => ("end", true),
        };
        let origin = if is_y { s.ruler_origin.1 } else { s.ruler_origin.0 };
        let paper = value * s.drawing_scale + origin;
        if (paper / s.drawing_scale).abs() > MAX_COORD {
            return Err(Self::too_big(sel));
        }
        let key = if is_y { "y" } else { "x" };
        let mut params = json!({"id": place.id, "end": end, "page": sel.page});
        if let Some(object) = params.as_object_mut() {
            object.insert(key.to_owned(), inch(paper));
        }
        self.execute("shape.set_end", &params).map(|_| ()).map_err(|e| refusal_words(&e))
    }

    /// The length of a line, by `shape.set_length`.
    fn commit_length(&mut self, sel: &Selected, text: &str) -> Result<(), String> {
        let s = &sel.settings;
        let Some(place) = sel.read.shapes.first() else { return Ok(()) };
        let value = parse_length(text, s.ruler_unit)?;
        if value > MAX_COORD {
            return Err(Self::too_big(sel));
        }
        let paper = value * s.drawing_scale;
        if paper <= 0.0 {
            return Err("A length must be more than nothing.".to_owned());
        }
        let params = json!({"id": place.id, "length": inch(paper), "page": sel.page});
        self.execute("shape.set_length", &params).map(|_| ()).map_err(|e| refusal_words(&e))
    }
}

/// Why an end of a line cannot be set: the shape it is glued to, told as `held` says, or nothing to say which.
fn glued_words(end: &Option<End>, held: &str) -> String {
    match end.as_ref().and_then(|e| e.glued_to) {
        Some(id) => held.replace("{id}", &id.to_string()),
        None => tl!("This line's end cannot be set now").to_owned(),
    }
}

fn agree(values: impl Iterator<Item = f64>) -> Agree<f64> {
    let mut all = values;
    let Some(first) = all.next() else { return Agree::Mixed };
    if all.all(|v| (v - first).abs() <= SAME) { Agree::One(first) } else { Agree::Mixed }
}

/// Which of the nine places a shape's pin is at, as the answer's `pin_at` says: the index into `PIN_PLACES`. `None` for a point of its own and for a line.
fn pin_place(place: &Place) -> Option<usize> {
    let at = place.pin_at.as_deref()?;
    PIN_PLACES.iter().position(|(word, _, _)| *word == at)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/panes/size_position/tests.rs"]
mod tests;
