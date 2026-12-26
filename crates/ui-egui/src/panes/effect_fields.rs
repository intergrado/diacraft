//! The Reflection, Glow and Soft Edges sections of the Format Shape pane's Effects tab.
//!
//! Each has Presets (its "No ..." tile alone until the reference's values are measured), Glow has Color, and every number is a field in
//! the units over a spinner. Every control works on a shape with no effect, so a field shows what its cell holds
//! (`EffectFields`). With several shapes a field whose values differ is blank, no tile is marked and the spinner's buttons are quiet, and a
//! value typed writes all of them. The engine holds a typed number to its range, and the field then shows what was written; a text
//! that is no number is refused in words. A slider is shown on the page while dragged and is one undo step, and it is clamped
//! and rounded only when a person moves it.

mod measure;

pub(super) use measure::Measure;

use diacraft_engine::formatting::{EffectFields, GLOW_MAX_POINTS, REFLECTION_MAX_POINTS, Rgb, SOFT_EDGES_MAX_POINTS};
use diacraft_i18n::{n_, nc_, tc, text, tl};
use egui::{Ui, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::features::format::Mix;
use crate::panes::fields::{Field, LABEL_W, Target};
use crate::panes::format_fx::{ChoiceList, ColourBox};
use crate::window::i18n::ribbon_label;
use crate::window::theme::{self, Tokens, size};

/// How much a press of a spinner's button adds or takes off, in the field's unit (**ours**: the specification gives no step for these fields).
const STEP: f64 = 1.0;

const REFLECTION_ROWS: [Row; 4] = [
    Row {
        label: nc_!("ribbon", "Transparency"),
        spoken: n_!("Reflection transparency"),
        steps: [n_!("Decrease the reflection transparency"), n_!("Increase the reflection transparency")],
        name: "pane.format.reflection.transparency",
        key: "transparency",
        measure: Measure::Percent,
        most: 100.0,
        read: |f| f.reflection.transparency,
    },
    Row {
        label: nc_!("ribbon", "Size"),
        spoken: n_!("Reflection size"),
        steps: [n_!("Decrease the reflection size"), n_!("Increase the reflection size")],
        name: "pane.format.reflection.size",
        key: "size",
        measure: Measure::Percent,
        most: 100.0,
        read: |f| f.reflection.size,
    },
    Row {
        label: n_!("Blur"),
        spoken: n_!("Reflection blur"),
        steps: [n_!("Decrease the reflection blur"), n_!("Increase the reflection blur")],
        name: "pane.format.reflection.blur",
        key: "blur",
        measure: Measure::Points,
        most: REFLECTION_MAX_POINTS,
        read: |f| f.reflection.blur,
    },
    Row {
        label: n_!("Distance"),
        spoken: n_!("Reflection distance"),
        steps: [n_!("Decrease the reflection distance"), n_!("Increase the reflection distance")],
        name: "pane.format.reflection.distance",
        key: "distance",
        measure: Measure::Points,
        most: REFLECTION_MAX_POINTS,
        read: |f| f.reflection.distance,
    },
];

const GLOW_ROWS: [Row; 2] = [
    Row {
        label: nc_!("ribbon", "Size"),
        spoken: n_!("Glow size"),
        steps: [n_!("Decrease the glow size"), n_!("Increase the glow size")],
        name: "pane.format.glow.size",
        key: "size",
        measure: Measure::Points,
        most: GLOW_MAX_POINTS,
        read: |f| f.glow.size,
    },
    Row {
        label: nc_!("ribbon", "Transparency"),
        spoken: n_!("Glow transparency"),
        steps: [n_!("Decrease the glow transparency"), n_!("Increase the glow transparency")],
        name: "pane.format.glow.transparency",
        key: "transparency",
        measure: Measure::Percent,
        most: 100.0,
        read: |f| f.glow.transparency,
    },
];

const SOFT_EDGES_ROWS: [Row; 1] = [Row {
    label: nc_!("ribbon", "Size"),
    spoken: n_!("Soft edges size"),
    steps: [n_!("Decrease the soft edges size"), n_!("Increase the soft edges size")],
    name: "pane.format.soft_edges.size",
    key: "size",
    measure: Measure::Points,
    most: SOFT_EDGES_MAX_POINTS,
    read: |f| f.soft_edges,
}];

/// An effect with a section of its own here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Effect {
    Reflection,
    Glow,
    SoftEdges,
}

/// A field of a section.
struct Row {
    label: &'static str,
    /// What a screen reader calls its slider.
    spoken: &'static str,
    /// What it calls the two buttons of its spinner, down and up.
    steps: [&'static str; 2],
    /// The pane's name of the field.
    name: &'static str,
    /// The key of the effect's command it writes.
    key: &'static str,
    measure: Measure,
    /// The most the cell takes, in the field's unit (the least is 0).
    most: f64,
    read: fn(&EffectFields) -> f64,
}

/// One of a spinner's two buttons: the effect and row it steps, the end of its element's name and what a screen reader calls it, the shared value, the step and
/// whether the field works.
struct SpinButton<'a> {
    effect: Effect,
    row: &'a Row,
    words: (&'a str, &'a str),
    one: Option<f64>,
    delta: f64,
    selected: bool,
}

impl Effect {
    const ALL: [Effect; 3] = [Effect::Reflection, Effect::Glow, Effect::SoftEdges];

    /// The window's command for the shapes selected.
    const fn command(self) -> &'static str {
        match self {
            Effect::Reflection => "format.reflection",
            Effect::Glow => "format.glow",
            Effect::SoftEdges => "format.softEdges",
        }
    }

    /// The engine's command, for a value typed for the shapes a field showed.
    const fn engine(self) -> &'static str {
        match self {
            Effect::Reflection => "shape.reflection",
            Effect::Glow => "shape.glow",
            Effect::SoftEdges => "shape.soft_edges",
        }
    }

    /// The name of the tile that takes the effect away, as the Presets button says it.
    const fn none_name(self) -> &'static str {
        match self {
            Effect::Reflection => nc_!("ribbon", "No Reflection"),
            Effect::Glow => nc_!("ribbon", "No Glow"),
            Effect::SoftEdges => nc_!("ribbon", "No Soft Edges"),
        }
    }

    const fn presets_name(self) -> &'static str {
        match self {
            Effect::Reflection => "pane.format.reflection.presets",
            Effect::Glow => "pane.format.glow.presets",
            Effect::SoftEdges => "pane.format.soft_edges.presets",
        }
    }

    fn rows(self) -> &'static [Row] {
        match self {
            Effect::Reflection => &REFLECTION_ROWS,
            Effect::Glow => &GLOW_ROWS,
            Effect::SoftEdges => &SOFT_EDGES_ROWS,
        }
    }

    /// The size that says whether the effect shows: "No ..." writes it 0.
    fn size(self, f: &EffectFields) -> f64 {
        match self {
            Effect::Reflection => f.reflection.size,
            Effect::Glow => f.glow.size,
            Effect::SoftEdges => f.soft_edges,
        }
    }
}

impl DiacraftApp {
    /// What `of` gives of the effect fields of every shape selected, when it is the same.
    pub(super) fn effect_mix<T: PartialEq>(&self, of: impl Fn(&EffectFields) -> T) -> Mix<T> {
        self.format_view().map_or(Mix::Nothing, |v| v.mix(|l| of(&l.fx.effects.fields)))
    }

    /// The glow colour of the shapes selected, for the swatch and the Colors dialog.
    pub(crate) fn glow_colour_mix(&self) -> Mix<Rgb> {
        self.effect_mix(|f| f.glow.colour)
    }

    /// The controls of the section of `effect`. `selected` says whether a shape is selected.
    pub(super) fn effect_section(&mut self, ui: &mut Ui, t: &Tokens, effect: Effect, selected: bool) {
        self.effect_presets(ui, t, effect, selected);
        if effect == Effect::Glow {
            let colour = ("FillColorGallery", "format.glow", ColourBox::Glow, None);
            self.colour_swatch(ui, t, tc!("ribbon", "Color"), "pane.format.glow.colour", selected, colour);
        }
        for row in effect.rows() {
            self.effect_row(ui, t, effect, row, selected);
        }
    }

    /// The Presets button: "No ..." while no shape has the effect, **Custom** while they all have the same one, else blank.
    fn effect_presets(&mut self, ui: &mut Ui, t: &Tokens, effect: Effect, selected: bool) {
        let same = match effect {
            Effect::Reflection => matches!(self.effect_mix(|f| f.reflection), Mix::One(_)),
            Effect::Glow => matches!(self.effect_mix(|f| f.glow), Mix::One(_)),
            Effect::SoftEdges => matches!(self.effect_mix(|f| f.soft_edges), Mix::One(_)),
        };
        let shown = match self.effect_mix(|f| effect.size(f) <= 0.0) {
            Mix::One(true) => Some(ribbon_label(effect.none_name()).to_owned()),
            Mix::One(false) if same => Some(tc!("effect.preset", "Custom").to_owned()),
            _ => None,
        };
        let items = [(ribbon_label(effect.none_name()).to_owned(), json!({"preset": "none"}))];
        let presets =
            ChoiceList { label: tl!("Presets"), name: effect.presets_name(), shown, items: &items, command: effect.command(), enabled: selected };
        self.choice_list(ui, t, presets);
    }

    /// A field of `effect` over its spinner.
    fn effect_row(&mut self, ui: &mut Ui, t: &Tokens, effect: Effect, row: &Row, selected: bool) {
        let one = match self.effect_mix(|f| (row.read)(f)) {
            Mix::One(value) => Some(value),
            _ => None,
        };
        let shapes = self.format_target();
        let target = shapes.as_ref().map(|(page, ids)| Target { page: *page, ids });
        let shown = one.map(|value| row.measure.shown(value));
        let label = ribbon_label(row.label);
        self.pane_field(ui, t, Field { label, name: row.name, shown, enabled: selected, why_not: Some(tl!("Nothing is selected")), target });
        ui.horizontal(|ui| {
            ui.add_space(LABEL_W + ui.spacing().item_spacing.x);
            let [fewer, more] = row.steps.map(text);
            self.spinner_button(ui, SpinButton { effect, row, words: ("down", fewer), one, delta: -STEP, selected });
            self.effect_slider(ui, t, effect, row, one, selected);
            self.spinner_button(ui, SpinButton { effect, row, words: ("up", more), one, delta: STEP, selected });
        });
    }

    /// One of a spinner's two buttons: `delta` added to the value every shape has, held to the range. Quiet at the end of the range and while the shapes differ.
    fn spinner_button(&mut self, ui: &mut Ui, button: SpinButton<'_>) {
        let SpinButton { effect, row, words, one, delta, selected } = button;
        let (part, name) = words;
        let next = one.map(|value| (((value + delta) * 1.0e4).round() / 1.0e4).clamp(0.0, row.most));
        let ok = selected && next.zip(one).is_some_and(|(next, now)| (next - now) * delta > 0.0);
        let label = if delta < 0.0 { "-" } else { "+" };
        let r = ui.add_enabled(ok, egui::Button::new(egui::RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(22.0, 20.0)));
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ok, name));
        self.note(format!("{}.{part}", row.name), r.rect, ok);
        if r.clicked()
            && ok
            && let Some(next) = next
        {
            self.pane_send(effect.command(), json!({ (row.key): next }));
        }
    }

    /// The slider of a field, over the range of its cell. While the shapes differ it stands at the start, and a drag writes them all.
    fn effect_slider(&mut self, ui: &mut Ui, t: &Tokens, effect: Effect, row: &Row, one: Option<f64>, selected: bool) {
        // Room for the second button after it.
        ui.spacing_mut().slider_width = (ui.available_width() - 36.0).clamp(50.0, 150.0);
        let mut value = one.unwrap_or(0.0);
        let resp = ui
            .scope(|ui| {
                Self::slider_colours(ui, t);
                // Clamped only when a person moves it: a value a file holds past the range, or between two whole numbers, is shown and not written.
                ui.add_enabled(
                    selected,
                    egui::Slider::new(&mut value, 0.0..=row.most).show_value(false).step_by(1.0).clamping(egui::SliderClamping::Edits),
                )
            })
            .inner;
        let name = format!("{}.slider", row.name);
        self.note(name.clone(), resp.rect, selected);
        resp.widget_info(|| egui::WidgetInfo::slider(selected, value, text(row.spoken)));
        if selected {
            self.slider_send(&resp, &name, effect.command(), &json!({ (row.key): value }));
        }
    }
}

/// What a value typed in an effect's field sends: the engine's command and its parameters, or why not. `None` for a name that is no such field.
pub(super) fn typed_effect(name: &str, text: &str) -> Option<Result<(&'static str, Value), String>> {
    Effect::ALL.into_iter().find_map(|effect| {
        let row = effect.rows().iter().find(|row| row.name == name)?;
        Some(row.measure.typed(text, row.label).map(|value| (effect.engine(), json!({ (row.key): value }))))
    })
}
