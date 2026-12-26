//! Publish as PDF: after the name of a `.pdf` file is chosen a card asks the size and whether to open the file, and its
//! Options dialog the pages and what goes into them; the engine's `file.export` writes it off the window's thread. Dialogs and the opener are stood in for by the test's own.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use diacraft_ui_egui::{DiacraftApp, ExportPicker, FileOpener, OpenError, PublishChoices, PublishRange};
use eframe::App as _;
use egui::accesskit::Toggled;
use egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::json;

use crate::edit::text::editing::{drag_tile_to, edit_window_with, key};
use crate::files::saving::ctrl;
use crate::files::web_page_export::start_export;
use crate::host::automation_roots::pump;
use crate::support::{Rest, TempDir, Window, call, controlled_with, fast_window, press, run_command};

const OPEN_AFTER: &str = "Open file after publishing";

type Opened = Arc<Mutex<Vec<PathBuf>>>;

/// A Save dialog that answers `path`.
fn picker(path: PathBuf) -> ExportPicker {
    Arc::new(move |_suggestion| Some(path.clone()))
}

/// A way to open a file that remembers the paths it was given and answers `answer`.
fn opener(opened: &Opened, answer: Result<(), String>) -> FileOpener {
    let opened = Arc::clone(opened);
    Arc::new(move |path: &Path| {
        opened.lock().unwrap().push(path.to_path_buf());
        answer.clone().map_err(OpenError::NotStarted)
    })
}

/// A window on a drawing with three pages, "Page-1" (with a rectangle, not selected) on view, "Second" and "Third", whose Export dialog answers `path`.
fn window_with(path: PathBuf, opener: Option<FileOpener>) -> Window {
    let picker = picker(path);
    let mut w = edit_window_with([1280.0, 900.0], |app| {
        let app = app.with_export_picker(picker);
        match opener {
            Some(opener) => app.with_published_opener(opener),
            None => app,
        }
    });
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    let first = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    for name in ["Second", "Third"] {
        run_command(&mut w, "page.add", json!({"name": name}));
    }
    run_command(&mut w, "page.select", json!({"id": first}));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    w
}

/// The card, open.
fn card(dir: &TempDir, opener: Option<FileOpener>) -> Window {
    let mut w = window_with(dir.file("plan.pdf"), opener);
    start_export(&mut w);
    assert!(w.state().publish_card_open(), "the card is asked");
    w
}

/// The card with its Options dialog over it.
fn options(dir: &TempDir) -> Window {
    let mut w = card(dir, None);
    press(&mut w, "publish.options");
    w.rest();
    assert!(w.state().publish_options_open());
    w
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn choices(w: &Window) -> PublishChoices {
    w.state().publish_choices().expect("a card is open")
}

/// Replaces what a box of a dialog holds.
fn type_into(w: &mut Window, name: &str, text: &str) {
    press(w, name);
    key(w, Key::A, ctrl());
    w.input_mut().events.push(egui::Event::Text(text.to_owned()));
    w.rest();
}

/// The pages of a PDF file.
fn pages(path: &Path) -> usize {
    let bytes = std::fs::read(path).expect("the file is written");
    assert!(bytes.starts_with(b"%PDF-"));
    bytes.windows(11).filter(|w| *w == b"/Type/Page/").count()
}

/// Rests after a name is given, taking the card `kind` asks before it is written: the output options of a PNG, Publish as PDF for a PDF.
pub(crate) fn rest_taking_cards(w: &mut Window, kind: &str) {
    crate::files::picture_export::rest_taking_options(w, kind == "png");
    if kind == "pdf" {
        publish(w);
    }
}

fn publish(w: &mut Window) {
    press(w, "publish.ok");
    w.rest();
}

fn ticked(w: &Window) -> bool {
    w.get_by_label(OPEN_AFTER).accesskit_node().toggled() == Some(Toggled::True)
}

/// The first card has Standard chosen and no tick without an opener, nothing is written until Publish, and Publish writes every page and says so.
#[test]
fn the_card_opens_with_standard_and_publish_writes_every_page() {
    let dir = TempDir::new("publish-ok");
    let mut w = card(&dir, None);
    for name in ["publish.standard", "publish.minimum", "publish.options", "publish.ok", "publish.cancel"] {
        assert!(enabled(&w, name), "{name}");
    }
    assert!(w.state().element("publish.open").is_none(), "no program to open a file with, so no tick");
    assert!(w.state().is_modal_open(), "nothing under the card takes the keys");
    assert_eq!(w.state().publish_minimum_size(), Some(false), "Standard");
    assert!(!dir.file("plan.pdf").exists(), "nothing is written before Publish");
    let (revision, dirty) = (w.state().session().revision(), w.state().is_dirty());
    publish(&mut w);
    assert!(!w.state().publish_card_open());
    assert_eq!(pages(&dir.file("plan.pdf")), 3);
    assert_eq!(w.state().notice(), Some("Exported plan.pdf."));
    assert_eq!((w.state().session().revision(), w.state().is_dirty()), (revision, dirty), "an export is not an edit");
    assert_eq!(w.state().ui_panics(), 0);
}

/// All, the page boxes 1 and 3 grayed, Selection grayed with nothing selected, color and PDF/A clear, the three others ticked.
#[test]
fn the_options_start_as_the_reference_reads_them() {
    let dir = TempDir::new("publish-first");
    let w = options(&dir);
    let first = PublishChoices {
        range: PublishRange::All,
        from: "1".to_owned(),
        to: "3".to_owned(),
        black: false,
        background: true,
        properties: true,
        tags: true,
        archive: false,
    };
    assert_eq!(choices(&w), first);
    for name in ["publishopts.all", "publishopts.current", "publishopts.view", "publishopts.range", "publishopts.black", "publishopts.background"] {
        assert!(enabled(&w, name), "{name}");
    }
    for name in ["publishopts.properties", "publishopts.tags", "publishopts.archive", "publishopts.ok", "publishopts.cancel"] {
        assert!(enabled(&w, name), "{name}");
    }
    assert!(!enabled(&w, "publishopts.selection"), "nothing is selected");
    assert!(!enabled(&w, "publishopts.from") && !enabled(&w, "publishopts.to"), "grayed until Page(s) is chosen");
}

#[test]
fn page_boxes_are_grayed_until_page_range_is_chosen() {
    let dir = TempDir::new("publish-boxes");
    let mut w = options(&dir);
    press(&mut w, "publishopts.range");
    w.rest();
    assert!(enabled(&w, "publishopts.from") && enabled(&w, "publishopts.to"));
    press(&mut w, "publishopts.all");
    w.rest();
    assert!(!enabled(&w, "publishopts.from") && !enabled(&w, "publishopts.to"));
}

/// The shapes that were selected when Export was pressed can be chosen, and they alone are published.
#[test]
fn a_selection_is_offered_once_a_shape_is_selected() {
    let dir = TempDir::new("publish-selection");
    let mut w = window_with(dir.file("plan.pdf"), None);
    let id = w.state().session().document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    start_export(&mut w);
    press(&mut w, "publish.options");
    w.rest();
    assert!(enabled(&w, "publishopts.selection"));
    press(&mut w, "publishopts.selection");
    press(&mut w, "publishopts.ok");
    w.rest();
    publish(&mut w);
    assert_eq!(pages(&dir.file("plan.pdf")), 1);
}

#[test]
fn the_current_page_and_a_range_write_the_pages_they_name() {
    let dir = TempDir::new("publish-pages");
    let mut w = options(&dir);
    press(&mut w, "publishopts.current");
    press(&mut w, "publishopts.ok");
    w.rest();
    publish(&mut w);
    assert_eq!(pages(&dir.file("plan.pdf")), 1);
    start_export(&mut w);
    press(&mut w, "publish.options");
    w.rest();
    press(&mut w, "publishopts.range");
    type_into(&mut w, "publishopts.from", "2");
    press(&mut w, "publishopts.ok");
    w.rest();
    publish(&mut w);
    assert_eq!(pages(&dir.file("plan.pdf")), 2);
}

#[test]
fn the_current_view_is_one_page() {
    let dir = TempDir::new("publish-view");
    let mut w = options(&dir);
    press(&mut w, "publishopts.view");
    press(&mut w, "publishopts.ok");
    w.rest();
    publish(&mut w);
    assert_eq!(pages(&dir.file("plan.pdf")), 1);
}

#[test]
fn a_range_out_of_bounds_is_said_in_words_and_the_dialog_stays() {
    let dir = TempDir::new("publish-range");
    let mut w = options(&dir);
    press(&mut w, "publishopts.range");
    type_into(&mut w, "publishopts.to", "9");
    press(&mut w, "publishopts.ok");
    w.rest();
    assert!(w.state().publish_options_open(), "the dialog stays");
    assert!(w.state().element("publishopts.error").is_some());
    assert!(w.query_by_label_contains("Type page numbers from 1 to 3").is_some());
    assert!(!dir.file("plan.pdf").exists());
    type_into(&mut w, "publishopts.to", "3");
    press(&mut w, "publishopts.ok");
    w.rest();
    assert!(!w.state().publish_options_open() && w.state().publish_card_open());
}

/// PDF/A grays Document properties and leaves its tick showing.
#[test]
fn pdf_a_grays_document_properties_and_keeps_its_tick() {
    let dir = TempDir::new("publish-archive");
    let mut w = options(&dir);
    press(&mut w, "publishopts.archive");
    w.rest();
    assert!(!enabled(&w, "publishopts.properties"));
    assert!(choices(&w).properties, "the tick stays");
    assert!(enabled(&w, "publishopts.tags") && enabled(&w, "publishopts.background") && enabled(&w, "publishopts.black"), "nothing else changes");
    press(&mut w, "publishopts.archive");
    w.rest();
    assert!(enabled(&w, "publishopts.properties"));
}

#[test]
fn cancel_in_the_options_gives_the_old_choices_back() {
    let dir = TempDir::new("publish-cancel-options");
    let mut w = options(&dir);
    let before = choices(&w);
    for name in ["publishopts.black", "publishopts.background", "publishopts.current", "publishopts.archive"] {
        press(&mut w, name);
    }
    w.rest();
    press(&mut w, "publishopts.cancel");
    w.rest();
    assert!(!w.state().publish_options_open() && w.state().publish_card_open());
    press(&mut w, "publish.options");
    w.rest();
    assert_eq!(choices(&w), before);
}

/// The kept choices: PDF/A stays for the run; color, tags and the pages go back at the next opening, and Optimize for is Standard again.
#[test]
fn pdf_a_stays_and_the_other_choices_go_back() {
    let dir = TempDir::new("publish-kept");
    let mut w = card(&dir, None);
    press(&mut w, "publish.minimum");
    w.rest();
    assert_eq!(w.state().publish_minimum_size(), Some(true));
    press(&mut w, "publish.options");
    w.rest();
    for name in ["publishopts.black", "publishopts.tags", "publishopts.current", "publishopts.archive"] {
        press(&mut w, name);
    }
    press(&mut w, "publishopts.ok");
    w.rest();
    publish(&mut w);
    start_export(&mut w);
    assert_eq!(w.state().publish_minimum_size(), Some(false), "Standard every time");
    press(&mut w, "publish.options");
    w.rest();
    let again = choices(&w);
    assert!(again.archive, "PDF/A stays");
    assert!(!again.black && again.tags && again.range == PublishRange::All, "{again:?}");
}

/// The tick is kept from the last publish, the file is opened once by the program the window has, and clearing it opens nothing.
#[test]
fn the_open_tick_is_kept_and_opens_the_file_once() {
    let dir = TempDir::new("publish-open");
    let opened = Opened::default();
    let mut w = card(&dir, Some(opener(&opened, Ok(()))));
    assert!(!ticked(&w), "clear at first");
    press(&mut w, "publish.open");
    publish(&mut w);
    assert_eq!(opened.lock().unwrap().as_slice(), std::slice::from_ref(&dir.file("plan.pdf")));
    start_export(&mut w);
    assert!(ticked(&w), "kept");
    press(&mut w, "publish.open");
    publish(&mut w);
    assert_eq!(opened.lock().unwrap().len(), 1, "cleared, so nothing opens");
    start_export(&mut w);
    assert!(!ticked(&w), "kept clear");
}

#[test]
fn the_open_tick_is_kept_after_a_new_start() {
    let dir = TempDir::new("publish-restart");
    let opened = Opened::default();
    let host = Arc::new(MemoryHost::default());
    let start = |host: &Arc<MemoryHost>| {
        let (profile, _) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
        let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
            .with_export_picker(picker(dir.file("plan.pdf")))
            .with_published_opener(opener(&opened, Ok(())))
            .with_prefs(profile);
        let mut w = fast_window(app, [1280.0, 900.0]);
        w.rest();
        start_export(&mut w);
        w
    };
    let mut first = start(&host);
    press(&mut first, "publish.open");
    publish(&mut first);
    // The window closes, which saves the settings.
    first.state_mut().on_exit();
    drop(first);
    assert!(ticked(&start(&host)), "the tick is a setting of the program");
}

#[test]
fn a_file_that_no_program_opens_is_said_in_words_and_stays() {
    let dir = TempDir::new("publish-noprogram");
    let opened = Opened::default();
    let mut w = card(&dir, Some(opener(&opened, Err("none".to_owned()))));
    press(&mut w, "publish.open");
    publish(&mut w);
    assert!(dir.file("plan.pdf").exists());
    assert_eq!(w.state().notice(), Some("Exported plan.pdf, but no program could be started to show it."));
}

/// Publish pressed by a program writes the file and opens nothing; the person's press opens it.
#[test]
fn a_programs_press_publishes_and_opens_nothing() {
    let dir = TempDir::new("publish-program");
    let (target, opened) = (dir.file("plan.pdf"), Opened::default());
    let (chooser, shows) = (picker(target.clone()), opener(&opened, Ok(())));
    let (mut w, tx) = controlled_with(move |app| app.with_export_picker(chooser).with_published_opener(shows));
    run_command(&mut w, "file.new", json!({}));
    start_export(&mut w);
    press(&mut w, "publish.open");
    w.rest();
    call(&mut w, &tx, "ui.click", json!({"element": "publish.ok"})).unwrap();
    pump(&mut w);
    assert!(target.exists(), "the file is written");
    assert!(opened.lock().unwrap().is_empty(), "a program's press opened the file");
    assert_eq!(w.state().notice(), Some("Exported plan.pdf. Only a person's click opens the file."));
}

#[test]
fn cancel_and_escape_write_nothing_and_enter_publishes() {
    let dir = TempDir::new("publish-cancel");
    let mut w = card(&dir, None);
    press(&mut w, "publish.cancel");
    w.rest();
    assert!(!w.state().publish_card_open() && !dir.file("plan.pdf").exists());
    start_export(&mut w);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!w.state().publish_card_open() && !dir.file("plan.pdf").exists());
    start_export(&mut w);
    press(&mut w, "publish.options");
    w.rest();
    key(&mut w, Key::Escape, Modifiers::NONE);
    w.rest();
    assert!(!w.state().publish_options_open() && w.state().publish_card_open(), "Escape closed the Options alone");
    key(&mut w, Key::Enter, Modifiers::NONE);
    w.rest();
    assert!(!w.state().publish_card_open() && dir.file("plan.pdf").exists(), "Enter is Publish");
}

#[test]
fn a_drawing_replaced_under_the_card_is_not_published() {
    let dir = TempDir::new("publish-replaced");
    let mut w = card(&dir, None);
    run_command(&mut w, "file.new", json!({}));
    assert!(!w.state().publish_card_open(), "the card is gone with its drawing");
    assert!(!dir.file("plan.pdf").exists());
}

/// The controls of a dialog whose names start with `prefix`.
fn controls(w: &Window, prefix: &str) -> Vec<(String, egui::Rect)> {
    w.state().elements().iter().filter(|e| e.name.starts_with(prefix)).map(|e| (e.name.clone(), e.rect)).collect()
}

/// No control of a dialog is cut at a side or lies over another; OK (or Publish) and Cancel are on the screen.
#[track_caller]
fn assert_laid_out(w: &Window, prefix: &str, size: [f32; 2]) {
    let drawn = controls(w, prefix);
    assert!(drawn.len() > 3, "{prefix}: {drawn:?}");
    for (name, rect) in &drawn {
        assert!(rect.left() >= 0.0 && rect.right() <= size[0], "{size:?}: {name} is cut at a side: {rect:?}");
    }
    let foot: Vec<f32> = drawn.iter().filter(|(n, _)| n.ends_with(".ok") || n.ends_with(".cancel")).map(|(_, r)| r.bottom()).collect();
    assert!(foot.len() == 2 && foot.iter().all(|b| *b <= size[1]), "{size:?}: the buttons are off the screen: {foot:?}");
    let room = drawn.iter().find(|(n, _)| n.ends_with(".ok")).map_or(size[1], |(_, r)| r.top());
    let shown: Vec<_> = drawn.iter().filter(|(n, r)| !n.ends_with(".ok") && !n.ends_with(".cancel") && r.bottom() <= room).collect();
    for (n, (one, first)) in shown.iter().enumerate() {
        for (other, second) in shown.iter().skip(n + 1) {
            assert!(!first.shrink(0.5).intersects(second.shrink(0.5)), "{size:?}: {one} lies over {other}: {first:?} {second:?}");
        }
    }
}

/// Both dialogs in German, the longest of the languages offered, at a small and a large window.
#[test]
fn both_dialogs_fit_small_and_wide_windows_in_german() {
    for size in [[640.0, 480.0], [1920.0, 1080.0]] {
        let dir = TempDir::new("publish-layout");
        let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
            .with_export_picker(picker(dir.file("plan.pdf")))
            .with_published_opener(opener(&Opened::default(), Ok(())))
            .with_language_override("de");
        let mut w = fast_window(app, size);
        w.rest();
        run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
        // A window 480 high is too short to show the File view's own Export entry, so Export is asked for as that entry does.
        let ctx = w.ctx.clone();
        w.state_mut().export_dialog(&ctx);
        w.rest();
        assert!(w.state().publish_card_open(), "{size:?}");
        assert_laid_out(&w, "publish.", size);
        press(&mut w, "publish.options");
        w.rest();
        assert_laid_out(&w, "publishopts.", size);
    }
}
