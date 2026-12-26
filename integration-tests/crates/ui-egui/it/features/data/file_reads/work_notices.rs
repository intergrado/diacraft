//! The status bar's notice of work under way goes when its own work ends, though other work still runs. A refresh the person asks for reads a file that
//! the test holds, and an export ends meanwhile with no notice of its own.

use std::path::PathBuf;
use std::sync::Arc;

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::ExportPicker;
use diacraft_ui_egui::render_worker::bundled_drawer;
use serde_json::json;

use super::{Held, MORE, file, import, until};
use crate::support::{Rest, TempDir, fast_window, press, run_command};

#[test]
fn the_words_of_an_export_that_has_ended_go_while_a_refresh_still_reads() {
    let held = Held::default();
    let dir = TempDir::new("reads-notice");
    let mut s = diacraft_testkit::fixtures::landscape_session();
    import(&mut s, &dir, "costs.csv");
    file(&dir, "costs.csv", MORE);
    // The folder is not there, so the export fails: its words are on the banner, and it says nothing in the status bar.
    let target: PathBuf = dir.file("no such folder").join("x.svg");
    let picker: ExportPicker = Arc::new(move |_| Some(target.clone()));
    let reader = held.clone();
    let app =
        DiacraftApp::new(s, None).with_inline_pictures(bundled_drawer()).with_data_reader(move |work| reader.read(work)).with_export_picker(picker);
    let mut w = fast_window(app, [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "window.refreshData", json!({}));
    press(&mut w, "refreshdata.refresh_all");
    held.until_begun(&mut w, 1);
    assert_eq!(w.state().notice(), Some("Reading the data files..."), "the refresh says that it reads");
    press(&mut w, "refreshdata.close");

    w.state_mut().execute("window.backstage", &json!({"page": "Home"})).unwrap();
    w.step();
    press(&mut w, "backstage.Export");
    until(&mut w, "the export fails", |w| w.state().open_error().is_some() && !w.state().exporting_now());
    w.step();

    assert!(w.state().importing_data_now(), "the refresh still reads");
    assert_eq!(w.state().notice(), None, "the words of the export are gone with it");
    held.allow_all();
    until(&mut w, "the rows come", |w| !w.state().importing_data_now());
}
