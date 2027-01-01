//! The drawing of the Define Styles dialog. The words of the dialog are here and nowhere else.

use diacraft_i18n::{reason, tc, tl};
use egui::{Context, Id, RichText, Ui, vec2};

use super::DefineStyles;
use crate::app::DiacraftApp;
use crate::window::theme::{self, Tokens, size};

/// What a press of the dialog asks for.
#[derive(Clone, Copy, Default)]
struct Pressed {
    add: bool,
    delete: bool,
    rename: bool,
    text: bool,
    shape: bool,
    apply: bool,
    ok: bool,
    cancel: bool,
}

/// What was drawn: the names, places and states of the controls, for the tests.
type Seen = Vec<(String, egui::Rect, bool)>;

impl DiacraftApp {
    pub(crate) fn define_styles_dialog(&mut self, ctx: &Context, t: Tokens) {
        self.refresh_styles();
        let Some(mut dialog) = self.ui.define_styles.take() else { return };
        if self.ui.text_dialog.is_none() {
            dialog.text_style = None;
        }
        // A dialog over this one takes the keys and the presses.
        let covered = dialog.rename.is_some() || dialog.shape.is_some() || self.ui.text_dialog.is_some();
        // With shapes selected the foot has Apply where it has OK with none.
        let selected = self.selection_here().is_some_and(|(_, ids)| !ids.is_empty());
        let width = (crate::dialog_room(ctx).width() - 60.0).clamp(280.0, 420.0);
        let mut pressed = Pressed::default();
        // Enter is OK while no control has the keyboard; one that has it (reached by Tab) takes Enter as a press of its own.
        if !covered && crate::window::widgets::take_default_enter(ctx, self.ui.menu_was_open) {
            (pressed.apply, pressed.ok) = (selected, !selected);
        }
        let mut seen: Seen = Vec::new();
        let modal = crate::modal(ctx, Id::unique("define_styles")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            crate::window::widgets::dialog_title(ui, &t, tl!("Define Styles"));
            ui.add_space(8.0);
            name_row(ui, &t, &mut dialog, !selected, &mut seen);
            based_on_row(ui, &t, &mut dialog, &mut seen);
            boxes(ui, &t, &mut dialog, &mut pressed, &mut seen);
            action_row(ui, &t, &dialog, &mut pressed, &mut seen);
            if let Some(error) = &dialog.error {
                ui.add_space(4.0);
                ui.add(egui::Label::new(RichText::new(reason(error)).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                crate::window::widgets::dialog_help(ui, "define_styles", None);
                if selected {
                    pressed.apply |= button(ui, &t, tl!("Apply"), "definestyles.apply", !dialog.name.trim().is_empty(), &mut seen);
                } else {
                    pressed.ok |= button(ui, &t, tl!("OK"), "definestyles.ok", true, &mut seen);
                }
                pressed.cancel |= button(ui, &t, tl!("Cancel"), "definestyles.cancel", true, &mut seen);
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !covered && crate::window::widgets::take_escape(ctx, self.ui.menu_was_open) {
            pressed.cancel = true;
        }
        self.ui.define_styles = Some(dialog);
        self.do_define_styles(pressed);
        self.rename_style_dialog(ctx, t);
        self.style_shape_dialog(ctx, t);
    }

    fn do_define_styles(&mut self, pressed: Pressed) {
        if pressed.cancel {
            self.close_define_styles();
        } else if pressed.ok {
            self.ok_define_styles();
        } else if pressed.apply {
            self.apply_define_styles();
        } else if pressed.add {
            self.save_style();
        } else if pressed.delete {
            self.delete_define_style();
        } else if pressed.rename {
            self.start_rename_style();
        } else if pressed.text {
            self.change_style_text();
        } else if pressed.shape {
            self.change_style_shape();
        }
    }
}

/// A button of the dialog. → whether it was pressed.
fn button(ui: &mut Ui, t: &Tokens, label: &str, name: &str, enabled: bool, seen: &mut Seen) -> bool {
    let r = ui.add_enabled(enabled, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL)).color(t.text)).min_size(vec2(76.0, 26.0)));
    seen.push((name.to_owned(), r.rect, enabled));
    r.clicked()
}

fn caption(ui: &mut Ui, t: &Tokens, words: &str) {
    ui.add_sized(vec2(90.0, 22.0), egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text)));
}

/// The Name box, which takes a new name too, with the list of the styles behind its arrow. With nothing selected (`new_entry`) the list begins with an entry for a new style.
fn name_row(ui: &mut Ui, t: &Tokens, d: &mut DefineStyles, new_entry: bool, seen: &mut Seen) {
    ui.horizontal(|ui| {
        caption(ui, t, tl!("Name"));
        let new_style = tl!("<New style>");
        let name = egui::TextEdit::singleline(&mut d.name).desired_width(180.0).char_limit(255).hint_text(new_style).font(theme::font(size::LABEL));
        let r = ui.add(name);
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, tl!("Name")));
        seen.push(("definestyles.name".to_owned(), r.rect, true));
        let list = ui.add(egui::Button::new(RichText::new("\u{25be}").font(theme::font(size::LABEL))).min_size(vec2(22.0, 22.0)));
        list.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tl!("Styles")));
        seen.push(("definestyles.name.list".to_owned(), list.rect, true));
        let (mut picked, mut new) = (None, false);
        egui::Popup::menu(&list).close_behavior(egui::PopupCloseBehavior::CloseOnClick).show(|ui| {
            egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                if new_entry {
                    let row = ui.add(egui::Button::selectable(d.name.is_empty(), RichText::new(new_style).font(theme::font(size::LABEL))));
                    seen.push(("definestyles.name.item.new".to_owned(), row.rect, true));
                    new = row.clicked();
                }
                for style in &d.styles {
                    let row = ui.add(egui::Button::selectable(false, RichText::new(&style.name).font(theme::font(size::LABEL))));
                    seen.push((format!("definestyles.name.item.{}", style.id), row.rect, true));
                    if row.clicked() {
                        picked = Some(style.id);
                    }
                }
            });
        });
        if let Some(id) = picked {
            d.load(id);
            d.error = None;
        } else if new {
            d.load_new();
            d.error = None;
        }
    });
}

fn based_on_row(ui: &mut Ui, t: &Tokens, d: &mut DefineStyles, seen: &mut Seen) {
    let chosen = d.chosen().map(|s| s.id);
    // Style 0 is based on nothing.
    let enabled = chosen != Some(0);
    ui.horizontal(|ui| {
        caption(ui, t, tl!("Based on"));
        let shown = d.styles.iter().find(|s| s.id == d.based_on).map_or_else(String::new, |s| s.name.clone());
        let mut based_on = d.based_on;
        let combo = ui.add_enabled_ui(enabled, |ui| {
            egui::ComboBox::from_id_salt("definestyles.basedon").width(200.0).selected_text(shown).show_ui(ui, |ui| {
                for style in d.styles.iter().filter(|s| Some(s.id) != chosen) {
                    let row = ui.add(egui::Button::selectable(style.id == based_on, RichText::new(&style.name).font(theme::font(size::LABEL))));
                    seen.push((format!("definestyles.basedon.item.{}", style.id), row.rect, true));
                    if row.clicked() {
                        based_on = style.id;
                    }
                }
            })
        });
        let response = combo.inner.response;
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, tl!("Based on")));
        seen.push(("definestyles.basedon".to_owned(), response.rect, enabled));
        d.based_on = based_on;
    });
}

/// A check box with its name. The mark is turned by the press.
fn check(ui: &mut Ui, t: &Tokens, label: &str, name: &str, on: &mut bool, seen: &mut Seen) {
    let r = ui.checkbox(on, RichText::new(label).font(theme::font(size::LABEL)).color(t.text));
    seen.push((name.to_owned(), r.rect, true));
}

/// Includes, Change, Hidden style and Preserve local formatting.
fn boxes(ui: &mut Ui, t: &Tokens, d: &mut DefineStyles, pressed: &mut Pressed, seen: &mut Seen) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        caption(ui, t, tl!("Includes"));
        let labels = [(tl!("Text"), "text"), (tc!("ribbon", "Line"), "line"), (tc!("ribbon", "Fill"), "fill")];
        for ((label, key), on) in labels.into_iter().zip(d.includes.iter_mut()) {
            check(ui, t, label, &format!("definestyles.includes.{key}"), on, seen);
        }
    });
    let named = !d.name.trim().is_empty();
    ui.horizontal(|ui| {
        caption(ui, t, tl!("Change"));
        pressed.text |= button(ui, t, tl!("Text..."), "definestyles.textbutton", named, seen);
        pressed.shape |= button(ui, t, tl!("Shape..."), "definestyles.shapebutton", named, seen);
    });
    check(ui, t, tl!("Hidden style"), "definestyles.hidden", &mut d.hidden, seen);
    check(ui, t, tl!("Preserve local formatting on apply"), "definestyles.preserve", &mut d.preserve, seen);
}

/// Add or Change, Delete and Rename.
fn action_row(ui: &mut Ui, t: &Tokens, d: &DefineStyles, pressed: &mut Pressed, seen: &mut Seen) {
    let chosen = d.chosen();
    let own = chosen.is_some_and(|s| !s.built_in);
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let words = if chosen.is_some() { tl!("Change") } else { tl!("Add") };
        pressed.add |= button(ui, t, words, "definestyles.add", !d.name.trim().is_empty(), seen);
        pressed.delete |= button(ui, t, tl!("Delete"), "definestyles.delete", own, seen);
        pressed.rename |= button(ui, t, tl!("Rename..."), "definestyles.rename", own, seen);
    });
}
