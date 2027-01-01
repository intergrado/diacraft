//! What the pane remembers: the tab, the sections of the Effects tab that are open, and the colours the Solid fill and Solid line choices start from when the shape has none (the last colour any shape had).

use serde_json::{Map, Value, json};

use super::FormatTab;
use super::pattern_samples::PatternSamples;
use crate::app::DiacraftApp;
use crate::panes::effect_sections::Sections;
use crate::panes::section_folds::FillLineFolds;

/// What the pane remembers: the tab, the sections of the Effects tab that are open, and the colours the Solid fill and Solid line choices start from when the shape has none
/// (the last colour any shape had).
#[derive(Debug)]
pub struct FormatState {
    pub tab: FormatTab,
    /// Which sections of the Effects tab are open (`effect_sections.rs`).
    pub(crate) effects: Sections,
    /// Which sections of the Fill & Line tab are open (`section_folds.rs`).
    pub(crate) folds: FillLineFolds,
    /// The samples of the line patterns in the Dash type list (`pattern_samples.rs`).
    pub(crate) samples: PatternSamples,
    pub(super) solid_fill: String,
    pub(super) solid_line: String,
    /// What the pane remembers for its gradient, pattern and transparency controls (`format_fx.rs`).
    pub(crate) fx: crate::features::format_fx::FxState,
    /// The name of the steps of what the section being drawn changes, [`None`] while none is drawn (the pane gives its names with its calls).
    pub(crate) naming: Option<&'static str>,
    /// [`FormatState::naming`] as it was when the Colors dialog was opened, which sends its colour later.
    pub(crate) colors_naming: Option<&'static str>,
}

impl DiacraftApp {
    /// Gives `params` the name of the section of the pane that sends them, as `label`, where the call names none: what the Format Shape pane changes is Fill Effects or Line Style.
    pub(crate) fn name_for_pane(&self, params: &mut Map<String, Value>) {
        if let Some(name) = self.ui.panes.format.naming {
            params.entry("label").or_insert_with(|| json!(name));
        }
    }
}

impl Default for FormatState {
    fn default() -> Self {
        // **Ours** (no specification says what Solid fill starts as): a light blue for a fill and the dark grey a line usually is.
        FormatState {
            tab: FormatTab::FillLine,
            effects: Sections::default(),
            folds: FillLineFolds::default(),
            samples: PatternSamples::default(),
            solid_fill: "#cfe2f3".to_owned(),
            solid_line: "#404040".to_owned(),
            // The first hatch, over white.
            fx: crate::features::format_fx::FxState { stop: 0, live: None, pattern: 2, background: "#ffffff".to_owned() },
            naming: None,
            colors_naming: None,
        }
    }
}
