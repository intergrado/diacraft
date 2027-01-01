//! The card of a scenario's settings (`window.scenarioSettings`): its boxes, what OK writes of them and what refuses one.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};

use diacraft_engine::{EngineError, Result};
use diacraft_i18n::{filled, tl};
use egui::{Align, Context, Id, Layout, Rect, Response, RichText, TextEdit, Ui, vec2};
use jiff::civil::{Date, Time};
use serde_json::{Map, Value, json};

use super::duration::{DurationDraft, UNITS, unit_name, unit_word};
use crate::app::DiacraftApp;
use crate::commands::bad;
use crate::commands::refusal::refusal_words;
use crate::help::ScreenTips as _;
use crate::insert::screen_tip::line_feeds;
use crate::panes::measure::universal;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets;

const ID: &str = "window.scenarioSettings";
/// The longest run and warm-up, in seconds: 36,500 days.
const LONGEST: f64 = 36_500.0 * 86_400.0;
/// The most replications of a scenario.
const MOST_REPLICATIONS: u32 = 1_000;
/// The width of the captions at the left of the boxes.
const CAPTION: f32 = 110.0;

/// The card while it is open.
pub(crate) struct ScenarioCard {
    generation: u64,
    scenario: String,
    /// What the card showed when it opened: OK writes only what differs from it.
    held: Draft,
    draft: Draft,
    /// What the scenario holds and no run uses, by the words of `simulation.scenario`.
    kept: Vec<String>,
    /// The names of the drawing's other scenarios, none of which this one may take.
    others: Vec<String>,
    refusal: Option<Refusal>,
    /// Whether the name box takes the keyboard in the next frame.
    focus: bool,
}

/// What the boxes hold.
#[derive(Clone, Debug, PartialEq)]
struct Draft {
    name: String,
    description: String,
    author: String,
    version: String,
    start_date: String,
    start_time: String,
    duration: DurationDraft,
    warm_up: DurationDraft,
    time_unit: &'static str,
    currency: String,
    seed: String,
    replications: String,
}

/// What the rows of the card draw with.
struct Rows<'a> {
    t: &'a Tokens,
    /// The width of the room of a box.
    width: f32,
    refused: Option<Refusal>,
    /// Where each box and button is, for a test and a program.
    seen: Vec<(String, Rect)>,
}

/// A box that was refused, or "" for the card as a whole, and why.
type Refusal = (&'static str, String);

impl DiacraftApp {
    /// Opens the card of `scenario`, or of the one the pane shows, or else of the first that holds no results of a run.
    pub(crate) fn open_scenario_card(&mut self, scenario: Option<&str>) -> Result<()> {
        self.commit_pending_text();
        let listed = self.execute("simulation.scenarios", &json!({}))?;
        if let Some(why) = listed["unreadable"].as_str() {
            return Err(bad(ID, why));
        }
        let all = listed["scenarios"].as_array().map(Vec::as_slice).unwrap_or_default();
        let runnable = all.iter().find(|one| one["output_of"].is_null());
        let chosen = scenario.map(str::to_owned).or_else(|| self.ui.simulation.scenario.clone());
        let id = chosen
            .or_else(|| runnable.and_then(|one| one["scenario"].as_str().map(str::to_owned)))
            .ok_or_else(|| EngineError::Disabled { cmd: ID.to_owned(), reason: "This drawing has no scenario yet.".to_owned() })?;
        let said = self.execute("simulation.scenario", &json!({"scenario": id}))?;
        if !said["output_of"].is_null() {
            let name = said["name"].as_str().unwrap_or_default();
            return Err(bad(ID, format!("{name} holds the results of a run. Choose another scenario.")));
        }
        let draft = draft_of(&said);
        let rest = all.iter().filter(|one| one["scenario"].as_str() != Some(id.as_str()));
        let others = rest.filter_map(|one| one["name"].as_str().map(str::to_owned)).collect();
        let kept = said["kept"].as_array().into_iter().flatten().filter_map(|word| word.as_str().map(str::to_owned)).collect();
        let held = draft.clone();
        self.ui.scenario_card =
            Some(ScenarioCard { generation: self.ui.generation, scenario: id, held, draft, kept, others, refusal: None, focus: true });
        Ok(())
    }

    /// Takes the card away; what was typed in it is dropped.
    pub(crate) fn close_scenario_card(&mut self) {
        self.ui.scenario_card = None;
    }

    /// What `window.state` tells of the card.
    pub(crate) fn scenario_card_state(&self) -> Value {
        self.ui.scenario_card.as_ref().map_or(Value::Null, |card| {
            let draft = &card.draft;
            let time = |time: &DurationDraft| json!({"number": universal(&time.number), "unit": time.unit});
            let (at, why) = card.refusal.as_ref().map_or((None, None), |(at, why)| (Some(*at), Some(why.as_str())));
            json!({
                "scenario": card.scenario, "name": draft.name, "description": draft.description, "author": draft.author, "version": draft.version,
                "startDate": draft.start_date, "startTime": draft.start_time, "duration": time(&draft.duration), "warmUp": time(&draft.warm_up),
                "timeUnit": draft.time_unit, "currency": draft.currency, "seed": draft.seed, "replications": draft.replications,
                "kept": card.kept, "error": why, "errorAt": at,
            })
        })
    }

    /// Draws the card, writes it on OK and takes it away on Cancel and Escape.
    pub(crate) fn scenario_settings_card(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut card) = self.ui.scenario_card.take() else { return };
        if card.generation != self.ui.generation {
            return;
        }
        let screen = crate::dialog_room(ctx);
        let width = (screen.width() - 60.0).clamp(300.0, 460.0);
        let mut rows = Rows { t: &t, width: width - CAPTION - 30.0, refused: card.refusal.clone(), seen: Vec::new() };
        let before = card.draft.clone();
        let (mut ok, mut cancel) = (false, false);
        let modal = crate::modal(ctx, Id::unique("scenario_settings_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            // i18n: The heading of the card in which the settings of a scenario of a simulation are changed.
            crate::window::widgets::dialog_title(ui, &t, tl!("Scenario Settings"));
            ui.add_space(6.0);
            let room = (screen.height() - 150.0).max(120.0);
            // The bar is drawn wherever the pointer is, so that nothing of the card is hidden without a sign.
            ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
            crate::card_scroll(room).id_salt("scenario_settings").show(ui, |ui| {
                text_boxes(ui, &mut card, &mut rows);
                self.settings_times(ui, &mut card, &mut rows);
                self.number_boxes(ui, &mut card, &mut rows);
            });
            refusal_under(ui, &mut rows, "");
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                widgets::dialog_help(ui, "scenario_settings", None);
                let button = |label| egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0));
                let save = ui.add(button(tl!("OK")));
                let close = ui.add(button(tl!("Cancel")));
                rows.seen.push(("scenarioset.ok".to_owned(), save.rect));
                rows.seen.push(("scenarioset.cancel".to_owned(), close.rect));
                (ok, cancel) = (save.clicked(), close.clicked());
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect) in rows.seen {
            self.note(name, rect, true);
        }
        if card.draft != before {
            card.refusal = None;
        }
        if cancel || widgets::take_escape(ctx, self.ui.menu_was_open) {
            return;
        }
        // A box of one line gives up the keyboard on Enter, so that OK takes it; the description keeps it for a new line.
        let ok = ok || widgets::take_default_enter(ctx, self.ui.menu_was_open);
        if ok && self.write_scenario_card(&mut card) {
            return;
        }
        self.ui.scenario_card = Some(card);
    }

    /// Writes what the card changed, as one step, and none when nothing changed. → whether the card may close: a refused box keeps it open.
    fn write_scenario_card(&mut self, card: &mut ScenarioCard) -> bool {
        let mut params = match changes(&card.held, &card.draft, &card.others) {
            Ok(changes) => changes,
            Err(refusal) => {
                card.refusal = Some(refusal);
                return false;
            }
        };
        if params.is_empty() {
            return true;
        }
        params.insert("scenario".to_owned(), json!(card.scenario));
        match self.execute("simulation.scenario_set", &Value::Object(params)) {
            Ok(_) => true,
            Err(why) => {
                card.refusal = Some(("", refusal_words(&why)));
                false
            }
        }
    }

    /// Start, duration, warm-up and the unit of the times.
    fn settings_times(&mut self, ui: &mut Ui, card: &mut ScenarioCard, rows: &mut Rows<'_>) {
        // i18n: A box of a scenario's settings: the date on which a simulated run begins.
        row(ui, rows, tl!("Start date"), |ui, rows, caption| {
            let draft = &mut card.draft.start_date;
            text_box(
                ui,
                rows,
                "startDate",
                TextEdit::singleline(&mut *draft).desired_width(120.0).hint_text(tl!("YYYY-MM-DD")).char_limit(10),
                caption,
            );
            let button = ui.add(egui::Button::new("...").min_size(vec2(24.0, 20.0)));
            widgets::name_button(&button, true, tl!("Pick a date"));
            rows.seen.push(("scenarioset.startPick".to_owned(), button.rect));
            let button = button.screen_tip(tl!("Pick a date"));
            let chosen = Date::strptime("%Y-%m-%d", draft.trim()).ok();
            if let Some(day) = self.date_popup(ui, rows.t, &button, Id::unique("scenario_start_picker"), chosen) {
                *draft = day.to_string();
            }
        });
        refusal_under(ui, rows, "startDate");
        // i18n: A box of a scenario's settings: the time of day at which a simulated run begins.
        row(ui, rows, tl!("Start time"), |ui, rows, caption| {
            let edit = TextEdit::singleline(&mut card.draft.start_time).desired_width(80.0).hint_text(tl!("HH:MM")).char_limit(8);
            text_box(ui, rows, "startTime", edit, caption);
        });
        refusal_under(ui, rows, "startTime");
        // i18n: A box of a scenario's settings: how long a simulated run lasts, a number and a unit of time.
        duration_row(ui, rows, tl!("Duration"), "duration", &mut card.draft.duration);
        under(ui, tl!("Without a duration a run ends when nothing is left to do."), rows.t.text_dim);
        // i18n: A box of a scenario's settings: the first part of a simulated run, of which nothing is counted.
        duration_row(ui, rows, tl!("Warm-up"), "warmUp", &mut card.draft.warm_up);
        // i18n: A box of a scenario's settings: the unit of the times of a simulation, such as minutes or hours.
        row(ui, rows, tl!("Time unit"), |ui, rows, caption| unit_combo(ui, rows, "timeUnit", &mut card.draft.time_unit, caption));
        under(ui, tl!("Existing times keep their meaning. The cost per time unit is worked out again."), rows.t.text_dim);
    }

    /// The currency, the seed, the replications and what the scenario holds and no run uses.
    fn number_boxes(&mut self, ui: &mut Ui, card: &mut ScenarioCard, rows: &mut Rows<'_>) {
        // i18n: A box of a scenario's settings: the currency of its costs, three letters such as USD.
        row(ui, rows, tl!("Currency"), |ui, rows, caption| {
            text_box(ui, rows, "currency", TextEdit::singleline(&mut card.draft.currency).desired_width(60.0).char_limit(8), caption);
        });
        refusal_under(ui, rows, "currency");
        // i18n: A box of a scenario's settings: the number from which the random numbers of a run are made.
        row(ui, rows, tl!("Seed"), |ui, rows, caption| {
            text_box(ui, rows, "seed", TextEdit::singleline(&mut card.draft.seed).desired_width(140.0).char_limit(20), caption);
            // i18n: A button: takes a new random number as the seed of a scenario.
            let button = ui.button(tl!("New seed"));
            rows.seen.push(("scenarioset.newSeed".to_owned(), button.rect));
            if button.clicked() {
                card.draft.seed = self.new_seed().to_string();
            }
        });
        refusal_under(ui, rows, "seed");
        under(ui, tl!("The same seed gives the same result."), rows.t.text_dim);
        // i18n: A box of a scenario's settings: how many runs a later comparison of scenarios makes.
        row(ui, rows, tl!("Replications"), |ui, rows, caption| {
            text_box(ui, rows, "replications", TextEdit::singleline(&mut card.draft.replications).desired_width(60.0).char_limit(6), caption);
        });
        refusal_under(ui, rows, "replications");
        under(ui, tl!("Kept for a later comparison of scenarios. A run runs once."), rows.t.text_dim);
        if !card.kept.is_empty() {
            let list: Vec<&str> = card.kept.iter().map(|word| kept_words(word)).collect();
            ui.add_space(6.0);
            // i18n: What a scenario of a simulation holds that no run uses, listed by kind, such as "calendars, requests".
            let line = filled(tl!("Held and not used: {list}."), &[("list", &list.join(", "))]);
            ui.add(egui::Label::new(RichText::new(line).font(theme::font(size::LABEL - 1.0)).color(rows.t.text_dim)).wrap());
        }
    }

    /// A seed from the system's random numbers, from 1 to 999,999,999. The window's clocks are mixed in, as a web build has poor random numbers of its own.
    fn new_seed(&self) -> i64 {
        let mut hasher = RandomState::new().build_hasher();
        hasher.write_u128(self.clock.now().as_nanos());
        hasher.write_i64(self.session.now().unwrap_or(0));
        i64::try_from(hasher.finish() % 999_999_999).unwrap_or(0).saturating_add(1)
    }
}

/// The boxes of words: name, description, author and version.
fn text_boxes(ui: &mut Ui, card: &mut ScenarioCard, rows: &mut Rows<'_>) {
    let width = rows.width;
    // i18n: A box of a scenario's settings: its name.
    row(ui, rows, tl!("Name"), |ui, rows, caption| {
        let name = text_box(ui, rows, "name", TextEdit::singleline(&mut card.draft.name).desired_width(width).char_limit(255), caption);
        if std::mem::take(&mut card.focus) {
            name.request_focus();
        }
    });
    refusal_under(ui, rows, "name");
    // i18n: A box of a scenario's settings: words about it.
    row(ui, rows, tl!("Description"), |ui, rows, caption| {
        let edit = TextEdit::multiline(&mut card.draft.description).desired_rows(3).desired_width(width).char_limit(4_096);
        text_box(ui, rows, "description", edit, caption);
    });
    // i18n: A box of a scenario's settings: who made it.
    row(ui, rows, tl!("Author"), |ui, rows, caption| {
        text_box(ui, rows, "author", TextEdit::singleline(&mut card.draft.author).desired_width(width).char_limit(255), caption);
    });
    // i18n: A box of a scenario's settings: the version of the scenario.
    row(ui, rows, tl!("Version"), |ui, rows, caption| {
        text_box(ui, rows, "version", TextEdit::singleline(&mut card.draft.version).desired_width(width).char_limit(255), caption);
    });
}

/// A row of the card: the caption at the left and the boxes at its right, which take the caption as their name.
fn row(ui: &mut Ui, rows: &mut Rows<'_>, caption: &str, boxes: impl FnOnce(&mut Ui, &mut Rows<'_>, Id)) {
    let ink = rows.t.text;
    ui.horizontal(|ui| {
        let label = ui.allocate_ui_with_layout(vec2(CAPTION, 22.0), Layout::left_to_right(Align::Center), |ui| {
            ui.set_min_width(CAPTION);
            ui.add(egui::Label::new(RichText::new(caption).font(theme::font(size::LABEL)).color(ink)).wrap())
        });
        boxes(ui, rows, label.inner.id);
    });
}

/// A box that takes its name from the caption, noted as `scenarioset.<key>`.
fn text_box(ui: &mut Ui, rows: &mut Rows<'_>, key: &str, edit: TextEdit<'_>, caption: Id) -> Response {
    let edit = ui.add(edit.font(theme::font(size::LABEL))).labelled_by(caption);
    rows.seen.push((format!("scenarioset.{key}"), edit.rect));
    edit
}

fn duration_row(ui: &mut Ui, rows: &mut Rows<'_>, caption: &str, key: &'static str, time: &mut DurationDraft) {
    row(ui, rows, caption, |ui, rows, id| {
        text_box(ui, rows, key, TextEdit::singleline(&mut time.number).desired_width(80.0).char_limit(20), id);
        unit_combo(ui, rows, if key == "duration" { "durationUnit" } else { "warmUpUnit" }, &mut time.unit, id);
    });
    refusal_under(ui, rows, key);
}

fn unit_combo(ui: &mut Ui, rows: &mut Rows<'_>, key: &str, unit: &mut &'static str, caption: Id) {
    // The word by its value: the box holds its text while the list writes `unit`.
    let chosen = *unit;
    let combo = egui::ComboBox::from_id_salt(("scenario_unit", key)).selected_text(unit_name(chosen)).width(100.0).show_ui(ui, |ui| {
        for word in UNITS {
            let item = ui.selectable_value(unit, word, unit_name(word));
            rows.seen.push((format!("scenarioset.{key}.{word}"), item.rect));
        }
    });
    let shown = combo.response.labelled_by(caption);
    rows.seen.push((format!("scenarioset.{key}"), shown.rect));
}

/// A line of words under a box, lined up with the boxes.
fn under(ui: &mut Ui, words: &str, ink: egui::Color32) -> Response {
    ui.horizontal(|ui| {
        ui.add_space(CAPTION + ui.spacing().item_spacing.x);
        ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL - 1.0)).color(ink)).wrap())
    })
    .inner
}

/// Why the box of `key` was refused, under it, when it was; "" for the card as a whole.
fn refusal_under(ui: &mut Ui, rows: &mut Rows<'_>, key: &str) {
    let Some((_, why)) = rows.refused.as_ref().filter(|(at, _)| *at == key) else { return };
    let ink = rows.t.notice_text;
    let said = if key.is_empty() {
        ui.add(egui::Label::new(RichText::new(why).font(theme::font(size::LABEL)).color(ink)).wrap())
    } else {
        under(ui, why, ink)
    };
    let name = if key.is_empty() { "scenarioset.error".to_owned() } else { format!("scenarioset.{key}Error") };
    rows.seen.push((name, said.rect));
}

/// The boxes as what `simulation.scenario` says fills them.
fn draft_of(said: &Value) -> Draft {
    let text = |key: &str| line_feeds(said[key].as_str().unwrap_or_default());
    let time_unit = said["time_unit"].as_str().and_then(unit_word).unwrap_or("min");
    let start = said["start"].as_str().unwrap_or_default().trim_end_matches('Z');
    let (start_date, clock) = start.split_once('T').unwrap_or((start, ""));
    let start_time = clock.strip_suffix(":00").filter(|short| short.len() == 5).unwrap_or(clock);
    Draft {
        name: text("name"),
        description: text("description"),
        author: text("author"),
        version: text("version"),
        start_date: start_date.to_owned(),
        start_time: start_time.to_owned(),
        duration: DurationDraft::of(&said["duration"], time_unit),
        warm_up: DurationDraft::of(&said["warm_up"], time_unit),
        time_unit,
        currency: text("currency"),
        seed: said["seed"].as_i64().unwrap_or(0).to_string(),
        replications: said["replications"].as_u64().unwrap_or(1).to_string(),
    }
}

/// What OK writes of `draft` against `held`, by the keys of `simulation.scenario_set`, or the box that refuses and why.
fn changes(held: &Draft, draft: &Draft, others: &[String]) -> std::result::Result<Map<String, Value>, Refusal> {
    let mut out = Map::new();
    word_changes(held, draft, others, &mut out)?;
    time_changes(held, draft, &mut out)?;
    number_changes(held, draft, &mut out)?;
    Ok(out)
}

fn word_changes(held: &Draft, draft: &Draft, others: &[String], out: &mut Map<String, Value>) -> std::result::Result<(), Refusal> {
    if draft.name != held.name {
        let name = draft.name.trim();
        if name.is_empty() || name.chars().nth(255).is_some() {
            return Err(("name", tl!("A scenario's name has 1 to 255 characters.").to_string()));
        }
        let folded = name.to_lowercase();
        if let Some(taken) = others.iter().find(|other| other.to_lowercase() == folded) {
            // i18n: The name typed for a scenario of a simulation is that of another one of the drawing.
            return Err(("name", filled(tl!("Another scenario is named {name}."), &[("name", taken.as_str())])));
        }
        if name != held.name {
            out.insert("name".to_owned(), json!(name));
        }
    }
    let rows =
        [("description", &draft.description, &held.description), ("author", &draft.author, &held.author), ("version", &draft.version, &held.version)];
    for (key, now, was) in rows {
        if now != was {
            out.insert(key.to_owned(), json!(line_feeds(now)));
        }
    }
    Ok(())
}

fn time_changes(held: &Draft, draft: &Draft, out: &mut Map<String, Value>) -> std::result::Result<(), Refusal> {
    if (&draft.start_date, &draft.start_time) != (&held.start_date, &held.start_time) {
        out.insert("start".to_owned(), start_of(&draft.start_date, &draft.start_time)?);
    }
    let is_run_new = draft.duration != held.duration;
    if is_run_new {
        let fits = |time: &DurationDraft| time.seconds().is_some_and(|seconds| seconds > 0.0 && seconds <= LONGEST);
        if !draft.duration.is_empty() && !fits(&draft.duration) {
            return Err(("duration", tl!("A duration is above 0 and at most 36,500 days.").to_string()));
        }
        out.insert("duration".to_owned(), draft.duration.param());
    }
    let is_warm_up_new = draft.warm_up != held.warm_up;
    if is_warm_up_new {
        if !draft.warm_up.is_empty() && !draft.warm_up.seconds().is_some_and(|seconds| seconds <= LONGEST) {
            return Err(("warmUp", tl!("A time is from 0 to 36,500 days.").to_string()));
        }
        out.insert("warm_up".to_owned(), draft.warm_up.param());
    }
    // A file may hold a warm-up as long as the run: it is judged only when one of the two is changed.
    let lengths = draft.duration.seconds().zip(draft.warm_up.seconds());
    if (is_run_new || is_warm_up_new) && lengths.is_some_and(|(run, warm_up)| warm_up >= run) {
        return Err(("warmUp", tl!("The warm-up is as long as the run.").to_string()));
    }
    if draft.time_unit != held.time_unit {
        out.insert("time_unit".to_owned(), json!(draft.time_unit));
    }
    Ok(())
}

/// The start that the two boxes give: null for two empty ones, and midnight for a date without a time.
fn start_of(date: &str, time: &str) -> std::result::Result<Value, Refusal> {
    let (date, time) = (date.trim(), time.trim());
    if date.is_empty() {
        return if time.is_empty() { Ok(Value::Null) } else { Err(("startDate", tl!("A start needs a date.").to_string())) };
    }
    let no_date = || ("startDate", tl!("A date is written as year, month and day, such as 2026-03-04.").to_string());
    let day = Date::strptime("%Y-%m-%d", date).map_err(|_| no_date())?;
    let no_time = |_| ("startTime", tl!("A time is written as hours and minutes, such as 08:30.").to_string());
    let clock = match time {
        "" => Time::midnight(),
        _ => Time::strptime("%H:%M:%S", time).or_else(|_| Time::strptime("%H:%M", time)).map_err(no_time)?,
    };
    Ok(json!(format!("{day}T{clock}")))
}

fn number_changes(held: &Draft, draft: &Draft, out: &mut Map<String, Value>) -> std::result::Result<(), Refusal> {
    if draft.currency != held.currency {
        let code = draft.currency.trim().to_ascii_uppercase();
        if code.len() != 3 || !code.bytes().all(|letter| letter.is_ascii_uppercase()) {
            return Err(("currency", tl!("A currency is three letters from A to Z.").to_string()));
        }
        out.insert("currency".to_owned(), json!(code));
    }
    if draft.seed != held.seed {
        let seed = draft.seed.trim().parse::<i64>().map_err(|_| ("seed", tl!("A seed is a whole number.").to_string()))?;
        out.insert("seed".to_owned(), json!(seed));
    }
    if draft.replications != held.replications {
        let count = draft.replications.trim().parse::<u32>().ok().filter(|count| (1..=MOST_REPLICATIONS).contains(count));
        let count = count.ok_or_else(|| ("replications", tl!("Replications are a whole number from 1 to 1,000.").to_string()))?;
        out.insert("replications".to_owned(), json!(count));
    }
    Ok(())
}

/// The word of the window for a kind of value that a scenario holds and no run uses.
fn kept_words(word: &str) -> &str {
    match word {
        // i18n: A kind of value of a scenario that no run uses: the times at which something is open.
        "calendars" => tl!("calendars"),
        // i18n: A kind of value of a scenario that no run uses: what a result of a run is asked for.
        "requests" => tl!("requests"),
        // i18n: A kind of value of a scenario that no run uses: what another program added.
        "extensions" => tl!("extensions"),
        // i18n: A kind of value of a scenario that no run uses: named values of an element.
        "properties" => tl!("properties"),
        other => other,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/features/simulation/scenario/settings_card/tests.rs"]
mod tests;
