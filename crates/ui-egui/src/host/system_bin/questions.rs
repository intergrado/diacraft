//! The questions Delete file asks, on a card each.

use diacraft_i18n::{filled, tl};
use egui::{Context, Id, Key, Modifiers, vec2};

use super::{folder_of, place_of};
use crate::app::DiacraftApp;
use crate::files::file_open::name_of;
use crate::window::theme::{self, Tokens, size};

/// A question of Delete file: its words, and its two buttons by element name and label.
struct Card {
    id: &'static str,
    heading: String,
    details: Vec<String>,
    yes: (&'static str, String),
    no: (&'static str, &'static str),
}

impl DiacraftApp {
    /// Delete file's question that is on the screen, if one is.
    pub(crate) fn bin_question(&mut self, ctx: &Context, t: Tokens) {
        if self.binning.asking.is_some() {
            self.bin_first_question(ctx, t);
        } else if self.binning.warning.is_some() {
            self.bin_warning(ctx, t);
        } else if self.binning.copy.is_some() {
            self.bin_copy_question(ctx, t);
        }
    }

    /// The question "Move plan.vsdx to the Trash?": Move to Trash moves the file, Cancel and Escape leave it.
    fn bin_first_question(&mut self, ctx: &Context, t: Tokens) {
        let Some((path, scope)) = self.binning.asking.clone() else { return };
        let bin = self.bin_name();
        let card = Card {
            id: "card_bin",
            // i18n: {bin} is the name of the system's bin: "Trash" or "Recycle Bin".
            heading: filled(tl!("Move {name} to the {bin}?"), &[("name", &name_of(&path)), ("bin", &bin)]),
            details: vec![tl!("It is in {folder}.").replace("{folder}", &folder_of(&path))],
            // i18n: {bin} is the name of the system's bin: "Trash" or "Recycle Bin".
            yes: ("bin.move", tl!("Move to {bin}").replace("{bin}", &bin)),
            no: ("bin.cancel", tl!("Cancel")),
        };
        match self.bin_card(ctx, t, &card, false) {
            Some(true) => {
                self.binning.asking = None;
                scope.run_beneath(|| self.move_to_bin(ctx, &path));
            }
            Some(false) => self.binning.asking = None,
            None => {}
        }
    }

    /// The second question, when the bin cannot take the file: it says that the file will be deleted permanently, and only **Delete permanently**
    /// deletes it. **A program cannot say yes** (`bin_card`).
    fn bin_warning(&mut self, ctx: &Context, t: Tokens) {
        let program = !self.person_acts();
        let Some(warning) = self.binning.warning.as_mut() else { return };
        warning.program_used |= program;
        let (path, why, program_used) = (warning.path.clone(), warning.why.clone(), warning.program_used);
        // i18n: {bin} is the name of the system's bin: "Trash" or "Recycle Bin".
        let form = tl!("{name} cannot be moved to the {bin}. Delete it permanently?");
        let card = Card {
            id: "card_bin_permanent",
            heading: filled(form, &[("name", &name_of(&path)), ("bin", &self.bin_name())]),
            details: vec![
                tl!("It is in {folder}.").replace("{folder}", &folder_of(&path)),
                tl!("It cannot be moved because {why}.").replace("{why}", &why),
                tl!("It cannot be got back.").to_owned(),
            ],
            yes: ("bin.delete", tl!("Delete permanently").to_owned()),
            no: ("bin.keep", tl!("Cancel")),
        };
        match self.bin_card(ctx, t, &card, program_used) {
            Some(true) if program => self.refuse_to_bin(&path, tl!("a program cannot say yes to deleting a file permanently")),
            Some(true) => {
                self.binning.warning = None;
                self.delete_for_good(ctx, &path);
            }
            Some(false) => self.binning.warning = None,
            None => {}
        }
    }

    /// The question after the fact, when the bin does not show the file: it names the place of the copy, and only **Delete copy** deletes it; **Keep copy** is the default.
    /// A program cannot say yes.
    fn bin_copy_question(&mut self, ctx: &Context, t: Tokens) {
        let program = !self.person_acts();
        let Some(asking) = self.binning.copy.as_mut() else { return };
        asking.program_used |= program;
        let (path, copy, program_used) = (asking.path.clone(), asking.copy.clone(), asking.program_used);
        // i18n: {bin} is the name of the system's bin: "Trash" or "Recycle Bin".
        let form = tl!("The {bin} did not take {name}.");
        let card = Card {
            id: "card_bin_copy",
            heading: filled(form, &[("bin", &self.bin_name()), ("name", &name_of(&path))]),
            details: vec![tl!("A copy is kept in {place}.").replace("{place}", &place_of(&copy)), tl!("Delete the copy permanently?").to_owned()],
            yes: ("bin.copy.delete", tl!("Delete copy").to_owned()),
            no: ("bin.copy.keep", tl!("Keep copy")),
        };
        match self.bin_card(ctx, t, &card, program_used) {
            Some(true) if program => self.say_copy_stays(&path, &copy, tl!("a program cannot say yes to deleting a file permanently")),
            Some(true) => {
                self.binning.copy = None;
                self.delete_the_copy(ctx, &path, copy);
            }
            Some(false) => self.binning.copy = None,
            None => {}
        }
    }

    /// Draws a question of Delete file. → `Some(true)` for its yes, `Some(false)` for its no or Escape. The no button has the keyboard when the card first appears, so
    /// that Enter, pressed by habit, leaves things as they are.
    ///
    /// `program_used`: input a program handed the window has reached this question, so the keyboard may be where the program put it. The yes then takes a press of the
    /// pointer on the button and nothing of the keyboard, and in a program's frame the keyboard is given back to the no.
    fn bin_card(&mut self, ctx: &Context, t: Tokens, card: &Card, program_used: bool) -> Option<bool> {
        let screen = crate::dialog_room(ctx);
        let fresh = std::mem::take(&mut self.binning.fresh);
        let program = !self.person_acts();
        let (mut yes, mut no) = (false, false);
        let mut drawn: Vec<(&'static str, egui::Rect)> = Vec::new();
        let modal = crate::modal(ctx, Id::unique(card.id)).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_max_width((screen.width() - 80.0).clamp(220.0, 420.0));
            let label = ui.add(egui::Label::new(egui::RichText::new(&card.heading).font(theme::font(size::TAB + 1.0)).color(t.text)).wrap());
            label.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &card.heading));
            crate::window::widgets::dialog_label(ui, &card.heading, label.id);
            for detail in &card.details {
                ui.add(egui::Label::new(egui::RichText::new(detail).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
            }
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                crate::window::widgets::dialog_help(ui, card.id, None);
                let button = ui.add(egui::Button::new(egui::RichText::new(&card.yes.1).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                yes = if program_used { button.clicked_by(egui::PointerButton::Primary) } else { button.clicked() };
                drawn.push((card.yes.0, button.rect));
                let other = ui.add(egui::Button::new(egui::RichText::new(card.no.1).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                if fresh || program {
                    other.request_focus();
                }
                no = other.clicked();
                drawn.push((card.no.0, other.rect));
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect) in drawn {
            self.note(name, rect, true);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            no = true;
        }
        if no { Some(false) } else { yes.then_some(true) }
    }
}
