//! Define Styles: the dialog's state and what its buttons send. Add or Change writes the style and keeps the dialog. With shapes selected the foot has Apply,
//! which writes the style, gives it to them and closes; with none it has OK, which writes and closes. Cancel drops what was not saved. Each is a `style.*` command, one step Define Styles.

mod rename;
mod shape;
mod view;

use diacraft_engine::draw::protect::document_protection::DocumentProtection;
use diacraft_engine::draw::sheet::styles::sample_of;
use diacraft_engine::formatting::look_of;
use diacraft_engine::undo_label;
use serde_json::{Map, Value, json};

use super::{FormatView, fonts_ready};
use crate::answer::id_of;
use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;

pub(crate) use shape::StyleShape;

/// The three things a style may include, in the order of the dialog's boxes: the key of `style.list`, then of `style.add` and `style.set`.
const INCLUDES: [(&str, &str); 3] = [("text", "includes_text"), ("line", "includes_line"), ("fill", "includes_fill")];

/// One style as `style.list` answers it.
#[derive(Clone)]
pub(crate) struct StyleRow {
    pub(crate) id: u32,
    pub(crate) name: String,
    pub(crate) based_on: Option<u32>,
    pub(crate) includes: [bool; 3],
    pub(crate) hidden: bool,
    pub(crate) built_in: bool,
}

/// The Define Styles dialog while it is open, with the Rename Style and Style Shape dialogs over it.
pub(crate) struct DefineStyles {
    pub(crate) styles: Vec<StyleRow>,
    /// The drawing and the change the styles were read for.
    read_for: (u64, u64),
    pub(crate) name: String,
    pub(crate) based_on: u32,
    pub(crate) includes: [bool; 3],
    pub(crate) hidden: bool,
    pub(crate) preserve: bool,
    pub(crate) error: Option<String>,
    pub(crate) rename: Option<rename::Rename>,
    pub(crate) shape: Option<StyleShape>,
    /// The style whose letters the Text dialog on view writes, while it is on view.
    pub(crate) text_style: Option<u32>,
}

impl DefineStyles {
    /// The style the Name box stands for, if the drawing has one of that name in any case.
    pub(crate) fn chosen(&self) -> Option<&StyleRow> {
        let name = self.name.trim().to_lowercase();
        self.styles.iter().find(|style| style.name.to_lowercase() == name)
    }

    /// Shows the style `id`: its name, parent and boxes.
    fn load(&mut self, id: u32) {
        let Some(style) = self.styles.iter().find(|style| style.id == id) else { return };
        self.name.clone_from(&style.name);
        self.based_on = style.based_on.unwrap_or(0);
        self.includes = style.includes;
        self.hidden = style.hidden;
    }
}

impl DefineStyles {
    /// The command that writes the style of the Name box: `style.add` for a new one, `style.set` for a known one that differs, none where nothing differs.
    fn pending(&self) -> Option<(&'static str, Map<String, Value>)> {
        let mut params = self.params();
        match self.chosen() {
            Some(_) if params.is_empty() => None,
            Some(style) => {
                params.insert("id".to_owned(), json!(style.id));
                Some(("style.set", params))
            }
            None if self.name.trim().is_empty() => None,
            None => {
                params.insert("name".to_owned(), json!(self.name));
                Some(("style.add", params))
            }
        }
    }

    /// Shows a new style: no name, based on style 0, with text, line and fill.
    pub(super) fn load_new(&mut self) {
        self.name.clear();
        self.based_on = 0;
        self.includes = [true; 3];
        self.hidden = false;
    }

    /// The keys of `style.add` and `style.set` for what differs: a new style takes all of them, a known one those that changed.
    fn params(&self) -> Map<String, Value> {
        let chosen = self.chosen();
        let mut p = Map::new();
        // Style 0 is based on nothing.
        if chosen.is_none_or(|s| s.id != 0 && s.based_on.unwrap_or(0) != self.based_on) {
            p.insert("based_on".to_owned(), json!(self.based_on));
        }
        for (i, (_, key)) in INCLUDES.iter().enumerate() {
            if chosen.is_none_or(|s| s.includes.get(i) != self.includes.get(i)) {
                p.insert((*key).to_owned(), json!(self.includes.get(i)));
            }
        }
        if chosen.is_none_or(|s| s.hidden != self.hidden) {
            p.insert("hidden".to_owned(), json!(self.hidden));
        }
        p
    }
}

impl DiacraftApp {
    /// What the dialog shows, for the window state and tests: `null` when it is closed.
    pub(crate) fn define_styles_state(&self) -> Value {
        let Some(d) = &self.ui.define_styles else { return Value::Null };
        let [text, line, fill] = d.includes;
        json!({ "name": d.name, "style": d.chosen().map(|s| s.id), "basedOn": d.based_on, "text": text, "line": line, "fill": fill,
                "hidden": d.hidden, "preserve": d.preserve })
    }

    /// Why Define Styles and Delete Style cannot run now: no drawing, or Protect Document's Styles box.
    pub(crate) fn styles_verdict(&self) -> Result<(), String> {
        let Some(doc) = self.session.document() else { return Err("no document open".to_owned()) };
        if DocumentProtection::of(doc).styles {
            return Err(
                "Protect Document protects the styles. Turn off Styles in Protect Document, on the drawing's row of Drawing Explorer.".to_owned()
            );
        }
        Ok(())
    }

    /// Opens the dialog on `style`, else on the line style of the shape selected first, else on a new style. An open dialog shows `style` when one is given.
    pub(crate) fn open_define_styles(&mut self, style: Option<u32>) -> diacraft_engine::Result<()> {
        if let Some(dialog) = self.ui.define_styles.as_mut() {
            if let Some(id) = style {
                dialog.load(id);
            }
            return Ok(());
        }
        let styles = self.read_styles()?;
        let shown = style.or_else(|| self.selected_style());
        let mut dialog = DefineStyles {
            styles,
            read_for: (self.ui.generation, self.session.revision()),
            name: String::new(),
            based_on: 0,
            includes: [true; 3],
            hidden: false,
            preserve: true,
            error: None,
            rename: None,
            shape: None,
            text_style: None,
        };
        if let Some(shown) = shown {
            dialog.load(shown);
        }
        self.ui.define_styles = Some(dialog);
        Ok(())
    }

    pub(crate) fn close_define_styles(&mut self) {
        self.ui.define_styles = None;
    }

    /// The style of the shape selected first: its line style, or style 0 for a shape that names none. None with nothing selected.
    fn selected_style(&mut self) -> Option<u32> {
        let (page, ids) = self.selection_here()?;
        let first = *ids.first()?;
        let doc = self.session.document()?;
        let at = doc.find_shape(diacraft_engine::doc::Owner::Page(page), first)?;
        Some(doc.shape(&at)?.sheet.links.line.unwrap_or(0))
    }

    fn read_styles(&mut self) -> diacraft_engine::Result<Vec<StyleRow>> {
        let answer = self.execute("style.list", &json!({}))?;
        Ok(rows_of(&answer))
    }

    /// Reads the styles again when the drawing changed under the dialog.
    fn refresh_styles(&mut self) {
        let now = (self.ui.generation, self.session.revision());
        if self.ui.define_styles.as_ref().is_none_or(|d| d.read_for == now) {
            return;
        }
        let Ok(styles) = self.read_styles() else { return };
        if let Some(d) = self.ui.define_styles.as_mut() {
            d.styles = styles;
            d.read_for = now;
        }
    }

    /// Shows a refusal in the dialog.
    fn styles_failed(&mut self, words: String) {
        if let Some(d) = self.ui.define_styles.as_mut() {
            d.error = Some(words);
        }
    }

    /// Writes the style of the Name box as the dialog has it: a new one is added, a known one changed where it differs → its `ID`, none when it could not be written.
    fn save_style(&mut self) -> Option<u32> {
        self.refresh_styles();
        let d = self.ui.define_styles.as_mut()?;
        d.error = None;
        let id = d.chosen().map(|style| style.id);
        let Some((command, params)) = d.pending() else { return id };
        match self.execute(command, &Value::Object(params)) {
            Ok(answer) => {
                self.refresh_styles();
                let id = id_of(&answer, "id").or(id);
                if let (Some(d), Some(id)) = (self.ui.define_styles.as_mut(), id) {
                    d.load(id);
                }
                id
            }
            Err(e) => {
                self.styles_failed(refusal_words(&e));
                None
            }
        }
    }

    /// Apply, which stands where OK does while shapes are selected: writes the style, gives the style of the Name box to them for text, line and fill, and closes. One step.
    fn apply_define_styles(&mut self) {
        self.refresh_styles();
        let Some((page, ids)) = self.selection_here().filter(|(_, ids)| !ids.is_empty()) else { return };
        let Some(d) = self.ui.define_styles.as_mut() else { return };
        let name = d.name.trim().to_owned();
        if name.is_empty() {
            return;
        }
        d.error = None;
        let mut steps: Vec<Value> = d.pending().map(|(command, params)| json!({"command": command, "params": params})).into_iter().collect();
        steps.push(json!({"command": "style.apply", "params": {"name": name, "ids": ids, "page": page, "preserve": d.preserve}}));
        match self.execute("command.batch", &json!({"commands": steps, "label": undo_label::DEFINE_STYLES})) {
            Ok(_) => self.close_define_styles(),
            Err(e) => self.styles_failed(refusal_words(&e)),
        }
    }

    /// OK, with nothing selected: writes the style and closes, and changes no shape.
    fn ok_define_styles(&mut self) {
        if self.save_if_changed() {
            self.close_define_styles();
        }
    }

    /// Saves what OK would keep: a change to the style shown, or a style the person named and has not added. → whether nothing is left unsaved.
    fn save_if_changed(&mut self) -> bool {
        self.refresh_styles();
        let Some(d) = &self.ui.define_styles else { return false };
        let nothing = d.chosen().is_none() && d.name.trim().is_empty();
        nothing || self.save_style().is_some()
    }

    fn delete_define_style(&mut self) {
        self.refresh_styles();
        let Some(style) = self.ui.define_styles.as_ref().and_then(|d| d.chosen().filter(|s| !s.built_in).cloned()) else { return };
        match self.execute("style.delete", &json!({"id": style.id})) {
            Ok(_) => {
                self.refresh_styles();
                if let Some(d) = self.ui.define_styles.as_mut() {
                    d.error = None;
                    d.load(style.based_on.unwrap_or(0));
                }
            }
            Err(e) => self.styles_failed(refusal_words(&e)),
        }
    }

    /// Text...: saves, then opens the Text dialog on the letters and paragraphs of the style.
    fn change_style_text(&mut self) {
        let Some(id) = self.save_style() else { return };
        let Some(doc) = self.session.document() else { return };
        let Some((sample, page, shape)) = sample_of(doc, id) else { return };
        let looks = look_of(&sample, page, &[shape]).unwrap_or_default();
        if let Some(d) = self.ui.define_styles.as_mut() {
            d.text_style = Some(id);
        }
        let key = (self.ui.generation, self.session.revision(), page, vec![shape], fonts_ready(), true);
        self.ui.format.view = Some(FormatView { key, looks });
        if let Err(e) = self.open_text_dialog_for_style((sample, page, shape)) {
            self.styles_failed(refusal_words(&e));
        }
    }

    /// Shape...: saves, then opens the Style Shape dialog on the line and fill of the style.
    fn change_style_shape(&mut self) {
        let Some(id) = self.save_style() else { return };
        let Some(dialog) = self.session.document().map(|doc| StyleShape::of(doc, id)) else { return };
        if let Some(d) = self.ui.define_styles.as_mut() {
            d.shape = Some(dialog);
        }
    }
}

/// The styles of an answer of `style.list`.
fn rows_of(answer: &Value) -> Vec<StyleRow> {
    let flag = |style: &Value, key: &str| style.get(key).and_then(Value::as_bool).unwrap_or(false);
    let number = |style: &Value, key: &str| style.get(key).and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok());
    let styles = answer.get("styles").and_then(Value::as_array);
    styles
        .map(|styles| {
            styles
                .iter()
                .filter_map(|style| {
                    Some(StyleRow {
                        id: number(style, "id")?,
                        name: style.get("name").and_then(Value::as_str)?.to_owned(),
                        based_on: number(style, "based_on"),
                        includes: INCLUDES.map(|(key, _)| flag(style, key)),
                        hidden: flag(style, "hidden"),
                        built_in: flag(style, "built_in"),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}
