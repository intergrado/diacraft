//! The lines over the table of results: the scenario, the level, the length and how the run ended, what can be done with them, the tabs and the notes of the run.

use diacraft_engine::simulation::{Cell, Ended, Limit, TableName};
use diacraft_i18n::{filled, reason, text, tl};
use egui::{Align, Label, Layout, Response, RichText, ScrollArea, Sense, Ui, WidgetInfo, vec2};
use serde_json::json;

use super::data::ResultsData;
use super::{cells, heading};
use crate::app::DiacraftApp;
use crate::features::comments as comments_ui;
use crate::features::simulation::level_choice::name_of;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, label_colour, paint_button_bg};

/// The most height of the list of notes, in points.
const NOTES_H: f32 = 66.0;
const TAB_H: f32 = 22.0;

impl DiacraftApp {
    /// The lines above the table.
    pub(super) fn simulation_results_head(&mut self, ui: &mut Ui, t: &Tokens, data: &ResultsData) {
        self.results_summary_line(ui, t, data);
        self.results_old_line(ui, t);
        self.results_question(ui, t);
        self.results_tabs(ui, t, data);
        self.results_notes(ui, t, data);
    }

    /// The scenario, the level, the length of the run and how it ended.
    pub(super) fn results_summary_words(&self, data: &ResultsData) -> String {
        let Some(run) = self.ui.simulation.run.as_ref() else { return String::new() };
        // i18n: In the line above the results of a simulation: the run used no scenario.
        let scenario = run.scenario.clone().unwrap_or_else(|| tl!("No scenario").to_owned());
        let results = data.results();
        let length = cells::shown(&Cell::Time(results.at.in_unit(data.unit)), data.unit);
        // i18n: In the line above the results of a simulation: how long the run lasted on its own clock. {time} is such as "2 h".
        let length = filled(tl!("Length {time}"), &[("time", &length)]);
        let parts = [scenario, text(name_of(run.level)).to_owned(), length, results.ended.map(ended_words).unwrap_or_default().to_owned()];
        parts.into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" · ")
    }

    fn results_summary_line(&mut self, ui: &mut Ui, t: &Tokens, data: &ResultsData) {
        let words = self.results_summary_words(data);
        let can_export = self.can_export_results();
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // i18n: The button that asks for a file and writes the results of a simulation to it.
                let export = comments_ui::text_button(ui, t, tl!("Export..."), can_export);
                self.note("simulation.results.export", export.rect, can_export);
                if export.clicked() {
                    self.export_simulation_results(ui.ctx());
                }
                // i18n: The button that puts the rows of the results of a simulation on the clipboard.
                let copy = comments_ui::text_button(ui, t, tl!("Copy"), true);
                self.note("simulation.results.copy", copy.rect, true);
                if copy.clicked() {
                    self.copy_simulation_results(ui.ctx());
                }
                let label = Label::new(RichText::new(&words).font(theme::font(size::LABEL)).color(t.text)).truncate();
                let response = ui.with_layout(Layout::left_to_right(Align::Center), |ui| ui.add(label)).inner;
                self.note("simulation.results.summary", response.rect, true);
            });
        });
    }

    /// After an edit the numbers are of the drawing as it was: said, with a button that runs it again.
    fn results_old_line(&mut self, ui: &mut Ui, t: &Tokens) {
        if !self.ui.simulation.run.as_ref().is_some_and(|run| self.is_old(run)) {
            return;
        }
        ui.horizontal(|ui| {
            let words = RichText::new(tl!("The drawing has changed since this run.")).font(theme::font(size::LABEL)).color(t.notice_text);
            ui.add(Label::new(words).wrap());
            // i18n: The button that runs a simulation again, after the drawing has changed.
            let again = comments_ui::text_button(ui, t, tl!("Run again"), true);
            self.note("simulation.results.runAgain", again.rect, true);
            if again.clicked() {
                self.execute_or_say("window.simulationRun", &json!({"action": "start"}));
                ui.ctx().request_repaint();
            }
        });
    }

    /// Before an export of a run that the drawing has moved on from: Export anyway, or Cancel. Escape cancels.
    fn results_question(&mut self, ui: &mut Ui, t: &Tokens) {
        if !self.ui.simulation.results.is_asking {
            return;
        }
        // i18n: Asked before the results of a simulation are exported after the drawing was changed: the export runs the drawing as it is now.
        let question = tl!("The drawing has changed since this run, so the file would hold other numbers. Export it as it is now?");
        ui.add(Label::new(RichText::new(question).font(theme::font(size::LABEL)).color(t.text)).wrap());
        let mut answer = None;
        ui.horizontal(|ui| {
            // i18n: The answer that exports the results of a simulation although the drawing has changed.
            let go = comments_ui::text_button(ui, t, tl!("Export anyway"), true);
            self.note("simulation.results.ask.export", go.rect, true);
            let cancel = comments_ui::text_button(ui, t, tl!("Cancel"), true);
            self.note("simulation.results.ask.cancel", cancel.rect, true);
            if go.clicked() {
                answer = Some(true);
            }
            if cancel.clicked() || widgets::take_escape(ui.ctx(), false) {
                answer = Some(false);
            }
        });
        match answer {
            Some(true) => self.ask_for_results_file(ui.ctx()),
            Some(false) => self.ui.simulation.results.is_asking = false,
            None => {}
        }
    }

    /// A tab for each table there is, and the button that folds the notes out.
    fn results_tabs(&mut self, ui: &mut Ui, t: &Tokens, data: &ResultsData) {
        let front = self.ui.simulation.results.front().map(|table| table.name);
        let mut chosen = None;
        ui.horizontal(|ui| {
            for table in &data.tables {
                if results_tab(ui, t, table.name, front == Some(table.name), self) {
                    chosen = Some(table.name);
                }
            }
            if !data.notes.is_empty() {
                ui.add_space(12.0);
                let count = data.notes.len().to_string();
                // i18n: The button that folds out what a person should know of a run of a simulation. {count} is how many notes there are.
                let words = filled(tl!("Notes ({count})"), &[("count", &count)]);
                let button = comments_ui::text_button(ui, t, &words, true);
                self.note("simulation.results.notes", button.rect, true);
                if button.clicked() {
                    self.ui.simulation.results.is_notes_open = !self.ui.simulation.results.is_notes_open;
                    ui.ctx().request_repaint();
                }
            }
        });
        if let Some(table) = chosen {
            self.ui.simulation.results.choose(table);
            ui.ctx().request_repaint();
        }
    }

    /// The notes, when they are folded out. A note about a shape shows it.
    fn results_notes(&mut self, ui: &mut Ui, t: &Tokens, data: &ResultsData) {
        if !self.ui.simulation.results.is_notes_open {
            return;
        }
        let mut chosen = None;
        ScrollArea::vertical().id_salt("simulation_results_notes").max_height(NOTES_H).auto_shrink([false, true]).show(ui, |ui| {
            for note in &data.notes {
                let words = RichText::new(reason(&note.words)).font(theme::font(size::LABEL)).color(t.text);
                let sense = if note.shape.is_some() { Sense::click() } else { Sense::hover() };
                if ui.add(Label::new(words).wrap().sense(sense)).clicked() {
                    chosen = note.shape;
                }
            }
        });
        if let Some((page, id)) = chosen {
            self.show_the_shape(page, id);
        }
    }
}

/// The tab of one table. → whether it was pressed.
fn results_tab(ui: &mut Ui, t: &Tokens, table: TableName, is_front: bool, app: &mut DiacraftApp) -> bool {
    let words = heading::tab(table);
    let width = widgets::text_width(ui, words, &theme::font(size::LABEL)) + 18.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, TAB_H), Sense::click());
    response.widget_info(|| WidgetInfo::selected(egui::Role::Tab, true, is_front, words));
    paint_tab(ui, t, &response, is_front, words);
    app.note(format!("simulation.results.tab.{}", table.words().to_lowercase()), rect, true);
    response.clicked()
}

fn paint_tab(ui: &Ui, t: &Tokens, response: &Response, is_front: bool, words: &str) {
    let rect = response.rect;
    paint_button_bg(ui, rect, response, true, is_front, t, 3);
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, words, theme::font(size::LABEL), label_colour(t, true));
    if is_front {
        ui.painter().hline(rect.x_range().shrink(4.0), rect.bottom() - 1.0, egui::Stroke::new(2.0, t.accent));
    }
}

/// How a run ended, as the line above the table says it.
fn ended_words(ended: Ended) -> &'static str {
    match ended {
        // i18n: How a run of a simulation ended, in the line above its results.
        Ended::Done => tl!("Ended when nothing was left to do"),
        // i18n: How a run of a simulation ended: it came to the end of the time that it was given.
        Ended::Duration => tl!("Ended at the duration"),
        // i18n: How a run of a simulation ended: a person pressed Stop.
        Ended::Stopped => tl!("Ended by Stop"),
        // i18n: How a run of a simulation ended: it made the most tokens that a run makes. A token stands for one case that goes through the process.
        Ended::Limit(Limit::Tokens) => tl!("Ended at the limit of tokens"),
        // i18n: How a run of a simulation ended: it took the most steps that a run takes.
        Ended::Limit(Limit::Events) => tl!("Ended at the limit of steps"),
        // i18n: How a run of a simulation ended: it lasted the longest that a run lasts.
        Ended::Limit(Limit::Time) => tl!("Ended at the limit of time"),
    }
}
