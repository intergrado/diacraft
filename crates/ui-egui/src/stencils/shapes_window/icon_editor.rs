//! Edit Icon: the small editor of a master's icon, a dialog over the window that `window.iconEditor {stencil?, master}` opens.
//!
//! It holds the picture of 32 by 32 points (`icon_editor/picture.rs`), shows it as squares to draw on (`icon_editor/canvas.rs`) and at its true size, and has a Pencil, a Bucket, a color for
//! each mouse button (`icon_editor/colour_button.rs`), From Shape, its own Undo and Redo, OK and Cancel. OK sends one `master.icon`, and nothing when the picture is as it was. The drawing
//! changes through no other command. A master that goes away closes the dialog and the status bar says so.

mod canvas;
mod colour_button;
mod line_step;
mod picture;
mod side;

pub(crate) use side::Side;

use diacraft_engine::formatting::Rgb;
use diacraft_engine::{EngineError, Result};
use diacraft_i18n::tl;
use egui::{Context, CornerRadius, Id, Key, Modifiers, Rect, RichText, Stroke, StrokeKind, Ui, pos2, vec2};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::window::theme::{self, Tokens, size};
use picture::{Colour, Picture, SIDE, written};

const COMMAND: &str = "window.iconEditor";

/// The most and the least points of a square.
const CELL_MOST: f32 = 16.0;
const CELL_LEAST: f32 = 8.0;
/// The room the dialog keeps beside and below the squares: the column of tools, the heading, the buttons and the margins.
const BESIDE: f32 = 216.0;
const BELOW: f32 = 132.0;
/// The side of the icon at its true size, and the room round it on the tile's ground.
const TRUE_SIDE: f32 = SIDE as f32;
const PAD: f32 = 8.0;

/// The editor while it is open.
pub(crate) struct IconEditor {
    /// The stencil and the master, as `master.icon` takes them.
    stencil: String,
    master: u64,
    picture: Picture,
    /// The points at the start: OK sends nothing while the picture has them.
    original: Vec<Colour>,
    /// What the engine held of the icon when it last looked, and whether it has changed since the start, which makes OK send the picture whatever it holds.
    stored: Value,
    overtaken: bool,
    tool: Tool,
    left: Colour,
    right: Colour,
    /// The point the keys are on.
    mark: (i32, i32),
    stroke: Option<Drag>,
    /// The window's generation of the drawing when it opened: another drawing closes it.
    generation: u64,
    /// The revision of the session and the count of changes of its stencils when the master was last looked for.
    seen: (u64, u64),
    /// Why From Shape or OK did nothing.
    said: Option<String>,
    focused_once: bool,
}

/// What a press on the picture does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tool {
    Pencil,
    Bucket,
}

/// A button that is down on the picture.
#[derive(Clone, Copy, Debug)]
struct Drag {
    button: egui::PointerButton,
    side: Side,
    /// The point the pointer was last at, which may lie outside the picture.
    last: (i32, i32),
}

/// What the buttons and the keys of a frame asked for.
#[derive(Default)]
struct Press {
    ok: bool,
    cancel: bool,
    from_shape: bool,
    undo: bool,
    redo: bool,
    /// More Colors... of a color button.
    more: Option<Side>,
}

impl IconEditor {
    fn colour(&self, side: Side) -> Colour {
        if side == Side::Left { self.left } else { self.right }
    }

    fn set_colour(&mut self, side: Side, colour: Colour) {
        match side {
            Side::Left => self.left = colour,
            Side::Right => self.right = colour,
        }
    }

    /// The parameters that name the master.
    fn names(&self) -> Map<String, Value> {
        Map::from_iter([("stencil".to_owned(), json!(self.stencil)), ("master".to_owned(), json!(self.master))])
    }

    fn params(&self, key: &str, value: Value) -> Value {
        let mut map = self.names();
        map.insert(key.to_owned(), value);
        Value::Object(map)
    }
}

impl DiacraftApp {
    /// The editor's state for the window state: `null` when it is closed.
    pub(crate) fn icon_editor_state(&self) -> Value {
        let Some(e) = &self.ui.icon_editor else { return Value::Null };
        json!({
            "stencil": e.stencil,
            "master": e.master,
            "tool": if e.tool == Tool::Pencil { "pencil" } else { "bucket" },
            "left": e.left.map(written),
            "right": e.right.map(written),
            "mark": [e.mark.0, e.mark.1],
            "pixels": e.picture.rows(),
            "can_undo": e.picture.can_undo(),
            "can_redo": e.picture.can_redo(),
            "said": e.said,
        })
    }

    /// The color of one button, for the Colors dialog: `None` while the editor is closed, `Some(None)` for Transparent.
    pub(crate) fn icon_editor_colour(&self, side: Side) -> Option<Colour> {
        self.ui.icon_editor.as_ref().map(|e| e.colour(side))
    }

    /// The color the Colors dialog gives a button.
    pub(crate) fn set_icon_editor_colour(&mut self, side: Side, rgb: Rgb) {
        if let Some(e) = self.ui.icon_editor.as_mut() {
            e.set_colour(side, Some([rgb.0, rgb.1, rgb.2, u8::MAX]));
        }
    }

    /// Opens the editor on the master that `stencil` and `master` name as the engine takes them; one that is open stays as it is. Refused in the engine's words for a master of a stencil
    /// that is not open for editing, one that is not there and one whose own window is in front.
    pub(crate) fn open_icon_editor(&mut self, stencil: Option<&Value>, master: Option<&Value>) -> Result<()> {
        if self.ui.icon_editor.is_some() {
            return Ok(());
        }
        let given = [("stencil", stencil), ("master", master)];
        let params = Value::Object(given.into_iter().filter_map(|(key, value)| Some((key.to_owned(), value?.clone()))).collect());
        let answer = self.session.execute("master.icon_pixels", &params)?;
        let (stencil, master) = match (answer["stencil"].as_str(), answer["master"].as_u64()) {
            (Some(stencil), Some(master)) => (stencil.to_owned(), master),
            _ => return Err(failed("the engine named no master")),
        };
        if let Some(words) = u32::try_from(master).ok().and_then(|id| self.session.master_window_in_front(&stencil, id)) {
            return Err(failed(words));
        }
        let mut editor = IconEditor {
            stencil,
            master,
            picture: Picture::clear(),
            original: Vec::new(),
            stored: answer["pixels"].clone(),
            overtaken: false,
            tool: Tool::Pencil,
            left: Some([0, 0, 0, u8::MAX]),
            right: None,
            mark: (0, 0),
            stroke: None,
            generation: self.ui.generation,
            seen: (self.session.revision(), self.session.stencils().changes()),
            said: None,
            focused_once: false,
        };
        editor.picture = match Picture::from_rows(&answer["pixels"]) {
            Some(picture) => picture,
            None => self.picture_of_shapes(&editor).unwrap_or_else(Picture::clear),
        };
        editor.original = editor.picture.points().to_vec();
        self.ui.icon_editor = Some(editor);
        Ok(())
    }

    /// Closes the editor and the Colors dialog it opened.
    pub(crate) fn close_icon_editor(&mut self) {
        self.ui.icon_editor = None;
        if self.colors_dialog_is_for_icon() {
            self.close_colors_dialog();
        }
    }

    /// The picture the master's shapes give, which writes nothing; `None` where they give none.
    fn picture_of_shapes(&mut self, editor: &IconEditor) -> Option<Picture> {
        let answer = self.session.execute("master.icon_pixels", &editor.params("from", json!("shapes"))).ok()?;
        Picture::from_rows(&answer["pixels"])
    }

    /// Whether the editor still has a master to edit; another drawing, and a master that is gone, end it.
    fn follow_icon_master(&mut self, editor: &mut IconEditor) -> bool {
        if editor.generation != self.ui.generation {
            return false;
        }
        let seen = (self.session.revision(), self.session.stencils().changes());
        if seen == editor.seen {
            return true;
        }
        editor.seen = seen;
        match self.session.execute("master.icon_pixels", &Value::Object(editor.names())) {
            Ok(answer) => {
                if answer["pixels"] != editor.stored {
                    editor.stored = answer["pixels"].clone();
                    editor.overtaken = true;
                }
                true
            }
            Err(_) => {
                self.set_notice(tl!("The master is no longer in the stencil."));
                false
            }
        }
    }

    /// The dialog over the window, and its keys: Escape is Cancel, Enter is OK, Ctrl+Z and Ctrl+Y undo and redo.
    pub(crate) fn icon_editor_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut editor) = self.ui.icon_editor.take() else { return };
        if !self.follow_icon_master(&mut editor) {
            self.close_icon_editor();
            return;
        }
        let mut press = Press::default();
        let mut seen: Vec<(String, Rect, bool)> = Vec::new();
        let modal = crate::modal(ctx, Id::unique("icon_editor_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            self.icon_editor_body(ui, t, &mut editor, &mut press, &mut seen);
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !egui::Popup::is_any_open(ctx) && self.ui.colors_dialog.is_none() {
            icon_keys(ctx, &mut press, self.ui.menu_was_open);
        }
        self.icon_editor_answer(editor, &press);
    }

    /// What was pressed: the picture changes, the dialog goes, or it stays.
    fn icon_editor_answer(&mut self, mut editor: IconEditor, press: &Press) {
        if press.undo {
            editor.picture.undo();
        }
        if press.redo {
            editor.picture.redo();
        }
        if press.from_shape {
            match self.picture_of_shapes(&editor) {
                Some(shapes) => {
                    editor.picture.replace(&shapes);
                    editor.said = None;
                }
                None => editor.said = Some(tl!("The shapes of this master cannot be drawn as an icon.").to_owned()),
            }
        }
        let done = press.cancel || (press.ok && self.send_icon(&mut editor));
        if !done {
            self.ui.icon_editor = Some(editor);
            if let Some(side) = press.more
                && let Err(e) = self.execute("window.colorsDialog", &json!({ "target": format!("icon_{}", side.word()) }))
            {
                self.say_failure(&e);
            }
        }
    }

    /// OK: one `master.icon` where the picture is not as it was. → whether the dialog is done; a refusal is said in it.
    fn send_icon(&mut self, editor: &mut IconEditor) -> bool {
        editor.picture.end();
        if editor.picture.points() == editor.original.as_slice() && !editor.overtaken {
            return true;
        }
        let params = editor.params("pixels", editor.picture.rows());
        match self.execute("master.icon", &params) {
            Ok(_) => true,
            Err(e) => {
                editor.said = Some(refusal_words(&e));
                false
            }
        }
    }

    /// The heading, the squares beside the tools, what was refused and the buttons.
    fn icon_editor_body(&mut self, ui: &mut Ui, t: Tokens, editor: &mut IconEditor, press: &mut Press, seen: &mut Vec<(String, Rect, bool)>) {
        let room = crate::dialog_room(ui.ctx());
        let cell = ((room.width() - BESIDE).min(room.height() - BELOW) / TRUE_SIDE).floor().clamp(CELL_LEAST, CELL_MOST);
        crate::window::widgets::dialog_title(ui, &t, tl!("Edit Icon"));
        ui.add_space(6.0);
        crate::window::widgets::modal_place::card_scroll((room.height() - BELOW).max(cell * TRUE_SIDE)).show(ui, |ui| {
            ui.horizontal_top(|ui| {
                let picture = canvas::show(ui, editor, t, cell);
                seen.push(("icon_editor.picture".to_owned(), picture.rect, true));
                ui.add_space(12.0);
                ui.vertical(|ui| self.icon_tools(ui, t, editor, press, seen));
            });
        });
        if let Some(said) = &editor.said {
            ui.add_space(4.0);
            let line = ui.add(egui::Label::new(RichText::new(said).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
            seen.push(("icon_editor.said".to_owned(), line.rect, true));
        }
        ui.add_space(8.0);
        buttons(ui, press, seen);
    }

    /// The icon at its true size, the two tools, the two colors, From Shape, Undo and Redo.
    fn icon_tools(&mut self, ui: &mut Ui, t: Tokens, editor: &mut IconEditor, press: &mut Press, seen: &mut Vec<(String, Rect, bool)>) {
        let preview = true_size(ui, t, &editor.picture);
        seen.push(("icon_editor.preview".to_owned(), preview, true));
        ui.add_space(8.0);
        for (tool, words, name) in [(Tool::Pencil, tl!("Pencil"), "icon_editor.pencil"), (Tool::Bucket, tl!("Bucket"), "icon_editor.bucket")] {
            let button = small_button(ui, words, true, editor.tool == tool);
            seen.push((name.to_owned(), button.rect, true));
            if button.clicked() {
                editor.tool = tool;
            }
        }
        ui.add_space(8.0);
        for side in [Side::Left, Side::Right] {
            self.icon_colour_button(ui, t, editor, side, press, seen);
        }
        ui.add_space(8.0);
        let (undo, redo) = (editor.picture.can_undo(), editor.picture.can_redo());
        let rows = [
            (tl!("From Shape"), "icon_editor.from_shape", true, &mut press.from_shape),
            (tl!("Undo"), "icon_editor.undo", undo, &mut press.undo),
            (tl!("Redo"), "icon_editor.redo", redo, &mut press.redo),
        ];
        for (words, name, enabled, asked) in rows {
            let button = small_button(ui, words, enabled, false);
            seen.push((name.to_owned(), button.rect, enabled));
            *asked |= button.clicked();
        }
    }
}

/// A button of the column of tools, pressed in when `selected`.
fn small_button(ui: &mut Ui, words: &str, enabled: bool, selected: bool) -> egui::Response {
    let button = egui::Button::new(RichText::new(words).font(theme::font(size::LABEL))).selected(selected).min_size(vec2(112.0, 24.0));
    ui.add_enabled(enabled, button)
}

/// The icon as large as it is, on the ground of a tile. → where it stands.
fn true_size(ui: &mut Ui, t: Tokens, picture: &Picture) -> Rect {
    let side = TRUE_SIDE + 2.0 * PAD;
    let (rect, response) = ui.allocate_exact_size(vec2(side, side), egui::Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, tl!("Icon at its true size")));
    ui.painter().rect_filled(rect, CornerRadius::same(4), t.tile_fill);
    ui.painter().rect_stroke(rect, CornerRadius::same(4), Stroke::new(1.0, t.tile_border), StrokeKind::Inside);
    // On whole pixels, so that each point of the picture is one.
    let scale = ui.ctx().pixels_per_point();
    let origin = pos2(((rect.left() + PAD) * scale).round() / scale, ((rect.top() + PAD) * scale).round() / scale);
    let mut mesh = egui::Mesh::default();
    for (at, colour) in picture.points().iter().enumerate() {
        if let Some([red, green, blue, alpha]) = *colour {
            let (x, y) = ((at % SIDE) as f32, (at / SIDE) as f32);
            mesh.add_colored_rect(Rect::from_min_size(origin + vec2(x, y), vec2(1.0, 1.0)), theme::document_colour_alpha(red, green, blue, alpha));
        }
    }
    ui.painter().add(mesh);
    rect
}

/// Help, OK and Cancel.
fn buttons(ui: &mut Ui, press: &mut Press, seen: &mut Vec<(String, Rect, bool)>) {
    ui.horizontal(|ui| {
        crate::window::widgets::dialog_help(ui, "icon_editor", None);
        for (words, name, primary) in [(tl!("OK"), "icon_editor.ok", true), (tl!("Cancel"), "icon_editor.cancel", false)] {
            let b = ui.add(egui::Button::new(RichText::new(words).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
            seen.push((name.to_owned(), b.rect, true));
            if b.clicked() {
                if primary { press.ok = true } else { press.cancel = true }
            }
        }
    });
}

/// The dialog's keys: Escape is Cancel, Enter is OK (with the picture or nothing on the keyboard), Ctrl+Z and Ctrl+Y the editor's undo and redo.
fn icon_keys(ctx: &Context, press: &mut Press, menu_was_open: bool) {
    press.cancel |= crate::window::widgets::take_escape(ctx, menu_was_open);
    let free = !menu_was_open && ctx.memory(|m| m.focused().is_none_or(|held| held == canvas::id()));
    press.ok |= free && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
    press.undo |= ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Z));
    press.redo |= ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Y));
}

fn failed(msg: impl Into<String>) -> EngineError {
    EngineError::Failed { cmd: COMMAND.to_owned(), msg: msg.into() }
}
