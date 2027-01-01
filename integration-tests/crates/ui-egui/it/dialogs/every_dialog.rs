//! Every dialog of the window, when a program puts another drawing in the place of the one it was opened on. The list is the registry of the window's dialogs ([`DIALOGS`]), which
//! `help::help_map` holds every modal to, so a dialog that has no row here fails the test.

use std::sync::Arc;

use diacraft_ui_egui::{DIALOGS, FileHost, Pane, SavePicker};
use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::json;

use crate::dialogs::garden::garden_panel::window_with_repeat_card;
use crate::edit::clipboard::clipboard_shapes::{Shared, blank, key_event, paste, released, send, settle, window as clipboard_window};
use crate::edit::text::editing::{at, drag_tile_to, edit_window, edit_window_with, key};
use crate::edit::text::text_edit::labelled_window;
use crate::features::org::org_families::{right_click, with_chart};
use crate::files::drawio_save_ui::{open_with_the_dialog, save_as, window_with, with_macros};
use crate::files::export::bpmn::desktop_card;
use crate::files::export::replace_model::ask_save;
use crate::files::saving::{ctrl, ctrl_shift};
use crate::files::stencil_close::ask_to_close;
use crate::files::{fixture, questions, web_page_export};
use crate::help::help_map::open;
use crate::host::clipboard_external::{png, saved_drawing};
use crate::host::file_host::{Memory, Page};
use crate::host::stencil_fetch::{Fake, file, in_the_browser};
use crate::host::stencil_polish::{finish, setup_stencils, setup_window, setup_with_a_table};
use crate::stencils::master_menu::a_master_in_use_is_deleted;
use crate::stencils::my_shapes_menu::with_the_card_of_a_new_stencil;
use crate::stencils::stencil_wait::frames;
use crate::support::{Rest, TempDir, Window, press, run_command};
use crate::window::theme::kept_letters::{fill_the_picture_of_letters, stale_texts};

/// The dialogs that hold no shape, page, layer or master and whose OK writes nothing into a drawing: they may stay over a new one. With each, its OK or Close button, where it has a
/// named one. The question about unsaved changes is among them: it asks about whatever drawing is in the window when it is answered.
const MAY_STAY: [(&str, Option<&str>); 7] = [
    ("auto_correct", Some("autocorrect.ok")),
    ("auto_correct_exceptions", Some("autocorrect.exceptions.ok")),
    ("card_unsaved", Some("prompt.save")),
    ("custom_dictionaries", None),
    ("licenses_window", Some("licenses.close")),
    ("options", Some("options.ok")),
    ("splash", None),
];

const ROWS: &[(&str, Opened)] = &[
    ("activity_resources", Opened::AsInTheHelpTest),
    ("add_shape_data_set", Opened::AsInTheHelpTest),
    ("align_shapes", Opened::AsInTheHelpTest),
    ("array_shapes", Opened::AsInTheHelpTest),
    ("ask_shape_data", Opened::AsInTheHelpTest),
    ("assign_layer", Opened::AsInTheHelpTest),
    ("auto_correct", Opened::AsInTheHelpTest),
    ("auto_correct_exceptions", Opened::AsInTheHelpTest),
    ("behavior", Opened::AsInTheHelpTest),
    ("bpmn_export", Opened::SetUp(the_export_of_a_process_asks)),
    ("callout_fields", Opened::AsInTheHelpTest),
    ("card_apply_new_graphic", Opened::AsInTheHelpTest),
    ("card_bin", Opened::Not(NotOpened::AboutNoDrawing)),
    ("card_bin_copy", Opened::Not(NotOpened::AboutNoDrawing)),
    ("card_bin_permanent", Opened::Not(NotOpened::AboutNoDrawing)),
    ("card_break_master", Opened::AsInTheHelpTest),
    ("card_changed", Opened::SetUp(the_file_changed_on_the_disk)),
    ("card_clear_recent", Opened::Not(NotOpened::AboutNoDrawing)),
    ("card_close_wait", Opened::Not(NotOpened::AboutNoDrawing)),
    ("card_data_set_name", Opened::AsInTheHelpTest),
    ("card_kept_discard", Opened::Not(NotOpened::AboutNoDrawing)),
    ("card_kept_remove", Opened::Not(NotOpened::AboutNoDrawing)),
    ("card_delete_data_graphic", Opened::AsInTheHelpTest),
    ("rename_data_graphic", Opened::AsInTheHelpTest),
    ("card_delete_data_set", Opened::AsInTheHelpTest),
    ("card_delete_pattern", Opened::AsInTheHelpTest),
    ("card_delete_master", Opened::SetUp(a_master_in_use_is_deleted)),
    ("card_delete_scenario", Opened::AsInTheHelpTest),
    ("card_shape_data_protected", Opened::AsInTheHelpTest),
    ("card_loading_stencils", Opened::SetUp(the_setup_waits_for_its_stencils)),
    ("card_macros", Opened::SetUp(a_save_would_leave_the_macros_out)),
    ("card_name", Opened::SetUp(the_page_asks_for_a_file_name)),
    ("card_opening", Opened::Not(NotOpened::OnlyByAChooserOrAFile)),
    ("card_paste_drawing", Opened::SetUp(a_pasted_list_holds_a_drawing)),
    ("card_remove_pictures", Opened::AsInTheHelpTest),
    ("card_replace", Opened::SetUp(a_save_would_replace_a_file)),
    ("card_replace_link", Opened::AsInTheHelpTest),
    ("card_replace_model", Opened::SetUp(a_save_would_replace_a_model)),
    ("card_refresh_trust", Opened::AsInTheHelpTest),
    ("card_change_source", Opened::AsInTheHelpTest),
    ("card_refresh_error", Opened::AsInTheHelpTest),
    ("card_save_leaves_out", Opened::Not(NotOpened::OverAMaster)),
    ("card_saving", Opened::Not(NotOpened::OnlyByAChooserOrAFile)),
    ("card_unsaved", Opened::SetUp(closing_the_drawing_asks_about_it)),
    ("card_update_master", Opened::Not(NotOpened::OverAMaster)),
    ("colors", Opened::AsInTheHelpTest),
    ("column_settings", Opened::AsInTheHelpTest),
    ("compare", Opened::AsInTheHelpTest),
    ("configure_refresh", Opened::AsInTheHelpTest),
    ("custom_dictionaries", Opened::AsInTheHelpTest),
    ("custom_properties", Opened::AsInTheHelpTest),
    ("data_graphic_edit", Opened::AsInTheHelpTest),
    ("data_graphic_field", Opened::AsInTheHelpTest),
    ("data_graphic_item", Opened::AsInTheHelpTest),
    ("data_selector", Opened::AsInTheHelpTest),
    ("define_styles", Opened::AsInTheHelpTest),
    ("define_shape_data", Opened::AsInTheHelpTest),
    ("distribute", Opened::AsInTheHelpTest),
    ("documentation", Opened::AsInTheHelpTest),
    ("field", Opened::AsInTheHelpTest),
    ("find", Opened::AsInTheHelpTest),
    ("fit_curve", Opened::AsInTheHelpTest),
    ("hyperlink_target", Opened::AsInTheHelpTest),
    ("hyperlinks", Opened::AsInTheHelpTest),
    ("icon_editor", Opened::AsInTheHelpTest),
    ("language", Opened::AsInTheHelpTest),
    ("layer_properties", Opened::AsInTheHelpTest),
    ("licenses_window", Opened::AsInTheHelpTest),
    ("link_data", Opened::AsInTheHelpTest),
    ("master_properties", Opened::AsInTheHelpTest),
    ("move_shapes", Opened::AsInTheHelpTest),
    ("my_shapes_new", Opened::SetUp(with_the_card_of_a_new_stencil)),
    ("new_layer", Opened::AsInTheHelpTest),
    ("new_master", Opened::AsInTheHelpTest),
    ("off_page_reference", Opened::AsInTheHelpTest),
    ("offset", Opened::AsInTheHelpTest),
    ("options", Opened::AsInTheHelpTest),
    ("org_arrange", Opened::SetUp(a_position_asks_how_its_reports_sit)),
    ("page", Opened::AsInTheHelpTest),
    ("page_setup", Opened::AsInTheHelpTest),
    ("paste_special", Opened::SetUp(paste_special_lists_the_clipboard)),
    ("pattern", Opened::AsInTheHelpTest),
    ("picture_options", Opened::SetUp(an_export_asks_about_the_picture)),
    ("print_header_footer", Opened::AsInTheHelpTest),
    ("process_document", Opened::AsInTheHelpTest),
    ("process_properties", Opened::AsInTheHelpTest),
    ("protect_document", Opened::AsInTheHelpTest),
    ("protection", Opened::AsInTheHelpTest),
    ("publish_options", Opened::SetUp(a_pdf_asks_its_options)),
    ("publish_pdf", Opened::SetUp(an_export_asks_about_the_pdf)),
    ("quick_import", Opened::AsInTheHelpTest),
    ("recovery", Opened::Not(NotOpened::AboutNoDrawing)),
    ("refresh_data", Opened::AsInTheHelpTest),
    ("relayout", Opened::AsInTheHelpTest),
    ("reorder_pages", Opened::AsInTheHelpTest),
    ("repeat_plants", Opened::SetUp(a_plant_is_repeated)),
    ("rename_style", Opened::AsInTheHelpTest),
    ("reports", Opened::AsInTheHelpTest),
    ("resources", Opened::AsInTheHelpTest),
    ("routing_spacing", Opened::SetUp(page_setup_opens_its_spacing)),
    ("ruler_grid", Opened::AsInTheHelpTest),
    ("scenario_settings", Opened::AsInTheHelpTest),
    ("schedule", Opened::SetUp(a_calendar_is_dropped)),
    ("screen_tip", Opened::AsInTheHelpTest),
    ("select_by_type", Opened::AsInTheHelpTest),
    ("select_matching_row", Opened::AsInTheHelpTest),
    ("sheet_formula_card", Opened::SetUp(the_sheet_edits_a_formula)),
    ("sheet_insert_section", Opened::SetUp(the_sheet_offers_sections)),
    ("snap_glue", Opened::AsInTheHelpTest),
    ("source_properties", Opened::AsInTheHelpTest),
    ("spacing", Opened::AsInTheHelpTest),
    ("spelling", Opened::AsInTheHelpTest),
    ("splash", Opened::AsInTheHelpTest),
    ("style_shape", Opened::AsInTheHelpTest),
    ("symbol", Opened::AsInTheHelpTest),
    ("template_setup", Opened::SetUp(a_template_asks_its_questions)),
    ("text", Opened::AsInTheHelpTest),
    ("theme_colours", Opened::AsInTheHelpTest),
    ("types_and_units", Opened::AsInTheHelpTest),
    ("user_distribution", Opened::AsInTheHelpTest),
    ("web_page", Opened::SetUp(an_export_asks_about_the_web_page)),
    ("zoom", Opened::AsInTheHelpTest),
];

/// The dialogs a drawing is switched under: the Find and Replace window, which shades nothing and goes with its drawing, and the About panel, which is the program's.
const LETS_SWITCH: [&str; 2] = ["find", "splash"];

/// Dialogs named by a text they do not show in the tree of nodes, with the reason.
const NAMED_WITHOUT_HEADING: &[(&str, &str, &str)] = &[
    ("find", "Find", "the Find and Replace window paints its title in its title bar"),
    ("find", "Replace", "the Find and Replace window paints its title in its title bar"),
    ("splash", "About DiaCraft", "the cover has no heading"),
];

/// How a row of [`ROWS`] comes to have its dialog on the screen.
enum Opened {
    /// The way the help test opens it (`help::help_map`), by its command.
    AsInTheHelpTest,
    /// A way of its own: a selection, a second dialog, or a state of the window. It runs `check` with the window that shows the dialog.
    SetUp(SetUp),
    /// Not opened here, and why.
    Not(NotOpened),
}

/// Why a dialog is not opened here.
enum NotOpened {
    /// It is about the person, the program or a file on the disk: it holds no shape, page, layer or master, and writes no drawing.
    AboutNoDrawing,
    /// Only a file chooser, or a file being read or written, puts it on the screen.
    OnlyByAChooserOrAFile,
    /// It stands over the window of a master, and while one is open no program puts another drawing in the place of its own. That no other window comes to the front under it is in
    /// `drawings/master_window.rs`.
    OverAMaster,
}

/// Builds the window that shows a dialog and runs `check` with it, then looks at what else must hold.
type SetUp = fn(&mut dyn FnMut(&mut Window));

fn the_file_changed_on_the_disk(check: &mut dyn FnMut(&mut Window)) {
    let dir = TempDir::new("every-changed");
    let (mut w, path) = labelled_window(&dir, |app| app);
    run_command(&mut w, "shape.move", json!({"ids": [1], "dx": 1.0, "dy": 0.0}));
    std::fs::write(&path, b"changed by something else since the drawing was opened").unwrap();
    key(&mut w, Key::S, ctrl());
    w.rest();
    check(&mut w);
}

/// The window's close button asks: a new drawing opens in a tab of its own and asks nothing (`docs/commands/window.md`). The Save dialog of this window answers nothing, so that the
/// question's Save writes no file.
fn closing_the_drawing_asks_about_it(check: &mut dyn FnMut(&mut Window)) {
    let cancelled: SavePicker = Arc::new(|_| None);
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_save_picker(cancelled));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    ask_to_close(&mut w);
    check(&mut w);
}

fn a_save_would_replace_a_file(check: &mut dyn FnMut(&mut Window)) {
    let dir = TempDir::new("every-replace");
    std::fs::write(dir.file("plan.vsdx"), b"a file that is already here").unwrap();
    let target = dir.file("plan");
    let (mut w, _) = labelled_window(&dir, |app| app.with_save_picker(questions::save_picker(target)));
    key(&mut w, Key::S, ctrl_shift());
    w.rest();
    check(&mut w);
}

/// The save would write a process model over a file that holds more than the drawing has.
fn a_save_would_replace_a_model(check: &mut dyn FnMut(&mut Window)) {
    let dir = TempDir::new("every-model");
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    ask_save(&mut w, dir.file("plan.bpmn").to_str().unwrap(), vec!["2 elements that no diagram shows".to_owned()]);
    check(&mut w);
}

/// The export of a process asks how the file is written.
fn the_export_of_a_process_asks(check: &mut dyn FnMut(&mut Window)) {
    let dir = TempDir::new("every-bpmn");
    let (mut w, _) = desktop_card(&dir);
    check(&mut w);
}

fn a_save_would_leave_the_macros_out(check: &mut dyn FnMut(&mut Window)) {
    let dir = TempDir::new("every-macros");
    let source = fixture::write(dir.path(), "in.vsdm", &with_macros());
    let mut w = window_with(vec![source], vec![Some(dir.file("out.drawio"))], &Default::default());
    open_with_the_dialog(&mut w);
    save_as(&mut w);
    check(&mut w);
}

fn the_page_asks_for_a_file_name(check: &mut dyn FnMut(&mut Window)) {
    let _memory = Memory::on();
    let host: Arc<dyn FileHost> = Arc::new(Page::default());
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_file_host(host));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    key(&mut w, Key::S, ctrl_shift());
    check(&mut w);
}

/// The setup's Finish waits for the stencils it needs; they arrive after the drawing was replaced, and nothing of the chart is put into it.
fn the_setup_waits_for_its_stencils(check: &mut dyn FnMut(&mut Window)) {
    let _memory = Memory::on();
    in_the_browser(|| {
        let (host, page) = (Arc::new(Fake::default()), Page::new());
        let mut w = setup_window(&host, &page);
        setup_with_a_table(&mut w, &page);
        finish(&mut w);
        let needed = setup_stencils(&w);
        check(&mut w);
        for id in &needed {
            host.answer(id, file(id));
        }
        frames(&mut w, 6);
        w.rest();
        assert_eq!((undo_steps(&w), w.state().is_dirty()), (0, false), "the chart of the old drawing's setup was put into the new one");
    });
}

fn a_template_asks_its_questions(check: &mut dyn FnMut(&mut Window)) {
    let _memory = Memory::on();
    in_the_browser(|| {
        let (host, page) = (Arc::new(Fake::default()), Page::new());
        let mut w = setup_window(&host, &page);
        run_command(&mut w, "window.templateDetail", json!({"template": "organization_chart_wizard"}));
        press(&mut w, "backstage.detail.create");
        w.rest();
        check(&mut w);
    });
}

fn a_pasted_list_holds_a_drawing(check: &mut dyn FnMut(&mut Window)) {
    let path = saved_drawing("every-dialog");
    let desk = Shared::default();
    let mut w = clipboard_window(blank(), 1, &desk, false);
    let uri = format!("file://{}\n", path.display()).into_bytes();
    desk.lock().unwrap().other_program_puts(&[("text/uri-list", &uri)]);
    paste(&mut w);
    check(&mut w);
    std::fs::remove_file(&path).unwrap();
}

fn paste_special_lists_the_clipboard(check: &mut dyn FnMut(&mut Window)) {
    let desk = Shared::default();
    let mut w = clipboard_window(blank(), 1, &desk, false);
    let picture = png(96, 48);
    desk.lock().unwrap().other_program_puts(&[("image/png", &picture)]);
    let chord = Modifiers { alt: true, ctrl: false, shift: false, mac_cmd: false, command: true };
    send(&mut w, key_event(Key::V, chord, false));
    send(&mut w, released(Key::V, chord));
    settle(&mut w);
    check(&mut w);
}

fn a_position_asks_how_its_reports_sit(check: &mut dyn FnMut(&mut Window)) {
    let (mut w, [boss, ..]) = with_chart([1400.0, 900.0]);
    let corners = diacraft_engine::draw::shape_corners(w.state().session().document().unwrap(), 1, boss).unwrap();
    let on_boss = at(&w, corners.iter().map(|p| p.0).sum::<f64>() / 4.0, corners.iter().map(|p| p.1).sum::<f64>() / 4.0);
    run_command(&mut w, "edit.select", json!({"ids": [boss]}));
    right_click(&mut w, on_boss);
    press(&mut w, "menu.ShapeAction.SubordinateOptions");
    press(&mut w, "menu.ShapeAction.ArrangeSubs");
    check(&mut w);
}

fn a_plant_is_repeated(check: &mut dyn FnMut(&mut Window)) {
    let (mut w, _) = window_with_repeat_card("2 IN");
    check(&mut w);
}

fn page_setup_opens_its_spacing(check: &mut dyn FnMut(&mut Window)) {
    let mut w = open("page_setup", Some("layout-and-routing")).expect("Page Setup opens");
    press(&mut w, "pagesetup.routing.spacing");
    w.rest();
    check(&mut w);
}

fn a_calendar_is_dropped(check: &mut dyn FnMut(&mut Window)) {
    let mut w = edit_window([1280.0, 900.0]);
    w.state_mut().execute("stencil.open", &json!({"id": "calendar"})).unwrap();
    assert!(w.state_mut().show_stencil("calendar"));
    w.rest();
    drag_tile_to(&mut w, "Month", 5.5, 4.5);
    check(&mut w);
}

/// A window whose sheet of a rectangle is open, with the cell `Width` selected.
fn sheet_of_a_rectangle() -> Window {
    let mut w = edit_window([1400.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    run_command(&mut w, "window.shapesheet", json!({"of": "shape", "id": 1, "page": 1}));
    run_command(&mut w, "window.sheetSelect", json!({"cell": "Width"}));
    w
}

fn the_sheet_edits_a_formula(check: &mut dyn FnMut(&mut Window)) {
    let mut w = sheet_of_a_rectangle();
    run_command(&mut w, "window.sheetEditFormula", json!({}));
    check(&mut w);
}

fn the_sheet_offers_sections(check: &mut dyn FnMut(&mut Window)) {
    let mut w = sheet_of_a_rectangle();
    run_command(&mut w, "window.sheetInsertSection", json!({}));
    check(&mut w);
}

fn an_export_asks_about_the_picture(check: &mut dyn FnMut(&mut Window)) {
    let dir = TempDir::new("every-picture");
    let mut w = web_page_export::window_with(dir.file("plan.png"), None);
    web_page_export::start_export(&mut w);
    check(&mut w);
}

fn an_export_asks_about_the_web_page(check: &mut dyn FnMut(&mut Window)) {
    let dir = TempDir::new("every-webpage");
    let mut w = web_page_export::window_with(dir.file("plan.html"), None);
    web_page_export::start_export(&mut w);
    check(&mut w);
}

fn an_export_asks_about_the_pdf(check: &mut dyn FnMut(&mut Window)) {
    let dir = TempDir::new("every-pdf");
    let mut w = web_page_export::window_with(dir.file("plan.pdf"), None);
    web_page_export::start_export(&mut w);
    check(&mut w);
}

fn a_pdf_asks_its_options(check: &mut dyn FnMut(&mut Window)) {
    let dir = TempDir::new("every-pdf-options");
    let mut w = web_page_export::window_with(dir.file("plan.pdf"), None);
    web_page_export::start_export(&mut w);
    press(&mut w, "publish.options");
    w.rest();
    check(&mut w);
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// Replaces the drawing of the window that shows the dialog `id`, and says in `left` what is wrong afterwards: the dialog is still there, or, where it may stay, its OK wrote into the
/// new drawing.
fn replace_under(id: &str, w: &mut Window, left: &mut Vec<String>) {
    let button = format!("dialog.help.{id}");
    assert!(w.state().element(&button).is_some(), "`{id}` did not open");
    w.state_mut().execute("file.new", &json!({})).unwrap_or_else(|e| panic!("`{id}`: file.new failed: {e}"));
    frames(w, 6);
    if let Some((_, ok)) = MAY_STAY.iter().find(|(may, _)| *may == id) {
        w.rest();
        match ok {
            Some(name) if w.state().element(name).is_some() => press(w, name),
            _ => key(w, Key::Enter, Modifiers::NONE),
        }
        w.rest();
        if (undo_steps(w), w.state().is_dirty()) != (0, false) {
            left.push(format!("`{id}` wrote into the new drawing"));
        }
    } else if w.state().element(&button).is_some() {
        left.push(format!("`{id}` is still on the screen"));
    } else {
        w.rest();
    }
}

#[test]
fn a_new_drawing_closes_every_dialog_that_was_about_the_one_before_it() {
    let mut listed: Vec<&str> = ROWS.iter().map(|(id, _)| *id).collect();
    let mut registry: Vec<&str> = DIALOGS.iter().map(|d| d.id).collect();
    listed.sort_unstable();
    registry.sort_unstable();
    assert_eq!(listed, registry, "a dialog of the registry has no row here, or a row names none: say how it opens, or why it is not opened");
    let mut left = Vec::new();
    for (id, opened) in ROWS {
        match opened {
            Opened::AsInTheHelpTest => {
                let tab = DIALOGS.iter().find(|d| d.id == *id).and_then(|d| d.tabs.first().copied());
                let mut w = open(id, tab).unwrap_or_else(|| panic!("the help test has no way to open `{id}`"));
                replace_under(id, &mut w, &mut left);
            }
            Opened::SetUp(set_up) => set_up(&mut |w| replace_under(id, w, &mut left)),
            Opened::Not(NotOpened::AboutNoDrawing | NotOpened::OnlyByAChooserOrAFile | NotOpened::OverAMaster) => {}
        }
    }
    assert!(left.is_empty(), "a new drawing left these:\n{}", left.join("\n"));
}

/// Tries to show another drawing under the dialog `id`, by each way there is, and says in `wrong` what let it through or changed. The drawing is replaced afterwards, as the setups expect.
fn switch_under(id: &str, w: &mut Window, wrong: &mut Vec<String>) {
    let button = format!("dialog.help.{id}");
    assert!(w.state().element(&button).is_some(), "`{id}` did not open");
    let front = w.state().window_state()["drawings"]["active"].clone();
    let view = w.state_mut().open_behind(diacraft_testkit::fixtures::landscape_session()).expect("a second drawing fits");
    let ways = [("window.showView", json!({"view": view})), ("window.nextView", json!({})), ("window.previousView", json!({}))];
    for (command, params) in ways {
        match w.state_mut().execute(command, &params) {
            Err(e) if e.to_string().contains("Finish or close what is open first.") => {}
            other => wrong.push(format!("`{id}`: {command} answered {other:?}")),
        }
    }
    if w.state_mut().open_beside(diacraft_testkit::fixtures::landscape_session()).is_ok() {
        wrong.push(format!("`{id}`: a drawing was opened beside it"));
    }
    frames(w, 2);
    if w.state().window_state()["drawings"]["active"] != front || w.state().element(&button).is_none() {
        wrong.push(format!("`{id}`: another drawing is in front, or the dialog is gone"));
    }
    w.state_mut().execute("file.new", &json!({})).unwrap_or_else(|e| panic!("`{id}`: file.new failed: {e}"));
    frames(w, 6);
}

/// No dialog is ever about a drawing that is not on view: while one is up, no other drawing comes to the front, whatever asks for it.
#[test]
fn no_drawing_is_switched_with_a_dialog_up() {
    let mut wrong = Vec::new();
    for (id, opened) in ROWS.iter().filter(|(id, _)| !LETS_SWITCH.contains(id)) {
        match opened {
            Opened::AsInTheHelpTest => {
                let tab = DIALOGS.iter().find(|d| d.id == *id).and_then(|d| d.tabs.first().copied());
                let mut w = open(id, tab).unwrap_or_else(|| panic!("the help test has no way to open `{id}`"));
                switch_under(id, &mut w, &mut wrong);
            }
            Opened::SetUp(set_up) => set_up(&mut |w| switch_under(id, w, &mut wrong)),
            Opened::Not(NotOpened::AboutNoDrawing | NotOpened::OnlyByAChooserOrAFile | NotOpened::OverAMaster) => {}
        }
    }
    assert!(wrong.is_empty(), "a drawing was switched under these:\n{}", wrong.join("\n"));
}

/// What is on the screen and is no dialog: the box a comment is typed in, the box of a tab whose page is renamed and the pane of a comparison.
#[test]
fn a_new_drawing_closes_the_boxes_and_the_pane_that_are_no_dialog() {
    let mut left = Vec::new();

    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    run_command(&mut w, "window.newComment", json!({}));
    assert!(w.state().element("comments.compose").is_some(), "the box to write a comment is open");
    run_command(&mut w, "file.new", json!({}));
    if w.state().element("comments.compose").is_some() {
        left.push("the box a comment is written in");
    }

    let mut w = edit_window([1280.0, 900.0]);
    let tab = w.state().element("page-tab.1").expect("the page's tab").rect.center();
    right_click(&mut w, tab);
    press(&mut w, "page-menu.Rename");
    w.rest();
    assert!(w.state().element("page-tab.rename").is_some(), "the name is in a box over the tab");
    run_command(&mut w, "file.new", json!({}));
    if w.state().element("page-tab.rename").is_some() {
        left.push("the box of a tab's name");
    }

    let other = saved_drawing("every-compare");
    let mut w = edit_window([1400.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    run_command(&mut w, "window.compareDrawings", json!({"other": other}));
    assert!(w.state().pane_open(Pane::Compare), "the comparison's pane is open");
    run_command(&mut w, "file.new", json!({}));
    if w.state().pane_open(Pane::Compare) {
        left.push("the pane of a comparison");
    }
    std::fs::remove_file(&other).unwrap();

    assert!(left.is_empty(), "a new drawing left these: {left:?}");
}

/// Checks that every node on `w` with the role Dialog or AlertDialog has a name that is not empty and is one of the texts it shows, or the text
/// [`NAMED_WITHOUT_HEADING`] gives it with its reason.
fn check_dialog_name(id: &str, w: &Window, wrong: &mut Vec<String>) {
    let dialogs: Vec<_> = w.query_all(By::new().predicate(|node| matches!(node.role(), Role::Dialog | Role::AlertDialog))).collect();
    if dialogs.is_empty() {
        wrong.push(format!("`{id}`: no node with the role Dialog or AlertDialog"));
        return;
    }
    for (at, dialog) in dialogs.iter().enumerate() {
        let name = dialog.accesskit_node().label().unwrap_or_default();
        if name.trim().is_empty() {
            wrong.push(format!("`{id}`: dialog {at} has no name"));
            continue;
        }
        if NAMED_WITHOUT_HEADING.iter().any(|(who, what, _)| *who == id && *what == name.as_str()) {
            continue;
        }
        let texts: Vec<String> = dialog
            .children_recursive()
            .flat_map(|node| {
                let node = node.accesskit_node();
                [node.label(), node.value()].into_iter().flatten()
            })
            .collect();
        if !texts.iter().any(|text| text == &name) {
            wrong.push(format!("`{id}`: dialog {at} is named {name:?}, which is not one of its texts: {texts:?}"));
        }
    }
}

/// Every dialog of the window has a node whose role is Dialog or AlertDialog, and that node is named by its heading, in the language of the window.
#[test]
fn every_dialog_has_a_name_for_a_screen_reader_that_is_one_of_its_texts() {
    let mut wrong = Vec::new();
    let mut opened = 0_usize;
    for (id, opened_as) in ROWS {
        match opened_as {
            Opened::AsInTheHelpTest => {
                let tab = DIALOGS.iter().find(|d| d.id == *id).and_then(|d| d.tabs.first().copied());
                let w = open(id, tab).unwrap_or_else(|| panic!("the help test has no way to open `{id}`"));
                opened += 1;
                check_dialog_name(id, &w, &mut wrong);
            }
            Opened::SetUp(set_up) => {
                set_up(&mut |w| {
                    opened += 1;
                    check_dialog_name(id, w, &mut wrong);
                });
            }
            Opened::Not(NotOpened::AboutNoDrawing | NotOpened::OnlyByAChooserOrAFile | NotOpened::OverAMaster) => {}
        }
    }
    assert!(wrong.is_empty(), "these dialogs have no name or a name they do not show:\n{}", wrong.join("\n"));
    assert!(opened > 0, "the rows open the dialogs");
}

/// Changes the theme twice and has egui make its picture of the letters anew, all under the dialog `id`, and says in `wrong` which texts show pieces of other letters after each.
fn change_the_letters_under(id: &str, w: &mut Window, wrong: &mut Vec<String>) {
    let mut look = |w: &Window, when: &str| {
        let (stale, painted) = stale_texts(w);
        assert!(painted > 0, "`{id}`, {when}: no text is painted");
        if !stale.is_empty() {
            wrong.push(format!("`{id}`, {when}: {stale:?}"));
        }
    };
    look(w, "as it opened");
    for theme in ["dark", "light"] {
        w.state_mut().execute("window.theme", &json!({ "theme": theme })).unwrap_or_else(|e| panic!("`{id}`: window.theme failed: {e}"));
        frames(w, 4);
        look(w, theme);
    }
    fill_the_picture_of_letters(w);
    look(w, "a new picture of the letters");
}

/// No dialog keeps a text it laid out for an earlier picture of the letters (`window::theme::kept_letters`).
#[test]
fn every_dialog_shows_its_letters_after_a_change_of_the_theme_and_after_a_new_picture_of_the_letters() {
    let mut wrong = Vec::new();
    for (id, opened) in ROWS {
        match opened {
            Opened::AsInTheHelpTest => {
                let tab = DIALOGS.iter().find(|d| d.id == *id).and_then(|d| d.tabs.first().copied());
                let mut w = open(id, tab).unwrap_or_else(|| panic!("the help test has no way to open `{id}`"));
                change_the_letters_under(id, &mut w, &mut wrong);
            }
            Opened::SetUp(set_up) => set_up(&mut |w| change_the_letters_under(id, w, &mut wrong)),
            Opened::Not(NotOpened::AboutNoDrawing | NotOpened::OnlyByAChooserOrAFile | NotOpened::OverAMaster) => {}
        }
    }
    assert!(wrong.is_empty(), "these dialogs show pieces of other letters:\n{}", wrong.join("\n"));
}
