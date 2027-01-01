//! The dialogs in the pseudo language, the language that writes every text it looks up between `⟦` and `⟧`: each is opened by its command, its lists are opened, and a word
//! drawn without its marks was written outside the lookup. What the engine gives as data (paper and scale names, fields, formats, column headings), the names of fonts and of
//! languages, and numbers with their units stay as they are. The dialogs keep their buttons inside a small window, a choice made in another language writes the same cells, and a
//! real language shows the row of the place a word stands in.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_engine::draw::paper::{SCALES, scale_family};
use diacraft_engine::lengths::MEASURE_UNITS;
use diacraft_i18n::{Catalogs, install};
use diacraft_render::print::PAPERS;
use egui::{Rect, vec2};
use serde_json::{Value, json};

use super::audit::{Audit, element, escape, judged, new_texts, painted, words_of};
use crate::dialogs::text::text_dialog::{held, ok_is_one_step, open as open_text, window_with_text};
use crate::edit::clipboard::clipboard_shapes::{Shared, blank, key_event, released, send, settle, window as clipboard_window};
use crate::edit::text::editing::{drag_tile_to, edit_window, shape_ids};
use crate::help::help_map::open;
use crate::host::clipboard_external::png;
use crate::support::{Rest, Window, press, run_command};

/// The window the dialogs are held to.
const SMALL: [f32; 2] = [640.0, 520.0];

/// The units a number is written with, the sign between the sides of a paper and the halves of a day.
const UNITS: [&str; 13] = ["pt", "mm", "cm", "in", "ft", "m", "deg", "pc", "dd", "px", "x", "AM", "PM"];

/// The forms of 28 November 2026 with words in them. A timeline draws its dates in English in every language, and the list of its dialog shows them as it draws them.
const DATES_OF_A_TIMELINE: [&str; 8] =
    ["28 Nov 2026", "Saturday, November 28, 2026", "November 28, 2026", "28-Nov-26", "Nov. 28, 26", "28 November 2026", "November 26", "Nov-26"];

/// The dialogs the fit test opens, each on each of its tabs.
const WALKED: [(&str, Option<&str>); 31] = [
    ("auto_correct", Some("autocorrect")),
    ("auto_correct", Some("autoformat-as-you-type")),
    ("auto_correct_exceptions", Some("first-letter")),
    ("page_setup", Some("print-setup")),
    ("page_setup", Some("page-size")),
    ("page_setup", Some("drawing-scale")),
    ("page_setup", Some("page-properties")),
    ("page_setup", Some("layout-and-routing")),
    ("page_setup", Some("alt-text")),
    ("text", Some("font")),
    ("text", Some("paragraph")),
    ("text", Some("bullets")),
    ("snap_glue", Some("general")),
    ("snap_glue", Some("advanced")),
    ("layer_properties", None),
    ("behavior", None),
    ("define_shape_data", None),
    ("colors", Some("standard")),
    ("colors", Some("custom")),
    ("theme_colours", None),
    ("reports", None),
    ("symbol", Some("symbols")),
    ("symbol", Some("special-characters")),
    ("options", Some("general")),
    ("options", Some("save")),
    ("options", Some("advanced")),
    ("options", Some("customize-ribbon")),
    ("find", None),
    ("field", None),
    ("hyperlinks", None),
    ("select_by_type", None),
];

fn pseudo(w: &mut Window) {
    run_command(w, "window.displayLanguage", json!({"code": "pseudo"}));
}

/// The dialog `id` on `tab`, open in the pseudo language.
fn opened(id: &str, tab: Option<&str>) -> Window {
    let mut w = open(id, tab).unwrap_or_else(|| panic!("there is no way to open {id}"));
    pseudo(&mut w);
    w
}

fn is_open(w: &Window, id: &str) -> bool {
    w.state().element(&format!("dialog.help.{id}")).is_some()
}

/// Closes the dialog `id` with Escape, which closes a list of it first. Find and Replace, over which the drawing can be worked on, takes Escape in its box alone.
fn close(w: &mut Window, id: &str) {
    if id == "find" && is_open(w, id) {
        press(w, "find.what");
        w.rest();
    }
    for _ in 0..4 {
        if !is_open(w, id) {
            return;
        }
        escape(w);
        w.rest();
    }
    assert!(!is_open(w, id), "Escape does not close {id}");
}

/// Every text of `value`, at any depth.
fn all_texts(value: &Value, into: &mut BTreeSet<String>) {
    match value {
        Value::String(s) => {
            into.insert(s.clone());
        }
        Value::Array(items) => items.iter().for_each(|v| all_texts(v, into)),
        Value::Object(map) => map.values().for_each(|v| all_texts(v, into)),
        _ => {}
    }
}

/// An audit that lets through what a dialog shows as the engine, the system or the drawing has it.
fn audit_of(w: &mut Window) -> Audit {
    let mut audit = Audit::new();
    let exempt = &mut audit.exempt;
    // Colour models, the fonts a new drawing uses, two blocks of Unicode, the names the dialogs propose and the languages the schedules are written in.
    exempt.extend(
        [
            "RGB",
            "HSL",
            "Calibri",
            "Carlito",
            "Arial",
            "Liberation Sans",
            "Segoe UI",
            "Basic Latin",
            "Latin-1 Supplement",
            // The name the dialog proposes for the first set of colours of a drawing.
            "Custom Colors 1",
            // The form of a colour, which the box reads.
            "#RRGGBB",
            // The page, the layer and the value of the drawing the dialogs are opened on.
            "Page-1",
            "Walls",
            "Ada",
            "Report",
            "English",
            "Deutsch",
            "Español",
            "Français",
            "Italiano",
            "Nederlands",
            "Português",
        ]
        .map(str::to_owned),
    );
    exempt.extend(diacraft_i18n::offered().iter().map(|info| info.name.to_owned()));
    // The lists of fonts name those of this machine.
    exempt.extend(diacraft_fonts::FontDb::system_and_bundled().families());
    exempt.extend(MEASURE_UNITS.iter().map(|m| m.name.to_owned()));
    exempt.extend(SCALES.iter().map(|s| s.name.to_owned()));
    for scale in SCALES {
        // The family as the dialog shows it, each word with a capital.
        let words: Vec<String> = scale_family(scale.kind)
            .split(' ')
            .map(|word| {
                let mut letters = word.chars();
                letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
            })
            .collect();
        exempt.insert(words.join(" "));
    }
    engine_data(w, exempt);
    audit
}

/// What the engine answers for the shape data, the reports and the fields of this drawing: names and formats it gives as they are.
fn engine_data(w: &mut Window, exempt: &mut BTreeSet<String>) {
    let page = w.state().session().document().and_then(|doc| doc.pages.get(0).map(|p| p.id));
    let shape = shape_ids(w).first().copied();
    let mut queries = vec![("report.list", json!({}))];
    if let Some(page) = page {
        queries.push(("shapedata.types", json!({"page": page})));
        if let Some(id) = shape {
            queries.push(("text.field_choices", json!({"id": id, "page": page})));
        }
    }
    for (command, params) in queries {
        if let Ok(answer) = w.state_mut().execute(command, &params) {
            all_texts(&answer, exempt);
        }
    }
}

/// `words` without the name of a paper at their front, which the printer's table gives.
fn after_a_paper(words: &str) -> &str {
    let from = words.trim_start_matches([':', ' ']);
    let names = PAPERS.iter().filter_map(|paper| from.strip_prefix(paper.name));
    names.filter(|rest| rest.starts_with([':', ' '])).min_by_key(|rest| rest.len()).unwrap_or(words)
}

/// Papers, numbers with their units, dates, codes of characters and colours: data, not words of the window.
fn is_data(words: &str) -> bool {
    let hex = |w: &str| !w.is_empty() && w.chars().all(|c| c.is_ascii_hexdigit());
    let date = |w: &str| w.contains(['/', ':']) && w.split(['/', ':']).all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()));
    after_a_paper(words).split_whitespace().all(|word| {
        let word = word.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '#');
        let number = word.trim_end_matches(|c: char| c.is_ascii_alphabetic() || c == '%');
        let unit = &word[number.len()..];
        word.is_empty()
            || UNITS.contains(&word)
            || date(word)
            || (number.parse::<f64>().is_ok() && (unit.is_empty() || unit == "%" || UNITS.contains(&unit)))
            || word.strip_prefix('#').is_some_and(hex)
            || (word.len() >= 4 && hex(word))
    })
}

/// The texts of `with` that are not in `without`, each as often as it stands there more.
fn only_in(with: Vec<String>, without: &[String]) -> Vec<String> {
    let mut behind: BTreeMap<&str, usize> = BTreeMap::new();
    without.iter().for_each(|t| *behind.entry(t.as_str()).or_default() += 1);
    with.into_iter()
        .filter(|t| match behind.get_mut(t.as_str()) {
            Some(n) if *n > 0 => {
                *n -= 1;
                false
            }
            _ => true,
        })
        .collect()
}

/// Opens the list of the control `name`, when it can be used, judges what it shows that was not shown before, and closes it.
fn judge_list(w: &mut Window, audit: &mut Audit, name: &str) {
    let (_, enabled) = element(w, name).unwrap_or_else(|| panic!("{name} is not drawn"));
    if !enabled {
        return;
    }
    let before = painted(w);
    press(w, name);
    w.rest();
    audit.judge(&new_texts(w, &before), name);
    if egui::Popup::is_any_open(&w.ctx) {
        escape(w);
        w.rest();
    }
}

/// Judges the dialog `id` open in `w`: each of `lists`, then every word it paints, which is what the window paints with it and not without it.
fn judge_open(audit: &mut Audit, w: &mut Window, id: &str, at: &str, lists: &[&str]) {
    assert!(is_open(w, id), "{at} is not open");
    for name in lists {
        judge_list(w, audit, name);
    }
    let with = words_of(painted(w));
    close(w, id);
    let own = only_in(with, &words_of(painted(w)));
    assert!(own.iter().any(|t| t.contains('⟦')), "{at}: none of its words is looked up: {own:?}");
    audit.judge(&own, at);
}

/// Fails for the words found outside the lookup, data left out.
fn finish(mut audit: Audit) {
    audit.found.retain(|words, _| !is_data(words));
    judged(audit);
}

/// Opens `id` on `tab` and judges it.
fn judge_dialog(id: &str, tab: Option<&str>, lists: &[&str]) {
    let mut w = opened(id, tab);
    let mut audit = audit_of(&mut w);
    judge_open(&mut audit, &mut w, id, &format!("{id} {}", tab.unwrap_or_default()), lists);
    finish(audit);
}

#[test]
fn the_page_setup_dialog_draws_no_word_outside_the_lookup() {
    for tab in ["print-setup", "page-size", "drawing-scale", "alt-text"] {
        judge_dialog("page_setup", Some(tab), &[]);
    }
    judge_dialog("page_setup", Some("page-properties"), &["pagesetup.background", "pagesetup.units"]);
    judge_dialog(
        "page_setup",
        Some("layout-and-routing"),
        &[
            "pagesetup.routing.style",
            "pagesetup.routing.direction",
            "pagesetup.routing.separate",
            "pagesetup.routing.overlap",
            "pagesetup.routing.appearance",
            "pagesetup.routing.jump_to",
            "pagesetup.routing.jump_style",
        ],
    );
}

#[test]
fn the_text_dialog_draws_no_word_outside_the_lookup() {
    judge_dialog("text", Some("font"), &["textdialog.case", "textdialog.position", "textdialog.underline", "textdialog.strike"]);
    for tab in ["character", "paragraph", "text-block", "tabs", "bullets"] {
        judge_dialog("text", Some(tab), &[]);
    }
}

/// The dialog a drop of the tile `tile` of the stencil `stencil` opens, in the pseudo language.
fn dropped(stencil: &str, tile: &str) -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "stencil.open", json!({"id": stencil}));
    assert!(w.state_mut().show_stencil(stencil));
    w.rest();
    drag_tile_to(&mut w, tile, 5.5, 4.5);
    pseudo(&mut w);
    w
}

#[test]
fn the_schedule_dialogs_draw_no_word_outside_the_lookup() {
    let kinds: [(&str, &str, &[&str]); 3] = [
        ("calendar", "Month", &["schedule.month", "schedule.first_weekday"]),
        ("timeline", "Block timeline", &["schedule.scale", "schedule.date_format"]),
        ("gantt", "Gantt Chart frame", &[]),
    ];
    for (stencil, tile, lists) in kinds {
        let mut w = dropped(stencil, tile);
        let mut audit = audit_of(&mut w);
        audit.exempt.extend(DATES_OF_A_TIMELINE.map(str::to_owned));
        judge_open(&mut audit, &mut w, "schedule", stencil, lists);
        finish(audit);
    }
}

#[test]
fn the_snap_and_glue_dialog_draws_no_word_outside_the_lookup() {
    for tab in ["general", "advanced"] {
        judge_dialog("snap_glue", Some(tab), &[]);
    }
}

#[test]
fn the_layer_dialogs_draw_no_word_outside_the_lookup() {
    for id in ["layer_properties", "new_layer", "assign_layer"] {
        judge_dialog(id, None, &[]);
    }
}

#[test]
fn the_behavior_dialog_draws_no_word_outside_the_lookup() {
    judge_dialog("behavior", None, &[]);
}

#[test]
fn the_shape_data_dialogs_draw_no_word_outside_the_lookup() {
    for id in ["ask_shape_data", "define_shape_data", "add_shape_data_set"] {
        judge_dialog(id, None, &[]);
    }
}

#[test]
fn the_colour_dialogs_draw_no_word_outside_the_lookup() {
    for tab in ["standard", "custom"] {
        judge_dialog("colors", Some(tab), &[]);
    }
    judge_dialog("theme_colours", None, &[]);
}

#[test]
fn the_reports_dialogs_draw_no_word_outside_the_lookup() {
    judge_dialog("reports", None, &[]);
    judge_dialog("reports", Some("run"), &[]);
}

#[test]
fn the_paste_special_dialog_draws_no_word_outside_the_lookup() {
    let desk = Shared::default();
    let mut w = clipboard_window(blank(), 1, &desk, false);
    let picture = png(96, 48);
    desk.lock().unwrap().other_program_puts(&[("image/png", &picture)]);
    let chord = egui::Modifiers { alt: true, ctrl: false, shift: false, mac_cmd: false, command: true };
    send(&mut w, key_event(egui::Key::V, chord, false));
    send(&mut w, released(egui::Key::V, chord));
    settle(&mut w);
    pseudo(&mut w);
    let mut audit = audit_of(&mut w);
    judge_open(&mut audit, &mut w, "paste_special", "Paste Special", &[]);
    finish(audit);
}

#[test]
fn the_symbol_dialog_draws_no_word_outside_the_lookup() {
    for tab in ["symbols", "special-characters"] {
        judge_dialog("symbol", Some(tab), &[]);
    }
}

#[test]
fn the_small_dialogs_draw_no_word_outside_the_lookup() {
    for id in ["ruler_grid", "zoom", "protection", "select_by_type", "screen_tip"] {
        judge_dialog(id, None, &[]);
    }
}

#[test]
fn the_options_pages_draw_no_word_outside_the_lookup() {
    for tab in ["general", "proofing", "save", "language", "advanced", "customize-ribbon"] {
        judge_dialog("options", Some(tab), &[]);
    }
}

#[test]
fn the_find_and_replace_dialog_draws_no_word_outside_the_lookup() {
    judge_dialog("find", None, &["find.special"]);
    let mut w = opened("find", None);
    run_command(&mut w, "window.find", json!({"mode": "replace"}));
    let mut audit = audit_of(&mut w);
    judge_open(&mut audit, &mut w, "find", "Replace", &[]);
    finish(audit);
}

#[test]
fn the_field_dialog_draws_no_word_outside_the_lookup() {
    judge_dialog("field", None, &[]);
}

#[test]
fn the_hyperlinks_dialog_draws_no_word_outside_the_lookup() {
    judge_dialog("hyperlinks", None, &[]);
    judge_dialog("hyperlink_target", None, &[]);
}

/// The text's case and bullet and the page's routing after the same clicks, in the window's language `code`.
fn chosen_in(code: &str) -> (Option<String>, Option<String>, Value) {
    let (mut w, id) = window_with_text();
    run_command(&mut w, "window.displayLanguage", json!({"code": code}));
    open_text(&mut w, "Font");
    for name in ["textdialog.case", "textdialog.case.item.all_caps", "textdialog.tab.Bullets", "textdialog.bullet.3"] {
        press(&mut w, name);
        w.rest();
    }
    ok_is_one_step(&mut w);
    run_command(&mut w, "window.pageSetup", json!({"tab": "Layout and Routing"}));
    for name in [
        "pagesetup.routing.style",
        "pagesetup.routing.style.simple_horizontal_vertical",
        "pagesetup.routing.jump_style",
        "pagesetup.routing.jump_style.gap",
        "pagesetup.ok",
    ] {
        press(&mut w, name);
        w.rest();
    }
    let case = held(&w, id, Some("Character"), 0, "Case");
    let bullet = held(&w, id, Some("Paragraph"), 0, "Bullet");
    let routing = w.state_mut().execute("page.routing", &json!({})).unwrap();
    (case, bullet, routing)
}

#[test]
fn a_choice_made_in_another_language_writes_the_same_cell() {
    let english = chosen_in("en");
    assert_eq!((english.0.as_deref(), english.1.as_deref()), (Some("1"), Some("3")), "the clicks reach their cells: {english:?}");
    assert_eq!(english.2["style_code"], 21, "{}", english.2);
    assert_eq!(chosen_in("pseudo"), english);
}

/// The controls a dialog's words make wider: its buttons and its tabs. Its rows scroll in boxes of their own.
fn is_button(name: &str) -> bool {
    [".ok", ".cancel", ".apply", ".close"].iter().any(|end| name.ends_with(end)) || name.contains(".tab.")
}

fn places(w: &Window) -> BTreeMap<String, Rect> {
    w.state().elements().iter().map(|e| (e.name.clone(), e.rect)).collect()
}

/// The buttons and tabs of the dialog lie inside the window and none lies over another, and no control of it that was inside the window in English reaches past its right edge.
fn fits(id: &str, tab: Option<&str>) {
    let mut w = open(id, tab).unwrap_or_else(|| panic!("there is no way to open {id}"));
    w.set_size(vec2(SMALL[0], SMALL[1]));
    w.rest();
    let english = places(&w);
    pseudo(&mut w);
    let shown = places(&w);
    let screen = w.ctx.content_rect();
    close(&mut w, id);
    let behind = places(&w);
    let own: Vec<(&String, &Rect)> = shown.iter().filter(|(name, _)| !behind.contains_key(*name)).collect();
    assert!(!own.is_empty(), "{id} draws no control of its own");
    let buttons: Vec<(&String, &Rect)> = own.iter().copied().filter(|(name, _)| is_button(name)).collect();
    for (name, rect) in &buttons {
        assert!(screen.expand(0.5).contains_rect(**rect), "{id}: {name} at {rect:?} is outside {screen:?}");
        for (other, at) in &buttons {
            let over = rect.intersect(**at);
            assert!(name == other || over.width() <= 0.5 || over.height() <= 0.5, "{id}: {name} lies over {other}: {over:?}");
        }
    }
    for (name, rect) in own {
        if english.get(name).is_some_and(|was| was.right() <= screen.right() + 0.5) {
            assert!(rect.right() <= screen.right() + 0.5, "{id}: {name} at {rect:?} reaches past {screen:?}");
        }
    }
}

#[test]
fn every_dialog_fits_its_words_in_the_pseudo_language() {
    for (id, tab) in WALKED {
        fits(id, tab);
    }
}

#[test]
fn a_dialog_shows_the_rows_of_a_real_language() {
    install(Catalogs::from_owned("de", "dialog.routing\tSeparate\tTrennen\n\tOverlap\tÜberlappung\n"));
    let mut w = open("page_setup", Some("layout-and-routing")).unwrap();
    run_command(&mut w, "window.displayLanguage", json!({"code": "de"}));
    let drawn = words_of(painted(&w));
    for words in ["Trennen", "Überlappung"] {
        assert!(drawn.iter().any(|t| t == words), "{words} is drawn: {drawn:?}");
    }
}
