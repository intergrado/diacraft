//! **Edit Item** and New Item: the settings of one item of a data graphic definition, as `docs/commands/data.md`, "Edit Item",
//! and its rules give them.
//!
//! `window.dataGraphicItem {name, index?, close?}` opens it, from Data, Data Graphics, Configure and from Edit Data Graphic's New Item and Edit Item.
//! The window is thin: it reads the definition and the Shape Data of the page on view, keeps one draft for each type, and OK sends one
//! `data_graphic.item`; a refusal is said in the dialog, which stays. The rules of an icon set are as many as the set uses.
//! Data field is quiet when an item is edited, and its More Fields... opens the Field dialog (`insert/field.rs`) over this one.
//! Use default position greys Horizontal and Vertical and shows the definition's default in them; Color by Value has no position, so all three
//! are quiet. A reversed range is kept as typed, with no message.

mod calendar;
mod data_graphic_item_dialog;
mod icons;
mod operand_field;
mod page_fields;
mod position_part;
mod rows;

pub(crate) use data_graphic_item_dialog::DataGraphicItemDialog;
pub(crate) use page_fields::{PageField, page_fields};

use calendar::calendar;
use icons::Icons;
use position_part::position_part;
use rows::{AssignmentRow, ColourButton, DetailValue, EditBox, FieldValue, edit_box};

use std::sync::Arc;

use diacraft_engine::doc::Document;
use diacraft_engine::draw::data_graphic::definition::{
    self, Assignment, ColoringMethod, Item, ItemType, MAX_ASSIGNMENTS, MAX_ITEMS, MAX_VALUE_CHARS, Matches, Operand, OperandKind, Operator, RULES,
    Rule, rule_rows,
};
use diacraft_engine::draw::data_graphic::{ascending, bar_styles, offered_fill, offered_ranges, own_icon_page, shown_fill, text_styles};
use diacraft_engine::draw::shapedata;
use diacraft_engine::formatting::Rgb;
use diacraft_engine::{Result, Session, shown};
use diacraft_i18n::{filled, n_, tc, text, tl};
use diacraft_render::{Renderer, View, page_paper_size};
use egui::{Align2, ColorImage, Context, CornerRadius, Id, Key, Modifiers, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use jiff::civil::Date;
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::commands::bad;
use crate::commands::refusal::refusal_words;
use crate::features::data::graphic_captions::{item_word, shown_caption, shown_value};
use crate::help::ScreenTips as _;
use crate::insert::field::ItemTarget;
use crate::ribbon::controls::Cx;
use crate::ribbon::palette::{PaletteView, WIDTH as PALETTE_WIDTH, WordChoice, colour_of_word, word_chooser};
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, paint_button_bg};

const ID: &str = "window.dataGraphicItem";

/// The drawing theme's fill colour when the calculation cannot say: the colour of THEMEVAL("FillColor") with no theme.
const THEME_FILL: Rgb = Rgb(0x96, 0xaf, 0xcf);

/// The width of a row's caption, and the height of a row.
pub(crate) const CAPTION_W: f32 = 112.0;
pub(crate) const ROW_H: f32 = 22.0;
/// The side of the picture of a rule's icon, in points.
const ICON: f32 = 22.0;

/// What OK says of an icon set whose rules all compare with nothing.
const NO_RULE: &str = n_!("At least one rule must be defined.");

/// What is being changed in place.
#[derive(Clone, Debug)]
enum Editing {
    /// A value of Details.
    Detail { at: usize, before: String },
    /// The value or expression of an operand of a rule.
    Operand { rule: usize, which: usize, before: Option<Operand> },
    /// The calendar of an operand, on the month that starts at `month`.
    Date { rule: usize, which: usize, month: Date },
}

/// An entry of a Value list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Route {
    /// The value the operand has.
    Keep,
    Value,
    Date,
    Expression,
    /// More Fields...: another field.
    Field,
}

/// What a press in the dialog asks for, taken after the card is drawn.
#[derive(Default)]
struct Press {
    ok: bool,
    cancel: bool,
    /// More Colors... of the row last used: whether it is the text colour.
    more: Option<bool>,
    /// More Fields... of the Data field list or of a Value list: where the field goes.
    fields: Option<ItemTarget>,
    /// The draft changed in a way the frame's earlier widgets do not show yet.
    changed: bool,
}

/// A control the frame drew: its element name, where it is and whether it can be used.
pub(crate) type Seen = Vec<(String, Rect, bool)>;

impl DiacraftApp {
    /// The colour the fill, or the text colour, of row `n` of the item shows in its swatch: a colour of the reference's form as it shows, a range row with no fill the drawing theme's fill
    /// mixed with white by its place, any other as the palette knows it. `None`: Use Default, no colour of a unique-value row, or a word that is no colour.
    fn swatch_colour(d: &DataGraphicItemDialog, view: Option<&PaletteView>, n: usize, of_text: bool) -> Option<Rgb> {
        let row = d.draft()?.item.assignments.get(n)?;
        if !of_text && row.fill.is_empty() {
            let ranged = matches!(row.matches, Matches::Range { .. });
            return ranged.then(|| d.open_fills.get(n.min(3)).copied().flatten().unwrap_or_else(|| mixed_with_white(THEME_FILL, n)));
        }
        let word = if of_text { row.text_color.as_deref()? } else { row.fill.as_str() };
        shown_fill(word).or_else(|| colour_of_word(view, word))
    }

    /// The dialog for the window state and the tests: `null` when it is closed.
    pub(crate) fn data_graphic_item_state(&self) -> Value {
        let Some(d) = &self.ui.data_graphic_item else { return Value::Null };
        let item = d.item();
        let at = item.as_ref().map_or(d.default, |i| i.place(d.default));
        let drawn = d.kind != ItemType::ColorByValue;
        let calendar = match &d.editing {
            Some(Editing::Date { month, .. }) => Some(month.strftime("%Y-%m").to_string()),
            _ => None,
        };
        json!({
            "title": d.title(),
            "name": d.name,
            "draft": d.for_draft,
            "index": d.index,
            "fields": d.fields.iter().map(|f| f.label.clone()).collect::<Vec<_>>(),
            "fieldEnabled": d.index.is_none(),
            "styles": offered_styles(d.kind, item.as_ref().map_or("", |i| i.style.as_str())),
            "methods": d.methods().iter().map(|m| method_caption(*m)).collect::<Vec<_>>(),
            "item": item.as_ref().map(item_params),
            "detailRows": item.as_ref().map(|i| i.details.iter().map(|(n, v)| json!([n, detail_shown(i.kind, n, v)])).collect::<Vec<_>>()),
            "positionEnabled": drawn,
            "listsEnabled": drawn && item.as_ref().is_some_and(|i| !i.use_default_position),
            "shownPosition": {"horizontal": at.horizontal.caption(), "vertical": at.vertical.caption()},
            "selectedRow": d.row,
            "swatches": Self::swatches(d),
            "calendarMonth": calendar,
            "why": d.why(),
            "error": d.error,
        })
    }

    /// What each row of Color assignments shows in its two swatches, as `#rrggbb` or null.
    fn swatches(d: &DataGraphicItemDialog) -> Value {
        let rows = d.draft().map_or(0, |draft| draft.item.assignments.len());
        let shown = |n: usize, of_text: bool| Self::swatch_colour(d, None, n, of_text).map_or(Value::Null, |rgb| json!(rgb.hex()));
        Value::Array((0..rows).map(|n| json!({"fill": shown(n, false), "text": shown(n, true)})).collect())
    }

    /// The day it is, for the calendar.
    fn today(&self) -> Date {
        self.today_here().unwrap_or(Date::constant(1970, 1, 1))
    }

    /// `window.dataGraphicItem`: opens the dialog on an item of a definition or on a new one, or closes it.
    pub(crate) fn data_graphic_item_command(&mut self, p: &Map<String, Value>) -> Result<()> {
        match p.get("close") {
            Some(Value::Bool(true)) => {
                self.close_data_graphic_item();
                return Ok(());
            }
            None | Some(Value::Null | Value::Bool(false)) => {}
            Some(_) => return Err(bad(ID, "`close` must be true or false")),
        }
        let name = match p.get("name") {
            Some(Value::String(name)) => name.clone(),
            Some(_) => return Err(bad(ID, "`name` must be text")),
            None => return Err(bad(ID, "missing `name`, the data graphic the item is in (data_graphic.list lists them)")),
        };
        let index = match p.get("index") {
            None | Some(Value::Null) => None,
            Some(v) => Some(v.as_u64().ok_or_else(|| bad(ID, "`index` must be a whole number"))?),
        };
        self.open_data_graphic_item(&name, index)
    }

    /// Opens the dialog on item `index` (from 1) of the definition `name`, or on a new item. One that is open stays as it is.
    fn open_data_graphic_item(&mut self, name: &str, index: Option<u64>) -> Result<()> {
        if self.ui.data_graphic_item.is_some() {
            return Ok(());
        }
        let page = self.current_page().ok_or_else(|| bad(ID, "no document open"))?;
        let selected = self.ui.edit.selection().first().copied().filter(|_| self.ui.edit.selection_page() == Some(page));
        let today = self.today();
        let doc = self.session.document().ok_or_else(|| bad(ID, "no document open"))?;
        let found = definition::find(doc, name)
            .ok_or_else(|| bad(ID, format!("there is no data graphic called `{}` (data_graphic.list lists them)", shown(name, 64))))?;
        let count = found.items.len();
        let held = match index {
            Some(n) => {
                let at = usize::try_from(n).ok().and_then(|n| n.checked_sub(1));
                let item = at.and_then(|at| found.items.get(at).map(|item| (at + 1, item.clone())));
                Some(item.ok_or_else(|| bad(ID, format!("`index` is a number from 1 to {count}: the data graphic has {count} items")))?)
            }
            None if count >= MAX_ITEMS => return Err(bad(ID, format!("a data graphic holds at most {MAX_ITEMS} items"))),
            None => None,
        };
        let own = selected
            .and_then(|id| shapedata::read_fields(doc, page, id).ok())
            .and_then(|l| l.fields.iter().find(|f| !f.invisible).map(|f| if f.label.trim().is_empty() { f.row.clone() } else { f.label.clone() }));
        let fields = Arc::new(page_fields(doc, page));
        let open_fills = diacraft_engine::draw::data_graphic::open_fills(doc, page);
        let mut dialog = DataGraphicItemDialog::new(&found.name, held, found.default_position, own, fields, (page, selected), today);
        dialog.open_fills = open_fills;
        self.ui.data_graphic_item = Some(dialog);
        Ok(())
    }

    /// Opens the dialog on item `index` (from 1) of the draft Edit Data Graphic holds, or on a new item of it (New Item, Edit Item of that dialog). Its OK gives the item to the draft.
    pub(crate) fn open_data_graphic_item_for_draft(&mut self, index: Option<usize>) -> Result<()> {
        if self.ui.data_graphic_item.is_some() {
            return Ok(());
        }
        let today = self.today();
        let Some((draft, fields, page, selected)) = self.edit_dialog_draft() else { return Err(bad(ID, "Edit Data Graphic is not open")) };
        let count = draft.items.len();
        let held = match index {
            Some(n) => {
                let item = n.checked_sub(1).and_then(|at| draft.items.get(at).map(|item| (n, item.clone())));
                Some(item.ok_or_else(|| bad(ID, format!("`index` is a number from 1 to {count}: the data graphic has {count} items")))?)
            }
            None if count >= MAX_ITEMS => return Err(bad(ID, format!("a data graphic holds at most {MAX_ITEMS} items"))),
            None => None,
        };
        let own =
            self.session.document().zip(selected).and_then(|(doc, id)| shapedata::read_fields(doc, page, id).ok()).and_then(|l| {
                l.fields.iter().find(|f| !f.invisible).map(|f| if f.label.trim().is_empty() { f.row.clone() } else { f.label.clone() })
            });
        let open_fills = self.session.document().map_or([None; 4], |doc| diacraft_engine::draw::data_graphic::open_fills(doc, page));
        let mut dialog = DataGraphicItemDialog::new(&draft.name, held, draft.default_position, own, fields, (page, selected), today);
        dialog.open_fills = open_fills;
        dialog.for_draft = true;
        self.ui.data_graphic_item = Some(dialog);
        Ok(())
    }

    /// Closes the dialog, and the Colors dialog and the Field dialog over it.
    pub(crate) fn close_data_graphic_item(&mut self) {
        self.ui.data_graphic_item = None;
        if self.colors_dialog_is_for_data_graphic() {
            self.close_colors_dialog();
        }
        self.close_item_field();
    }

    /// What More Fields... chose, for the item's Data field: Displayed as stays as it is.
    pub(crate) fn set_data_graphic_item_field(&mut self, field: String) {
        if let Some(d) = self.ui.data_graphic_item.as_mut() {
            d.commit_editing();
            d.error = None;
            d.set_field(field);
        }
    }

    /// More Fields...: the Field dialog over this one, whose choice goes where `target` says.
    fn open_data_graphic_item_fields(&mut self, target: ItemTarget) {
        let Some(d) = self.ui.data_graphic_item.as_ref() else { return };
        let (page, shape) = (d.page, d.shape);
        if let Err(e) = self.open_item_field(page, shape, target)
            && let Some(d) = self.ui.data_graphic_item.as_mut()
        {
            d.error = Some(refusal_words(&e));
        }
    }

    /// The colour the row last used holds, its fill or its text's, as the Colors dialog starts from it; the text colour Use Default has none of its own. `None`: no dialog or no row.
    pub(crate) fn data_graphic_item_colour(&mut self, of_text: bool) -> Option<Option<Rgb>> {
        let word = {
            let d = self.ui.data_graphic_item.as_ref()?;
            let row = d.draft()?.item.assignments.get(d.row?)?;
            if of_text { row.text_color.clone() } else { Some(row.fill.clone()) }
        };
        let view = self.palette_view();
        Some(word.and_then(|w| colour_of_word(view.as_deref(), &w)))
    }

    /// Gives the row last used a colour picked in the palette or the Colors dialog: `None` is Use Default for the text.
    pub(crate) fn set_data_graphic_item_colour(&mut self, of_text: bool, word: Option<String>) {
        if let Some(d) = self.ui.data_graphic_item.as_mut() {
            let row = d.row;
            set_colour(d, row, of_text, word);
        }
    }

    /// OK: one `data_graphic.item`. A refusal stays in the dialog, in words.
    fn apply_data_graphic_item(&mut self) {
        let Some(d) = self.ui.data_graphic_item.as_mut() else { return };
        d.commit_editing();
        if d.why().is_some() {
            return;
        }
        let Some(item) = d.item() else { return };
        if item.kind == ItemType::IconSet && !has_a_defined_rule(&item) {
            d.error = Some(text(NO_RULE).to_owned());
            return;
        }
        // Edit Data Graphic's own item dialog: the item goes back to that dialog's list, and the drawing is changed by its OK. What the engine would not take then is said here.
        if d.for_draft {
            let index = d.index;
            if let Some(words) = self.draft_refusal(index, &item) {
                if let Some(d) = self.ui.data_graphic_item.as_mut() {
                    d.error = Some(words);
                }
                return;
            }
            self.close_data_graphic_item();
            self.give_item_to_edit_dialog(index, item);
            return;
        }
        let mut params = json!({"name": d.name, "item": item_params(&item)});
        if let (Some(index), Some(map)) = (d.index, params.as_object_mut()) {
            map.insert("index".to_owned(), json!(index));
        }
        match self.execute("data_graphic.item", &params) {
            Ok(_) => self.close_data_graphic_item(),
            Err(e) => {
                if let Some(d) = self.ui.data_graphic_item.as_mut() {
                    d.error = Some(refusal_words(&e));
                }
            }
        }
    }

    pub(crate) fn data_graphic_item_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut d) = self.ui.data_graphic_item.take() else { return };
        let screen = crate::dialog_room(ctx);
        let width = (screen.width() - 60.0).clamp(280.0, 520.0);
        let content_h = (screen.height() - 160.0).clamp(80.0, 620.0);
        // A list that is open, and the Colors dialog or the Field dialog over this one, take Escape and Enter first.
        let on_top = self.ui.colors_dialog.is_none() && self.ui.insert.field.is_none() && !egui::Popup::is_any_open(ctx);
        let editing = d.editing.is_some();
        // Escape closes an edit box or the calendar before it closes the dialog.
        if on_top && editing && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            d.cancel_editing();
        }
        let mut press = Press::default();
        // Enter is OK while no control has the keyboard.
        if on_top && !editing && ctx.memory(|m| m.focused().is_none()) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            press.ok = true;
        }
        let mut seen = Seen::new();
        let modal = crate::modal(ctx, Id::unique(("data_graphic_item_dialog", d.opening))).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(
            ctx,
            |ui| {
                ui.set_width(width);
                ui.label(RichText::new(d.title()).font(theme::font(size::TAB + 1.0)).color(t.text));
                ui.add_space(4.0);
                let content = crate::card_scroll(content_h).id_salt("data_graphic_item_content");
                content.auto_shrink([false, true]).show(ui, |ui| {
                    self.display_part(ui, t, &mut d, &mut seen, &mut press);
                    ui.add_space(6.0);
                    position_part(ui, &t, &mut d, &mut seen, &mut press);
                });
                let why = d.why();
                if let Some(words) = d.error.as_deref().or(why) {
                    ui.add_space(4.0);
                    let said = ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                    seen.push((if d.error.is_some() { "dgitem.error" } else { "dgitem.why" }.to_owned(), said.rect, true));
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    crate::window::widgets::dialog_help(ui, "data_graphic_item", None);
                    if button(ui, "dgitem.ok", tl!("OK"), why.is_none(), &mut seen) {
                        press.ok = true;
                    }
                    if button(ui, "dgitem.cancel", tl!("Cancel"), true, &mut seen) {
                        press.cancel = true;
                    }
                });
            },
        );
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if on_top && !editing && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            press.cancel = true;
        }
        self.ui.data_graphic_item = Some(d);
        if press.cancel {
            self.close_data_graphic_item();
        } else if press.ok {
            self.apply_data_graphic_item();
        } else if let Some(target) = press.fields {
            self.open_data_graphic_item_fields(target);
        } else if let Some(of_text) = press.more {
            let target = if of_text { "data_graphic_text" } else { "data_graphic_fill" };
            if let Err(e) = self.execute("window.colorsDialog", &json!({ "target": target })) {
                self.say_failure(&e);
            }
        }
        if press.changed || press.ok || press.cancel || press.more.is_some() {
            ctx.request_repaint();
        }
    }

    /// The Display part: the field, the type and the type's own controls.
    fn display_part(&mut self, ui: &mut Ui, t: Tokens, d: &mut DataGraphicItemDialog, seen: &mut Seen, press: &mut Press) {
        heading(ui, &t, tl!("Display"));
        field_row(ui, &t, d, seen, press);
        type_row(ui, &t, d, seen, press);
        match d.kind {
            ItemType::Text | ItemType::DataBar => {
                style_row(ui, &t, d, seen, press);
                details_part(ui, &t, d, seen, press);
            }
            ItemType::IconSet => {
                style_row(ui, &t, d, seen, press);
                self.rules_part(ui, t, d, seen, press);
            }
            ItemType::ColorByValue => self.colour_part(ui, t, d, seen, press),
        }
    }

    /// The rules of an icon set, as many as the set uses: the icon, the operator and the values it compares with.
    fn rules_part(&mut self, ui: &mut Ui, t: Tokens, d: &mut DataGraphicItemDialog, seen: &mut Seen, press: &mut Press) {
        heading(ui, &t, tl!("Rules for showing each icon"));
        let rows = d.draft().map_or(RULES, |draft| rule_rows(&draft.item.style));
        for n in 0..rows {
            let Some(operator) = d.draft().and_then(|draft| draft.item.rules.get(n)).map(|r| r.operator) else { continue };
            let style = d.draft().map(|draft| draft.item.style.clone()).unwrap_or_default();
            ui.horizontal_wrapped(|ui| {
                let (rect, resp) = ui.allocate_exact_size(vec2(ICON, ICON), Sense::hover());
                paint_icon(ui, &t, rect, &mut d.icons, &style, n + 1);
                resp.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Image, true, tl!("Icon {number}").replace("{number}", &(n + 1).to_string()))
                });
                seen.push((format!("dgitem.rule.{n}.icon"), rect, true));
                resp.screen_tip(filled(tl!("Icon {number} of {style}"), &[("number", &(n + 1).to_string()), ("style", &style)]));
                let entries: Vec<(String, String, bool)> = Operator::ALL
                    .iter()
                    .map(|o| (format!("dgitem.rule.{n}.operator.{}", o.word()), shown_caption(o.caption()).to_owned(), *o == operator))
                    .collect();
                let spoken = tl!("Rule {number} operator").replace("{number}", &(n + 1).to_string());
                let picked = list(ui, &format!("dgitem.rule.{n}.operator"), &spoken, shown_caption(operator.caption()), &entries, 160.0, seen);
                if let Some(chosen) = picked.and_then(|k| Operator::ALL.get(k)) {
                    d.commit_editing();
                    if let Some(rule) = d.rule_mut(n) {
                        rule.operator = *chosen;
                    }
                    d.error = None;
                    press.changed = true;
                }
                match operator.operands() {
                    0 => {}
                    1 => operand_box(ui, d, n, 0, tl!("Value"), seen, press),
                    _ => {
                        operand_box(ui, d, n, 0, tl!("First Value"), seen, press); // i18n: The word between the two values of a rule, as "10 and 20".
                        ui.label(label_text(tl!("and"), &t));
                        operand_box(ui, d, n, 1, tl!("Second Value"), seen, press);
                    }
                }
            });
            if matches!(d.editing, Some(Editing::Date { rule, .. }) if rule == n) {
                calendar(ui, &t, d, seen, press);
            }
        }
    }

    /// Coloring method and the table of Color assignments with Insert and Delete.
    fn colour_part(&mut self, ui: &mut Ui, t: Tokens, d: &mut DataGraphicItemDialog, seen: &mut Seen, press: &mut Press) {
        let methods = d.methods();
        let Some(method) = d.draft().map(|draft| draft.item.coloring) else { return };
        captioned(ui, &t, tl!("Coloring method"), |ui| {
            let rows: Vec<_> = methods.iter().map(|m| (format!("dgitem.method.{}", m.word()), method_caption(*m).to_owned(), *m == method)).collect();
            if let Some(chosen) =
                list(ui, "dgitem.method", tl!("Coloring method"), method_caption(method), &rows, 260.0, seen).and_then(|n| methods.get(n))
            {
                d.set_method(*chosen);
                press.changed = true;
            }
        });
        heading(ui, &t, tl!("Color assignments"));
        let ranged = method == ColoringMethod::Range;
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            let captions: &[(&str, f32)] = if ranged {
                &[(tl!("Value 1"), 76.0), (tl!("Value 2"), 76.0), (tl!("Fill Color"), 64.0), (tl!("Text Color"), 64.0)]
            } else {
                &[(tl!("Value"), 160.0), (tl!("Fill Color"), 64.0), (tl!("Text Color"), 64.0)]
            };
            for (caption, wide) in captions {
                let (rect, cell) = ui.allocate_exact_size(vec2(*wide, 16.0), Sense::hover());
                let font = theme::font(size::GROUP);
                // A word of another language may be longer than its column: the tip gives it whole.
                if widgets::text_width(ui, caption, &font) > *wide {
                    cell.screen_tip(*caption);
                }
                ui.painter().with_clip_rect(rect).text(pos2(rect.left(), rect.center().y), Align2::LEFT_CENTER, *caption, font, t.text_dim);
            }
        });
        let rows = d.draft().map(|draft| draft.item.assignments.clone()).unwrap_or_default();
        egui::ScrollArea::vertical().id_salt("data_graphic_item_rows").max_height(160.0).auto_shrink([false, true]).show(ui, |ui| {
            for (n, row) in rows.iter().enumerate() {
                self.assignment_row(ui, t, AssignmentRow { d, n, row }, seen, press);
            }
        });
        ui.horizontal(|ui| {
            if button(ui, "dgitem.insert", tl!("Insert"), rows.len() < MAX_ASSIGNMENTS, seen) {
                d.insert_row();
                press.changed = true;
            }
            if button(ui, "dgitem.delete", tl!("Delete"), d.row.is_some_and(|r| r < rows.len()), seen) {
                d.delete_row();
                press.changed = true;
            }
        });
    }

    /// One row of Color assignments: its value or its two bounds, its fill and its text colour.
    fn assignment_row(&mut self, ui: &mut Ui, t: Tokens, row: AssignmentRow<'_>, seen: &mut Seen, press: &mut Press) {
        let AssignmentRow { d, n, row } = row;
        ui.horizontal(|ui| {
            let (mark, _) = ui.allocate_exact_size(vec2(4.0, ROW_H), Sense::hover());
            if d.row == Some(n) {
                ui.painter().rect_filled(mark, CornerRadius::same(1), t.accent);
            }
            let mut matches = row.matches.clone();
            let mut used = false;
            let cell = |ui: &mut Ui, part: &str, spoken: &str, text: &mut String, wide: f32, seen: &mut Seen| {
                let resp = ui.add(egui::TextEdit::singleline(text).char_limit(MAX_VALUE_CHARS).desired_width(wide).font(theme::font(size::LABEL)));
                let held = text.clone();
                resp.widget_info(|| egui::WidgetInfo {
                    current_text_value: Some(held.clone()),
                    ..egui::WidgetInfo::labeled(egui::Role::TextInput, true, spoken)
                });
                seen.push((format!("dgitem.assign.{n}.{part}"), resp.rect, true));
                (resp.has_focus() || resp.clicked() || resp.gained_focus(), resp.changed())
            };
            let mut changed = false;
            match &mut matches {
                Matches::Value(value) => {
                    let (focus, edited) = cell(ui, "value", &tl!("Row {number} value").replace("{number}", &(n + 1).to_string()), value, 152.0, seen);
                    used |= focus;
                    changed |= edited;
                }
                Matches::Range { from, to } => {
                    for (part, spoken, text) in [("from", tl!("Value 1"), from), ("to", tl!("Value 2"), to)] {
                        let (focus, edited) = cell(
                            ui,
                            part,
                            &filled(tl!("Row {number} {part}"), &[("number", &(n + 1).to_string()), ("part", spoken)]),
                            text,
                            68.0,
                            seen,
                        );
                        used |= focus;
                        changed |= edited;
                    }
                }
            }
            if used && d.row != Some(n) {
                d.row = Some(n);
                press.changed = true;
            }
            if changed {
                if let Some(held) = d.item_mut().and_then(|i| i.assignments.get_mut(n)) {
                    held.matches = matches;
                }
                d.error = None;
                press.changed = true;
            }
            self.colour_button(ui, t, ColourButton { d, n, of_text: false }, seen, press);
            self.colour_button(ui, t, ColourButton { d, n, of_text: true }, seen, press);
        });
    }

    /// The Fill Color or Text Color button of a row, and the window's palette it opens.
    fn colour_button(&mut self, ui: &mut Ui, t: Tokens, button: ColourButton<'_>, seen: &mut Seen, press: &mut Press) {
        let ColourButton { d, n, of_text } = button;
        let Some(row) = d.draft().and_then(|draft| draft.item.assignments.get(n)) else { return };
        let word = if of_text { row.text_color.clone() } else { Some(row.fill.clone()) };
        let view = self.palette_view();
        let colour = Self::swatch_colour(d, view.as_deref(), n, of_text);
        let part = if of_text { "text" } else { "fill" };
        let caption = if of_text { tl!("Text Color") } else { tl!("Fill Color") };
        let (rect, resp) = ui.allocate_exact_size(vec2(64.0, ROW_H), Sense::click());
        widgets::name_button(&resp, true, &filled(tl!("Row {number} {part}"), &[("number", &(n + 1).to_string()), ("part", caption)]));
        paint_button_bg(ui, rect, &resp, true, false, &t, 3);
        let swatch = Rect::from_min_max(rect.min + vec2(4.0, 4.0), pos2(rect.right() - 16.0, rect.bottom() - 4.0));
        match colour {
            Some(Rgb(r, g, b)) => {
                ui.painter().rect_filled(swatch, CornerRadius::same(2), theme::document_colour(r, g, b));
                ui.painter().rect_stroke(swatch, CornerRadius::same(2), Stroke::new(1.0, t.input_border), StrokeKind::Inside);
            }
            None => {
                let said = match word.as_deref() {
                    None => tl!("Default"),
                    Some("") => tc!("data.colour", "None"),
                    Some(_) => "?",
                };
                ui.painter().with_clip_rect(swatch.expand(2.0)).text(swatch.center(), Align2::CENTER_CENTER, said, theme::font(size::GROUP), t.text);
            }
        }
        crate::window::icons::chevron(ui.painter(), pos2(rect.right() - 8.0, rect.center().y), 2.5, t.text);
        seen.push((format!("dgitem.assign.{n}.{part}"), rect, true));
        if resp.clicked() {
            d.row = Some(n);
            press.changed = true;
        }
        let key = format!("dgitem.{n}.{part}");
        let cx = Cx { t, tab: "dialog" };
        egui::Popup::menu(&resp).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            ui.set_width(PALETTE_WIDTH);
            let room = (ui.ctx().content_rect().height() - 24.0).max(112.0);
            egui::ScrollArea::vertical().max_height(room).auto_shrink([true, true]).show(ui, |ui| {
                let choice = word_chooser(self, ui, cx, &key, colour, of_text);
                match choice {
                    Some(WordChoice::Colour(picked)) => {
                        // A colour picked in the palette is held as its RGB value.
                        let value = colour_of_word(view.as_deref(), &picked).map_or(picked, |rgb| rgb.hex());
                        set_colour(d, Some(n), of_text, Some(value));
                    }
                    Some(WordChoice::Default) => set_colour(d, Some(n), of_text, None),
                    Some(WordChoice::More) => press.more = Some(of_text),
                    None => return,
                }
                d.row = Some(n);
                press.changed = true;
                ui.close();
            });
        });
    }
}

/// A field written in braces, as an item holds a Shape Data label.
pub(crate) fn braced(label: &str) -> String {
    format!("{{{label}}}")
}

/// The label of a field written in braces.
pub(crate) fn label_in(field: &str) -> Option<&str> {
    field.strip_prefix('{')?.strip_suffix('}')
}

/// What the dialog shows for a field: the label of one in braces, a formula as it is.
pub(crate) fn field_caption(field: &str) -> &str {
    label_in(field).unwrap_or(field)
}

/// The name of an element made of words: `Traffic signal 1` is `traffic-signal-1`.
fn slug(words: &str) -> String {
    words.to_ascii_lowercase().replace(' ', "-")
}

/// The place of a type among [`ItemType::ALL`].
fn place_of(kind: ItemType) -> usize {
    ItemType::ALL.iter().position(|k| *k == kind).unwrap_or(0)
}

/// Whether the styles of a type are built: every style of Text, Data Bar and Icon Set draws, and Color by Value has none to choose.
fn is_built(kind: ItemType) -> bool {
    kind != ItemType::ColorByValue
}

/// The styles offered for a type: the ones that are built, and `held` where it is another.
fn offered_styles(kind: ItemType, held: &str) -> Vec<&str> {
    let mut out: Vec<&str> = if is_built(kind) { kind.styles().to_vec() } else { Vec::new() };
    if !held.is_empty() && !out.contains(&held) {
        out.push(held);
    }
    out
}

/// What the Details list shows for the value of the setting `name` of an item of `kind`.
fn detail_shown(kind: ItemType, name: &str, value: &str) -> String {
    match kind {
        ItemType::DataBar if bar_styles::field_number(name).is_some() => shown_value(field_caption(value)).to_owned(),
        ItemType::DataBar => shown_value(bar_styles::shown_detail(name, value)).to_owned(),
        ItemType::Text => shown_value(text_styles::shown_detail(name, value)).to_owned(),
        ItemType::IconSet | ItemType::ColorByValue => value.to_owned(),
    }
}

/// Whether one of the rules an icon set uses is defined: an operator other than Not Used, with its first value.
fn has_a_defined_rule(item: &Item) -> bool {
    item.rules
        .iter()
        .take(rule_rows(&item.style))
        .any(|rule| rule.operator.operands() > 0 && rule.first.as_ref().is_some_and(|value| !value.text.trim().is_empty()))
}

/// The colour `base` mixed with white by a third for each place of a row (0, 1, 2 and then wholly), as a range row with no fill shows when the calculation cannot say.
fn mixed_with_white(base: Rgb, place: usize) -> Rgb {
    let white = f64::from(u8::try_from(place.min(3)).unwrap_or(3)) / 3.0;
    let mix = |c: u8| {
        let c = f64::from(c);
        (c + (255.0 - c) * white).round().clamp(0.0, 255.0) as u8
    };
    Rgb(mix(base.0), mix(base.1), mix(base.2))
}

/// A new row of Color assignments, the `n`th of the table: a unique value takes the next colour of the generator, a range has no colour (its swatch is the drawing theme's fill mixed with white).
fn new_row(matches: Matches, n: usize) -> Assignment {
    let fill = match matches {
        Matches::Range { .. } => String::new(),
        Matches::Value(_) => offered_fill(n.saturating_add(1)),
    };
    Assignment { matches, fill, text_color: None }
}

/// The rows of a new unique-value table: one for each of `values`, in ascending order, each the next colour of the generator.
fn unique_rows(values: Vec<String>) -> Vec<Assignment> {
    ascending(values).into_iter().enumerate().map(|(n, v)| new_row(Matches::Value(v), n)).collect()
}

/// The rows of a new table of ranges: the four ranges of `values`, the highest first, with no colour.
fn range_rows(values: &[String]) -> Vec<Assignment> {
    offered_ranges(values).into_iter().enumerate().map(|(n, (from, to))| new_row(Matches::Range { from, to }, n)).collect()
}

/// The two tables a new Color by Value item starts with, the unique-value rows and the ranges: on a number field both are made at once, and on any other field the ranges are left out.
fn starting_tables(values: Vec<String>, numeric: bool) -> (Vec<Assignment>, Vec<Assignment>) {
    let ranges = if numeric { range_rows(&values) } else { Vec::new() };
    (unique_rows(values), ranges)
}

/// The caption of a coloring method.
fn method_caption(method: ColoringMethod) -> &'static str {
    match method {
        ColoringMethod::Unique => tl!("Each color represents a unique value"),
        ColoringMethod::Range => tl!("Each color represents a range of values"),
    }
}

/// The text of an operand as the Value list shows it.
fn operand_caption(operand: &Operand) -> String {
    match operand.kind {
        OperandKind::Field => field_caption(&operand.text).to_owned(),
        OperandKind::Value | OperandKind::Date | OperandKind::Expression => operand.text.clone(),
    }
}

/// The item as `data_graphic.item` takes it.
pub(crate) fn item_params(item: &Item) -> Value {
    let mut out = Map::new();
    out.insert("type".to_owned(), json!(item.kind.word()));
    out.insert("field".to_owned(), json!(item.field));
    out.insert("tag".to_owned(), json!(item.tag));
    if item.kind == ItemType::ColorByValue {
        out.insert("coloring_method".to_owned(), json!(item.coloring.word()));
        out.insert("assignments".to_owned(), Value::Array(item.assignments.iter().map(assignment_params).collect()));
        out.insert("other_assignments".to_owned(), Value::Array(item.other_assignments.iter().map(assignment_params).collect()));
        return Value::Object(out);
    }
    out.insert("style".to_owned(), json!(item.style));
    out.insert("details".to_owned(), Value::Object(item.details.iter().map(|(n, v)| (n.clone(), json!(v))).collect()));
    out.insert("use_default_position".to_owned(), json!(item.use_default_position));
    out.insert("horizontal".to_owned(), json!(item.position.horizontal.word()));
    out.insert("vertical".to_owned(), json!(item.position.vertical.word()));
    if item.kind == ItemType::IconSet {
        out.insert("rules".to_owned(), Value::Array(item.rules.iter().map(rule_params).collect()));
    }
    Value::Object(out)
}

/// Gives `item` another field, as the Data field list of Edit Data Graphic's table does: a Color by Value item starts again with a row for each value the field holds, and
/// the other types keep what they have.
pub(crate) fn retarget(item: &mut Item, field: &str, fields: &[PageField]) {
    item.field = field.to_owned();
    if item.kind != ItemType::ColorByValue {
        return;
    }
    item.coloring = ColoringMethod::Unique;
    let (values, numeric) =
        label_in(field).and_then(|label| fields.iter().find(|f| f.label == label)).map(|f| (f.values.clone(), f.numeric)).unwrap_or_default();
    (item.assignments, item.other_assignments) = starting_tables(values, numeric);
}

/// A rule: its operator and as many operands as the operator compares with.
fn rule_params(rule: &Rule) -> Value {
    let operand = |o: &Option<Operand>| o.as_ref().map_or(Value::Null, |o| json!({"kind": o.kind.word(), "value": o.text}));
    let mut operands = vec![operand(&rule.first), operand(&rule.second)];
    operands.truncate(rule.operator.operands());
    if operands.is_empty() { json!({"operator": rule.operator.word()}) } else { json!({"operator": rule.operator.word(), "operands": operands}) }
}

fn assignment_params(row: &Assignment) -> Value {
    let text = row.text_color.as_deref().unwrap_or("default");
    let mut out = match &row.matches {
        Matches::Value(value) => json!({"value": value, "text_color": text}),
        Matches::Range { from, to } => json!({"from": from, "to": to, "text_color": text}),
    };
    // A row with no colour sends no fill, and a unique-value row says null.
    if !row.fill.is_empty() {
        out["fill"] = json!(row.fill);
    } else if matches!(row.matches, Matches::Value(_)) {
        out["fill"] = Value::Null;
    }
    out
}

pub(crate) fn label_text(text: &str, t: &Tokens) -> RichText {
    RichText::new(text).font(theme::font(size::LABEL)).color(t.text)
}

pub(crate) fn heading(ui: &mut Ui, t: &Tokens, text: &str) {
    ui.add_space(2.0);
    ui.label(RichText::new(text).font(theme::font(size::LABEL)).color(t.text_dim));
}

/// A caption and, beside it, what `add` draws.
pub(crate) fn captioned(ui: &mut Ui, t: &Tokens, caption: &str, add: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(CAPTION_W, ROW_H), Sense::hover());
        ui.painter().with_clip_rect(rect).text(pos2(rect.left(), rect.center().y), Align2::LEFT_CENTER, caption, theme::font(size::LABEL), t.text);
        add(ui);
    });
}

/// A drop-down list named `name` (its element, and its name for a screen reader is `spoken`): it shows `shown`, its entries are `(element, caption, chosen)`. → the entry pressed.
pub(crate) fn list(
    ui: &mut Ui,
    name: &str,
    spoken: &str,
    shown_text: &str,
    entries: &[(String, String, bool)],
    width: f32,
    seen: &mut Seen,
) -> Option<usize> {
    let mut picked = None;
    let font = theme::font(size::LABEL);
    // Tall enough for every style of a data bar and of Text at once.
    let combo = egui::ComboBox::from_id_salt(name).selected_text(RichText::new(shown_text).font(font.clone())).width(width).height(600.0);
    let out = combo.show_ui(ui, |ui| {
        for (n, (element, caption, chosen)) in entries.iter().enumerate() {
            let resp = ui.selectable_label(*chosen, RichText::new(caption).font(font.clone()));
            seen.push((element.clone(), resp.rect, true));
            if resp.clicked() {
                picked = Some(n);
            }
        }
    });
    let enabled = ui.is_enabled();
    out.response.widget_info(|| egui::WidgetInfo {
        current_text_value: Some(shown_text.to_owned()),
        ..egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, spoken)
    });
    seen.push((name.to_owned(), out.response.rect, enabled));
    picked
}

/// A button of the dialog.
pub(crate) fn button(ui: &mut Ui, name: &str, caption: &str, enabled: bool, seen: &mut Seen) -> bool {
    let resp = ui.add_enabled(enabled, egui::Button::new(RichText::new(caption).font(theme::font(size::LABEL))).min_size(vec2(72.0, 24.0)));
    seen.push((name.to_owned(), resp.rect, enabled));
    resp.clicked()
}

/// The Data field row: the fields of the page, and More Fields... after them.
fn field_row(ui: &mut Ui, t: &Tokens, d: &mut DataGraphicItemDialog, seen: &mut Seen, press: &mut Press) {
    captioned(ui, t, tl!("Data field"), |ui| {
        let mut entries: Vec<(String, String, bool)> =
            d.fields.iter().enumerate().map(|(n, f)| (format!("dgitem.field.{n}"), f.label.clone(), braced(&f.label) == d.field)).collect();
        entries.push(("dgitem.field.more".to_owned(), tl!("More Fields...").to_owned(), false));
        let shown_text = if d.field.is_empty() { tl!("(choose a field)").to_owned() } else { shown(field_caption(&d.field), 48) };
        let live = d.index.is_none();
        let Some(picked) = ui.add_enabled_ui(live, |ui| list(ui, "dgitem.field", tl!("Data field"), &shown_text, &entries, 220.0, seen)).inner else {
            return;
        };
        match d.fields.get(picked).map(|f| braced(&f.label)) {
            Some(field) => d.set_field(field),
            None => press.fields = Some(ItemTarget::DataField),
        }
        press.changed = true;
    });
}

/// The Displayed as row: the four types.
fn type_row(ui: &mut Ui, t: &Tokens, d: &mut DataGraphicItemDialog, seen: &mut Seen, press: &mut Press) {
    captioned(ui, t, tl!("Displayed as"), |ui| {
        let entries: Vec<_> =
            ItemType::ALL.iter().map(|k| (format!("dgitem.type.{}", k.word()), shown_caption(k.caption()).to_owned(), *k == d.kind)).collect();
        if let Some(kind) =
            list(ui, "dgitem.type", tl!("Displayed as"), shown_caption(d.kind.caption()), &entries, 220.0, seen).and_then(|n| ItemType::ALL.get(n))
        {
            d.set_kind(*kind);
            press.changed = true;
        }
    });
}

/// The Style row of the three types that draw something.
fn style_row(ui: &mut Ui, t: &Tokens, d: &mut DataGraphicItemDialog, seen: &mut Seen, press: &mut Press) {
    let Some(held) = d.draft().map(|draft| draft.item.style.clone()) else { return };
    let kind = d.kind;
    let styles: Vec<String> = offered_styles(kind, &held).into_iter().map(str::to_owned).collect();
    captioned(ui, t, tl!("Style"), |ui| {
        let entries: Vec<_> = styles.iter().map(|s| (format!("dgitem.style.{}", slug(s)), item_word(s).to_owned(), *s == held)).collect();
        if let Some(style) = list(ui, "dgitem.style", tl!("Style"), item_word(&held), &entries, 220.0, seen).and_then(|n| styles.get(n)) {
            d.set_style(style);
            press.changed = true;
        }
    });
}

/// The Details list: the settings of the style, each value changed in place.
fn details_part(ui: &mut Ui, t: &Tokens, d: &mut DataGraphicItemDialog, seen: &mut Seen, press: &mut Press) {
    heading(ui, t, tl!("Details"));
    let details = d.draft().map(|draft| draft.item.details.clone()).unwrap_or_default();
    if details.is_empty() {
        ui.label(label_text(tl!("This style has no settings."), t));
        return;
    }
    for (at, (name, value)) in details.iter().enumerate() {
        captioned(ui, t, item_word(name), |ui| detail_value(ui, t, DetailValue { d, at, name, value }, seen, press));
    }
}

/// The value of one detail: a list where the engine's tables of the style know the choices, else a box that a click turns into an
/// edit box.
fn detail_value(ui: &mut Ui, t: &Tokens, detail: DetailValue<'_>, seen: &mut Seen, press: &mut Press) {
    let DetailValue { d, at, name, value } = detail;
    let element = format!("dgitem.detail.{at}");
    if d.kind == ItemType::DataBar && bar_styles::field_number(name).is_some() {
        field_value(ui, FieldValue { d, at, name, value, element: &element }, seen, press);
        return;
    }
    let listed = definition::detail_choices(d.kind, name);
    if !listed.is_empty() {
        let entries: Vec<_> =
            listed.iter().enumerate().map(|(n, c)| (format!("{element}.choice.{n}"), item_word(c).to_owned(), *c == value)).collect();
        if let Some(choice) = list(ui, &element, item_word(name), item_word(value), &entries, 160.0, seen).and_then(|n| listed.get(n))
            && let Some(detail) = d.item_mut().and_then(|i| i.details.get_mut(at))
        {
            detail.1 = (*choice).to_owned();
            d.error = None;
            press.changed = true;
        }
        return;
    }
    if matches!(d.editing, Some(Editing::Detail { at: held, .. }) if held == at) {
        let mut focus = d.focus;
        let mut done = false;
        if let Some(detail) = d.drafts.get_mut(place_of(d.kind)).and_then(|draft| draft.item.details.get_mut(at)) {
            done = edit_box(
                ui,
                EditBox {
                    name: &format!("{element}.edit"),
                    spoken: item_word(name),
                    text: &mut detail.1,
                    limit: MAX_VALUE_CHARS,
                    width: 160.0,
                    focus: &mut focus,
                },
                seen,
            );
        }
        d.focus = focus;
        if done {
            d.commit_editing();
            press.changed = true;
        }
        return;
    }
    let said = detail_shown(d.kind, name, value);
    let (rect, resp) = ui.allocate_exact_size(vec2(168.0, ROW_H - 2.0), Sense::click());
    widgets::name_button(&resp, true, &format!("{}: {}", item_word(name), said));
    ui.painter().rect(rect, CornerRadius::same(2), t.input_fill, Stroke::new(1.0, t.input_border), StrokeKind::Inside);
    let clipped = ui.painter().with_clip_rect(rect.shrink(2.0));
    clipped.text(pos2(rect.left() + 6.0, rect.center().y), Align2::LEFT_CENTER, shown(&said, 64), theme::font(size::LABEL), t.text);
    seen.push((element, rect, true));
    if resp.clicked() {
        d.commit_editing();
        d.editing = Some(Editing::Detail { at, before: value.to_owned() });
        d.focus = true;
        d.error = None;
        press.changed = true;
    }
}

/// The list of a Field 2 to Field 5 of a data bar that draws several values: \[Not used\] and the fields of the page.
fn field_value(ui: &mut Ui, field: FieldValue<'_>, seen: &mut Seen, press: &mut Press) {
    let FieldValue { d, at, name, value, element } = field;
    let values: Vec<String> = std::iter::once(bar_styles::NOT_USED.to_owned()).chain(d.fields.iter().map(|f| braced(&f.label))).collect();
    let entries: Vec<_> =
        values.iter().enumerate().map(|(n, v)| (format!("{element}.choice.{n}"), shown_value(field_caption(v)).to_owned(), v == value)).collect();
    let held = shown(shown_value(field_caption(value)), 48);
    if let Some(chosen) = list(ui, element, item_word(name), &held, &entries, 160.0, seen).and_then(|n| values.get(n))
        && let Some(detail) = d.item_mut().and_then(|i| i.details.get_mut(at))
    {
        detail.1.clone_from(chosen);
        d.error = None;
        press.changed = true;
    }
}

/// The operand `which` of rule `rule`: its Value list, or the box, or nothing more while the calendar is open.
fn operand_box(ui: &mut Ui, d: &mut DataGraphicItemDialog, rule: usize, which: usize, placeholder: &str, seen: &mut Seen, press: &mut Press) {
    let element = format!("dgitem.rule.{rule}.value{}", which + 1);
    let spoken = filled(tl!("Rule {number} {part}"), &[("number", &(rule + 1).to_string()), ("part", placeholder)]);
    match d.editing {
        Some(Editing::Operand { rule: r, which: w, .. }) if r == rule && w == which => {
            let mut focus = d.focus;
            let mut done = false;
            if let Some(Some(operand)) = d.operand_mut(rule, which) {
                done = edit_box(
                    ui,
                    EditBox {
                        name: &format!("{element}.edit"),
                        spoken: &spoken,
                        text: &mut operand.text,
                        limit: MAX_VALUE_CHARS,
                        width: 120.0,
                        focus: &mut focus,
                    },
                    seen,
                );
            }
            d.focus = focus;
            if done {
                d.commit_editing();
                press.changed = true;
            }
        }
        _ => {
            let held = d.operand(rule, which).filter(|o| !o.text.is_empty()).map(operand_caption);
            let mut routes: Vec<(String, String, Route)> = Vec::with_capacity(5);
            if let Some(current) = &held {
                routes.push((format!("{element}.current"), shown(current, 48), Route::Keep));
            }
            for (word, caption, route) in [
                ("enter_value", tl!("Enter a value"), Route::Value),
                ("enter_date", tl!("Enter a date..."), Route::Date),
                ("enter_expression", tl!("Enter an expression"), Route::Expression),
                ("more_fields", tl!("More Fields..."), Route::Field),
            ] {
                routes.push((format!("{element}.{word}"), caption.to_owned(), route));
            }
            let entries: Vec<(String, String, bool)> = routes.iter().map(|(e, c, route)| (e.clone(), c.clone(), *route == Route::Keep)).collect();
            let shown_text = held.as_deref().map_or_else(|| placeholder.to_owned(), |h| shown(h, 24));
            if let Some(route) = list(ui, &element, &spoken, &shown_text, &entries, 120.0, seen).and_then(|n| routes.get(n)).map(|r| r.2) {
                d.take_route(rule, which, route);
                if route == Route::Field {
                    press.fields = Some(ItemTarget::Operand { rule, which });
                }
                press.changed = true;
            }
        }
    }
}

/// A drawing of the stencil's set `style` showing icon `number`, its page fitted to it. `None` where the master cannot be dropped (a stencil not loaded yet).
fn stencil_icon_page(style: &str, number: usize) -> Option<Document> {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).ok()?;
    let page = session.document()?.first_foreground_page()?.id;
    let master = format!("icon-sets.{}", slug(style));
    let dropped = session.execute("shape.drop", &json!({"master": master, "page": page, "x": 4.0, "y": 4.0})).ok()?;
    let id = crate::answer::id_of(&dropped, "id")?;
    let row = if style == "Filled circles" { "DataIcon" } else { "DisplayIcon" };
    session.execute("shapedata.set", &json!({"id": id, "page": page, "values": [{"row": row, "value": number.to_string()}]})).ok()?;
    session.execute("page.fit_to_drawing", &json!({"page": page})).ok()?;
    session.document().cloned()
}

/// The picture of icon `number` (1 to 5) of the set `style`: the engine's own drawing of the set, or the stencil's master with its row that says which icon shows, drawn with its page
/// `pixels` across and cut to what is drawn. `None` where it cannot be drawn.
fn icon_image(style: &str, number: usize, pixels: u32) -> Option<ColorImage> {
    let doc = own_icon_page(style, number).or_else(|| stencil_icon_page(style, number))?;
    let doc = &doc;
    let page = doc.first_foreground_page()?.id;
    let (width, height) = page_paper_size(doc, page)?;
    let view = View::fit_page(doc, page, f64::from(pixels) / width.max(height))?;
    let rendered = Renderer::new().render(doc, page, &view);
    let size = [usize::try_from(rendered.width).ok()?, usize::try_from(rendered.height).ok()?];
    if rendered.rgba_premul.len() != size[0].checked_mul(size[1])?.checked_mul(4)? {
        return None;
    }
    let image = ColorImage::from_rgba_premultiplied(size, &rendered.rgba_premul);
    Some(trimmed(image))
}

/// The picture cut to the smallest rectangle that holds every pixel that is not the paper's, which its first pixel gives: the page keeps a margin round the drawing that is wider than an
/// icon. A picture of paper alone is kept whole.
fn trimmed(image: ColorImage) -> ColorImage {
    let [width, height] = image.size;
    let Some(paper) = image.pixels.first().copied() else { return image };
    let (mut left, mut top, mut right, mut bottom) = (width, height, 0, 0);
    for (y, row) in image.pixels.chunks_exact(width.max(1)).enumerate() {
        for (x, _) in row.iter().enumerate().filter(|(_, pixel)| **pixel != paper) {
            left = left.min(x);
            top = top.min(y);
            right = right.max(x + 1);
            bottom = bottom.max(y + 1);
        }
    }
    if left >= right || top >= bottom {
        return image;
    }
    image.region_by_pixels([left, top], [right - left, bottom - top])
}

/// The picture of an icon of the set, or its number where there is no picture.
fn paint_icon(ui: &mut Ui, t: &Tokens, rect: Rect, icons: &mut Icons, style: &str, number: usize) {
    let scale = ui.ctx().pixels_per_point();
    // The icon is about a third of its page: five times the box leaves it about twice the box's size once it is cut out.
    let pixels = (ICON * scale * 5.0).round().clamp(64.0, 512.0) as u32;
    match icons.picture(ui.ctx(), style, number, pixels) {
        Some(texture) => {
            let drawn = texture.size_vec2();
            let room = rect.shrink(2.0);
            let fit = (room.width() / drawn.x.max(1.0)).min(room.height() / drawn.y.max(1.0));
            let at = Rect::from_center_size(rect.center(), drawn * fit);
            ui.painter().rect_filled(rect, CornerRadius::same(2), t.input_fill);
            ui.painter().image(texture.id(), at, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), t.picture_tint);
        }
        None => {
            ui.painter().rect(rect, CornerRadius::same(2), t.input_fill, Stroke::new(1.0, t.input_border), StrokeKind::Inside);
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, number.to_string(), theme::font(size::LABEL), t.text);
        }
    }
}

/// Writes a colour into a row: the fill, or the text's, where `None` is Use Default.
fn set_colour(d: &mut DataGraphicItemDialog, row: Option<usize>, of_text: bool, word: Option<String>) {
    let Some(n) = row else { return };
    let Some(item) = d.item_mut() else { return };
    let Some(held) = item.assignments.get_mut(n) else { return };
    match (of_text, word) {
        (true, word) => held.text_color = word,
        (false, Some(word)) => held.fill = word,
        // A fill always has a colour.
        (false, None) => return,
    }
    d.error = None;
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/data/graphic_item/tests.rs"]
mod tests;
