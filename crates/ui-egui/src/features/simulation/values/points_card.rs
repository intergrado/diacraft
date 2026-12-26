//! The card of a user distribution: a table of values and their shares, their sum and whether only the values written are drawn. Two columns pasted into it fill the table.

mod row;

use diacraft_i18n::{Format, tl, tn};
use egui::{Context, Event, Id, Rect, RichText, TextEdit, Ui, vec2};
use serde_json::{Value, json};

use row::Row;

use super::Key;
use super::numbers::{json_of, read, show};
use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};

/// The most points a user distribution has.
const MOST_POINTS: usize = 1_000;

/// The name of the card in `ui.elements`.
const NAME: &str = "simulation.points";

/// The height of one row of the table.
const ROW_H: f32 = 24.0;

/// The card while it is open.
pub(in crate::features::simulation) struct PointsCard {
    pub(super) generation: u64,
    pub(super) page: u32,
    pub(super) ids: Vec<u32>,
    pub(super) key: Key,
    pub(super) unit: String,
    pub(super) rows: Vec<Row>,
    pub(super) discrete: bool,
    /// Why nothing was written, said over the buttons.
    pub(super) error: Option<String>,
}

/// What the table drew, to be told to `ui.elements`.
type Seen = Vec<(String, Rect)>;

impl PointsCard {
    /// The card for the value `value` of the shapes `ids`, whose points it shows. Any other value gives two empty rows.
    pub(super) fn of(value: Option<&Value>, at: (u64, u32, &[u32]), key: Key, unit: &str, format: &Format) -> PointsCard {
        let (generation, page, ids) = at;
        let points = value.and_then(|value| value["points"].as_array());
        let number = |point: &Value, word: &str, times: f64| point[word].as_f64().map(|number| show(format, number * times)).unwrap_or_default();
        let mut rows: Vec<Row> = points
            .into_iter()
            .flatten()
            .take(MOST_POINTS)
            .map(|point| Row { value: number(point, "value", 1.0), share: number(point, "probability", 100.0) })
            .collect();
        if rows.is_empty() {
            rows = vec![Row::default(), Row::default()];
        }
        let discrete = value.is_some_and(|value| value["discrete"] == true);
        PointsCard { generation, page, ids: ids.to_vec(), key, unit: unit.to_owned(), rows, discrete, error: None }
    }

    /// The sum of the shares that are numbers, in percent.
    pub(super) fn sum(&self, format: &Format) -> f64 {
        self.rows.iter().filter_map(|row| read(format, &row.share)).sum()
    }

    /// Fills the table with the two columns of `text`: a value and a share in each line. A first line that holds no number is a heading.
    /// Shares that sum to 1 at most, none with a percent sign, are fractions and become percent.
    pub(super) fn paste(&mut self, text: &str, format: &Format) {
        let mut lines = text.lines().map(str::trim).filter(|line| !line.is_empty()).peekable();
        if lines.peek().is_some_and(|first| {
            columns_of(first, format).is_none_or(|(value, share)| read(format, share).is_none() || read(format, value).is_none())
        }) {
            lines.next();
        }
        let mut rows = Vec::new();
        for line in lines {
            let Some((value, share)) = columns_of(line, format) else {
                // i18n: In the card of a list of values with their shares: a pasted line that does not hold two numbers. {line} is the line.
                self.error = Some(tl!("This line does not hold a value and a share: {line}").replace("{line}", line));
                return;
            };
            if rows.len() >= MOST_POINTS {
                // i18n: In the card of a list of values with their shares, when more lines are pasted than it takes.
                self.error = Some(tl!("A user distribution has at most 1,000 points.").to_owned());
                return;
            }
            rows.push(Row { value: value.to_owned(), share: share.to_owned() });
        }
        if rows.is_empty() {
            return;
        }
        self.rows = rows;
        self.fractions_to_percent(format);
        self.error = None;
    }

    fn fractions_to_percent(&mut self, format: &Format) {
        let has_sign = self.rows.iter().any(|row| row.share.trim_end().ends_with('%'));
        let all_read = self.rows.iter().all(|row| read(format, &row.share).is_some());
        if has_sign || !all_read || self.sum(format) > 1.001 {
            return;
        }
        for row in &mut self.rows {
            if let Some(share) = read(format, &row.share) {
                row.share = show(format, share * 100.0);
            }
        }
    }

    /// What `simulation.set` takes: the points of the rows that are not empty. → the words for a row that holds no two numbers.
    pub(super) fn value(&self, format: &Format) -> Result<Value, String> {
        let points = self
            .rows
            .iter()
            .enumerate()
            .filter(|(_, row)| !row.is_empty())
            .map(|(at, row)| {
                let both = read(format, &row.value).zip(read(format, &row.share));
                // i18n: In the card of a list of values with their shares. {row} is the number of the row.
                let words = || tl!("Row {row} does not hold a value and a share.").replace("{row}", &(at + 1).to_string());
                both.map(|(value, share)| json!({"value": json_of(value), "probability": share / 100.0})).ok_or_else(words)
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(json!({"distribution": "user", "points": points, "discrete": self.discrete, "unit": self.unit}))
    }
}

impl DiacraftApp {
    /// Draws the card, writes it on OK and takes it away on Cancel and Escape.
    pub(crate) fn points_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut card) = self.ui.simulation.points.take() else { return };
        if card.generation != self.ui.generation {
            return;
        }
        let format = self.simulation_numbers();
        if let Some(pasted) = take_pasted_columns(ctx) {
            card.paste(&pasted, &format);
        }
        let mut seen = Seen::new();
        let width = (crate::dialog_room(ctx).width() - 60.0).clamp(200.0, 340.0);
        let modal = crate::modal(ctx, Id::unique("user_distribution_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            content(ui, &t, &mut card, &format, &mut seen)
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect) in seen {
            self.note(name, rect, true);
        }
        let (ok, cancel) = modal.inner;
        if cancel || crate::window::widgets::take_escape(ctx, self.ui.menu_was_open) {
            return;
        }
        let ok = ok || crate::window::widgets::take_default_enter(ctx, self.ui.menu_was_open);
        if ok && self.write_points_card(&mut card, &format) {
            return;
        }
        self.ui.simulation.points = Some(card);
    }

    /// Writes the points of the card as one step. → whether they were taken; else the card says why.
    fn write_points_card(&mut self, card: &mut PointsCard, format: &Format) -> bool {
        let written = card.value(format).and_then(|value| self.write_value(card.key, value, card.page, &card.ids));
        match written {
            Ok(()) => true,
            Err(why) => {
                card.error = Some(why);
                false
            }
        }
    }
}

/// The value and the share of one pasted line: parted by a tab or a semicolon, else by a comma where the comma is no decimal sign, else by spaces.
fn columns_of<'a>(line: &'a str, format: &Format) -> Option<(&'a str, &'a str)> {
    let decimal_is_comma = read(format, "0,5").is_some_and(|half| (half - 0.5).abs() < 1e-9);
    let part = |at: char| line.split_once(at).map(|(value, share)| (value.trim(), share.trim()));
    part('\t')
        .or_else(|| part(';'))
        .or_else(|| (!decimal_is_comma).then(|| part(',')).flatten())
        .or_else(|| line.split_once(char::is_whitespace).map(|(value, share)| (value.trim(), share.trim())))
        .filter(|(value, share)| !value.is_empty() && !share.is_empty())
}

fn table_row(ui: &mut Ui, at: usize, row: &mut Row, seen: &mut Seen) -> (bool, bool) {
    let mut removed = false;
    let mut changed = false;
    ui.horizontal(|ui| {
        // i18n: The share, in percent, of a value in a list of values with how likely each is.
        for (word, label, text) in [("value", tl!("Value"), &mut row.value), ("share", tl!("Share"), &mut row.share)] {
            let out = ui.add(TextEdit::singleline(text).desired_width(90.0).char_limit(40).font(theme::font(size::LABEL)));
            changed |= out.changed();
            let said = format!("{label} {}", at + 1);
            out.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, &said));
            seen.push((format!("{NAME}.{word}.{at}"), out.rect));
        }
        ui.label(RichText::new("%").font(theme::font(size::LABEL)));
        let button = ui.add(egui::Button::new(RichText::new("\u{00d7}").font(theme::font(size::LABEL))));
        // i18n: A button in a row of a table: takes the row out.
        let words = tl!("Remove Row");
        crate::window::widgets::name_button(&button, true, words);
        seen.push((format!("{NAME}.remove.{at}"), button.rect));
        removed = button.clicked();
    });
    (removed, changed)
}

fn table(ui: &mut Ui, card: &mut PointsCard, height: f32, seen: &mut Seen) {
    ui.horizontal(|ui| {
        let head = |ui: &mut Ui, words: &str| ui.add_sized(vec2(98.0, 18.0), egui::Label::new(RichText::new(words).font(theme::font(size::LABEL))));
        head(ui, &tl!("Value ({unit})").replace("{unit}", super::distribution::unit_name(&card.unit)));
        head(ui, tl!("Share"));
    });
    let (mut removed, mut changed) = (None, false);
    crate::card_scroll(height).id_salt("simulation_points").auto_shrink([false, true]).show_rows(ui, ROW_H, card.rows.len(), |ui, shown| {
        for at in shown {
            let Some(row) = card.rows.get_mut(at) else { continue };
            let (gone, typed) = table_row(ui, at, row, seen);
            changed |= typed;
            removed = removed.or(gone.then_some(at));
        }
    });
    if let Some(at) = removed.filter(|at| *at < card.rows.len()) {
        card.rows.remove(at);
        changed = true;
    }
    if changed {
        card.error = None;
    }
}

/// The text pasted into the card when it holds two columns, taken out of the frame's input so that no box takes it too.
fn take_pasted_columns(ctx: &Context) -> Option<String> {
    ctx.input_mut(|input| {
        let found = input.events.iter().position(|event| matches!(event, Event::Paste(text) if text.contains('\n') || text.contains('\t')))?;
        match input.events.remove(found) {
            Event::Paste(text) => Some(text),
            _ => None,
        }
    })
}

/// The help button, OK and Cancel. → whether OK and whether Cancel was pressed.
fn buttons(ui: &mut Ui, seen: &mut Seen) -> (bool, bool) {
    ui.horizontal(|ui| {
        crate::window::widgets::dialog_help(ui, "user_distribution", None);
        let button = |words| egui::Button::new(RichText::new(words).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0));
        let save = ui.add(button(tl!("OK")));
        let close = ui.add(button(tl!("Cancel")));
        seen.push((format!("{NAME}.ok"), save.rect));
        seen.push((format!("{NAME}.cancel"), close.rect));
        (save.clicked(), close.clicked())
    })
    .inner
}

/// The body of the card. → whether OK and whether Cancel was pressed.
fn content(ui: &mut Ui, t: &Tokens, card: &mut PointsCard, format: &Format, seen: &mut Seen) -> (bool, bool) {
    // i18n: The title of the card of a list of values with their shares, from which a time is drawn.
    ui.label(RichText::new(tl!("User Distribution")).font(theme::font(size::TAB + 1.0)).color(t.text));
    // i18n: A line of the card of a list of values with their shares.
    let help = RichText::new(tl!("Paste two columns, of values and shares, to fill the table.")).font(theme::font(size::LABEL)).color(t.text_dim);
    ui.add(egui::Label::new(help).wrap());
    table(ui, card, (crate::dialog_room(ui.ctx()).height() - 260.0).clamp(80.0, 320.0), seen);
    // i18n: A button: adds a row to a table of values with their shares.
    let add = ui.add_enabled(card.rows.len() < MOST_POINTS, egui::Button::new(RichText::new(tl!("Add Row")).font(theme::font(size::LABEL))));
    seen.push((format!("{NAME}.add"), add.rect));
    if add.clicked() {
        card.rows.push(Row::default());
    }
    let sum = tl!("The shares add up to {sum} %.").replace("{sum}", &show(format, card.sum(format)));
    let points = u64::try_from(card.rows.iter().filter(|row| !row.is_empty()).count()).unwrap_or(u64::MAX);
    ui.label(RichText::new(format!("{sum} {}", tn!(points, "{n} point.", "{n} points."))).font(theme::font(size::LABEL)).color(t.text));
    seen.push((format!("{NAME}.sum"), ui.min_rect()));
    // i18n: A tick box of a list of values with their shares: a time is then one of the values written, never a value between two.
    let discrete = ui.checkbox(&mut card.discrete, RichText::new(tl!("Discrete: only the values written")).font(theme::font(size::LABEL)));
    seen.push((format!("{NAME}.discrete"), discrete.rect));
    if let Some(error) = &card.error {
        ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
    }
    ui.add_space(6.0);
    buttons(ui, seen)
}
