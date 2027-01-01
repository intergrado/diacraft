//! The block "From a BPMN file" of the Info page: how many elements hold settings of other programs and whose they are, how many hold technical details, and the button that takes
//! them out.
//!
//! The engine is asked when the page's fields are read, once for a drawing and revision. It tells the namespaces, counts and no value of a setting or a detail.

mod settings;
mod taken;

use self::settings::Settings;
use self::taken::Taken;
use diacraft_i18n::{filled, reason, tl, tn};
use egui::{Button, RichText, Ui};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::commands::refusal::refusal_words;
use crate::files::pages_choice::say_why_off;
use crate::help::ScreenTips as _;
use crate::window::theme::{self, Tokens, size};

/// The command of the button. It takes the details out with the settings, so that one click is one Undo.
const REMOVE: &str = "document.remove_bpmn_settings";

/// What the drawing holds of its BPMN file.
#[derive(Clone, Debug)]
struct Held {
    settings: Option<Settings>,
    /// How many elements hold technical details.
    details: u64,
    /// Why the button is grey, in the engine's words.
    refused: Option<String>,
}

/// What the Info page holds for the block.
#[derive(Debug, Default)]
pub(crate) struct FromBpmn {
    /// What the drawing holds, as it was last read.
    held: Option<Held>,
    /// What the button took out.
    taken: Option<Taken>,
    /// Why the button did nothing, in the engine's words.
    failed: Option<String>,
}

impl Held {
    /// `bpmn_settings` and `bpmn_details` of `document.inspect`, `None` when no element holds either.
    fn told(info: &Value) -> Option<Held> {
        let settings = Settings::told(&info["bpmn_settings"]);
        let details = info["bpmn_details"]["holders"].as_u64().unwrap_or(0);
        (settings.is_some() || details > 0).then_some(Held { settings, details, refused: None })
    }

    /// The label of the button and the line beside it, which says what goes. A drawing with settings alone has the words for those.
    fn button(&self) -> (&'static str, String) {
        if self.details == 0 {
            let goes = tl!("Shapes and texts stay as they are. The other program will not find its settings again.");
            return (tl!("Remove Settings of Other Programs"), goes.to_owned());
        }
        let settings = self
            .settings
            .as_ref()
            .map(|settings| tn!(settings.holders, "settings of other programs ({n} element)", "settings of other programs ({n} elements)"));
        let details = tn!(self.details, "technical details ({n} element)", "technical details ({n} elements)");
        let parts: Vec<String> = settings.into_iter().chain([details]).collect();
        let goes = tl!("Takes out: {parts}. Shapes and texts stay as they are. A BPMN file saved afterwards no longer holds them.");
        (tl!("Remove What the BPMN File Brought"), filled(goes, &[("parts", &parts.join(", "))]))
    }
}

impl DiacraftApp {
    /// Reads what the drawing holds of its BPMN file. The page calls it when it reads its fields, so never in each frame.
    pub(super) fn read_from_bpmn(&mut self) {
        crate::work::count(|w| w.info_inspects += 1);
        let answer = self.execute("document.inspect", &json!({})).ok();
        let mut held = answer.as_ref().and_then(Held::told);
        if let Some(held) = &mut held {
            held.refused = self.command_enabled(REMOVE).err();
        }
        let block = &mut self.ui.info.from_bpmn;
        block.held = held;
        block.failed = None;
    }

    /// The block, under the button of the custom properties. Nothing shows when the drawing holds nothing of the two and nothing was just taken out.
    pub(super) fn bpmn_settings_block(&mut self, ui: &mut Ui, t: &Tokens) {
        let (at, pass) = ((self.ui.generation, self.session().revision()), ui.ctx().cumulative_pass_nr());
        let block = &mut self.ui.info.from_bpmn;
        // What was taken out is told while the page stays on view, pass after pass, and the drawing stays as the step left it.
        let taken = block.taken.filter(|taken| taken.at == at && pass.saturating_sub(taken.pass) <= 1);
        block.taken = taken.map(|taken| Taken { pass, ..taken });
        let held = block.held.clone();
        if taken.is_none() && held.is_none() {
            return;
        }
        ui.add_space(8.0);
        ui.separator();
        ui.label(RichText::new(tl!("From a BPMN file")).font(theme::font(size::TAB + 2.0)).color(t.text));
        let words = |text: &str| RichText::new(text).font(theme::font(size::LABEL)).color(t.text);
        if let Some(taken) = taken {
            ui.label(words(&taken.words()));
            return;
        }
        let Some(held) = held else { return };
        let mut said = Vec::new();
        if let Some(settings) = &held.settings {
            let sentence = settings.sentence();
            ui.label(words(&sentence)).screen_tip(settings.namespaces.join("\n"));
            said.push(sentence);
        }
        if held.details > 0 {
            let sentence = tn!(
                held.details,
                "{n} element holds technical details, such as the date of a timer, a message or the mark that a process can be run.",
                "{n} elements hold technical details, such as the date of a timer, a message or the mark that a process can be run."
            );
            ui.label(words(&sentence));
            said.push(sentence);
        }
        self.remove_button(ui, t, &held, &said.join(" "));
        if let Some(why) = &self.ui.info.from_bpmn.failed {
            ui.label(words(why));
        }
    }

    /// The button and the line beside it. One click takes all of it out, in one step of its own.
    fn remove_button(&mut self, ui: &mut Ui, t: &Tokens, held: &Held, said: &str) {
        let enabled = held.refused.is_none();
        let (label, goes) = held.button();
        let button = ui.horizontal_wrapped(|ui| {
            // A page too narrow for the words breaks them inside the button, which stays whole.
            let button = ui.add_enabled(enabled, Button::new(label).wrap());
            ui.label(RichText::new(goes).font(theme::font(size::LABEL)).color(t.text_dim));
            button
        });
        let button = button.inner;
        self.note("doc-properties.settings.remove", button.rect, enabled);
        match &held.refused {
            Some(why) => say_why_off(ui, &button, &reason(why), t),
            None => {
                ui.ctx().accesskit_node_builder(button.id, |node| node.set_description(said));
            }
        }
        if !button.clicked() {
            return;
        }
        // What is typed into a field is a step of its own, before this one.
        self.commit_info_edits();
        match self.execute(REMOVE, &json!({"details": true})) {
            Ok(answer) => {
                let count = |name: &str| answer[name].as_u64().unwrap_or(0);
                let (settings, details) = (count("holders"), count("details"));
                let at = (self.ui.generation, self.session().revision());
                self.ui.info.from_bpmn.taken = Some(Taken { settings, details, at, pass: ui.ctx().cumulative_pass_nr() });
                ui.ctx().request_repaint();
            }
            Err(error) => self.ui.info.from_bpmn.failed = Some(refusal_words(&error)),
        }
    }
}
