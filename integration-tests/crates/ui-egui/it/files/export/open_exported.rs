//! A picture opened once it is exported: File, Options, Save, "Open a picture after exporting it".
//! Ticked at first; while it is, the file the window wrote for a person is handed to the opener the app gave. The opener is the test's own, and no file outside a scratch folder is
//! touched.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use diacraft_engine::memfs;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use diacraft_ui_egui::{ExportPicker, FileHost, FileOpener, OpenError};
use egui::accesskit::Toggled;
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::json;

use crate::edit::text::editing::{drag_tile_to, edit_window_with};
use crate::files::picture_export::{accept_options, rest_taking_options};
use crate::files::web_page_export::start_export;
use crate::host::automation_roots::pump;
use crate::host::file_host::{Memory, Page};
use crate::support::{Rest, TempDir, Window, call, controlled_with, press, run_command};

/// The words of the box.
const CAPTION: &str = "Open a picture after exporting it";

/// The notice of a picture that is written and that no program shows.
const NOT_SHOWN: &str = "Exported plan.svg, but no program could be started to show it.";

/// What the test's opener was given: each path, and the length of the file at that moment.
type Opened = Arc<Mutex<Vec<(PathBuf, u64)>>>;

/// An opener that remembers what it was given and answers `answer`.
fn opener(opened: &Opened, answer: Result<(), String>) -> FileOpener {
    let opened = Arc::clone(opened);
    Arc::new(move |path: &Path| {
        let length = std::fs::metadata(path).map_or(0, |meta| meta.len());
        opened.lock().unwrap().push((path.to_path_buf(), length));
        answer.clone().map_err(OpenError::NotStarted)
    })
}

/// A Save dialog that answers `path`.
fn picker(path: PathBuf) -> ExportPicker {
    Arc::new(move |_suggestion| Some(path.clone()))
}

/// A window on a drawing with one rectangle, whose Export dialog answers `path` and whose opener is `shows`.
fn window_for(path: PathBuf, shows: FileOpener) -> Window {
    let chooser = picker(path);
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_export_picker(chooser).with_picture_opener(shows));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    w
}

/// A window with the person's settings in `host`, a rectangle on the page, whose Export dialog answers `path` and whose opener is `shows`.
fn window_with_settings(host: &Arc<MemoryHost>, path: PathBuf, shows: FileOpener) -> Window {
    let (profile, _) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    let chooser = picker(path);
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_prefs(profile).with_export_picker(chooser).with_picture_opener(shows));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    w
}

/// Exports with the picture's default choices; `asks` says that the type asks its output options.
fn export(w: &mut Window, asks: bool) {
    start_export(w);
    rest_taking_options(w, asks);
}

fn save_page(w: &mut Window) {
    run_command(w, "window.options", json!({"tab": "Save"}));
}

fn ticked(w: &Window) -> bool {
    w.get_by_label(CAPTION).accesskit_node().toggled() == Some(Toggled::True)
}

fn config(w: &mut Window, host: &MemoryHost) -> String {
    w.state_mut().prefs_mut().unwrap().flush().unwrap();
    host.config_text().unwrap_or_default()
}

/// The Save page holds the box in a group of its own, under the recovery copies, ticked for a new profile.
#[test]
fn the_save_page_holds_the_box_ticked_in_a_group_of_its_own() {
    let opened = Opened::default();
    let dir = TempDir::new("open-first");
    let mut w = window_for(dir.file("a.svg"), opener(&opened, Ok(())));
    save_page(&mut w);
    assert!(w.query_by_label("Exported pictures").is_some(), "the group has a name");
    let box_rect = w.state().element("options.openExported").expect("the box is there").rect;
    assert!(box_rect.top() > w.state().element("options.keepLastVersion").unwrap().rect.bottom(), "it stands under the recovery copies");
    assert!(ticked(&w));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Clearing the box and OK keeps it clear for the next window, where an export opens nothing.
#[test]
fn clearing_the_box_is_kept_and_the_next_window_opens_nothing() {
    let host = Arc::new(MemoryHost::default());
    let dir = TempDir::new("open-clear");
    let opened = Opened::default();
    let mut w = window_with_settings(&host, dir.file("first.svg"), opener(&opened, Ok(())));
    save_page(&mut w);
    press(&mut w, "options.openExported");
    assert!(!ticked(&w));
    export_nothing_yet(&opened);
    press(&mut w, "options.ok");
    w.rest();
    let text = config(&mut w, &host);
    assert!(text.lines().any(|line| line == "open_exported_picture = false"), "{text}");

    let mut again = window_with_settings(&host, dir.file("next.svg"), opener(&opened, Ok(())));
    save_page(&mut again);
    assert!(!ticked(&again), "the next window starts with the box clear");
    press(&mut again, "options.cancel");
    again.rest();
    export(&mut again, false);
    assert!(dir.file("next.svg").exists(), "{:?}", again.state().open_error());
    export_nothing_yet(&opened);
}

/// Nothing has been handed to the opener.
#[track_caller]
fn export_nothing_yet(opened: &Opened) {
    assert!(opened.lock().unwrap().is_empty(), "{:?}", opened.lock().unwrap());
}

/// OK with the box as it was sends nothing: a setting changed by a command while the dialog is open stays.
#[test]
fn ok_with_an_unchanged_box_sends_nothing() {
    let host = Arc::new(MemoryHost::default());
    let dir = TempDir::new("open-unchanged");
    let mut w = window_with_settings(&host, dir.file("a.svg"), opener(&Opened::default(), Ok(())));
    save_page(&mut w);
    run_command(&mut w, "window.openExported", json!({"on": false}));
    press(&mut w, "options.ok");
    w.rest();
    assert!(config(&mut w, &host).lines().any(|line| line == "open_exported_picture = false"), "OK wrote over the command's choice");
}

/// The command sets the setting both ways and refuses what is no flag; the box shows what it set.
#[test]
fn the_command_sets_the_setting_and_refuses_what_is_no_flag() {
    let dir = TempDir::new("open-command");
    let mut w = window_for(dir.file("a.svg"), opener(&Opened::default(), Ok(())));
    run_command(&mut w, "window.openExported", json!({"on": false}));
    save_page(&mut w);
    assert!(!ticked(&w));
    press(&mut w, "options.cancel");
    run_command(&mut w, "window.openExported", json!({"on": true}));
    save_page(&mut w);
    assert!(ticked(&w));
    for refused in [json!({}), json!({"on": 3}), json!({"on": "yes"})] {
        let error = w.state_mut().execute("window.openExported", &refused).expect_err("no flag");
        assert!(error.to_string().contains("`on` must be true or false"), "{refused}: {error}");
    }
}

/// Each of the eight picture types is handed to the opener once, after it is written, by the path written.
#[test]
fn each_picture_type_is_opened_once_after_it_is_written() {
    let types =
        [("a.png", true), ("a.jpg", true), ("a.gif", true), ("a.tif", true), ("a.bmp", true), ("a.svg", false), ("a.emf", false), ("a.wmf", false)];
    let dir = TempDir::new("open-types");
    for (name, asks) in types {
        let (opened, target) = (Opened::default(), dir.file(name));
        let mut w = window_for(target.clone(), opener(&opened, Ok(())));
        export(&mut w, asks);
        let length = std::fs::metadata(&target).map_or(0, |meta| meta.len());
        assert!(length > 0, "{name}: {:?}", w.state().open_error());
        assert_eq!(opened.lock().unwrap().as_slice(), [(target, length)], "{name}: once, whole");
    }
}

/// A name with no type gets `.png`, and that file is the one opened.
#[test]
fn a_name_with_no_type_is_opened_as_the_png_it_is_written_as() {
    let dir = TempDir::new("open-untyped");
    let opened = Opened::default();
    let mut w = window_for(dir.file("plan"), opener(&opened, Ok(())));
    export(&mut w, true);
    let written = dir.file("plan.png");
    assert!(written.exists(), "{:?}", w.state().open_error());
    assert_eq!(opened.lock().unwrap().iter().map(|(path, _)| path.clone()).collect::<Vec<_>>(), [written]);
}

/// A PDF, a web page (with its own box), a draw.io file, a diagram inside a picture, an Excalidraw scene, a presentation and a flowchart are not opened.
#[test]
fn what_is_not_a_picture_of_the_shapes_is_not_opened() {
    let dir = TempDir::new("open-other");
    for name in ["a.pdf", "a.drawio", "a.drawio.png", "a.drawio.svg", "a.excalidraw", "a.pptx", "a.mmd", "a.html"] {
        let (opened, target) = (Opened::default(), dir.file(name));
        let mut w = window_for(target.clone(), opener(&opened, Ok(())));
        start_export(&mut w);
        // A card asks first for a web page and a PDF, where the window has one.
        for ok in ["webpage.ok", "publish.ok"] {
            if w.state().element(ok).is_some() {
                press(&mut w, ok);
                w.rest();
            }
        }
        assert!(target.exists(), "{name}: {:?}", w.state().open_error());
        assert!(opened.lock().unwrap().is_empty(), "{name} was opened");
    }
}

/// A program's press on the Export button, or on OK of the output options card, writes the file and opens nothing; the person's own OK opens it.
#[test]
fn a_programs_press_on_the_dialog_opens_nothing() {
    let dir = TempDir::new("open-program");
    for (name, asks) in [("button.svg", false), ("card.png", true)] {
        let (opened, target) = (Opened::default(), dir.file(name));
        let (chooser, shows) = (picker(target.clone()), opener(&opened, Ok(())));
        let (mut w, tx) = controlled_with(move |app| app.with_export_picker(chooser).with_picture_opener(shows));
        run_command(&mut w, "file.new", json!({}));
        run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0}));
        run_command(&mut w, "window.backstage", json!({"page": "Home"}));
        if asks {
            press(&mut w, "backstage.Export");
            w.rest();
            call(&mut w, &tx, "ui.click", json!({"element": "picture.ok"})).unwrap();
        } else {
            call(&mut w, &tx, "ui.click", json!({"element": "backstage.Export"})).unwrap();
        }
        pump(&mut w);
        assert!(target.exists(), "{name}: {:?}", w.state().open_error());
        assert!(opened.lock().unwrap().is_empty(), "{name}: a program's press opened it");
        // The person's own presses open the next one.
        run_command(&mut w, "window.backstage", json!({"page": "Home"}));
        press(&mut w, "backstage.Export");
        rest_taking_options(&mut w, asks);
        assert_eq!(opened.lock().unwrap().len(), 1, "{name}: the person's export opens it");
    }
}

/// `file.export` run by a program writes the picture and opens nothing.
#[test]
fn a_programs_export_opens_nothing() {
    let dir = TempDir::new("open-command-export");
    let (opened, target) = (Opened::default(), dir.file("plan.svg"));
    let shows = opener(&opened, Ok(()));
    let (mut w, tx) = controlled_with(move |app| app.with_picture_opener(shows));
    run_command(&mut w, "file.new", json!({}));
    call(&mut w, &tx, "engine.execute", json!({"command": "file.export", "params": {"path": target.to_str().unwrap()}})).unwrap();
    w.rest();
    assert!(target.exists());
    assert!(opened.lock().unwrap().is_empty());
}

/// A write that fails opens nothing.
#[test]
fn a_write_that_fails_opens_nothing() {
    let dir = TempDir::new("open-failed");
    let opened = Opened::default();
    let mut w = window_for(dir.file("nowhere").join("plan.svg"), opener(&opened, Ok(())));
    export(&mut w, false);
    let said = w.state().open_error().unwrap_or_default().to_owned();
    assert!(said.contains("was not exported"), "{said}");
    assert!(opened.lock().unwrap().is_empty());
}

/// An opener that cannot start a program, or panics, leaves the file and says so.
#[test]
fn an_opener_that_fails_or_panics_says_that_the_written_picture_could_not_be_shown() {
    let dir = TempDir::new("open-fails");
    let refused: FileOpener = Arc::new(|_: &Path| Err(OpenError::Refused("not this file".to_owned())));
    let panics: FileOpener = Arc::new(|_: &Path| -> Result<(), OpenError> { panic!("the opener panicked") });
    for (name, shows) in [("none", opener(&Opened::default(), Err("no program here".to_owned()))), ("refused", refused), ("panics", panics)] {
        let target = dir.file(&format!("{name}-plan.svg"));
        let plan = dir.file("plan.svg");
        let _ = std::fs::remove_file(&plan);
        let mut w = window_for(plan.clone(), shows);
        export(&mut w, false);
        assert!(plan.exists(), "{name}: the file stays");
        assert_eq!(w.state().notice(), Some(NOT_SHOWN), "{name}");
        assert_eq!(w.state().ui_panics(), 0, "{name}");
        std::fs::rename(&plan, target).unwrap();
    }
}

/// In the browser the page has no box, and an export is handed over and opened by nothing.
#[test]
fn in_the_browser_there_is_no_box_and_nothing_is_opened() {
    let _memory = Memory::on();
    let page = Page::new();
    let host: Arc<dyn FileHost> = Arc::clone(&page) as Arc<dyn FileHost>;
    let opened = Opened::default();
    let shows = opener(&opened, Ok(()));
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_file_host(host).with_picture_opener(shows));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    save_page(&mut w);
    assert!(w.state().element("options.openExported").is_none(), "the browser lists no box");
    assert!(w.query_by_label("Exported pictures").is_none(), "nor its group");
    press(&mut w, "options.cancel");
    w.rest();
    let ctx = w.ctx.clone();
    w.state_mut().export_dialog(&ctx);
    w.rest();
    press(&mut w, "name_card.kind.png");
    press(&mut w, "name_card.save");
    accept_options(&mut w);
    assert!(page.delivered().pop().is_some(), "handed over");
    assert!(opened.lock().unwrap().is_empty());
    assert_eq!(memfs::entries(), 0);
}
