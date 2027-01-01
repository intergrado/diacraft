//! What the page draws: the heading, the commands at the left, the toolbar at the right with what moves entries between and along, and the box for the place.

use diacraft_i18n::tl;
use egui::{Label, Rect, RichText, Ui, vec2};

use super::QuickAccessDraft;
use super::list::{ListView, command_list};
use super::source::Source;
use crate::backstage::options_dialog::OptionsDialog;
use crate::help::ScreenTips as _;
use crate::window::theme::{self, Tokens, size};

/// From this width of the page, in points, the two lists stand side by side.
const LISTS_BESIDE_FROM: f32 = 440.0;

/// The width of a column of buttons, and the room between columns, in points.
const BUTTONS_W: f32 = 100.0;
const GAP: f32 = 8.0;

/// The most the list of sources opens, in points: all the choices show at once.
const SOURCES_H: f32 = 440.0;

/// The longest words the box over the list takes.
const WORDS_CHARS: usize = 100;

type Seen = Vec<(String, Rect, bool)>;

/// The page of the Quick Access Toolbar.
pub(in super::super) fn quick_access_page(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Seen) {
    let draft = &mut dialog.quick;
    heading(ui, t, draft.in_browser);
    let width = ui.available_width();
    if width >= LISTS_BESIDE_FROM {
        beside(ui, t, draft, width, seen);
    } else {
        over(ui, t, draft, seen);
    }
    ui.add_space(8.0);
    below_box(ui, t, draft, seen);
}

/// The page's name, and whose the toolbar is.
fn heading(ui: &mut Ui, t: &Tokens, in_browser: bool) {
    // i18n: The heading of the Quick Access Toolbar page of the Options dialog.
    let title = tl!("Customize the Quick Access Toolbar");
    ui.label(RichText::new(title).font(theme::font(size::TAB)).color(t.text));
    ui.add_space(4.0);
    let note = if in_browser {
        // i18n: The note of Options, Quick Access Toolbar in a browser: the toolbar is the person's and not a drawing's.
        tl!("The toolbar is for every drawing and is kept in this browser.")
    } else {
        // i18n: The note of Options, Quick Access Toolbar: the toolbar is the person's and not a drawing's.
        tl!("The toolbar is for every drawing and is kept on this computer.")
    };
    ui.add(Label::new(RichText::new(note).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
    ui.add_space(6.0);
}

/// The two lists side by side, Add and Remove between them and Move Up and Move Down after them.
fn beside(ui: &mut Ui, t: &Tokens, draft: &mut QuickAccessDraft, width: f32, seen: &mut Seen) {
    let list_w = ((width - 2.0 * BUTTONS_W - 3.0 * GAP) / 2.0).max(80.0);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        let top = column(ui, list_w, |ui| commands_part(ui, t, draft, seen));
        column(ui, BUTTONS_W, |ui| {
            down_to(ui, top);
            add_remove(ui, draft, seen);
        });
        column(ui, list_w, |ui| entries_part(ui, t, draft, Some(top), seen));
        column(ui, BUTTONS_W, |ui| {
            down_to(ui, top);
            up_down(ui, draft, seen);
        });
    });
}

/// The two lists over each other, the buttons between them.
fn over(ui: &mut Ui, t: &Tokens, draft: &mut QuickAccessDraft, seen: &mut Seen) {
    commands_part(ui, t, draft, seen);
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        add_remove(ui, draft, seen);
        up_down(ui, draft, seen);
    });
    ui.add_space(6.0);
    entries_part(ui, t, draft, None, seen);
}

/// One column `width` points wide.
fn column<R>(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.vertical(|ui| {
        ui.set_width(width);
        add(ui)
    })
    .inner
}

/// Leaves room until `top`, where the lists start.
fn down_to(ui: &mut Ui, top: f32) {
    ui.add_space((top - ui.cursor().top()).max(0.0));
}

fn caption(ui: &mut Ui, t: &Tokens, words: &str) {
    ui.label(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim));
}

/// Choose commands from, the box that narrows and the list of commands. → where the list starts.
fn commands_part(ui: &mut Ui, t: &Tokens, draft: &mut QuickAccessDraft, seen: &mut Seen) -> f32 {
    // i18n: The caption over the list of sources of Options, Quick Access Toolbar.
    let choose = tl!("Choose commands from");
    caption(ui, t, choose);
    source_box(ui, draft, choose, seen);
    search_box(ui, draft, seen);
    let top = ui.cursor().top();
    let reveal = std::mem::take(&mut draft.reveal.left);
    // i18n: The name assistive technology gives the list of commands of Options, Quick Access Toolbar.
    let label = tl!("Commands to choose");
    let chosen = draft.chosen_command();
    let view = ListView { element: "options.qat.commands", prefix: "options.qat.command.", label, rows: &draft.commands, chosen, reveal };
    let asked = command_list(ui, t, &view, seen);
    if let Some(row) = asked.chosen.and_then(|at| draft.commands.get(at)) {
        draft.left = Some(row.entry.id);
    }
    if asked.taken {
        draft.add();
        ui.ctx().request_repaint();
    }
    top
}

/// The toolbar in its order and Reset. With `top` the list starts there, beside the other one.
fn entries_part(ui: &mut Ui, t: &Tokens, draft: &mut QuickAccessDraft, top: Option<f32>, seen: &mut Seen) {
    // i18n: The caption over the list of the buttons of the Quick Access Toolbar, in the order they stand.
    let caption_words = tl!("On the toolbar");
    caption(ui, t, caption_words);
    if let Some(top) = top {
        down_to(ui, top);
    }
    let reveal = std::mem::take(&mut draft.reveal.right);
    // i18n: The name assistive technology gives the list of the buttons of Options, Quick Access Toolbar.
    let label = tl!("Buttons on the toolbar");
    let view = ListView { element: "options.qat.entries", prefix: "options.qat.entry.", label, rows: &draft.entries, chosen: draft.right, reveal };
    let asked = command_list(ui, t, &view, seen);
    if let Some(at) = asked.chosen {
        draft.right = Some(at);
    }
    if asked.taken {
        draft.remove();
        ui.ctx().request_repaint();
    }
    ui.add_space(4.0);
    // i18n: The button of Options, Quick Access Toolbar that gives Save, Undo and Redo again.
    let reset = tl!("Reset");
    if action(ui, reset, "options.qat.reset", true, None, seen) {
        draft.reset();
        ui.ctx().request_repaint();
    }
}

/// The list of sources.
fn source_box(ui: &mut Ui, draft: &mut QuickAccessDraft, name: &str, seen: &mut Seen) {
    let now = draft.source.caption();
    let combo = egui::ComboBox::from_id_salt("options_qat_source")
        .selected_text(RichText::new(now).font(theme::font(size::LABEL)))
        .width(ui.available_width())
        .height(SOURCES_H);
    let mut chosen = None;
    let out = combo.show_ui(ui, |ui| {
        for choice in Source::choices() {
            let item = ui.selectable_label(choice.key() == draft.source.key(), choice.caption());
            seen.push((format!("options.qat.source.{}", choice.key()), item.rect, true));
            if item.clicked() {
                chosen = Some(choice);
            }
        }
    });
    out.response
        .widget_info(|| egui::WidgetInfo { current_text_value: Some(now.to_owned()), ..egui::WidgetInfo::labeled(egui::Role::ComboBox, true, name) });
    seen.push(("options.qat.source".to_owned(), out.response.rect, true));
    if let Some(choice) = chosen {
        draft.choose_source(choice);
        ui.ctx().request_repaint();
    }
}

/// The box that narrows the list by the words typed.
fn search_box(ui: &mut Ui, draft: &mut QuickAccessDraft, seen: &mut Seen) {
    // i18n: The hint of the box over the list of commands of Options, Quick Access Toolbar.
    let hint = tl!("Type to narrow the list");
    let edit = egui::TextEdit::singleline(&mut draft.words)
        .hint_text(hint)
        .char_limit(WORDS_CHARS)
        .desired_width(ui.available_width())
        .font(theme::font(size::LABEL));
    let said = ui.add(edit);
    said.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, hint));
    seen.push(("options.qat.search".to_owned(), said.rect, true));
    if said.changed() {
        draft.narrow();
        ui.ctx().request_repaint();
    }
}

fn add_remove(ui: &mut Ui, draft: &mut QuickAccessDraft, seen: &mut Seen) {
    let refusal = draft.add_refusal();
    // i18n: The button that puts the chosen command on the Quick Access Toolbar.
    let add = tl!("Add");
    if action(ui, add, "options.qat.add", refusal.is_none(), refusal.as_deref(), seen) {
        draft.add();
        ui.ctx().request_repaint();
    }
    // i18n: The button that takes the chosen button off the Quick Access Toolbar.
    let remove = tl!("Remove");
    let chosen = draft.right.is_some_and(|at| at < draft.list.len());
    if action(ui, remove, "options.qat.remove", chosen, None, seen) {
        draft.remove();
        ui.ctx().request_repaint();
    }
}

fn up_down(ui: &mut Ui, draft: &mut QuickAccessDraft, seen: &mut Seen) {
    // i18n: The button that moves the chosen button one place toward the start of the Quick Access Toolbar.
    let up = tl!("Move Up");
    if action(ui, up, "options.qat.up", draft.step_to(false).is_some(), None, seen) {
        draft.step(false);
        ui.ctx().request_repaint();
    }
    // i18n: The button that moves the chosen button one place toward the end of the Quick Access Toolbar.
    let down = tl!("Move Down");
    if action(ui, down, "options.qat.down", draft.step_to(true).is_some(), None, seen) {
        draft.step(true);
        ui.ctx().request_repaint();
    }
}

/// A button of the page, noted as `key`. While it is greyed, its tip says `why`. → whether it was pressed.
fn action(ui: &mut Ui, label: &str, key: &str, enabled: bool, why: Option<&str>, seen: &mut Seen) -> bool {
    let button = egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).wrap().min_size(vec2(84.0, 26.0));
    let resp = ui.add_enabled(enabled, button);
    seen.push((key.to_owned(), resp.rect, enabled));
    let clicked = resp.clicked();
    if let Some(why) = why {
        resp.disabled_screen_tip(why);
    }
    clicked
}

/// Where the toolbar stands.
fn below_box(ui: &mut Ui, t: &Tokens, draft: &mut QuickAccessDraft, seen: &mut Seen) {
    // i18n: The check box of Options, Quick Access Toolbar: the toolbar stands under the ribbon and not on the title bar.
    let words = tl!("Show Quick Access Toolbar below the Ribbon");
    let said = ui.checkbox(&mut draft.below, RichText::new(words).font(theme::font(size::LABEL)).color(t.text));
    seen.push(("options.qat.below".to_owned(), said.rect, true));
}
