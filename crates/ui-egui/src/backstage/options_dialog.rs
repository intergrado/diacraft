//! The Options dialog: File, Options, its list of ten sections and the pages behind them.
//!
//! General, Proofing, Save, Language, Advanced, Customize Ribbon and Quick Access Toolbar have pages; the other sections are listed
//! quiet, with a tooltip that says they are not available yet. Customize Ribbon's Main Tabs list is where the Developer tab is turned on: its box is the one that can change, and the other tabs are ticked and
//! quiet. What each page holds, with the spec row of each box, is on the function that draws it. OK sends one window command for each
//! choice that was changed, and Cancel and Escape send none. The commands, which settings are saved, and what of the dialog is ours are
//! in `docs/commands/window.md` (`window.options`, and "Options: language and the ribbon").

mod advanced;
mod apply;
mod exported;
mod general;
mod language;
mod options_tab;
mod personal;
mod proofing;
mod quick_access;
mod save;
mod transitions;

pub(crate) use language::{AI_LINE, GUIDE_URL};
pub(crate) use options_tab::OptionsTab;

use advanced::{advanced_page, smoothing_step};
use apply::{StoredOptions, TypedOptions, send_option_commands, store_options, typed_options};
use general::general_page;
use quick_access::{QuickAccessDraft, quick_access_page};

use egui::{Context, CornerRadius, Id, RichText, Sense, Stroke, StrokeKind, Ui, vec2};

use diacraft_help::fold::Casing;
use diacraft_i18n::{filled, n_, tl};
use diacraft_units::Unit;

use crate::app::DiacraftApp;
use crate::commands::refusal::said_words;
use crate::help::ScreenTipStyle;
use crate::help::ScreenTips as _;
use crate::panes::measure::length_text;
use crate::ribbon::keytips::MacKeyTips;
use crate::window::theme::{self, ThemeChoice, Tokens, size};
use crate::window::widgets::{BoxMark, paint_check_box};

/// The sections of the dialog's list, in the order. An English name is the section's key; [`section_caption`] gives the name the dialog shows.
pub const SECTIONS: [&str; 10] = [
    // i18n: A page of the Options dialog: the settings that fit no other page.
    n_!("General"),
    // i18n: A page of the Options dialog: the settings of the spelling check.
    n_!("Proofing"),
    // i18n: A page of the Options dialog: the settings of saving. A noun where the language has one, not the command.
    n_!("Save"),
    // i18n: A page of the Options dialog: the languages of the window and of text.
    n_!("Language"),
    // i18n: A page of the Options dialog.
    n_!("Accessibility"),
    // i18n: A page of the Options dialog: the settings few people change.
    n_!("Advanced"),
    // i18n: A page of the Options dialog: which tabs the ribbon shows. Its row of the list has room for about 22 letters.
    n_!("Customize Ribbon"),
    // i18n: A page of the Options dialog: the small toolbar over the ribbon. Its row of the list has room for about 22 letters.
    n_!("Quick Access Toolbar"),
    // i18n: A page of the Options dialog: the programs added to DiaCraft.
    n_!("Add-ins"),
    // i18n: A page of the Options dialog: where a person says which files and macros are trusted.
    n_!("Trust Center"),
];

/// The least width the list of sections and the page beside it need, in points; a narrower dialog shows the page alone.
const BESIDE_FROM: f32 = 440.0;

/// The width of the list of sections, in points.
const LIST_W: f32 = 150.0;

/// The height of a row of a list, in points.
const ROW_H: f32 = 24.0;

/// The most the dialog is wide, in points; the Quick Access Toolbar page, with its two lists side by side, may be wider.
const WIDEST: f32 = 560.0;
const WIDEST_QUICK_ACCESS: f32 = 720.0;

/// Where a check box's words start, from the left of its row, in points; the words of the note under a row start there too.
const WORDS_AT: f32 = 26.0;

/// The most the pages' room is high, in points. A window 900 points high shows the Advanced page of a Mac down to the row of developer mode.
const MOST_CONTENT_H: f32 = 760.0;

/// The height the dialog needs beside the pages' room, in points: its title, its buttons, its margins and a little of the window round it.
const BESIDE_CONTENT_H: f32 = 140.0;

/// The Options dialog while it is open.
pub(crate) struct OptionsDialog {
    tab: OptionsTab,
    /// Whether the Developer tab was on when the dialog opened.
    start: bool,
    /// What the Developer box shows now.
    developer: bool,
    /// Whether "Select shapes partially within area" was on when the dialog opened, and what its box shows now.
    partial_start: bool,
    partial: bool,
    /// Whether "Pressing ENTER commits shape text" was on when the dialog opened, and what its box shows now.
    enter_start: bool,
    enter: bool,
    /// The boxes Name and Initials of General, and what the person had when the dialog opened.
    personal: personal::PersonalDraft,
    /// Whether "Show Shapes window ScreenTips" was on when the dialog opened, and what its box shows now.
    tips_start: bool,
    tips: bool,
    /// Whether "Show New screen on launch" was on when the dialog opened, and what its box shows now.
    new_screen_start: bool,
    new_screen: bool,
    /// Whether "Run in developer mode" was on when the dialog opened, and what its box shows now.
    developer_mode_start: bool,
    developer_mode: bool,
    /// Show Mini Toolbar on selection, of General.
    mini: general::MiniDraft,
    /// Whether "Show Action Tags on shapes" was on when the dialog opened, and what its box shows now.
    action_tags_start: bool,
    action_tags: bool,
    transitions: transitions::TransitionsDraft,
    /// The ScreenTip style when the dialog opened, and what it shows now.
    style_start: ScreenTipStyle,
    style: ScreenTipStyle,
    /// "Collapse the Search box by default", "Show other ScreenTips" and "Show shortcut keys in ScreenTips" when the dialog opened, and what their boxes show now.
    collapse_start: bool,
    collapse: bool,
    other_tips_start: bool,
    other_tips: bool,
    tip_keys_start: bool,
    tip_keys: bool,
    /// Color theme as the dialog opened with it, and as its list shows it now.
    theme_start: ThemeChoice,
    theme: ThemeChoice,
    /// Whether Enable AutoConnect was on when the dialog opened, and what its box shows now.
    autoconnect_start: bool,
    autoconnect: bool,
    /// The Freeform precision as a whole step from 0 to 10 when the dialog opened, and what its slider shows now.
    precision_start: u8,
    precision: u8,
    /// Whether "Zoom with the mouse wheel" was on when the dialog opened, and what its box shows now.
    zoom_with_wheel_start: bool,
    zoom_with_wheel: bool,
    /// The Freeform smoothing as a whole step from 0 to 10 when the dialog opened, and what its slider shows now.
    smoothing_start: u8,
    smoothing: u8,
    /// What "Show KeyTips with" showed when the dialog opened, and what it shows now: `None` but on a Mac desktop, where alone the row is drawn.
    mac_keytips: Option<(MacKeyTips, MacKeyTips)>,
    /// The minimum distance between doubled connection points as the box showed it when the dialog opened, and as it shows now (a length with a unit, millimetres at first).
    min_gap_start: String,
    min_gap: String,
    /// Why OK was refused: the box holds no distance in the range. Said under the box, and the dialog stays open.
    error: Option<String>,
    /// Show this number of Recent Documents as the box showed it when the dialog opened, and as it shows now.
    recent_start: String,
    recent: String,
    /// Why OK was refused: the box of the number of recent drawings holds no whole number from 0 to 50. Said under the box, and the dialog stays open.
    recent_error: Option<String>,
    /// Maximum number of undos (File, Options, Advanced; `window.maxUndos`) as the box showed it when the dialog opened, and as it shows now.
    max_undos_start: String,
    max_undos: String,
    /// Why OK was refused: the box of the maximum number of undos holds no whole number from 0 to 1000. Said under the box, and the dialog stays open.
    max_undos_error: Option<String>,
    /// Save AutoRecover information every [n] minutes: the Save page's check box and box, and what the window had when the dialog opened.
    recovery: save::RecoveryDraft,
    /// The Save page's box for exported pictures.
    exported: exported::ExportedDraft,
    /// The Language page's rows.
    language: language::LanguageDraft,
    /// The Proofing page's boxes, and whether its button for the custom dictionaries was pressed.
    proofing: proofing::ProofingDraft,
    proofing_dictionaries: bool,
    proofing_autocorrect: bool,
    /// The Quick Access Toolbar page.
    quick: QuickAccessDraft,
}

/// What a press in the dialog chose, taken after the card is drawn.
#[derive(Default)]
struct Pressed {
    ok: bool,
    cancel: bool,
}

/// One check box row: its words, whether it is ticked, whether a press can change it, its test key and its quiet tooltip.
struct CheckRow<'a> {
    label: &'a str,
    on: bool,
    works: bool,
    key: String,
    quiet: &'a str,
}

impl DiacraftApp {
    /// Whether the Options dialog is open, and on which tab.
    pub fn options_dialog_tab(&self) -> Option<&'static str> {
        self.ui.options_dialog.as_ref().map(|d| d.tab.name())
    }

    /// Opens the dialog on `tab`, with the boxes as the window has them. One that is open keeps what was chosen. The File view closes behind it.
    pub(crate) fn open_options_dialog(&mut self, tab: OptionsTab) {
        self.ui.backstage = None;
        match self.ui.options_dialog.as_mut() {
            Some(dialog) => dialog.tab = tab,
            None => {
                let (on, partial, enter) = (self.developer_tab(), self.select_partial(), self.enter_ends_text());
                let personal = personal::PersonalDraft::of(self.person_author());
                let gap = length_text(self.connection_min_gap(), Unit::Millimetre);
                let tips = self.shapes_tips();
                let (style, collapse, other_tips, tip_keys) = (self.screentip_style(), self.search_collapsed(), self.other_tips(), self.tip_keys());
                let new_screen = self.new_screen_on_launch();
                let developer_mode = self.developer_mode();
                let action_tags = self.show_action_tags();
                let (theme, autoconnect, zoom_with_wheel) = (self.theme_choice(), self.enable_autoconnect(), self.zoom_with_wheel());
                let (precision, smoothing) = (smoothing_step(self.freeform_precision()), smoothing_step(self.freeform_smoothing()));
                let mac_keytips = self.on_a_mac_desktop().then(|| (self.mac_keytips(), self.mac_keytips()));
                let recent = self.recent_count().to_string();
                let max_undos = self.max_undos().to_string();
                let recovery = save::RecoveryDraft::of(self.recovery_interval(), self.keeps_last_version(), self.keeps_copies_in_a_page());
                let exported = exported::ExportedDraft::of(self.can_open_exported_pictures(), self.opens_exported_pictures());
                let language = language::LanguageDraft::of(self);
                let proofing = proofing::ProofingDraft::of(self);
                let casing = Casing::for_language(self.display_language_code());
                let quick = QuickAccessDraft::of(self.quick_access_prefs(), casing, self.in_browser());
                self.ui.options_dialog = Some(OptionsDialog {
                    tab,
                    start: on,
                    developer: on,
                    partial_start: partial,
                    partial,
                    enter_start: enter,
                    enter,
                    personal,
                    tips_start: tips,
                    tips,
                    new_screen_start: new_screen,
                    new_screen,
                    developer_mode_start: developer_mode,
                    developer_mode,
                    action_tags_start: action_tags,
                    action_tags,
                    transitions: transitions::TransitionsDraft::of(self),
                    style_start: style,
                    style,
                    collapse_start: collapse,
                    collapse,
                    mini: general::MiniDraft::of(self.mini_on_selection()),
                    other_tips_start: other_tips,
                    other_tips,
                    tip_keys_start: tip_keys,
                    tip_keys,
                    theme_start: theme,
                    theme,
                    autoconnect_start: autoconnect,
                    autoconnect,
                    precision_start: precision,
                    precision,
                    zoom_with_wheel_start: zoom_with_wheel,
                    zoom_with_wheel,
                    smoothing_start: smoothing,
                    smoothing,
                    mac_keytips,
                    min_gap_start: gap.clone(),
                    min_gap: gap,
                    error: None,
                    recent_start: recent.clone(),
                    recent,
                    recent_error: None,
                    max_undos_start: max_undos.clone(),
                    max_undos,
                    max_undos_error: None,
                    recovery,
                    exported,
                    language,
                    proofing,
                    proofing_dictionaries: false,
                    proofing_autocorrect: false,
                    quick,
                });
            }
        }
    }

    pub(crate) fn close_options_dialog(&mut self) {
        self.ui.options_dialog = None;
        self.forget_half_dictionary();
    }

    /// OK: the dialog closes and sends one command for each choice that was changed, as the `window.options` params doc lists them (its row in `commands/app_views.rs`).
    /// When a box refuses what was typed (no value, or one out of its range), **the dialog stays open** on that box's page with the words under the box, and nothing is sent.
    fn apply_options_dialog(&mut self) {
        let Some((start, now, partial_start, partial)) = self.ui.options_dialog.as_ref().map(|d| (d.start, d.developer, d.partial_start, d.partial))
        else {
            return;
        };
        let typed = match self.ui.options_dialog.as_ref().map(typed_options) {
            Some(Ok(typed)) => typed,
            Some(Err(refusal)) => {
                if let Some(dialog) = self.ui.options_dialog.as_mut() {
                    dialog.refuse(refusal);
                }
                return;
            }
            None => return,
        };
        let TypedOptions { gap, recent, max_undos } = typed;
        let (recovery, keep, exported) = (self.recovery_choice(), self.keep_choice(), self.exported_choice());
        if recovery == save::Choice::Refused {
            return;
        }
        // The name and initials are checked last: what comes before changes nothing, so a refusal here leaves all as it was.
        if !self.apply_personal() {
            return;
        }
        let enter = self.ui.options_dialog.as_ref().filter(|d| d.enter != d.enter_start).map(|d| d.enter);
        let tips = self.ui.options_dialog.as_ref().filter(|d| d.tips != d.tips_start).map(|d| d.tips);
        let tip_changes = self.ui.options_dialog.as_ref().map(OptionsDialog::tip_changes).unwrap_or_default();
        let language_changes = self.ui.options_dialog.as_ref().map(|d| d.language.changes()).unwrap_or_default();
        let proofing_change = self.ui.options_dialog.as_ref().and_then(|d| d.proofing.change());
        let toolbar = self.ui.options_dialog.as_ref().map(|d| d.quick.changes()).unwrap_or_default();
        let new_screen = self.ui.options_dialog.as_ref().filter(|d| d.new_screen != d.new_screen_start).map(|d| d.new_screen);
        let developer_mode = self.ui.options_dialog.as_ref().filter(|d| d.developer_mode != d.developer_mode_start).map(|d| d.developer_mode);
        let action_tags = self.ui.options_dialog.as_ref().filter(|d| d.action_tags != d.action_tags_start).map(|d| d.action_tags);
        let mac_keytips = self.ui.options_dialog.as_ref().and_then(|d| d.mac_keytips).filter(|(start, now)| start != now).map(|(_, now)| now);
        let theme = self.ui.options_dialog.as_ref().filter(|d| d.theme != d.theme_start).map(|d| d.theme);
        let autoconnect = self.ui.options_dialog.as_ref().filter(|d| d.autoconnect != d.autoconnect_start).map(|d| d.autoconnect);
        let precision = self.ui.options_dialog.as_ref().filter(|d| d.precision != d.precision_start).map(|d| d.precision);
        let zoom_with_wheel = self.ui.options_dialog.as_ref().filter(|d| d.zoom_with_wheel != d.zoom_with_wheel_start).map(|d| d.zoom_with_wheel);
        let smoothing = self.ui.options_dialog.as_ref().filter(|d| d.smoothing != d.smoothing_start).map(|d| d.smoothing);
        self.close_options_dialog();
        self.send_recovery_choice(recovery, keep);
        self.send_exported_choice(exported);
        send_option_commands(self, proofing_change, language_changes, tip_changes, toolbar);
        let stored = StoredOptions {
            mac_keytips,
            recent,
            max_undos,
            tips,
            new_screen,
            developer_mode,
            action_tags,
            start,
            now,
            partial_start,
            partial,
            enter,
            gap,
            theme,
            autoconnect,
            precision,
            zoom_with_wheel,
            smoothing,
        };
        store_options(self, stored);
    }

    pub(crate) fn options_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.ui.options_dialog.take() else { return };
        let screen = crate::dialog_room(ctx);
        let widest = if dialog.tab == OptionsTab::QuickAccess { WIDEST_QUICK_ACCESS } else { WIDEST };
        let width = (screen.width() - 60.0).clamp(280.0, widest);
        let content_h = (screen.height() - BESIDE_CONTENT_H).clamp(140.0, MOST_CONTENT_H);
        let mut pressed = Pressed::default();
        // The Custom Dictionaries window stands over the dialog and takes the keys and the pointer.
        let covered = self.ui.proof.dictionaries.is_some() || self.ui.proof.auto_correct.is_some();
        // Enter is OK while no control has the keyboard; one that has it (reached by Tab) takes Enter as a press of its own.
        if !covered && crate::window::widgets::take_default_enter(ctx, self.ui.menu_was_open) {
            pressed.ok = true;
        }
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = crate::modal(ctx, Id::unique("options_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            // i18n: The title of the Options dialog.
            crate::window::widgets::dialog_title(ui, &t, tl!("Options"));
            ui.add_space(8.0);
            ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
            egui::ScrollArea::vertical()
                .id_salt("options_content")
                .min_scrolled_height(content_h)
                .max_height(content_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let inner = ui.available_width();
                    ui.set_width(inner);
                    body(ui, &t, &mut dialog, &mut seen);
                });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                crate::window::widgets::dialog_help(ui, "options", Some(dialog.tab.name()));
                for (label, key, ok) in [(tl!("OK"), "options.ok", true), (tl!("Cancel"), "options.cancel", false)] {
                    let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), b.rect, true));
                    if b.clicked() {
                        if ok { pressed.ok = true } else { pressed.cancel = true }
                    }
                }
            });
        });
        crate::dialogs::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !covered && crate::window::widgets::take_escape(ctx, self.ui.menu_was_open) {
            pressed.cancel = true;
        }
        if dialog.language.take_guide_click() {
            self.click_opens(ctx, language::GUIDE_URL);
        }
        if dialog.language.editing.take_dictionary_pick() {
            self.ask_for_dictionary();
        }
        // A dictionary was added: the states the page lists are read again.
        if self.take_language_added() {
            dialog.language.editing.read_states(self);
        }
        if std::mem::take(&mut dialog.proofing_dictionaries) {
            self.open_custom_dictionaries();
        }
        if std::mem::take(&mut dialog.proofing_autocorrect)
            && let Err(why) = self.open_auto_correct(None)
        {
            self.set_notice(&said_words(&why));
        }
        // The line under the list is in the marked language, so that language's catalog is wanted while the page shows.
        self.fetch_catalog(ctx, dialog.language.previewed());
        self.ui.options_dialog = Some(dialog);
        if pressed.cancel {
            self.close_options_dialog();
        } else if pressed.ok {
            self.apply_options_dialog();
        }
    }
}

/// The name of the section `name` as the dialog shows it: the catalog's row for the English name, else the English name.
fn section_caption(name: &str) -> &str {
    diacraft_i18n::text(name)
}

/// The list of sections beside the page of the one open, or the page alone in a narrow window.
fn body(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    let width = ui.available_width();
    if width < BESIDE_FROM {
        // The list of sections does not fit beside the page: the ones that work are a row of buttons over it, so that a narrow window reaches both (`options.page.<name>`: the list itself, `options.section.<name>`, is left out there).
        ui.horizontal_wrapped(|ui| {
            for tab in OptionsTab::ALL.iter().copied() {
                let caption = section_caption(tab.name());
                let button = ui.selectable_label(dialog.tab == tab, RichText::new(caption).font(theme::font(size::LABEL)).color(t.text));
                seen.push((format!("options.page.{}", tab.name()), button.rect, true));
                if button.clicked() {
                    dialog.tab = tab;
                }
            }
        });
        ui.add_space(6.0);
        page(ui, t, dialog, seen);
        return;
    }
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.vertical(|ui| {
            ui.set_width(LIST_W);
            if let Some(chosen) = sections(ui, t, dialog.tab, seen) {
                dialog.tab = chosen;
            }
        });
        ui.add_space(12.0);
        ui.vertical(|ui| {
            ui.set_width(width - LIST_W - 12.0);
            page(ui, t, dialog, seen);
        });
    });
}

/// The list of the ten sections: those that work can be chosen (the open one is shaded), and the rest are quiet and say they are not available yet. → the section a click chose.
fn sections(ui: &mut Ui, t: &Tokens, open: OptionsTab, seen: &mut Vec<(String, egui::Rect, bool)>) -> Option<OptionsTab> {
    ui.spacing_mut().item_spacing.y = 2.0;
    let mut chosen = None;
    for name in SECTIONS {
        let tab = OptionsTab::from_name(name);
        let works = tab.is_some();
        let caption = section_caption(name);
        let (rect, resp) = ui.allocate_exact_size(vec2(LIST_W, ROW_H), if works { Sense::click() } else { Sense::hover() });
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, works, tab == Some(open), caption));
        let painter = ui.painter_at(rect);
        if tab == Some(open) {
            painter.rect_filled(rect, CornerRadius::same(3), t.hover);
        }
        let colour = if works { t.text } else { t.text_disabled };
        painter.text(egui::pos2(rect.left() + 8.0, rect.center().y), egui::Align2::LEFT_CENTER, caption, theme::font(size::LABEL), colour);
        seen.push((format!("options.section.{name}"), rect, works));
        if !works {
            // i18n: The tip of a page of the Options dialog that is not built. {name} is the page's name.
            resp.screen_tip(tl!("{name} (not available yet)").replace("{name}", caption));
        } else if resp.clicked() {
            chosen = tab;
        }
    }
    chosen
}

/// The page of the section that is open.
fn page(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    match dialog.tab {
        OptionsTab::General => general_page(ui, t, dialog, seen),
        OptionsTab::Save => save::save_page(ui, t, dialog, seen),
        OptionsTab::Language => language::language_page(ui, t, dialog, seen),
        OptionsTab::Proofing => proofing::proofing_page(ui, t, dialog, seen),
        OptionsTab::CustomizeRibbon => ribbon_page(ui, t, dialog, seen),
        OptionsTab::Advanced => advanced_page(ui, t, dialog, seen),
        OptionsTab::QuickAccess => quick_access_page(ui, t, dialog, seen),
    }
}

/// The page of Customize Ribbon: the Main Tabs, with the Developer tab's box.
fn ribbon_page(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    // i18n: The heading of the Customize Ribbon page of the Options dialog.
    ui.label(RichText::new(tl!("Customize the ribbon")).font(theme::font(size::TAB)).color(t.text));
    ui.add_space(4.0);
    ui.label(RichText::new(tl!("Main Tabs")).font(theme::font(size::LABEL)).color(t.text_dim));
    ui.spacing_mut().item_spacing.y = 2.0;
    let tabs = crate::ribbon::spec::visible_tabs(crate::ribbon::spec::TabContext {
        developer: true,
        org_chart: false,
        ..crate::ribbon::spec::TabContext::default()
    });
    for tab in tabs {
        let working = tab.label == "Developer";
        let on = if working { dialog.developer } else { true };
        let caption = crate::ribbon::spec::tab_caption(tab.label);
        let quiet = filled(tl!("{tab} always shows: the window cannot hide it yet"), &[("tab", caption)]);
        if check_row(ui, t, row(caption, on, working, format!("options.tab.{}", tab.label), &quiet), seen) {
            dialog.developer = !dialog.developer;
        }
    }
    ui.add_space(8.0);
    let words = tl!(
        "Tick Developer to show its tab on the ribbon. The choice is kept with your settings, so the next window starts with the tab as you left it. The other tabs always show: the window cannot hide them yet."
    );
    let said = ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
    seen.push(("options.note".to_owned(), said.rect, true));
}

/// One check box row to draw.
fn row<'a>(label: &'a str, on: bool, works: bool, key: String, quiet: &'a str) -> CheckRow<'a> {
    CheckRow { label, on, works, key, quiet }
}

/// A check box row for `label`, known to tests as `key`: ticked or not, and whether a press can change it (when it cannot, `quiet` is its tooltip). → whether it was pressed.
fn check_row(ui: &mut Ui, t: &Tokens, row: CheckRow<'_>, seen: &mut Vec<(String, egui::Rect, bool)>) -> bool {
    let width = ui.available_width().max(60.0);
    check_row_width(ui, t, row, width, seen)
}

/// [`check_row`] over a row of `width` points, for a check box that has others of its row beside it (the Save page's).
fn check_row_width(ui: &mut Ui, t: &Tokens, row: CheckRow<'_>, width: f32, seen: &mut Vec<(String, egui::Rect, bool)>) -> bool {
    let CheckRow { label, on, works, key, quiet } = row;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, ROW_H), if works { Sense::click() } else { Sense::hover() });
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, works, on, label));
    let painter = ui.painter_at(rect);
    if works && resp.hovered() {
        painter.rect_filled(rect, CornerRadius::same(3), t.hover);
    }
    if resp.has_focus() {
        painter.rect_stroke(rect.shrink(0.5), CornerRadius::same(3), Stroke::new(1.0, t.accent), StrokeKind::Inside);
    }
    let b = egui::Rect::from_center_size(egui::pos2(rect.left() + 11.0, rect.center().y), vec2(14.0, 14.0));
    let (fill, edge) = if works { (if on { t.accent } else { t.input_fill }, t.input_border) } else { (t.input_fill, t.text_disabled) };
    let mark = if on { BoxMark::Tick(if works { t.accent_text } else { t.text_disabled }) } else { BoxMark::Clear };
    paint_check_box(&painter, b, fill, edge, mark);
    let colour = if works { t.text } else { t.text_disabled };
    painter.text(egui::pos2(rect.left() + WORDS_AT, rect.center().y), egui::Align2::LEFT_CENTER, label, theme::font(size::LABEL), colour);
    seen.push((key, rect, works));
    if !works {
        resp.screen_tip(quiet);
        return false;
    }
    resp.clicked()
}

/// The note under a row, noted as `options.note.<name>`: dim, wrapped and from where a check box's words start. One sentence, two at most; a row whose name says all has none.
fn row_note(ui: &mut Ui, t: &Tokens, words: &str, name: &str, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.horizontal(|ui| {
        ui.add_space(WORDS_AT);
        let said = ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
        seen.push((format!("options.note.{name}"), said.rect, true));
    });
    // More room under the note than over it: it reads as the row's above it.
    ui.add_space(4.0);
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/backstage/options_dialog/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/ui-egui/src/backstage/options_dialog/seams.rs"]
mod seams;
