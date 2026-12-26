//! Types and Units: how a column's values become shape data. The dialog is a draft over Column Settings (`column_settings.rs`): its OK hands the choice to the draft of
//! that dialog, which sends it with `data.columns` when its own OK is pressed, and its Cancel discards it.
//!
//! **Which fields are live** follows the type chosen, at once (the table). A greyed list says None, but Duration units says Days, and Calendar is empty while the type is a
//! string. The Calendar and the Language boxes are the Define Shape Data dialog's.
//!
//! **The Type list follows the column**: the type the column has in the drawing comes first, marked "(default)", and the others follow in alphabetical order.
//! Choosing another type moves nothing in the list while the dialog is open. The order of the units is the reference's. **Provisional** until their codes are read: the three
//! angle forms, which are listed greyed (`diacraft_engine::data_units`).

mod typing;

pub(super) use typing::Typing;

use std::sync::Arc;

use diacraft_engine::data_units::{DEFAULT_DURATION_UNIT, DURATION_UNITS, DataUnit, NUMBER_UNITS, UnitCode};
use diacraft_engine::doc::data_sets::{Column, ColumnType};
use diacraft_engine::draw::shapedata::offered_calendars;
use diacraft_i18n::{Lang, context_text, current, nc_, tc, tl};
use egui::{Context, Id, Key, Modifiers, RichText, Ui, WidgetInfo, vec2};
use serde_json::{Value, json};

use super::currency_names::{currencies, finds, state_name};
use crate::app::DiacraftApp;
use crate::dialogs::shape_data::{CalendarBox, calendar_combo, calendar_shown};
use crate::window::language_list::{LanguageBox, find_box, language_box, languages, searched_box};
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::menu_scroll::{self, Keys};

/// The types the Type list offers every column, in alphabetical order; the column's own comes before them ([`offered_types`]).
const TYPES: [ColumnType; 6] =
    [ColumnType::Boolean, ColumnType::Currency, ColumnType::Date, ColumnType::Duration, ColumnType::Number, ColumnType::String];

/// What a greyed list says, and the first entry of Measurement units.
const NONE: &str = nc_!("data.units", "None");

/// The room the popup of a list has, so that all the units show at once on a window tall enough.
const POPUP_H: f32 = 520.0;

/// Which fields of the dialog are live for a type (the table; the two list types read a language, as their shape data types do).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Live {
    units: bool,
    duration: bool,
    currency: bool,
    calendar: bool,
    language: bool,
    hyperlink: bool,
}

/// The Types and Units dialog, while it is open.
pub(super) struct TypesUnits {
    /// The line of Column Settings it is for.
    pub line: usize,
    /// The column's name, as Column Settings shows it.
    column: String,
    /// The type the column has in the drawing, which the Type list names first.
    own: ColumnType,
    pub draft: Typing,
    calendars: Vec<(u32, String)>,
    languages: Arc<Vec<(String, String)>>,
    /// The entries of the Currency list, and the language they are named and ordered in.
    currencies: (Lang, Arc<Vec<(&'static str, &'static str)>>),
    /// What is typed in the Language list's find box.
    filter: String,
    /// What is typed in the Currency list's find box.
    currency_filter: String,
}

/// What the dialog was told in a frame.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Outcome {
    Open,
    Chosen,
    Cancelled,
}

/// A box that holds a list: its name among the elements and for assistive technology, what it says, whether it applies (one that does not is greyed) and its width.
struct ListBox<'a> {
    name: &'static str,
    label: &'a str,
    shown: &'a str,
    enabled: bool,
    width: f32,
}

type Seen = Vec<(String, egui::Rect, bool)>;

impl TypesUnits {
    /// The dialog for the column of line `line`, which Column Settings calls `name`, showing `draft`. `held` is the column as the drawing has it: its type is the one the Type list names
    /// first, and its calendar is offered beside Gregorian.
    pub(super) fn new(line: usize, name: &str, draft: Typing, held: &Column) -> TypesUnits {
        TypesUnits {
            line,
            column: name.to_owned(),
            own: held.kind,
            draft,
            calendars: offered_calendars(held.calendar).into_iter().map(|(code, name)| (code, name.to_owned())).collect(),
            languages: Arc::new(languages()),
            currencies: (current(), Arc::new(currencies())),
            filter: String::new(),
            currency_filter: String::new(),
        }
    }

    /// Makes the Currency list anew when the window's language is another than the one it was made in.
    fn relist(&mut self) {
        if self.currencies.0 != current() {
            self.currencies = (current(), Arc::new(currencies()));
        }
    }

    /// What the Measurement units box says.
    fn units_shown(&self) -> String {
        match self.draft.unit.as_deref().filter(|_| live(self.draft.kind).units) {
            None => NONE.to_owned(),
            Some(code) => unit_name(&NUMBER_UNITS, code),
        }
    }

    /// What the Duration units box says.
    fn duration_shown(&self) -> String {
        let code = if live(self.draft.kind).duration { self.draft.duration.as_str() } else { DEFAULT_DURATION_UNIT };
        unit_name(&DURATION_UNITS, code)
    }

    /// What the Currency box says: the name of the currency in the window's language.
    fn currency_shown(&self) -> String {
        if !live(self.draft.kind).currency {
            return NONE.to_owned();
        }
        let found = self.currencies.1.iter().find(|(code, _)| *code == self.draft.currency);
        found.map_or_else(|| self.draft.currency.clone(), |(_, name)| (*name).to_owned())
    }

    /// What the window state says of the Currency box, in English in every language.
    fn currency_said(&self) -> String {
        if live(self.draft.kind).currency { state_name(&self.draft.currency) } else { NONE.to_owned() }
    }

    /// What the Calendar box says.
    fn calendar_words(&self) -> String {
        if live(self.draft.kind).calendar {
            calendar_shown(&self.calendars, self.draft.calendar)
        } else if self.draft.kind == ColumnType::String {
            String::new()
        } else {
            NONE.to_owned()
        }
    }

    /// What the Language box says.
    fn language_shown(&self) -> String {
        if !live(self.draft.kind).language {
            return NONE.to_owned();
        }
        let found = self.languages.iter().find(|(tag, _)| *tag == self.draft.language);
        found.map_or_else(|| self.draft.language.clone(), |(_, name)| name.clone())
    }

    /// What the window state says of the dialog: the type, what each box says and which of them are live.
    pub(super) fn state(&self) -> Value {
        let live = live(self.draft.kind);
        json!({
            "type": self.draft.kind.word(),
            "units": self.units_shown(),
            "durationUnits": self.duration_shown(),
            "currency": self.currency_said(),
            "calendar": self.calendar_words(),
            "language": self.language_shown(),
            "hyperlink": live.hyperlink && self.draft.hyperlink,
            "live": {
                "units": live.units,
                "durationUnits": live.duration,
                "currency": live.currency,
                "calendar": live.calendar,
                "language": live.language,
                "hyperlink": live.hyperlink,
            },
        })
    }

    fn type_row(&mut self, ui: &mut Ui, t: &Tokens, width: f32, seen: &mut Seen) {
        ui.label(words(tl!("Type")).color(t.text));
        let own = self.own;
        let shown = type_words(self.draft.kind, own);
        let kind = &mut self.draft.kind;
        list_box(ui, &ListBox { name: "types.type", label: tl!("Type"), shown: &shown, enabled: true, width }, seen, |ui, seen| {
            for offered in offered_types(own) {
                if entry(ui, format!("types.type.{}", offered.word()), &type_words(offered, own), *kind == offered, true, seen) {
                    *kind = offered;
                }
            }
        });
        ui.end_row();
    }

    fn units_row(&mut self, ui: &mut Ui, t: &Tokens, width: f32, seen: &mut Seen) {
        ui.label(words(tl!("Measurement units")).color(t.text));
        let shown = self.units_shown();
        let enabled = live(self.draft.kind).units;
        let unit = &mut self.draft.unit;
        let this = ListBox { name: "types.units", label: tl!("Measurement units"), shown: drawn(&shown), enabled, width };
        list_box(ui, &this, seen, |ui, seen| {
            for (at, offered) in NUMBER_UNITS.iter().enumerate() {
                let (code, known) = match offered.code {
                    UnitCode::Plain => (None, true),
                    UnitCode::Code(code) => (Some(code), true),
                    UnitCode::Unknown => (None, false),
                };
                let chosen = known && unit.as_deref() == code;
                if entry(ui, format!("types.units.{at}"), context_text("unit", offered.name), chosen, known, seen) {
                    *unit = code.map(str::to_owned);
                }
            }
        });
        ui.end_row();
    }

    fn duration_row(&mut self, ui: &mut Ui, t: &Tokens, width: f32, seen: &mut Seen) {
        ui.label(words(tl!("Duration units")).color(t.text));
        let shown = self.duration_shown();
        let enabled = live(self.draft.kind).duration;
        let duration = &mut self.draft.duration;
        let this = ListBox { name: "types.duration", label: tl!("Duration units"), shown: drawn(&shown), enabled, width };
        list_box(ui, &this, seen, |ui, seen| {
            for (at, offered) in DURATION_UNITS.iter().enumerate() {
                let UnitCode::Code(code) = offered.code else { continue };
                if entry(ui, format!("types.duration.{at}"), context_text("unit", offered.name), duration.eq_ignore_ascii_case(code), true, seen) {
                    code.clone_into(duration);
                }
            }
        });
        ui.end_row();
    }

    fn currency_row(&mut self, ui: &mut Ui, t: &Tokens, width: f32, seen: &mut Seen) {
        ui.label(words(tl!("Currency")).color(t.text));
        let shown = self.currency_shown();
        let enabled = live(self.draft.kind).currency;
        let currencies = Arc::clone(&self.currencies.1);
        let (chosen, filter) = (&mut self.draft.currency, &mut self.currency_filter);
        let this = ListBox { name: "types.currency", label: tl!("Currency"), shown: drawn(&shown), enabled, width };
        let out = searched_box(ui, (this.name, this.shown), this.enabled, this.width, |ui, opened| {
            currency_entries(ui, &currencies, chosen, filter, opened, seen);
        });
        note_list_box(&out, &this, seen);
        ui.end_row();
    }

    fn calendar_row(&mut self, ui: &mut Ui, t: &Tokens, width: f32, seen: &mut Seen) {
        ui.label(words(tl!("Calendar")).color(t.text));
        let enabled = live(self.draft.kind).calendar;
        let this = CalendarBox {
            name: "types.calendar",
            calendars: &self.calendars,
            chosen: enabled.then_some(self.draft.calendar),
            shown: drawn(&self.calendar_words()).to_owned(),
            enabled,
            width,
        };
        if let Some(code) = calendar_combo(ui, &this, seen) {
            self.draft.calendar = code;
        }
        ui.end_row();
    }

    fn language_row(&mut self, ui: &mut Ui, t: &Tokens, width: f32, seen: &mut Seen) {
        ui.label(words(tl!("Language")).color(t.text));
        let enabled = live(self.draft.kind).language;
        let this = LanguageBox {
            name: "types.language",
            languages: &self.languages,
            kept: [Some(&self.draft.language), None],
            chosen: Some(if enabled { self.draft.language.as_str() } else { context_text("data.units", NONE) }),
            enabled,
            width,
            caption: None,
        };
        if let Some(tag) = language_box(ui, &this, &mut self.filter, seen) {
            self.draft.language = tag;
        }
        ui.end_row();
    }

    fn hyperlink_row(&mut self, ui: &mut Ui, t: &Tokens, seen: &mut Seen) {
        ui.label(words(tl!("Hyperlink")).color(t.text));
        let enabled = live(self.draft.kind).hyperlink;
        let mut on = enabled && self.draft.hyperlink;
        let tick = ui.add_enabled(enabled, egui::Checkbox::new(&mut on, ""));
        tick.widget_info(|| WidgetInfo::selected(egui::Role::CheckBox, enabled, on, tl!("Hyperlink")));
        seen.push(("types.hyperlink".to_owned(), tick.rect, enabled));
        if tick.changed() {
            self.draft.hyperlink = on;
        }
        ui.end_row();
    }
}

impl DiacraftApp {
    /// Draws Types and Units over the window. → what it was told.
    pub(super) fn types_units_dialog(&mut self, ctx: &Context, t: Tokens, d: &mut TypesUnits) -> Outcome {
        let width = (crate::dialog_room(ctx).width() - 80.0).clamp(300.0, 440.0);
        let box_w = (width - 150.0).max(130.0);
        let mut outcome = Outcome::Open;
        // A list that is open closes on Escape in the frame it is pressed, before the dialog could see it: whether one is open is asked before the dialog is drawn.
        let list_open = egui::Popup::is_any_open(ctx);
        if !list_open && ctx.memory(|m| m.focused().is_none()) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            outcome = Outcome::Chosen;
        }
        let mut seen = Seen::new();
        d.relist();
        let modal = crate::modal(ctx, Id::unique("types_and_units_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(words(tl!("Types and Units")).font(theme::font(size::TAB + 1.0)).color(t.text));
            // i18n: under the title of Types and Units: {name} is the column the dialog is for
            let column = tl!("Column: {name}").replace("{name}", &diacraft_engine::shown(&d.column, 60));
            ui.add(egui::Label::new(words(column).color(t.text_dim)).truncate());
            ui.add_space(8.0);
            egui::Grid::new("types_and_units").num_columns(2).spacing(vec2(10.0, 6.0)).show(ui, |ui| {
                d.type_row(ui, &t, box_w, &mut seen);
                d.units_row(ui, &t, box_w, &mut seen);
                d.duration_row(ui, &t, box_w, &mut seen);
                d.currency_row(ui, &t, box_w, &mut seen);
                d.calendar_row(ui, &t, box_w, &mut seen);
                d.language_row(ui, &t, box_w, &mut seen);
                d.hyperlink_row(ui, &t, &mut seen);
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                crate::window::widgets::dialog_help(ui, "types_and_units", None);
                for (label, name, then) in [(tl!("OK"), "types.ok", Outcome::Chosen), (tl!("Cancel"), "types.cancel", Outcome::Cancelled)] {
                    let button = ui.add(egui::Button::new(words(label)).min_size(vec2(84.0, 26.0)));
                    seen.push((name.to_owned(), button.rect, true));
                    if button.clicked() {
                        outcome = then;
                    }
                }
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !list_open && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            outcome = Outcome::Cancelled;
        }
        outcome
    }
}

/// What the Type list and its box call `kind` for a column whose own type is `own`.
fn type_words(kind: ColumnType, own: ColumnType) -> String {
    let name = match kind {
        // i18n: the data type of a column, text
        ColumnType::String => tl!("String"),
        // i18n: the data type of a column, true or false
        ColumnType::Boolean => tl!("Boolean"),
        ColumnType::Currency => tl!("Currency"),
        ColumnType::Date => tl!("Date"),
        ColumnType::Duration => tl!("Duration"),
        // i18n: the data type of a column, in the Type list of Types and Units
        ColumnType::Number => tc!("data.type", "Number"),
        ColumnType::FixedList => tl!("Fixed list"),
        ColumnType::VariableList => tl!("Variable list"),
    };
    // i18n: a type in the Type list: {name} is the type the column has in the drawing
    if kind == own { tl!("{name} (default)").replace("{name}", name) } else { name.to_owned() }
}

/// The types the Type list offers a column whose own type is `own`, in its order: its own, and then the others by name. A list type, which only a file gives a column, is offered to
/// the column that has it (ours).
fn offered_types(own: ColumnType) -> impl Iterator<Item = ColumnType> {
    std::iter::once(own).chain(TYPES.into_iter().filter(move |kind| *kind != own))
}

/// The words a units list gives the unit `code`, or the code where it names none of them (a unit a file gave).
fn unit_name(list: &[DataUnit], code: &str) -> String {
    let found = list.iter().find(|u| matches!(u.code, UnitCode::Code(c) if c.eq_ignore_ascii_case(code)));
    found.map_or_else(|| code.to_owned(), |u| context_text("unit", u.name).to_owned())
}

/// What a box says, as the window draws it: the word of a greyed box in its language, anything else as it is.
fn drawn(value: &str) -> &str {
    if value == NONE { context_text("data.units", NONE) } else { value }
}

fn live(kind: ColumnType) -> Live {
    Live {
        units: kind == ColumnType::Number,
        duration: kind == ColumnType::Duration,
        currency: kind == ColumnType::Currency,
        calendar: kind == ColumnType::Date,
        language: matches!(kind, ColumnType::String | ColumnType::FixedList | ColumnType::VariableList | ColumnType::Date),
        hyperlink: kind == ColumnType::String,
    }
}

fn words(text: impl Into<String>) -> RichText {
    RichText::new(text).font(theme::font(size::LABEL))
}

/// Draws a list box. `entries` draws the rows of its popup.
fn list_box(ui: &mut Ui, this: &ListBox<'_>, seen: &mut Seen, entries: impl FnOnce(&mut Ui, &mut Seen)) {
    let out = ui
        .add_enabled_ui(this.enabled, |ui| {
            let combo = egui::ComboBox::from_id_salt(this.name).selected_text(words(this.shown)).width(this.width).height(POPUP_H);
            combo.show_ui(ui, |ui| entries(ui, seen))
        })
        .inner;
    note_list_box(&out.response, this, seen);
}

/// Names the closed box of a list for assistive technology and notes it among the elements.
fn note_list_box(response: &egui::Response, this: &ListBox<'_>, seen: &mut Seen) {
    response.widget_info(|| {
        let mut info = WidgetInfo::labeled(egui::Role::ComboBox, this.enabled, this.label);
        info.current_text_value = Some(this.shown.to_owned());
        info
    });
    seen.push((this.name.to_owned(), response.rect, this.enabled));
}

/// The open Currency list: the find box and under it the entries it keeps, the chosen one marked. `opened` says the list opened in this frame: the box then takes the
/// keyboard and the chosen entry comes into view.
fn currency_entries(
    ui: &mut Ui,
    currencies: &[(&'static str, &'static str)],
    chosen: &mut String,
    filter: &mut String,
    opened: bool,
    seen: &mut Seen,
) {
    // i18n: the hint of the box that narrows the list of currencies in Types and Units
    find_box(ui, "types.currency", tl!("Find a currency"), filter, opened, seen);
    let kept: Vec<_> = currencies.iter().filter(|&&(code, name)| finds(filter, code, name)).collect();
    if kept.is_empty() {
        let said = ui.label(words(tl!("No matches")));
        seen.push(("types.currency.nothing".to_owned(), said.rect, true));
        return;
    }
    let mut picked = false;
    let area = egui::ScrollArea::vertical().id_salt(("types.currency", "list")).max_height(220.0);
    menu_scroll::list(ui, "currencies", Keys::Own, area, |ui| {
        for (code, name) in kept {
            let row = ui.add(egui::Button::selectable(chosen.as_str() == *code, words(*name)).min_size(vec2(230.0, 18.0)));
            seen.push((format!("types.currency.{code}"), row.rect, true));
            if opened && chosen.as_str() == *code {
                row.scroll_to_me(Some(egui::Align::Center));
            }
            if row.clicked() {
                (*code).clone_into(chosen);
                picked = true;
            }
        }
    });
    if picked {
        filter.clear();
        ui.close();
    }
}

/// One row of a list's popup. → whether it was pressed.
fn entry(ui: &mut Ui, name: String, text: &str, chosen: bool, enabled: bool, seen: &mut Seen) -> bool {
    let row = ui.add_enabled(enabled, egui::Button::selectable(chosen, words(text)).min_size(vec2(160.0, 18.0)));
    seen.push((name, row.rect, enabled));
    row.clicked()
}
