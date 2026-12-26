//! The list a person picks a language from, for the Text dialog's Language box and the Define Shape Data dialog's (one list for the whole
//! program, every tag of `lang::known` by its English name, none left out). The box shows the language's name, as a list box like the ones beside it (the box that adds a
//! language is a button); its list opens with a box that narrows it by words of a name or a tag. [`searched_box`] and [`find_box`] are the two parts that the Currency
//! list of Types and Units shares.

use diacraft_engine::doc::lang;
use diacraft_engine::{filter_words, keeps_language};
use diacraft_i18n::{nc_, tc, tl};
use diacraft_sort::SharedSort as _;
use egui::{RichText, Ui, vec2};

use crate::window::i18n::ribbon_label;
use crate::window::theme::{self, size};
use crate::window::widgets::menu_scroll::{self, Keys};

/// The most the open list of a list box takes, in points: the find box and the entries under it.
const LIST_ROOM: f32 = 300.0;

/// One Language box: what it shows and offers, and the names its parts are noted under.
pub(crate) struct LanguageBox<'a> {
    /// The names of the parts: `<name>` the box, `<name>.filter` the box that narrows the list and `<name>.item.<tag>` an entry.
    pub name: &'static str,
    /// The languages offered, as [`languages`] gives them.
    pub languages: &'a [(String, String)],
    /// Texts offered ahead of the list and shown as they are, each when the list does not hold it: what a file holds that is none of the list's.
    pub kept: [Option<&'a str>; 2],
    /// What is chosen: the empty text is no language, `None` shows nothing.
    pub chosen: Option<&'a str>,
    /// A box that does not apply is shown greyed.
    pub enabled: bool,
    pub width: f32,
    /// What the box says and is called while it shows no language: a button that adds one. `None` for a box that names the language chosen.
    pub caption: Option<&'static str>,
}

/// Every language a person can pick, `(tag, English name)`, by name: each tag of `lang::known`. The table is the program's own, so the list is no longer than it.
pub(crate) fn languages() -> Vec<(String, String)> {
    let mut list: Vec<(String, String)> =
        lang::known().iter().filter_map(|tag| lang::parse(tag).ok()).map(|tag| (tag.to_string(), lang::english_name(&tag))).collect();
    list.shared_sort_by(|a, b| a.1.cmp(&b.1));
    list
}

/// Draws the box and, while it is open, its list. → the tag picked in this frame. `filter` is what is typed in the list's find box.
pub(crate) fn language_box(ui: &mut Ui, this: &LanguageBox<'_>, filter: &mut String, seen: &mut Vec<(String, egui::Rect, bool)>) -> Option<String> {
    let shown = match this.chosen {
        Some("") => tl!("(no language)").to_owned(),
        Some(tag) => this.languages.iter().find(|(t, _)| t == tag).map_or_else(|| tag.to_owned(), |(_, name)| name.clone()),
        None => this.caption.map(ribbon_label).unwrap_or_default().to_owned(),
    };
    let (response, picked) = match this.caption {
        Some(_) => adding_button(ui, this, &shown, filter, seen),
        None => closed_box(ui, this, &shown, filter, seen),
    };
    response.widget_info(|| {
        let mut info =
            egui::WidgetInfo::labeled(egui::Role::ComboBox, this.enabled, ribbon_label(this.caption.unwrap_or(nc_!("ribbon", "Language"))));
        info.current_text_value = Some(shown.clone());
        info
    });
    seen.push((this.name.to_owned(), response.rect, this.enabled));
    picked
}

/// The box of the chosen language: a closed list box, as high and as coloured as the others, its word at the left and cut with an ellipsis where it does not fit.
fn closed_box(
    ui: &mut Ui,
    this: &LanguageBox<'_>,
    shown: &str,
    filter: &mut String,
    seen: &mut Vec<(String, egui::Rect, bool)>,
) -> (egui::Response, Option<String>) {
    let mut picked = None;
    let out = searched_box(ui, (this.name, shown), this.enabled, this.width, |ui, opened| picked = entries(ui, this, filter, seen, opened));
    (out, picked)
}

/// A closed list box whose open list starts with a find box: its name and what it says, whether it applies and its width. `list` draws the open list and is told
/// whether it opened in this frame.
pub(crate) fn searched_box(
    ui: &mut Ui,
    (name, shown): (&'static str, &str),
    enabled: bool,
    width: f32,
    list: impl FnOnce(&mut Ui, bool),
) -> egui::Response {
    let out = ui
        .add_enabled_ui(enabled, |ui| {
            ui.set_max_width(width);
            let was_open = egui::ComboBox::is_open(ui.ctx(), ui.make_persistent_id(egui::IdSalt::new(name)));
            egui::ComboBox::from_id_salt(name)
                .selected_text(RichText::new(shown).font(theme::font(size::LABEL)))
                .width(width)
                .height(LIST_ROOM)
                .truncate()
                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                .show_ui(ui, |ui| list(ui, !was_open))
        })
        .inner;
    out.response
}

/// The box that narrows the open list of a [`searched_box`] or a list like it, noted as `<name>.filter`, which takes the keyboard as the list opens (`opened`).
pub(crate) fn find_box(ui: &mut Ui, name: &str, hint: &str, filter: &mut String, opened: bool, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.set_min_width(240.0);
    let r = ui.add(egui::TextEdit::singleline(filter).desired_width(230.0).hint_text(hint).font(theme::font(size::LABEL)));
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, hint));
    seen.push((format!("{name}.filter"), r.rect, true));
    if opened {
        r.request_focus();
    }
}

/// The button that adds a language.
fn adding_button(
    ui: &mut Ui,
    this: &LanguageBox<'_>,
    shown: &str,
    filter: &mut String,
    seen: &mut Vec<(String, egui::Rect, bool)>,
) -> (egui::Response, Option<String>) {
    let button = ui.add_enabled(
        this.enabled,
        egui::Button::new(RichText::new(format!("{shown} \u{25be}")).font(theme::font(size::LABEL))).min_size(vec2(this.width, 20.0)).truncate(),
    );
    let opened = button.clicked();
    let mut picked = None;
    egui::Popup::menu(&button)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| picked = entries(ui, this, filter, seen, opened));
    (button, picked)
}

/// The open list: the box that narrows it, with the keyboard as it opens (`opened`), and under it the languages that are left. → the tag picked.
fn entries(ui: &mut Ui, this: &LanguageBox<'_>, filter: &mut String, seen: &mut Vec<(String, egui::Rect, bool)>, opened: bool) -> Option<String> {
    let mut picked = None;
    find_box(ui, this.name, tc!("ribbon", "Find a language"), filter, opened, seen);
    let asked = filter_words(filter);
    let mut own: Vec<&str> = Vec::new();
    for text in this.kept.iter().flatten().copied() {
        if !text.is_empty() && !own.contains(&text) && !this.languages.iter().any(|(tag, _)| tag == text) {
            own.push(text);
        }
    }
    let area = egui::ScrollArea::vertical().id_salt((this.name, "list")).max_height(220.0);
    menu_scroll::list(ui, "languages", Keys::Own, area, |ui| {
        let entries = own
            .iter()
            .map(|text| (*text, (*text).to_owned()))
            .chain(this.languages.iter().map(|(tag, name)| (tag.as_str(), format!("{name} ({tag})"))))
            .filter(|(tag, words)| keeps_language(&asked, words, tag));
        for (tag, words) in entries {
            let r = ui.add(
                egui::Button::selectable(this.chosen == Some(tag), RichText::new(words).font(theme::font(size::LABEL))).min_size(vec2(230.0, 18.0)),
            );
            seen.push((format!("{}.item.{tag}", this.name), r.rect, true));
            if r.clicked() {
                picked = Some(tag.to_owned());
            }
        }
    });
    if picked.is_some() {
        filter.clear();
        ui.close();
    }
    picked
}
