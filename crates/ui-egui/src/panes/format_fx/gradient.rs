//! The gradient editor's controls: its layout, its stop buttons and the stop selected.

use diacraft_engine::formatting::{GradientKind, GradientLook, GradientTarget};
use diacraft_i18n::{nc_, tc, tl};
use egui::Ui;
use serde_json::{Value, json};

use super::controls::{ChoiceList, PercentSlider};
use super::{DIRECTIONS, KINDS, RADIAL_ORIGINS, base, direction_of};
use crate::app::DiacraftApp;
use crate::panes::fields::{Field, LABEL_W, Target};
use crate::panes::measure::number_text;
use crate::panes::step_buttons::{room, stepped};
use crate::window::i18n::{ribbon_label, ribbon_label_in};
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets::{self, label_colour};

impl DiacraftApp {
    /// The layout: the type, the direction or origin and the angle, and the bar with its stops. → the stop selected.
    pub(super) fn gradient_layout(&mut self, ui: &mut Ui, t: &Tokens, target: GradientTarget, held: &GradientLook, enabled: bool) -> usize {
        let name = base(target);
        let target_word = target.word();
        let kind = GradientKind::of_dir(held.dir);
        let shown = KINDS.iter().find(|(word, _)| *word == kind.word()).map(|(_, text)| ribbon_label(text).to_owned());
        let items: Vec<(String, Value)> =
            KINDS.iter().map(|(word, text)| (ribbon_label(text).to_owned(), json!({"target": target_word, "kind": word}))).collect();
        // i18n: The layout of a gradient: linear, radial, rectangular or along the shape's outline.
        let label = tl!("Type");
        self.choice_list(ui, t, ChoiceList { label, name: &format!("{name}.type"), shown, items: &items, command: "format.gradient", enabled });
        match kind {
            GradientKind::Linear => {
                // i18n: The direction of a gradient whose angle is none of the list's.
                let custom = nc_!("format.gradient", "Custom");
                let shown = ribbon_label_in("format.gradient", direction_of(held.angle).unwrap_or(custom)).to_owned();
                let items: Vec<(String, Value)> = DIRECTIONS
                    .iter()
                    .map(|(text, degrees)| (ribbon_label(text).to_owned(), json!({"target": target_word, "angle": degrees})))
                    .collect();
                self.choice_list(
                    ui,
                    t,
                    ChoiceList {
                        label: tc!("format.gradient", "Direction"),
                        name: &format!("{name}.direction"),
                        shown: Some(shown),
                        items: &items,
                        command: "format.gradient",
                        enabled,
                    },
                );
                let shapes = self.format_target();
                let at = shapes.as_ref().map(|(page, ids)| Target { page: *page, ids });
                let angle = Some(format!("{}\u{b0}", number_text(held.angle)));
                self.pane_field(
                    ui,
                    t,
                    Field { label: tl!("Angle"), name: &format!("{name}.angle"), shown: angle, enabled, why_not: None, target: at },
                );
            }
            GradientKind::Radial | GradientKind::Rectangular => {
                let origins: Vec<(&str, &str)> =
                    RADIAL_ORIGINS.iter().filter(|(word, _)| kind == GradientKind::Radial || !matches!(*word, "top" | "bottom")).copied().collect();
                let at = GradientKind::origin_of(held.dir);
                let shown = origins.iter().find(|(word, _)| *word == at).map(|(_, text)| ribbon_label(text).to_owned());
                let items: Vec<(String, Value)> = origins
                    .iter()
                    .map(|(word, text)| (ribbon_label(text).to_owned(), json!({"target": target_word, "kind": kind.word(), "origin": word})))
                    .collect();
                let label = tc!("format.gradient", "Direction");
                self.choice_list(
                    ui,
                    t,
                    ChoiceList { label, name: &format!("{name}.direction"), shown, items: &items, command: "format.gradient", enabled },
                );
            }
            GradientKind::Path => {}
        }
        self.gradient_bar(ui, t, target, held, enabled);
        self.selected_stop(held.stops.len())
    }

    /// Add and remove: the two buttons that add a stop and remove the selected one.
    pub(super) fn gradient_add_remove(&mut self, ui: &mut Ui, target: GradientTarget, held: &GradientLook, enabled: bool) {
        let name = base(target);
        let target_word = target.word();
        let (add_on, remove_on) = (enabled && held.stops.len() < diacraft_engine::formatting::MAX_GRADIENT_STOPS, enabled && held.stops.len() > 2);
        ui.horizontal(|ui| {
            ui.add_space(LABEL_W + ui.spacing().item_spacing.x);
            // Two buttons that the pane has no room for side by side stand one below the other. A row wider than the pane would push every field of the tab past its edge.
            ui.horizontal_wrapped(|ui| {
                // i18n: A stop of a gradient is a point of it that has a colour.
                let (add, remove) = (tl!("Add stop"), tl!("Remove stop"));
                for (label, tag, on, params) in [
                    (add, "add", add_on, json!({"target": target_word, "add_stop": true})),
                    (remove, "remove", remove_on, json!({"target": target_word, "remove_stop": true})),
                ] {
                    let r = ui.add_enabled(on, egui::Button::new(egui::RichText::new(label).font(theme::font(size::LABEL))));
                    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, on, label));
                    self.note(format!("{name}.{tag}"), r.rect, on);
                    if r.clicked() && on {
                        self.pane_send("format.gradient", params);
                    }
                }
            });
        });
    }

    /// The stop selected: its colour, position and transparency, and whether the gradient rotates with the shape.
    pub(super) fn gradient_stop_selected(
        &mut self,
        ui: &mut Ui,
        t: &Tokens,
        target: GradientTarget,
        held: &GradientLook,
        selected: usize,
        enabled: bool,
    ) {
        let Some(stop) = held.stops.get(selected).copied() else { return };
        let name = base(target);
        let target_word = target.word();
        self.stop_colour(ui, t, target, selected, enabled);
        let shapes = self.format_target();
        let at = shapes.as_ref().map(|(page, ids)| Target { page: *page, ids });
        let position = Some(format!("{}%", number_text(stop.position * 100.0)));
        let position_name = format!("{name}.stop.position");
        let label = tc!("ribbon", "Position");
        self.pane_field(ui, t, Field { label, name: &position_name, shown: position, enabled, why_not: None, target: at });
        let place = stop.position * 100.0;
        let (down, up) = room(place);
        let moves = (tl!("Move the stop back"), tl!("Move the stop forward"));
        if let Some(step) = self.step_buttons(ui, &position_name, (enabled && down, enabled && up), moves) {
            self.pane_send("format.gradient", json!({"target": target_word, "stop_position": stepped(place, step) / 100.0}));
        }
        let at = shapes.as_ref().map(|(page, ids)| Target { page: *page, ids });
        let trans = Some(format!("{}%", number_text(stop.transparency)));
        let trans_name = format!("{name}.stop.transparency");
        let label = tc!("ribbon", "Transparency");
        self.pane_field(ui, t, Field { label, name: &trans_name, shown: trans, enabled, why_not: None, target: at });
        let (down, up) = room(stop.transparency);
        let clearer = (tl!("Less transparent"), tl!("More transparent"));
        if let Some(step) = self.step_buttons(ui, &trans_name, (enabled && down, enabled && up), clearer) {
            self.pane_send("format.gradient", json!({"target": target_word, "stop_transparency": stepped(stop.transparency, step)}));
        }
        let mut value = stop.transparency;
        let extra = json!({"target": target_word, "stop": selected}).to_string();
        self.percent_slider(
            ui,
            t,
            PercentSlider {
                name: &format!("{name}.stop.transparency.slider"),
                value: &mut value,
                enabled,
                command: "format.gradient",
                param: "stop_transparency",
                extra: &extra,
            },
        );
        if target == GradientTarget::Fill {
            let on = held.rotate_with_shape;
            let words = tl!("Rotate with shape");
            let r = ui.add_enabled(
                enabled,
                egui::Checkbox::new(&mut { on }, egui::RichText::new(words).font(theme::font(size::LABEL)).color(label_colour(t, enabled))),
            );
            widgets::name_check(&r, enabled, on, words);
            self.note(format!("{name}.rotate"), r.rect, enabled);
            if r.clicked() && enabled {
                self.pane_send("format.gradient", json!({"rotate_with_shape": !on}));
            }
        }
    }
}
