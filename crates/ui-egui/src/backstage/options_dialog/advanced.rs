//! The Advanced page of the Options dialog: its rows with the note under each, the boxes that take a number or a length, and what those boxes take.

use diacraft_engine::draw::conn_points::{MAX_MIN_GAP, MIN_MIN_GAP};
use diacraft_i18n::{filled, n_, tl};
use diacraft_units::Unit;
use egui::{Context, RichText, Ui, vec2};

use super::{OptionsDialog, check_row, row, row_note};
use crate::app::DiacraftApp;
use crate::commands::shortcuts;
use crate::help::ScreenTips as _;
use crate::host::prefs_host::{MOST_FREEFORM_PRECISION, MOST_FREEFORM_SMOOTHING, MOST_UNDOS};
use crate::panes::measure::{length_text, parse_length};
use crate::ribbon::keytips::MacKeyTips;
use crate::window::theme::{self, Tokens, size};

/// The longest text the box of the number of recent drawings takes, in characters.
const RECENT_CHARS: usize = 8;

/// The longest text the box of the minimum distance takes, in characters.
const MIN_GAP_CHARS: usize = 32;

/// The longest text the box of the maximum number of undos takes, in characters.
const MAX_UNDOS_CHARS: usize = 8;

/// The page of Advanced: under Editing options, "Select shapes partially within area" (off at first, kept with the
/// person's settings), "Pressing ENTER commits shape text" (off at first, kept with the person's settings), the minimum distance between doubled connection points, "Enable AutoConnect", the Freeform precision and smoothing,
/// "Zoom with the mouse wheel" (off at first, kept with the person's settings) and the maximum number of undos; under
/// Display, the three ScreenTip boxes, "Show Action Tags on shapes" (on at first, kept with the person's settings), "Enable transitions" (`transitions.rs`), the number of recent drawings, "Show New
/// screen on launch" and, on a Mac desktop alone, "Show KeyTips with"; under General, "Run in developer mode".
/// **Ours:** the General group, as R27 names the page only, the notes under the rows and the line at the foot.
pub(super) fn advanced_page(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.label(RichText::new(tl!("Advanced")).font(theme::font(size::TAB)).color(t.text));
    ui.add_space(4.0);
    editing_rows(ui, t, dialog, seen);
    display_rows(ui, t, dialog, seen);
    general_rows(ui, t, dialog, seen);
    ui.add_space(4.0);
    // i18n: The line at the foot of Options, Advanced. A note is the short line under a box.
    let foot = tl!("Kept with your settings, unless a note says otherwise.");
    let said = ui.add(egui::Label::new(RichText::new(foot).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
    seen.push(("options.note.foot".to_owned(), said.rect, true));
}

/// The group Editing options.
fn editing_rows(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.label(RichText::new(tl!("Editing options")).font(theme::font(size::LABEL)).color(t.text_dim));
    ui.spacing_mut().item_spacing.y = 2.0;
    if check_row(ui, t, row(tl!("Select shapes partially within area"), dialog.partial, true, "options.partial".to_owned(), ""), seen) {
        dialog.partial = !dialog.partial;
    }
    // i18n: The note under "Select shapes partially within area". A net is the rectangle a drag of the pointer draws to select shapes; Area Select and Lasso Select are commands.
    let note = tl!("A net, Area Select and Lasso Select also take shapes they only touch.");
    row_note(ui, t, note, "partial", seen);
    if check_row(ui, t, row(tl!("Pressing ENTER commits shape text"), dialog.enter, true, "options.enterEndsText".to_owned(), ""), seen) {
        dialog.enter = !dialog.enter;
    }
    // i18n: The note under "Pressing ENTER commits shape text". Shift and Enter are the keys of those names.
    row_note(ui, t, tl!("On, Shift+Enter starts a new line."), "enterEndsText", seen);
    min_gap_row(ui, t, dialog, seen);
    let note = doubling_note(ui.ctx());
    row_note(ui, t, &note, "min_gap", seen);
    if check_row(ui, t, row(tl!("Enable AutoConnect"), dialog.autoconnect, true, "options.enableAutoConnect".to_owned(), ""), seen) {
        dialog.autoconnect = !dialog.autoconnect;
    }
    // i18n: The note under "Enable AutoConnect". AutoConnect is the name of the feature that shows arrows beside a shape; View is a ribbon tab.
    let note = tl!("Off, no drawing shows AutoConnect arrows, and the AutoConnect box of the View tab is grayed out.");
    row_note(ui, t, note, "enableAutoConnect", seen);
    precision_row(ui, t, dialog, seen);
    smoothing_row(ui, t, dialog, seen);
    if check_row(ui, t, row(tl!("Zoom with the mouse wheel"), dialog.zoom_with_wheel, true, "options.zoomWithWheel".to_owned(), ""), seen) {
        dialog.zoom_with_wheel = !dialog.zoom_with_wheel;
    }
    max_undos_row(ui, t, dialog, seen);
}

/// The whole step of a Freeform slider, 0 to 10, nearest the window's value of 0 to 1.
pub(super) fn smoothing_step(value: f64) -> u8 {
    let step = value * f64::from(MOST_FREEFORM_SMOOTHING);
    (0..MOST_FREEFORM_SMOOTHING).find(|&n| step < f64::from(n) + 0.5).unwrap_or(MOST_FREEFORM_SMOOTHING)
}

/// The row "Freeform precision": a slider from 0 (Tight) to 10 (Loose) with its number beside it. **Ours:** the number.
fn precision_row(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    const CAPTION: &str = n_!("Freeform precision");
    // i18n: The tip of the slider "Freeform precision". Freeform is the name of a drawing tool; the pointer is the mouse or pen.
    let tip = tl!("How near the curve of the Freeform tool stays to the way of the pointer.");
    freeform_slider_row(ui, t, (CAPTION, tip), "freeformPrecision", &mut dialog.precision, MOST_FREEFORM_PRECISION, seen);
}

/// The row "Freeform smoothing": a slider from 0 (Tight) to 10 (Loose) with its number beside it. **Ours:** the number.
fn smoothing_row(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    const CAPTION: &str = n_!("Freeform smoothing");
    // i18n: The tip of the slider "Freeform smoothing". Freeform is the name of a drawing tool.
    let tip = tl!("How much a stroke of the Freeform tool is smoothed before its curve is fitted.");
    freeform_slider_row(ui, t, (CAPTION, tip), "freeformSmoothing", &mut dialog.smoothing, MOST_FREEFORM_SMOOTHING, seen);
}

/// One Freeform slider row: its caption, the slider from 0 (Tight) to `most` (Loose) and its number beside it, under the test keys `options.<name>` and
/// `options.<name>.value`. What the slider does is its ScreenTip, not a note under it: the page fits the dialog's room with the rows it has.
fn freeform_slider_row(
    ui: &mut Ui,
    t: &Tokens,
    (caption, tip): (&str, &str),
    name: &str,
    value: &mut u8,
    most: u8,
    seen: &mut Vec<(String, egui::Rect, bool)>,
) {
    let caption = diacraft_i18n::text(caption);
    let said = |words: &str| RichText::new(words).font(theme::font(size::LABEL)).color(t.text);
    // The slider, its ends and its number are one piece, which goes under the caption in a dialog too narrow for both in one row.
    ui.horizontal_wrapped(|ui| {
        ui.label(said(caption));
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            // The rail of an idle slider is the fill of an idle widget, which is white on the dialog's own ground.
            DiacraftApp::slider_colours(ui, t);
            // i18n: An end of the slider of how smooth a freeform line is drawn.
            ui.label(said(tl!("Tight")));
            let slider = ui.add(egui::Slider::new(&mut *value, 0..=most).show_value(false)).screen_tip(tip);
            slider.widget_info(|| egui::WidgetInfo::slider(true, f64::from(*value), caption));
            seen.push((format!("options.{name}"), slider.rect, true));
            // i18n: An end of the slider of how smooth a freeform line is drawn.
            ui.label(said(tl!("Loose")));
            let number = ui.label(said(&value.to_string()));
            seen.push((format!("options.{name}.value"), number.rect, true));
        });
    });
}

/// The group Display. The boxes of the shortcut keys and of the action tags have no note: their names say all.
fn display_rows(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.add_space(4.0);
    ui.label(RichText::new(tl!("Display")).font(theme::font(size::LABEL)).color(t.text_dim));
    if check_row(ui, t, row(tl!("Show Shapes window ScreenTips"), dialog.tips, true, "options.shapesTips".to_owned(), ""), seen) {
        dialog.tips = !dialog.tips;
    }
    // i18n: The note under "Show Shapes window ScreenTips".
    row_note(ui, t, tl!("A shape in the Shapes window shows its name under the pointer."), "shapesTips", seen);
    if check_row(ui, t, row(tl!("Show other ScreenTips"), dialog.other_tips, true, "options.otherTips".to_owned(), ""), seen) {
        dialog.other_tips = !dialog.other_tips;
    }
    // i18n: The note under "Show other ScreenTips": which tips the box covers.
    row_note(ui, t, tl!("The tips of the status bar, the panes and the page tabs."), "otherTips", seen);
    if check_row(ui, t, row(tl!("Show shortcut keys in ScreenTips"), dialog.tip_keys, true, "options.tipKeys".to_owned(), ""), seen) {
        dialog.tip_keys = !dialog.tip_keys;
    }
    if check_row(ui, t, row(tl!("Show Action Tags on shapes"), dialog.action_tags, true, "options.showActionTags".to_owned(), ""), seen) {
        dialog.action_tags = !dialog.action_tags;
    }
    dialog.transitions.draw(ui, t, seen);
    ui.add_space(4.0);
    recent_count_row(ui, t, dialog, seen);
    // i18n: The note under "Show this number of Recent Documents": the numbers the box takes, and that 0 hides the list without emptying it.
    row_note(ui, t, tl!("0 to 50. 0 shows none; the list is kept."), "recentCount", seen);
    if check_row(ui, t, row(tl!("Show New screen on launch"), dialog.new_screen, true, "options.newScreen".to_owned(), ""), seen) {
        dialog.new_screen = !dialog.new_screen;
    }
    // i18n: The note under "Show New screen on launch". "On" means with the box ticked; Home is the File view's Home page.
    row_note(ui, t, tl!("On, DiaCraft starts on Home. Takes effect at the next start."), "newScreen", seen);
    if let Some((_, choice)) = dialog.mac_keytips.as_mut() {
        mac_keytips_row(ui, t, choice, seen);
        // i18n: The note under "Show KeyTips with" on a Mac. The letters are the KeyTips; the tap is of the Option key.
        row_note(ui, t, tl!("What shows the letters over the ribbon. Esc or the same tap hides them."), "macKeyTips", seen);
    }
}

/// The group General.
fn general_rows(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.add_space(4.0);
    ui.label(RichText::new(tl!("General")).font(theme::font(size::LABEL)).color(t.text_dim));
    if check_row(ui, t, row(tl!("Run in developer mode"), dialog.developer_mode, true, "options.developerMode".to_owned(), ""), seen) {
        dialog.developer_mode = !dialog.developer_mode;
    }
    let note = tl!(
        // i18n: The note under "Run in developer mode". Show ShapeSheet is a row of the right-click menus. Name, Sort key, Move Up and Move Down are boxes and buttons of the Define Shape Data dialog, which shows them in English.
        "Adds Show ShapeSheet to right-click menus, and Name, Sort key, Move Up and Move Down to Define Shape Data. The Developer tab's box is in Customize Ribbon."
    );
    row_note(ui, t, note, "developerMode", seen);
}

/// The note under the box of the least distance, with the key of doubling as this system writes it.
fn doubling_note(ctx: &Context) -> String {
    let key = shortcuts::key_for(ctx.os(), true, "window.connectionPointsDo", r#"{"action":"double"}"#)
        .and_then(shortcuts::parse)
        .map_or_else(|| "Ctrl+Alt+K".to_owned(), |shortcut| shortcuts::shown_key(ctx, &shortcut));
    // i18n: The note under the box of the least distance between doubled connection points. {key} is the shortcut that doubles them.
    tl!("Doubling ({key}) puts no point closer to another than this.").replace("{key}", &key)
}

/// The row "Show KeyTips with" of a Mac desktop (keyboard shortcuts): what shows the ribbon's KeyTips there. **Ours:** its place under Display, its words and its three
/// buttons.
fn mac_keytips_row(ui: &mut Ui, t: &Tokens, now: &mut MacKeyTips, seen: &mut Vec<(String, egui::Rect, bool)>) {
    ui.horizontal_wrapped(|ui| {
        // The dialog's body packs its pieces with no room between them: three buttons in a row need some, or each reads as the next one's.
        ui.spacing_mut().item_spacing.x = 12.0;
        ui.label(RichText::new(tl!("Show KeyTips with")).font(theme::font(size::LABEL)).color(t.text));
        // i18n: The choices of "Show KeyTips with" on a Mac. Option and Shift are keys, named as the keyboard of a Mac names them.
        let choices = [(MacKeyTips::Off, tl!("Off")), (MacKeyTips::Option, tl!("Option")), (MacKeyTips::ShiftOption, tl!("Shift+Option"))];
        for (choice, words) in choices {
            let radio = ui.radio_value(now, choice, RichText::new(words).font(theme::font(size::LABEL)).color(t.text));
            seen.push((format!("options.macKeyTips.{}", choice.word()), radio.rect, true));
        }
    });
}

/// The row "Maximum number of undos" (`window.maxUndos`): a box that takes a whole number from 0 to 1000, 1000 at first, and the words that refused what was typed.
/// 0 keeps no step, so Undo is gray and the drawing still changes. **Ours:** the row and its words.
fn max_undos_row(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    // i18n: The caption of the box of the most undo steps each drawing keeps.
    const CAPTION: &str = n_!("Maximum number of undos");
    let caption = diacraft_i18n::text(CAPTION);
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(caption).font(theme::font(size::LABEL)).color(t.text));
        ui.add_space(6.0);
        let edit =
            ui.add(egui::TextEdit::singleline(&mut dialog.max_undos).desired_width(48.0).char_limit(MAX_UNDOS_CHARS).font(theme::font(size::LABEL)));
        edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, caption));
        seen.push(("options.maxUndos".to_owned(), edit.rect, true));
        if edit.changed() {
            dialog.max_undos_error = None;
        }
    });
    if let Some(error) = &dialog.max_undos_error {
        let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push(("options.maxUndos.error".to_owned(), said.rect, true));
    }
}

/// The number the box of the maximum number of undos holds: a whole number from 0 to `MOST_UNDOS`, else the words that say what the box takes.
pub(super) fn parse_max_undos(text: &str) -> Result<u32, String> {
    let typed = text.trim();
    let most = MOST_UNDOS;
    let words = || filled(tl!("Type a whole number from 0 to {most}."), &[("most", &most.to_string())]);
    if typed.is_empty() || !typed.bytes().all(|b| b.is_ascii_digit()) {
        return Err(words());
    }
    let value = typed.parse::<u32>().map_err(|_| words())?;
    if value > most { Err(words()) } else { Ok(value) }
}

/// The row "Show this number of Recent Documents": a box that takes a whole number from 0 to 50, with **Less** and **More** beside it, which take one off and add
/// one, and the words that refused what was typed. **Ours:** the buttons' look (a minus and a plus); the reference shows Less and More beside the box.
fn recent_count_row(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    const CAPTION: &str = n_!("Show this number of Recent Documents");
    let caption = diacraft_i18n::text(CAPTION);
    // The box and its two buttons are one piece, which goes under the caption in a dialog too narrow for both in one row.
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(caption).font(theme::font(size::LABEL)).color(t.text));
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let edit =
                ui.add(egui::TextEdit::singleline(&mut dialog.recent).desired_width(40.0).char_limit(RECENT_CHARS).font(theme::font(size::LABEL)));
            edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, caption));
            seen.push(("options.recentCount".to_owned(), edit.rect, true));
            if edit.changed() {
                dialog.recent_error = None;
            }
            let now = parse_recent_count(&dialog.recent).ok();
            let most = crate::backstage::recent_menu::MOST_RECENT_COUNT;
            for (glyph, name, key, step) in
                [("-", tl!("Less"), "options.recentCount.less", -1_i64), ("+", tl!("More"), "options.recentCount.more", 1)]
            {
                let next = now.map(|n| i64::from(n) + step).filter(|n| (0..=i64::from(most)).contains(n));
                let button =
                    ui.add_enabled(next.is_some(), egui::Button::new(RichText::new(glyph).font(theme::font(size::LABEL))).min_size(vec2(22.0, 20.0)));
                button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, next.is_some(), name));
                seen.push((key.to_owned(), button.rect, next.is_some()));
                if button.screen_tip(name).clicked()
                    && let Some(n) = next
                {
                    dialog.recent = n.to_string();
                    dialog.recent_error = None;
                }
            }
        });
    });
    if let Some(error) = &dialog.recent_error {
        let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push(("options.recentCount.error".to_owned(), said.rect, true));
    }
}

/// The number the box of recent drawings holds: a whole number of digits, of which the box keeps **the longest run of leading digits whose value is 50 at most** (999
/// gives 9, as observed; 51 gives 5 and 120 gives 12, ours until RQ6 answers), else the words that say what the box takes.
pub(super) fn parse_recent_count(text: &str) -> Result<u32, String> {
    let most = crate::backstage::recent_menu::MOST_RECENT_COUNT;
    let typed = text.trim();
    let words = || filled(tl!("Type a whole number from 0 to {most}."), &[("most", &most.to_string())]);
    if typed.is_empty() || !typed.bytes().all(|b| b.is_ascii_digit()) {
        return Err(words());
    }
    let mut value: u32 = 0;
    for digit in typed.bytes().map(|b| u32::from(b - b'0')) {
        match value.checked_mul(10).and_then(|v| v.checked_add(digit)) {
            Some(next) if next <= most => value = next,
            _ => break,
        }
    }
    Ok(value)
}

/// The row "Minimum distance between doubled connection points": a box that takes a length with a unit (a plain number is in millimetres, the unit the box
/// shows), and the words that refused it. **Ours:** the box's place under Editing options and its caption; the box shows millimetres at first, since the dialog has no choice of units yet.
fn min_gap_row(ui: &mut Ui, t: &Tokens, dialog: &mut OptionsDialog, seen: &mut Vec<(String, egui::Rect, bool)>) {
    const CAPTION: &str = n_!("Minimum distance between doubled connection points");
    let caption = diacraft_i18n::text(CAPTION);
    ui.label(RichText::new(caption).font(theme::font(size::LABEL)).color(t.text));
    let edit = ui.add(egui::TextEdit::singleline(&mut dialog.min_gap).desired_width(120.0).char_limit(MIN_GAP_CHARS).font(theme::font(size::LABEL)));
    edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, caption));
    seen.push(("options.min_gap".to_owned(), edit.rect, true));
    if edit.changed() {
        dialog.error = None;
    }
    if let Some(error) = &dialog.error {
        let said = ui.add(
            egui::Label::new(RichText::new(diacraft_i18n::reason(error).into_owned()).font(theme::font(size::LABEL)).color(t.notice_text)).wrap(),
        );
        seen.push(("options.error".to_owned(), said.rect, true));
    }
}

/// The distance the box holds, in paper inches: a length in the range of the setting (a plain number is in millimetres), else the words that say what the box takes.
pub(super) fn parse_min_gap(text: &str) -> Result<f64, String> {
    let in_both = |inches: f64| (length_text(inches, Unit::Inch), length_text(inches, Unit::Millimetre));
    let ((least, least_mm), (most, most_mm)) = (in_both(MIN_MIN_GAP), in_both(MAX_MIN_GAP));
    let places = [("least", least.as_str()), ("most", most.as_str()), ("least_mm", least_mm.as_str()), ("most_mm", most_mm.as_str())];
    let range = filled(tl!("Type a distance from {least} to {most} ({least_mm} to {most_mm})."), &places);
    // A hair of room at both ends: 0.254 mm typed is the least distance, and its inches come out a rounding away from 0.01.
    const SLACK: f64 = 1.0e-9;
    match parse_length(text, Unit::Millimetre) {
        Ok(inches) if inches.is_finite() && (MIN_MIN_GAP - SLACK..=MAX_MIN_GAP + SLACK).contains(&inches) => {
            Ok(inches.clamp(MIN_MIN_GAP, MAX_MIN_GAP))
        }
        Ok(_) => Err(range),
        Err(words) => {
            let both = format!("{} {range}", diacraft_i18n::reason(&words));
            Err(both)
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/backstage/options_dialog/advanced/tests.rs"]
mod tests;
