//! A report's CSV file is written by a job beside the window's thread: one export at a time, a drawing that is replaced meanwhile, a file that cannot be written, the
//! drawing's own file, the browser's hand-over and the words of a value cut as it was read.

use std::path::Path;
use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_ui_egui::{ExportPicker, FileHost, PreviewHold};
use egui::{Event, Key, Modifiers};
use serde_json::json;

use super::shape_reports::{BOM, asset_file, choose_csv, chosen, file_text, fixture_r, open_step, run_state};
use crate::edit::text::editing::{edit_window_on, edit_window_with, key_without_waiting};
use crate::files::saving::ctrl;
use crate::host::file_host::{Memory, Page};
use crate::panes::effects_pane::type_in;
use crate::support::{Rest, TempDir, Window, click, press};

/// A window whose exports are held at the hold given back, until a test opens it, and whose Export dialog answers `picture`.
fn held_window(picture: Option<std::path::PathBuf>) -> (Window, Arc<PreviewHold>) {
    let hold = PreviewHold::closed();
    let held = Arc::clone(&hold);
    let picker: ExportPicker = Arc::new(move |_| picture.clone());
    let w = edit_window_with([1400.0, 900.0], move |app| app.with_export_hold(held).with_export_picker(picker));
    (w, hold)
}

/// The step, open on the asset report with CSV file chosen and `out` typed, and OK pressed: the job has begun.
fn start_report(w: &mut Window, out: &Path) {
    open_step(w, "asset-report");
    choose_csv(w);
    type_in(w, "runreport.path", out.to_str().unwrap());
    press(w, "runreport.ok");
}

/// [`type_in`] without its waits, for a window whose export is held.
fn type_while_held(w: &mut Window, name: &str, text: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    key_without_waiting(w, Key::A, ctrl());
    w.input_mut().events.push(Event::Text(text.to_owned()));
    w.step();
    key_without_waiting(w, Key::Enter, Modifiers::NONE);
}

/// The step opened again on the asset report while an export is held, CSV file chosen and `out` typed, and OK pressed.
fn ok_while_held(w: &mut Window, out: &Path) {
    w.state_mut().execute("window.shapeReports", &json!({"report": "asset-report", "run": true})).unwrap();
    w.step();
    w.step();
    press(w, "runreport.format.csv");
    type_while_held(w, "runreport.path", out.to_str().unwrap());
    press(w, "runreport.ok");
}

fn said(w: &Window) -> String {
    run_state(w)["message"].as_str().unwrap_or_default().to_owned()
}

/// One export at a time: while a report is being written a second OK says so and starts nothing, and Export waits too.
#[test]
fn a_second_export_waits_while_a_report_is_written() {
    let (mut w, hold) = held_window(None);
    fixture_r(&mut w);
    let dir = TempDir::new("report-job-second");
    assert!(w.state().can_export());
    start_report(&mut w, &dir.file("a.csv"));
    assert!(!w.state().can_export(), "Export is dim while the report is written");
    ok_while_held(&mut w, &dir.file("b.csv"));
    assert!(said(&w).contains("still under way"), "{}", run_state(&w));
    assert!(!dir.file("b.csv").exists());
    hold.open();
    w.rest();
    assert!(dir.file("a.csv").exists() && !dir.file("b.csv").exists(), "the second was not started");
}

/// An export of a picture that is being written is the one job: the report's OK says so and starts nothing.
#[test]
fn a_report_waits_while_a_picture_is_exported() {
    let dir = TempDir::new("report-job-picture");
    let (mut w, hold) = held_window(Some(dir.file("page.svg")));
    fixture_r(&mut w);
    let ctx = w.ctx.clone();
    w.state_mut().export_dialog(&ctx);
    for _ in 0..400 {
        w.step();
        if w.state().exporting_now() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(w.state().exporting_now(), "the picture's export is held");
    ok_while_held(&mut w, &dir.file("a.csv"));
    assert!(said(&w).contains("still under way"), "{}", run_state(&w));
    hold.open();
    w.rest();
    assert!(dir.file("page.svg").exists() && !dir.file("a.csv").exists());
}

/// A drawing that is replaced while the report is written: the report is of the drawing it was asked for, and is written.
#[test]
fn a_drawing_replaced_meanwhile_is_still_the_one_reported() {
    let (mut w, hold) = held_window(None);
    fixture_r(&mut w);
    let dir = TempDir::new("report-job-replaced");
    let out = dir.file("a.csv");
    start_report(&mut w, &out);
    w.state_mut().execute("file.new", &json!({})).unwrap();
    w.step();
    hold.open();
    w.rest();
    assert_eq!(file_text(&out), asset_file());
    assert_eq!(w.state().notice(), Some("Exported a.csv: 3 rows."));
}

/// A report that cannot be written opens the step again with what was chosen and the words; in a drawing that has been replaced the words are told and no step opens over it.
#[test]
fn a_report_that_cannot_be_written_opens_the_step_again_with_its_words() {
    let (mut w, hold) = held_window(None);
    fixture_r(&mut w);
    let dir = TempDir::new("report-job-fails");
    let out = dir.file("nowhere").join("a.csv");
    start_report(&mut w, &out);
    assert!(chosen(&w).is_null(), "the step closes when the job starts");
    hold.open();
    w.rest();
    assert_eq!(chosen(&w), "asset-report", "the step opens again");
    assert!(said(&w).contains("a.csv was not exported"), "{}", run_state(&w));
    assert_eq!(run_state(&w)["path"], json!(out.to_str().unwrap()));
    assert!(!out.exists());
    hold.close();
    press(&mut w, "runreport.ok");
    w.state_mut().execute("file.new", &json!({})).unwrap();
    w.step();
    hold.open();
    w.rest();
    assert!(chosen(&w).is_null(), "no step over the new drawing");
    assert!(w.state().open_error().is_some_and(|words| words.contains("a.csv was not exported")), "{:?}", w.state().open_error());
}

/// The drawing's own file is never written, not even by a link named as a CSV file, which the job's copy of the drawing could not know.
#[cfg(unix)]
#[test]
fn a_link_to_the_drawings_own_file_is_refused_before_the_job() {
    let (mut w, _hold) = held_window(None);
    fixture_r(&mut w);
    let dir = TempDir::new("report-job-own");
    let own = dir.file("own.diacraft");
    w.state_mut().execute("file.save_as", &json!({"path": own.to_str().unwrap()})).unwrap();
    w.rest();
    let link = dir.file("own.csv");
    std::os::unix::fs::symlink(&own, &link).unwrap();
    let before = std::fs::read(&own).unwrap();
    open_step(&mut w, "asset-report");
    choose_csv(&mut w);
    type_in(&mut w, "runreport.path", link.to_str().unwrap());
    press(&mut w, "runreport.ok");
    assert!(!w.state().exporting_now(), "no job starts");
    assert!(said(&w).contains("own file"), "{}", run_state(&w));
    assert_eq!(std::fs::read(&own).unwrap(), before);
}

/// In the browser the report is written on the page's thread after the notice is drawn, and the file is handed over when the job has ended.
#[test]
fn in_the_browser_the_report_is_handed_over_when_the_job_has_ended() {
    let _memory = Memory::on();
    let page = Page::new();
    let host: Arc<dyn FileHost> = Arc::clone(&page) as Arc<dyn FileHost>;
    let mut w = edit_window_with([1400.0, 900.0], |app| app.with_file_host(host));
    fixture_r(&mut w);
    open_step(&mut w, "asset-report");
    choose_csv(&mut w);
    type_in(&mut w, "runreport.path", "a.csv");
    let ok = w.state().element("runreport.ok").expect("OK is drawn").rect.center();
    click(&mut w, ok);
    assert!(w.state().exporting_now(), "the job waits for the notice to be drawn");
    assert_eq!(w.state().notice(), Some("Exporting a.csv..."));
    assert!(page.delivered_names().is_empty(), "nothing is handed over before the job has ended");
    w.rest();
    assert_eq!(page.delivered_names(), ["a.csv"]);
    assert_eq!(w.state().notice(), Some("Exported a.csv: 3 rows. Your browser has downloaded the file."));
}

/// A window on a drawing whose one asset has a name of `chars` characters, which no command would write (`shapedata.set` refuses it).
fn window_with_a_long_name(chars: usize) -> Window {
    let prop = |shape: ShapeBuilder, row: &str, value: &str| {
        shape.row_cell("Property", None, diacraft_engine::doc::RowKey::Name(row.into()), "Value", value)
    };
    let shape = ShapeBuilder::new(1).cell("Width", "1").cell("Height", "1").cell("PinX", "2").cell("PinY", "2");
    let shape = prop(prop(shape, "ShapeClass", "Asset"), "Name", &"n".repeat(chars));
    let page = PageBuilder::new().cell_u("PageWidth", "11", "IN").cell_u("PageHeight", "8.5", "IN").shape(shape);
    let doc = DocBuilder::new().page(0, page).build();
    edit_window_on(Session::with_test_document(doc).unwrap(), [1400.0, 900.0])
}

/// The window's last words say what the reader of Shape Data cut, and nothing when it cut none.
#[test]
fn the_window_says_that_a_value_was_cut() {
    let dir = TempDir::new("report-job-long");
    for (chars, out, words) in [
        (40_000, "long.csv", "Exported long.csv: 1 row. 1 value was longer than 32,768 characters and was cut."),
        (32_768, "fits.csv", "Exported fits.csv: 1 row."),
    ] {
        let mut w = window_with_a_long_name(chars);
        start_report(&mut w, &dir.file(out));
        w.rest();
        assert_eq!(w.state().notice(), Some(words), "{chars}");
        assert!(file_text(&dir.file(out)).starts_with(&format!("{BOM}Text,Name")));
    }
}
