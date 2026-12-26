//! The ways out of the gateway selected, each with its share, and what stands for the rest. A click on a way lights its flow on the page.

use diacraft_engine::simulation::{Gateway, Way, WayTo, Ways};
use diacraft_i18n::{Format, reason, tl, tn};
use egui::{Label, RichText, Ui};
use serde_json::Value;

use super::numbers::show;
use super::row::{NumberBox, said, source_words};
use super::{Common, Item, Key, Shown, Source, common_of};
use crate::app::DiacraftApp;
use crate::features::comments::text_button;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets;

impl DiacraftApp {
    /// The ways out of the gateway selected, when one is.
    pub(in crate::features::simulation) fn flow_rows(&mut self, ui: &mut Ui, t: &Tokens, shown: &Shown) {
        let Some((ways, items)) = &shown.gateway else { return };
        // i18n: The heading of the list of the ways out of a gateway.
        widgets::dim_heading(ui, t, tl!("Flows"));
        let note = |ui: &mut Ui, words: &str| ui.add(Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
        if ways.ways.is_empty() {
            // i18n: A gateway that no flow leaves.
            note(ui, tl!("It has no way out yet."));
            return;
        }
        let is_parallel = ways.gateway == Gateway::Parallel;
        if is_parallel {
            // i18n: A parallel gateway sends a token down every way out.
            note(ui, tl!("A parallel gateway takes every way out, so it takes no shares."));
        }
        for way in &ways.ways {
            self.flow_row(ui, t, shown, way, is_parallel);
        }
        if is_parallel {
            return;
        }
        let format = self.simulation_numbers();
        if let Some(words) = rest_words(ways, items, &format) {
            note(ui, &words);
        }
        if ways.races {
            // i18n: An event gateway: the event after it that happens first takes the token.
            note(ui, tl!("The first event to happen decides. The shares are used at level 1."));
        }
    }

    /// The button that lights one way and, unless the gateway takes none, the box of its share.
    fn flow_row(&mut self, ui: &mut Ui, t: &Tokens, shown: &Shown, way: &Way, is_parallel: bool) {
        let name = way_name(way);
        let page = shown.asked.page;
        let prefix = format!("simulation.value.flow.{}", way.flow);
        ui.add_space(4.0);
        let is_lit = self.ui.simulation.lit == Some((page, way.flow));
        let button = text_button(ui, t, &name, true);
        widgets::name_toggle(&button, true, is_lit, &name);
        self.note(format!("{prefix}.light"), button.rect, true);
        if button.clicked() {
            self.ui.simulation.lit = (!is_lit).then_some((page, way.flow));
        }
        let Some((_, items)) = &shown.gateway else { return };
        if is_parallel {
            return;
        }
        let common = share_of(items, way);
        let format = self.simulation_numbers();
        let text = common.value.as_ref().and_then(Value::as_f64).map(|share| show(&format, share * 100.0)).unwrap_or_default();
        let source = source_words(shown, Key::Probability, &common);
        // i18n: What a screen reader says of the box of the share of one way out of a gateway. {name} is the way.
        let label = tl!("Probability of {name}").replace("{name}", &name);
        let ids = [way.flow];
        let number_box = NumberBox { name: &prefix, said: said(&label, &text, "%", &source), text, unit: "%", hint: None, page, ids: &ids };
        self.number_box(ui, t, number_box);
        if let Some(what) = &common.unusable {
            ui.add(Label::new(RichText::new(reason(what)).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        }
        let item = items.iter().find(|item| item.id == way.flow);
        let can_clear = item.is_some_and(|item| item.can_clear(Key::Probability));
        if self.source_line(ui, t, &prefix, &source, can_clear) {
            self.clear_value(Key::Probability, page, &ids);
        }
    }
}

/// What the name of a way is that has no words of its own.
fn way_name(way: &Way) -> String {
    if !way.label.is_empty() {
        return way.label.clone();
    }
    if !way.to.is_empty() {
        // i18n: A way out of a gateway, named by where it leads. {name} is the name of that element.
        return tl!("to {name}").replace("{name}", &way.to);
    }
    match way.to_kind {
        // i18n: A way out of a gateway that leads to a task with no name.
        WayTo::Task => tl!("to a task"),
        // i18n: A way out of a gateway that leads to a sub-process with no name.
        WayTo::SubProcess => tl!("to a sub-process"),
        // i18n: A way out of a gateway that leads to another gateway.
        WayTo::Gateway => tl!("to a gateway"),
        // i18n: A way out of a gateway that leads to an event with no name.
        WayTo::Event => tl!("to an event"),
        // i18n: A way out of a gateway that leads to a shape of no process kind.
        WayTo::Other => tl!("to a shape"),
        // i18n: A way out of a gateway whose end is loose.
        WayTo::Nothing => tl!("to nothing"),
    }
    .to_owned()
}

/// What the probability of the flow of `way` is.
fn share_of(items: &[Item], way: &Way) -> Common {
    let item = items.iter().find(|item| item.id == way.flow);
    item.map_or(Common { value: None, differs: false, from: Source::Default, unusable: None }, |item| common_of(item, Key::Probability))
}

/// "The other 30 % is shared by 2 flows.", or nothing when every flow has its share.
fn rest_words(ways: &Ways, items: &[Item], format: &Format) -> Option<String> {
    let shares: Vec<Option<f64>> = ways.ways.iter().map(|way| share_of(items, way).value.as_ref().and_then(Value::as_f64)).collect();
    let open = u64::try_from(shares.iter().filter(|share| share.is_none()).count()).unwrap_or(u64::MAX);
    if open == 0 {
        return None;
    }
    let left = ((1.0 - shares.iter().flatten().sum::<f64>()).max(0.0) * 10_000.0).round() / 100.0;
    // i18n: Under the shares of the ways out of a gateway. {share} is what the ways without a share of their own get together, in percent.
    let words = tn!(open, "The other {share} % is shared by {n} flow.", "The other {share} % is shared by {n} flows.");
    Some(words.replace("{share}", &show(format, left)))
}
