//! Run in developer mode (and the setting's half): a box in File, Options,
//! Advanced, under General. It is one of the person's settings and not a drawing's: off for a new profile, saved when OK closes the dialog with it changed, read at start, and
//! written into no drawing. The window command `window.developerMode` does what the box does and opens no dialog. The Developer tab's box in Customize Ribbon is another box.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use diacraft_ui_egui::{DiacraftApp, start_session};
use egui::accesskit::Toggled;
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::json;

use crate::edit::text::editing::{at, edit_window, key, legacy_drop};
use crate::support::{Rest, TempDir, Window, move_to, press, run_command, window};

/// The caption of the box.
const BOX: &str = "Run in developer mode";
const SIZE: [f32; 2] = [900.0, 600.0];

/// The window of a start with the person's settings in `host`.
fn open(host: &Arc<MemoryHost>) -> Window {
    let (profile, _) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    let mut w = window(DiacraftApp::new(start_session(), None).with_prefs(profile), SIZE);
    w.rest();
    w
}

/// The setting as the window state says it.
fn on(w: &Window) -> bool {
    w.state().window_state()["developerMode"].as_bool().expect("the window state says developerMode")
}

/// Whether the box of the open Options dialog is ticked.
fn ticked(w: &Window) -> bool {
    w.get_by_label(BOX).accesskit_node().toggled() == Some(Toggled::True)
}

/// Turns the wheel over the dialog until the box is above the dialog's buttons.
fn scroll_to_the_box(w: &mut Window) {
    for _ in 0..40 {
        let the_box = w.state().element("options.developerMode").expect("the box is drawn").rect;
        let ok = w.state().element("options.ok").unwrap().rect;
        if the_box.bottom() <= ok.top() - 8.0 {
            return;
        }
        move_to(w, egui::pos2(the_box.center().x, ok.top() - 60.0));
        w.input_mut().events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -40.0),
            phase: egui::TouchPhase::Move,
            modifiers: egui::Modifiers::NONE,
            source: egui::MouseWheelSource::Unknown,
        });
        for _ in 0..12 {
            w.step();
        }
        w.rest();
    }
    panic!("the box was not scrolled into the dialog");
}

/// Opens File, Options on Advanced and scrolls the box into view.
fn advanced(w: &mut Window) {
    run_command(w, "window.options", json!({"tab": "Advanced"}));
    scroll_to_the_box(w);
}

/// A new profile has the setting off, and the box is unticked, below the boxes of the group Display.
#[test]
fn a_new_profile_shows_the_box_unticked() {
    let host = Arc::new(MemoryHost::default());
    let mut w = open(&host);
    assert!(!on(&w));
    advanced(&mut w);
    assert!(!ticked(&w));
    let the_box = w.state().element("options.developerMode").expect("the box is drawn").rect;
    let last_of_display = w.state().element("options.newScreen").unwrap().rect;
    assert!(the_box.top() >= last_of_display.bottom(), "below the group Display: {the_box:?} {last_of_display:?}");
}

/// Tick the box, OK: the settings hold it on, and a new window read from those settings starts with it on, the box ticked.
#[test]
fn ticking_the_box_and_ok_saves_it_and_a_new_window_reads_it() {
    let host = Arc::new(MemoryHost::default());
    host.set_config("[interface]\nrecent_count = 7\n");
    let mut w = open(&host);
    advanced(&mut w);
    press(&mut w, "options.developerMode");
    assert!(ticked(&w));
    assert!(!on(&w), "nothing is set until OK");
    press(&mut w, "options.ok");
    w.rest();
    assert!(w.state().options_dialog_tab().is_none() && on(&w));
    w.state_mut().prefs_mut().unwrap().flush().unwrap();
    let text = host.config_text().unwrap();
    let interface = text.split("[interface]").nth(1).expect("an [interface] table");
    assert!(interface.contains("developer_mode = true"), "{text}");

    let mut again = open(&host);
    assert!(on(&again), "the next window starts with it on");
    advanced(&mut again);
    assert!(ticked(&again));
}

/// The setting is saved when OK closes the dialog with it changed, so Cancel and an OK with nothing changed leave it as it was.
#[test]
fn cancel_and_an_ok_with_nothing_changed_leave_the_setting_alone() {
    let host = Arc::new(MemoryHost::default());
    let mut w = open(&host);
    advanced(&mut w);
    press(&mut w, "options.developerMode");
    press(&mut w, "options.cancel");
    w.rest();
    assert!(!on(&w), "Cancel sends nothing");
    advanced(&mut w);
    assert!(!ticked(&w), "the box shows the setting, not what was cancelled");
    press(&mut w, "options.ok");
    w.rest();
    assert!(!on(&w), "an OK with nothing changed sends nothing");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The window command does what the box does, with no dialog, and changes nothing in the drawing. A value that is not true or false is refused in words.
#[test]
fn the_command_sets_it_without_the_dialog_and_changes_nothing_in_the_drawing() {
    let host = Arc::new(MemoryHost::default());
    let mut w = open(&host);
    let drawing = |w: &Window| {
        let session = w.state().session();
        (session.revision(), session.history().unwrap().undo_len(), w.state().is_dirty())
    };
    let before = drawing(&w);
    let refused = w.state_mut().execute("window.developerMode", &json!({"on": 5})).unwrap_err().to_string();
    assert!(refused.contains("true or false"), "{refused}");
    assert!(!on(&w));
    for (params, expect) in
        [(json!({}), true), (json!({}), false), (json!({"on": true}), true), (json!({"on": true}), true), (json!({"on": false}), false)]
    {
        run_command(&mut w, "window.developerMode", params.clone());
        assert_eq!(on(&w), expect, "{params}");
        assert!(w.state().options_dialog_tab().is_none() && !w.state().is_modal_open(), "{params}: no dialog");
        assert_eq!(drawing(&w), before, "{params}");
    }
}

/// A window with no settings keeps the choice for the run, as the other settings of this page do.
#[test]
fn a_window_with_no_settings_keeps_it_for_the_run() {
    let mut w = window(DiacraftApp::new(start_session(), None), SIZE);
    w.rest();
    assert!(!on(&w));
    run_command(&mut w, "window.developerMode", json!({}));
    assert!(on(&w));
}

/// The setting is the program's and not a drawing's: a drawing opened with it on is unchanged by it.
#[test]
fn a_drawing_opened_with_it_on_is_not_changed_by_it() {
    let dir = TempDir::new("developer-mode-drawing");
    let path = dir.file("plan.diacraft");
    let mut saved = Session::new();
    saved.execute("file.new", &json!({})).unwrap();
    saved.execute("file.save_as", &json!({"path": path})).unwrap();
    let host = Arc::new(MemoryHost::default());
    let mut w = open(&host);
    run_command(&mut w, "window.developerMode", json!({"on": true}));
    run_command(&mut w, "file.open", json!({"path": path}));
    assert!(on(&w));
    assert_eq!(w.state().session().path(), Some(path.as_path()));
    assert!(!w.state().is_dirty());
}

/// A right click at a point of the page, then the window comes to rest.
fn right_click(w: &mut Window, x: f64, y: f64) {
    let pos = at(w, x, y);
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        w.step();
    }
    w.rest();
}

/// The menu a right click on the point opens has Show ShapeSheet, or has not: then it is closed.
fn menu_has_sheet_row(w: &mut Window, x: f64, y: f64) -> bool {
    right_click(w, x, y);
    assert!(w.state().element("menu.CanvasPaste").is_some(), "the menu is open");
    let row = w.state().element("menu.CanvasShowShapeSheet").map(|e| e.enabled);
    key(w, egui::Key::Escape, egui::Modifiers::NONE);
    row == Some(true)
}

/// Chooses Show ShapeSheet of the menu at the point, and the sheet it opened, as the window state names it.
fn open_sheet_from_menu(w: &mut Window, x: f64, y: f64) -> serde_json::Value {
    right_click(w, x, y);
    press(w, "menu.CanvasShowShapeSheet");
    w.rest();
    let sheet = w.state().window_state()["sheet"].clone();
    assert_eq!(sheet["open"], json!(true), "the sheet opened: {sheet}");
    let shown = sheet["tabs"][usize::try_from(sheet["active"].as_u64().unwrap()).unwrap()]["sheet"].clone();
    run_command(w, "window.sheetClose", json!({}));
    shown
}

/// Show ShapeSheet is on a shape's right-click menu in developer mode, with the Developer tab off, and it opens the sheet of the
/// shape; the menu of a click on no shape has it too, for the page. The Developer tab alone keeps it, and with both off it is not there.
#[test]
fn developer_mode_puts_show_shapesheet_on_the_shape_menu() {
    let mut w = edit_window([1280.0, 900.0]);
    let id = legacy_drop(&mut w, "rectangle", 4.0, 5.0);
    assert!(!menu_has_sheet_row(&mut w, 4.0, 5.0), "both off: no row on the shape's menu");
    assert!(!menu_has_sheet_row(&mut w, 8.0, 2.0), "nor on the page's");

    run_command(&mut w, "window.developerMode", json!({"on": true}));
    assert!(w.state().element("tab.Developer").is_none(), "the Developer tab stays hidden");
    assert!(menu_has_sheet_row(&mut w, 4.0, 5.0), "developer mode: the row is on the shape's menu");
    let shape = open_sheet_from_menu(&mut w, 4.0, 5.0);
    assert_eq!((&shape["kind"], &shape["id"]), (&json!("shape"), &json!(id)), "{shape}");
    let page = open_sheet_from_menu(&mut w, 8.0, 2.0);
    assert_eq!(page["kind"], json!("page"), "{page}");

    run_command(&mut w, "window.developerMode", json!({"on": false}));
    run_command(&mut w, "window.developer", json!({"on": true}));
    assert!(menu_has_sheet_row(&mut w, 4.0, 5.0), "the Developer tab alone keeps the row");
    run_command(&mut w, "window.developer", json!({"on": false}));
    assert!(!menu_has_sheet_row(&mut w, 4.0, 5.0), "both off again: no row");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The Developer tab's box in Customize Ribbon is another box. Neither setting moves the other.
#[test]
fn the_developer_tab_box_and_run_in_developer_mode_are_two_settings() {
    let host = Arc::new(MemoryHost::default());
    let mut w = open(&host);
    run_command(&mut w, "window.developerMode", json!({"on": true}));
    assert!(w.state().element("tab.Developer").is_none(), "the Developer tab stays hidden");
    run_command(&mut w, "window.options", json!({"tab": "Customize Ribbon"}));
    assert_eq!(w.state().options_dialog_shows_developer(), Some(false));
    press(&mut w, "options.tab.Developer");
    press(&mut w, "options.ok");
    w.rest();
    assert!(w.state().element("tab.Developer").is_some());
    assert!(on(&w), "ticking Developer changes nothing here");
    run_command(&mut w, "window.developer", json!({"on": false}));
    assert!(on(&w), "and nor does hiding the tab");
    run_command(&mut w, "window.developerMode", json!({"on": false}));
    run_command(&mut w, "window.developer", json!({"on": true}));
    assert!(!on(&w), "showing the tab does not turn developer mode on");
}
