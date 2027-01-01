//! Process Document by type of file: the kind that the card chose is told to the Save dialog, and the file it wrote is shown with the opener of its type.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use diacraft_engine::process_doc::file_endings;
use diacraft_ui_egui::{DiacraftApp, FileOpener, SavePicker, SaveRequest};
use serde_json::json;

use super::{card, draw, picker, save};
use crate::edit::text::editing::edit_window_with;
use crate::support::{Rest, TempDir, Window, run_command};

/// What a picker or an opener was given, shared with the test.
type Kept<T> = Arc<Mutex<Vec<T>>>;

/// The dialog of a process document: it answers `path`, and keeps what it was asked.
fn report_dialog(path: Option<PathBuf>, asked: &Kept<SaveRequest>) -> SavePicker {
    let asked = Arc::clone(asked);
    Arc::new(move |request: SaveRequest| {
        asked.lock().unwrap().push(request);
        path.clone()
    })
}

/// An opener that keeps the paths it was given in `opened`.
fn keeping(opened: &Kept<PathBuf>) -> FileOpener {
    let opened = Arc::clone(opened);
    Arc::new(move |path: &std::path::Path| {
        opened.lock().unwrap().push(path.to_path_buf());
        Ok(())
    })
}

/// A window on the three pages with the dialogs and the openers that `given` puts in, and the card open with the type `word`.
fn report_window(word: &str, given: impl FnOnce(DiacraftApp) -> DiacraftApp) -> Window {
    let mut w = edit_window_with([1280.0, 900.0], given);
    draw(&mut w);
    run_command(&mut w, "window.processDocument", json!({"type": word}));
    w
}

/// Runs frames until `opened` holds a path, then gives the window a moment more.
fn until_opened(w: &mut Window, opened: &Kept<PathBuf>) {
    for _ in 0..200 {
        if !opened.lock().unwrap().is_empty() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
        w.step();
    }
    w.rest();
}

#[test]
fn the_dialog_of_a_report_is_told_the_type_of_the_card_and_no_other() {
    for word in ["html", "pdf", "docx"] {
        let (exports, reports): (Kept<String>, Kept<SaveRequest>) = <_>::default();
        let (export, report) = (picker(None, &exports), report_dialog(None, &reports));
        let mut w = report_window(word, |app| app.with_export_picker(export).with_process_document_picker(report));
        save(&mut w);
        let reports = reports.lock().unwrap();
        assert_eq!(reports.len(), 1, "{word}: the dialog of a report is asked");
        let endings: Vec<&str> = reports[0].kinds.iter().map(|kind| kind.extension).collect();
        assert_eq!(endings, [word], "{word}: the chosen kind and no other");
        assert!(endings.iter().all(|ending| file_endings().any(|(known, _)| known == *ending)), "{word}: process.document takes it");
        assert!(reports[0].name.ends_with(&format!(".{word}")), "{word}: {}", reports[0].name);
        assert!(exports.lock().unwrap().is_empty(), "{word}: the Export dialog is not asked");
    }
}

#[test]
fn open_when_done_opens_each_type_with_the_opener_of_that_type() {
    for word in ["html", "pdf"] {
        let dir = TempDir::new("pd-opener");
        let target = dir.file(&format!("report.{word}"));
        let (browsed, published): (Kept<PathBuf>, Kept<PathBuf>) = <_>::default();
        let (asked, reports): (Kept<String>, Kept<SaveRequest>) = <_>::default();
        let (export, report) = (picker(None, &asked), report_dialog(Some(target.clone()), &reports));
        let (browser, system) = (keeping(&browsed), keeping(&published));
        let mut w = report_window(word, |app| {
            app.with_export_picker(export).with_process_document_picker(report).with_file_opener(browser).with_published_opener(system)
        });
        assert_eq!(card(&w)["openWhenDone"], true, "{word}");
        save(&mut w);
        let (right, other) = if word == "pdf" { (&published, &browsed) } else { (&browsed, &published) };
        until_opened(&mut w, right);
        assert_eq!(right.lock().unwrap().as_slice(), std::slice::from_ref(&target), "{word}");
        assert!(other.lock().unwrap().is_empty(), "{word}: the other opener is not called");
        assert!(w.state().open_error().is_none(), "{word}: {:?}", w.state().open_error());
        assert!(w.state().notice().is_some_and(|notice| notice.starts_with("Wrote report.")), "{word}: {:?}", w.state().notice());
    }
}

/// A name typed with another ending than the card's: the browser's opener gets a web page and no file of another type.
#[test]
fn the_browser_gets_a_web_page_and_no_file_of_another_type() {
    for (word, name, shown) in [("html", "report.docx", false), ("pdf", "report.docx", false), ("html", "report.HTM", true)] {
        let dir = TempDir::new("pd-typed");
        let target = dir.file(name);
        let (browsed, published): (Kept<PathBuf>, Kept<PathBuf>) = <_>::default();
        let (asked, reports): (Kept<String>, Kept<SaveRequest>) = <_>::default();
        let (export, report) = (picker(None, &asked), report_dialog(Some(target.clone()), &reports));
        let (browser, system) = (keeping(&browsed), keeping(&published));
        let mut w = report_window(word, |app| {
            app.with_export_picker(export).with_process_document_picker(report).with_file_opener(browser).with_published_opener(system)
        });
        save(&mut w);
        for _ in 0..200 {
            if target.exists() && !w.state().exporting_now() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
            w.step();
        }
        // An opener runs on a thread of its own: it has the frames and the time to be called.
        for _ in 0..30 {
            std::thread::sleep(Duration::from_millis(10));
            w.step();
        }
        w.rest();
        assert!(target.exists(), "{word} {name}: the report is written");
        let expected: Vec<PathBuf> = shown.then(|| target.clone()).into_iter().collect();
        assert_eq!(*browsed.lock().unwrap(), expected, "{word} {name}: what the browser's opener got");
        assert!(published.lock().unwrap().is_empty(), "{word} {name}: the other opener is not called");
        assert!(w.state().open_error().is_none(), "{word} {name}: {:?}", w.state().open_error());
        assert!(w.state().notice().is_some_and(|notice| notice.starts_with("Wrote report.")), "{word} {name}: {:?}", w.state().notice());
    }
}

#[test]
fn the_box_to_open_is_offered_only_where_the_opener_of_the_type_is_there() {
    type Openers = (bool, bool);
    // Which openers the window has, the browser's and that of published files, and whether the box stands for each type.
    let cases: [(Openers, [bool; 3]); 3] =
        [((true, false), [true, false, false]), ((false, true), [false, true, false]), ((false, false), [false, false, false])];
    for ((browser, system), offered) in cases {
        for (word, offered) in ["html", "pdf", "docx"].into_iter().zip(offered) {
            let opened: Kept<PathBuf> = Arc::default();
            let export = picker(None, &Arc::default());
            let mut w = report_window(word, |app| {
                let app = app.with_export_picker(export);
                let app = if browser { app.with_file_opener(keeping(&opened)) } else { app };
                if system { app.with_published_opener(keeping(&opened)) } else { app }
            });
            w.rest();
            let has_box = w.state().element("processDocument.openWhenDone").is_some();
            assert_eq!(has_box, offered, "{word} with the openers {browser} and {system}");
            assert_eq!(!card(&w)["openWhenDone"].is_null(), offered, "{word}: the state tells the same");
        }
    }
}

/// A program's OK writes the PDF and starts no program to show it.
#[test]
fn save_pressed_by_a_program_writes_the_pdf_and_opens_nothing() {
    let dir = TempDir::new("pd-program");
    let target = dir.file("report.pdf");
    let opened: Kept<PathBuf> = Arc::default();
    let (asked, reports): (Kept<String>, Kept<SaveRequest>) = <_>::default();
    let (export, report, system) = (picker(None, &asked), report_dialog(Some(target.clone()), &reports), keeping(&opened));
    let (mut w, tx) =
        crate::support::controlled_with(move |app| app.with_export_picker(export).with_process_document_picker(report).with_published_opener(system));
    run_command(&mut w, "file.new", json!({}));
    run_command(&mut w, "shape.drop", json!({"master": "bpmn.task", "page": 1, "x": 3.0, "y": 6.0}));
    run_command(&mut w, "window.processDocument", json!({"type": "pdf"}));
    crate::support::call(&mut w, &tx, "ui.click", json!({"element": "processDocument.save"})).unwrap();
    for _ in 0..200 {
        if target.exists() && !w.state().exporting_now() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        w.step();
    }
    w.rest();
    assert!(target.exists(), "the report is written");
    assert!(opened.lock().unwrap().is_empty(), "a program's press started a program");
    assert!(w.state().notice().is_some_and(|notice| notice.ends_with("Only a person's click opens the file.")), "{:?}", w.state().notice());
}
