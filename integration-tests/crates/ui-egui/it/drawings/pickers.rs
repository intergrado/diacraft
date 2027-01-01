//! What the program gives the window, its file dialogs and its openers, is the window's: every drawing has each of them, not only the first one.
//!
//! The test gives a window all of them, each as a value that only the window and the test hold, opens more drawings and closes the first ones. A value that stayed in the state of
//! a drawing goes with it, and the test alone holds it then. A second test reads the sources, so that a new setter is in the list.

use std::path::Path;
use std::sync::Arc;

use diacraft_testkit::fixtures::landscape_session;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{DataPickers, DiacraftApp, ExportPicker, FileOpener, FilePicker, FolderPicker, SavePicker, SaveRequest, UrlOpener};
use serde_json::json;

use crate::support::{Rest, Window, run_command};

/// What was given, by the name of the setter, and how many hold it: the test and whatever else.
#[derive(Default)]
struct Given(Vec<(&'static str, Holders)>);

/// Tells how many hold a value.
type Holders = Box<dyn Fn() -> usize>;

impl Given {
    /// Keeps a hold on `value`, which goes to the window by `setter`.
    fn keep<T: ?Sized + 'static>(&mut self, setter: &'static str, value: Arc<T>) -> Arc<T> {
        let held = Arc::clone(&value);
        self.0.push((setter, Box::new(move || Arc::strong_count(&held))));
        value
    }

    fn file(&mut self, setter: &'static str) -> FilePicker {
        self.keep(setter, Arc::new(|| None))
    }

    fn export(&mut self, setter: &'static str) -> ExportPicker {
        self.keep(setter, Arc::new(|_: String| None))
    }

    fn save(&mut self, setter: &'static str) -> SavePicker {
        self.keep(setter, Arc::new(|_: SaveRequest| None))
    }

    fn folder(&mut self, setter: &'static str) -> FolderPicker {
        self.keep(setter, Arc::new(|| None))
    }

    fn opener(&mut self, setter: &'static str) -> FileOpener {
        self.keep(setter, Arc::new(|_: &Path| Ok(())))
    }

    /// The window of `app` with everything given to it.
    fn everything(&mut self, app: DiacraftApp) -> DiacraftApp {
        let url: UrlOpener = self.keep("with_url_opener", Arc::new(|_: &str, _: Option<&str>| Ok(())));
        app.with_file_picker(self.file("with_file_picker"))
            .with_stencil_picker(self.file("with_stencil_picker"))
            .with_compare_pickers(self.file("with_compare_pickers"), self.export("with_compare_pickers"))
            .with_rules_picker(self.file("with_rules_picker"))
            .with_picture_picker(self.file("with_picture_picker"))
            .with_dictionary_picker(self.file("with_dictionary_picker"))
            .with_link_file_picker(self.file("with_link_file_picker"))
            .with_employee_picker(self.file("with_employee_picker"))
            .with_data_pickers(DataPickers {
                workbook: self.file("with_data_pickers"),
                text: self.file("with_data_pickers"),
                any: self.file("with_data_pickers"),
            })
            .with_save_picker(self.save("with_save_picker"))
            .with_export_picker(self.export("with_export_picker"))
            .with_results_picker(self.save("with_results_picker"))
            .with_csv_picker(self.export("with_csv_picker"))
            .with_org_people_picker(self.export("with_org_people_picker"))
            .with_folder_picker(self.folder("with_folder_picker"))
            .with_print_pdf_picker(self.export("with_print_pdf_picker"))
            .with_url_opener(url)
            .with_file_opener(self.opener("with_file_opener"))
            .with_picture_opener(self.opener("with_picture_opener"))
            .with_published_opener(self.opener("with_published_opener"))
            .with_process_document_picker(self.save("with_process_document_picker"))
    }

    /// The setters whose value the window no longer holds.
    fn lost(&self) -> Vec<&'static str> {
        self.0.iter().filter(|(_, holders)| holders() < 2).map(|(setter, _)| *setter).collect()
    }
}

/// A window of everything on the drawing 1, with the drawings 2 and 3 behind it.
fn three_drawings(given: &mut Given) -> (Window, u32, u32) {
    let app = given.everything(DiacraftApp::new(landscape_session(), None).with_inline_pictures(bundled_drawer()));
    let mut w = crate::support::fast_window(app, [1100.0, 700.0]);
    w.rest();
    let second = w.state_mut().open_behind(landscape_session()).expect("a second drawing fits");
    let third = w.state_mut().open_behind(landscape_session()).expect("a third drawing fits");
    w.rest();
    (w, second, third)
}

#[test]
fn the_second_and_the_third_drawing_have_every_dialog_and_opener() {
    let mut given = Given::default();
    let (mut w, second, third) = three_drawings(&mut given);
    assert_eq!(given.lost(), Vec::<&str>::new(), "the control: the first drawing has them all");
    // The second drawing comes to the front and the first is closed: what only the first held is gone.
    run_command(&mut w, "window.showView", json!({"view": second}));
    run_command(&mut w, "window.closeDrawing", json!({"drawing": 1, "discard": true}));
    assert_eq!(given.lost(), Vec::<&str>::new(), "the second drawing");
    run_command(&mut w, "window.showView", json!({"view": third}));
    run_command(&mut w, "window.closeDrawing", json!({"drawing": 2, "discard": true}));
    assert_eq!(given.lost(), Vec::<&str>::new(), "the third drawing");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Every `.rs` file under `dir`, as text.
fn sources(dir: &Path, found: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(std::fs::read_to_string(&path).unwrap());
        }
    }
}

/// The names of the functions of the crate that give the window a dialog or an opener, sorted.
fn setters_of_the_sources() -> Vec<String> {
    let mut texts = Vec::new();
    sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut texts);
    let mut names: Vec<String> = texts
        .iter()
        .flat_map(|text| text.lines())
        .filter_map(|line| line.trim_start().strip_prefix("pub fn with_"))
        .filter_map(|rest| rest.split('(').next())
        .filter(|name| name.contains("picker") || name.contains("opener"))
        .map(|name| format!("with_{name}"))
        .collect();
    names.sort();
    names
}

#[test]
fn the_list_of_this_test_holds_every_setter_of_a_dialog_or_an_opener() {
    let mut given = Given::default();
    let _app = given.everything(DiacraftApp::new(landscape_session(), None));
    let mut listed: Vec<String> = given.0.iter().map(|(setter, _)| (*setter).to_owned()).collect();
    listed.sort();
    listed.dedup();
    let found = setters_of_the_sources();
    assert!(found.len() >= 20, "the control: the sources were read: {found:?}");
    assert_eq!(listed, found, "give the window of this test every one of them");
}
