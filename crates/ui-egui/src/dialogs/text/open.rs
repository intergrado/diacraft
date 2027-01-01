//! The phases of opening the Text dialog: reading the selection's values and the page's settings.

use diacraft_engine::EngineError;
use diacraft_engine::doc::Document;
use diacraft_engine::formatting::{TabAlign, TextUnits, text_settings};
use diacraft_units::Unit;
use serde_json::{Map, Value, json};

use super::{Draft, Start, TabsBox, TextDialog, TextLine, TextTab, fill_start, paper_unit};
use crate::app::DiacraftApp;
use crate::features::format::{Mix, Pressed};
use crate::ribbon::spec::Press;

impl DiacraftApp {
    /// Reads what the selection has, when the dialog opens: what each control starts from.
    pub(super) fn text_dialog_start(&self) -> Start {
        let rgb = match self.text_colour_mix() {
            Mix::One(c) => Some(c),
            _ => None,
        };
        let font = match self.font_mix() {
            Mix::One(f) => f,
            _ => None,
        };
        let size = match self.size_mix() {
            Mix::One(t) => Some(t as f64 / 1000.0),
            _ => None,
        };
        let one = |p: Press| self.press_state(p);
        let pressed_one = |list: &[(Press, &'static str)]| list.iter().find(|(p, _)| self.press_state(*p) == Pressed::On).map(|(_, w)| *w);
        let align = pressed_one(&[
            (Press::Left, "left"),
            (Press::Center, "center"),
            (Press::Right, "right"),
            (Press::Justify, "justify"),
            (Press::Distributed, "distributed"),
        ]);
        let valign = pressed_one(&[(Press::Top, "top"), (Press::Middle, "middle"), (Press::Bottom, "bottom")]);
        let case = match (self.press_state(Press::AllCaps), self.press_state(Press::SmallCaps)) {
            (Pressed::On, _) => Some("all_caps"),
            (_, Pressed::On) => Some("small_caps"),
            (Pressed::Off, Pressed::Off) => self.case_of_view(),
            _ => None,
        };
        Start {
            font,
            size,
            colour: rgb,
            bold: one(Press::Bold),
            italic: one(Press::Italic),
            underline: TextLine::agreed(self.underline_mix()),
            strike: TextLine::agreed(self.strike_mix()),
            align,
            valign,
            case,
            position: None,
            language: None,
            transparency: None,
            scale: None,
            spacing: None,
            ind_left: None,
            ind_right: None,
            ind_first: None,
            space_before: None,
            space_after: None,
            line: None,
            margins: [None; 4],
            tabs_differ: false,
            tabs_first: Vec::new(),
            default_tab: None,
            bullet: None,
            bullet_chars: None,
            bullet_size: None,
            text_position: None,
            units: TextUnits::new(),
        }
    }

    /// Opens the Text dialog on the first tab for a style: `sample` is a copy of the drawing with a shape that has the style, from which the values are read.
    pub(crate) fn open_text_dialog_for_style(&mut self, sample: (Document, u32, u32)) -> diacraft_engine::Result<()> {
        let mut start = self.text_dialog_start();
        let (doc, page, shape) = sample;
        let unit = self.page_settings_now(page).map_or(Unit::Inch, |settings| paper_unit(settings.ruler_unit));
        let read = text_settings(&doc, page, &[shape], None).map_err(|problem| problem.into_engine("window.defineStyles"))?;
        fill_start(&mut start, &read);
        self.ui.text_dialog = Some(dialog_of(TextTab::Font, start, unit));
        Ok(())
    }

    /// Writes what the dialog changed: into the style it was opened for, else into the shapes.
    pub(super) fn send_text_dialog(&mut self, mut params: Map<String, Value>) -> diacraft_engine::Result<Value> {
        match self.ui.define_styles.as_ref().and_then(|d| d.text_style) {
            Some(id) => {
                params.remove("label");
                self.execute("style.set", &json!({"id": id, "text_format": params}))
            }
            None => self.execute("format.text", &Value::Object(params)),
        }
    }

    /// The page settings of the target: the unit the paper lengths show in, and the values the shapes read into the start state.
    pub(super) fn text_page_settings(&mut self, start: &mut Start) -> diacraft_engine::Result<Unit> {
        let mut unit = Unit::Inch;
        // A new box that is open is no shape yet: the drawing its picture is made from holds it (`edit/typing/text/box_format.rs`).
        let target = match self.new_box_drawing() {
            Some(boxed) => Some((Some(boxed.doc), boxed.page, vec![boxed.shape], Some(boxed.range.0))),
            None => self.text_dialog_target().map(|(page, ids, at)| (None, page, ids, at)),
        };
        if let Some((boxed, page, ids, at)) = target {
            if let Some(settings) = self.page_settings_now(page) {
                unit = paper_unit(settings.ruler_unit);
            }
            let doc = boxed
                .as_deref()
                .or_else(|| self.session.document())
                .ok_or_else(|| EngineError::Failed { cmd: "window.textDialog".to_owned(), msg: "no document open".to_owned() })?;
            let read = text_settings(doc, page, &ids, at).map_err(|problem| problem.into_engine("window.textDialog"))?;
            fill_start(start, &read);
        }
        Ok(unit)
    }
}

/// The dialog on `tab`, with `start` read and nothing typed yet.
pub(super) fn dialog_of(tab: TextTab, start: Start, unit: Unit) -> TextDialog {
    TextDialog {
        tab,
        start,
        draft: Draft::default(),
        filter: String::new(),
        language_filter: String::new(),
        languages: crate::window::language_list::languages(),
        unit,
        stops: TabsBox { position: String::new(), align: TabAlign::Left, selected: None, position_changed: false },
        error: None,
    }
}
