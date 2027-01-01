//! The panel of the results below the drawing: across the drawing area's width, over the External Data window, with its title running up its left edge and its Close
//! button at the top. The person drags its top edge to make it taller or shorter. What it shows is `results/content.rs`.

use egui::{Frame, Panel, Rect, Sense, Stroke, Ui, pos2, vec2};
use serde_json::json;

use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::panes::external_data::dock::title_fitting;
use crate::window::theme::Tokens;
use crate::window::widgets::{self, paint_button_bg};

/// The width of the strip that holds the Close button and the title.
const STRIP_W: f32 = 24.0;
const BUTTON: f32 = 20.0;
/// The height of the lines over the table with the headings and one row, and of eight rows with them.
const LEAST: f32 = 100.0;
const OPENS_AT: f32 = 266.0;
/// The room that the page tabs and the tabs of the drawing's views take over the panel.
const TABS_ROOM: f32 = 60.0;

impl DiacraftApp {
    /// The panel below the drawing, when it is shown. The first panel drawn at the bottom is the lowest (`app/panels_below.rs`). `band` is the height of the window's
    /// middle before any panel below the drawing: the drawing keeps a third of it at least.
    pub(crate) fn simulation_results_below(&mut self, ui: &mut Ui, t: Tokens, band: f32) {
        if !self.simulation_results_shown() {
            return;
        }
        self.refresh_simulation_results();
        let (first, least, most) = sizes(ui.available_height(), band);
        // i18n: The title of the panel below the drawing that shows the results of a simulation of a process.
        let title = diacraft_i18n::tl!("Simulation Results");
        let panel = Panel::bottom("simulation_results_below")
            .resizable(true)
            .default_size(first)
            .size_range(least..=most)
            .show_separator_line(false)
            .frame(Frame::new().fill(t.panel_fill))
            .show(ui, |ui| {
                let rect = ui.max_rect();
                ui.set_min_size(rect.size());
                let strip = Rect::from_min_size(rect.min, vec2(STRIP_W, rect.height()));
                self.simulation_results_content(ui, &t, Rect::from_min_max(pos2(strip.right() + 4.0, rect.top() + 2.0), rect.max));
                self.simulation_results_strip(ui, &t, strip, title);
            });
        // i18n: The name of the handle at the top edge of the results of a simulation, which makes the panel taller or shorter.
        widgets::name_resize_handle(ui, "simulation_results_below", diacraft_i18n::tl!("Resize the simulation results"));
        let rect = panel.response.rect;
        ui.painter().hline(rect.x_range(), rect.top(), Stroke::new(1.0, t.separator));
        self.ui.simulation.results.area = Some(rect);
        self.note("simulation.results", rect, true);
    }

    /// The strip at the left: the Close button, and the title running up under it.
    fn simulation_results_strip(&mut self, ui: &Ui, t: &Tokens, strip: Rect, title: &str) {
        ui.painter().rect_filled(strip, 0.0, t.panel_header_fill);
        ui.painter().vline(strip.right() - 0.5, strip.y_range(), Stroke::new(1.0, t.separator));
        let close = Rect::from_center_size(pos2(strip.center().x, strip.top() + 13.0), vec2(BUTTON, BUTTON));
        let response = ui.interact(close, ui.scope_id().with("simulation_results_close"), Sense::click());
        // i18n: The button that hides the panel of the results of a simulation.
        let words = diacraft_i18n::tl!("Close Simulation Results");
        widgets::name_button(&response, true, words);
        paint_button_bg(ui, close, &response, true, false, t, 3);
        let (centre, r) = (close.center(), 4.5);
        let stroke = Stroke::new(1.3, t.text);
        ui.painter().line_segment([centre + vec2(-r, -r), centre + vec2(r, r)], stroke);
        ui.painter().line_segment([centre + vec2(-r, r), centre + vec2(r, -r)], stroke);
        self.note("simulation.results.close", close, true);
        if response.screen_tip(words).clicked() {
            self.execute_or_say("window.simulationResults", &json!({"shown": false}));
        }
        let room = Rect::from_min_max(pos2(strip.left(), close.bottom() + 2.0), strip.max);
        let galley = title_fitting(ui, t, title, room.height() - 4.0);
        let size = galley.size();
        let start = pos2(room.center().x - size.y / 2.0, (room.center().y + size.x / 2.0).min(room.bottom()));
        let turned = egui::epaint::TextShape::new(start, galley, t.text).with_angle(-std::f32::consts::FRAC_PI_2);
        ui.painter().with_clip_rect(room).add(egui::Shape::Text(turned));
    }
}

/// The height the panel opens at, the least and the most, where `room` points are left for it and the drawing of the `band` of the window's middle: the drawing keeps a
/// third of the band.
fn sizes(room: f32, band: f32) -> (f32, f32, f32) {
    let finite = |value: f32| if value.is_finite() { value.max(0.0) } else { 0.0 };
    let most = (finite(room) - finite(band) / 3.0 - TABS_ROOM).max(LEAST);
    (OPENS_AT.min(most), LEAST, most)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/simulation/results_dock/tests.rs"]
mod tests;
