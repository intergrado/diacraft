//! The pace at which a person watches a run: how much of the run's time passes in a second of the window.

use std::time::Duration;

use diacraft_engine::Result;
use diacraft_engine::simulation::{Ticks, TimeUnit};
use diacraft_i18n::tl;
use egui::{RichText, Slider, SliderClamping, Ui, WidgetInfo};
use serde_json::{Map, Value, json};

use super::super::status_words;
use crate::app::DiacraftApp;
use crate::commands::{bad, flag, optional_whole};
use crate::window::theme::{self, Tokens, size};

/// The command of the pace, which the controls of the pane send too.
const COMMAND: &str = "window.simulationPace";

/// The seconds of the run that pass in one second of watching, from the slowest to the fastest.
const RATES: [u64; 12] = [1, 5, 15, 60, 300, 900, 3_600, 14_400, 86_400, 604_800, 2_592_000, 31_536_000];

/// The longest that a stretch with no event is watched, in seconds.
const STRETCH: f64 = 0.5;

/// The most time that one pass counts: a window that was not drawn for a while, as a page of a browser in the background, does not jump.
const LONGEST_PASS: Duration = Duration::from_millis(250);

/// What a person chose of watching a run. The window keeps it for the session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) struct Pace {
    /// Whether the run is watched: it is not as fast as it can be.
    pub watching: bool,
    /// The place in [`RATES`] of how fast it is watched.
    pub at: usize,
    /// Whether the tokens are seen to move.
    pub dots: bool,
}

impl Pace {
    /// The seconds of the run that pass in one second; none when the run goes as fast as it can.
    pub(in super::super) fn rate(self) -> Option<f64> {
        self.watching.then(|| seconds(self.at))
    }

    /// Whether the tokens that move are seen.
    pub(in super::super) fn moves_dots(self) -> bool {
        self.watching && self.dots
    }

    /// The seconds of the run that pass in one second of watching, at the speed chosen.
    pub(in super::super) fn speed(self) -> u64 {
        RATES.get(self.at).copied().unwrap_or(1)
    }
}

impl DiacraftApp {
    /// `window.simulationPace`: sets what is given, leaves the rest and answers the three values. A value that the pane does not offer changes nothing.
    pub(crate) fn simulation_pace_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Value> {
        let mut pace = self.ui.simulation.pace;
        if let Some(watch) = flag(id, p, "watch")? {
            pace.watching = watch;
        }
        if let Some(speed) = optional_whole(id, p, "speed")? {
            pace.at = place_of(u64::from(speed)).ok_or_else(|| bad(id, format!("`speed` must be one of {}", offered())))?;
        }
        if let Some(dots) = flag(id, p, "dots")? {
            pace.dots = dots;
        }
        self.ui.simulation.pace = pace;
        Ok(json!({"watch": pace.watching, "speed": pace.speed(), "dots": pace.dots}))
    }

    /// The choice of pace in the pane: Fast or Watch, and while watching how fast and whether tokens are seen. Each control sends what it chose.
    pub(in super::super) fn simulation_pace_part(&mut self, ui: &mut Ui, t: &Tokens) {
        let pace = self.ui.simulation.pace;
        let words = |words: &str| RichText::new(words).font(theme::font(size::LABEL)).color(t.text);
        let mut chosen = None;
        ui.horizontal_wrapped(|ui| {
            // i18n: A choice: the simulation of a process runs as fast as it can.
            let fast = ui.radio(!pace.watching, words(tl!("Fast")));
            // i18n: A choice: the simulation of a process runs slowly, so that a person can follow it.
            let watch = ui.radio(pace.watching, words(tl!("Watch")));
            self.note("simulation.pace.fast", fast.rect, true);
            self.note("simulation.pace.watch", watch.rect, true);
            if fast.clicked() {
                chosen = Some(json!({"watch": false}));
            }
            if watch.clicked() {
                chosen = Some(json!({"watch": true}));
            }
        });
        if pace.watching {
            let each = status_words::time(Ticks(pace.speed().saturating_mul(TimeUnit::Second.ticks())), TimeUnit::Year);
            // i18n: How fast a simulation is watched. The time is such as "5 minutes".
            let told = tl!("{time} of the run in each second").replace("{time}", &each);
            let mut at = pace.at;
            let slider = Slider::new(&mut at, 0..=RATES.len() - 1).show_value(false).clamping(SliderClamping::Always).trailing_fill(true);
            let bar = ui.add(slider);
            bar.widget_info(|| WidgetInfo::slider(true, f64::from(u32::try_from(at).unwrap_or(0)), &told));
            self.note("simulation.pace.slider", bar.rect, true);
            ui.label(words(&told));
            let mut dots = pace.dots;
            // i18n: A tick: the tokens of a simulation are seen to move along the flows of the drawing.
            let tick = ui.checkbox(&mut dots, words(tl!("Show moving tokens")));
            self.note("simulation.pace.dots", tick.rect, true);
            if at != pace.at {
                chosen = Some(json!({"speed": Pace { at, ..pace }.speed()}));
            }
            if dots != pace.dots {
                chosen = Some(json!({"dots": dots}));
            }
        }
        if let Some(values) = chosen {
            self.execute_or_say(COMMAND, &values);
            ui.ctx().request_repaint();
        }
    }
}

impl Default for Pace {
    /// Fast, with a minute of the run a second once it is watched.
    fn default() -> Self {
        Pace { watching: false, at: 3, dots: true }
    }
}

/// The place in [`RATES`] of the speed of `seconds` of the run in each second; none when the pane does not offer it.
fn place_of(seconds: u64) -> Option<usize> {
    RATES.iter().position(|rate| *rate == seconds)
}

/// The speeds that the pane offers, in words for a refusal.
fn offered() -> String {
    let [first @ .., last] = RATES.map(|rate| rate.to_string());
    format!("{} or {last}", first.join(", "))
}

/// The run's time, in seconds, that a watched run has come up to after `gone` of the window's time: `target` and `rate` seconds of it for each
/// second. A stretch with no event, which would be watched longer than [`STRETCH`], is cut to that: `at` is the time of the last event.
pub(in super::super) fn came_to(target: f64, rate: f64, gone: Duration, at: f64) -> f64 {
    (target + rate * gone.min(LONGEST_PASS).as_secs_f64()).max(at - rate * STRETCH)
}

fn seconds(at: usize) -> f64 {
    let seconds = RATES.get(at).copied().unwrap_or(1);
    // Every rate is far under 2^53, so this loses nothing.
    Ticks(seconds.saturating_mul(TimeUnit::Second.ticks())).in_unit(TimeUnit::Second)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/features/simulation/counters/pace/tests.rs"]
mod tests;
