//! Export in the window: the File view's Export entry and the View tab's Export button ask for a file with the native Save dialog
//! (faked here), then the engine's `file.export` writes the page on view as a PNG, an SVG or a PDF, off the window's thread. The drawing is
//! never changed, and a refusal is told in words.

pub(crate) mod bpmn;
pub(crate) mod open_exported;
pub(crate) mod publish_pdf;
pub(crate) mod replace_model;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use diacraft_ui_egui::{ExportPicker, FileHost};
use egui::Key;
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::edit::text::editing::{drag_tile_to, edit_window_with, key, key_without_waiting};
use crate::files::drawio_save_ui::{Asked, extensions, last, note, save, window_with as save_window};
use crate::files::picture_export::accept_options;
use crate::files::saving::ctrl;
use crate::files::web_page_export::start_export;
use crate::host::file_host::{Memory, Page};
use crate::support::{Rest, TempDir, Window, click, press, run_command};

/// A Save dialog that answers `path` and remembers the names it was asked to start with.
fn picker(path: Option<PathBuf>, asked: &Arc<Mutex<Vec<String>>>) -> ExportPicker {
    let asked = Arc::clone(asked);
    Arc::new(move |suggestion| {
        asked.lock().unwrap().push(suggestion);
        path.clone()
    })
}

/// A window on a new drawing with a rectangle on it, whose Export dialog answers `path`.
pub(crate) fn exporting_window(path: Option<PathBuf>, asked: &Arc<Mutex<Vec<String>>>) -> Window {
    let picker = picker(path, asked);
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_export_picker(picker));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    w
}

/// A window on a new drawing with a rectangle on it, whose Export dialog is `picker`.
fn exporting_window_with(picker: ExportPicker) -> Window {
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_export_picker(picker));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    w
}

pub(crate) fn open_file_view(w: &mut Window) {
    run_command(w, "window.backstage", json!({"page": "Home"}));
}

/// Each kind is written from the File view's Export entry, the dialog starts with the drawing's name as a PNG, and nothing in the drawing
/// changes: no undo step, not unsaved, no file of its own.
#[test]
fn export_in_the_file_view_writes_each_kind_and_leaves_the_drawing_alone() {
    let dir = TempDir::new("export");
    for (name, magic) in [("page.png", &b"\x89PNG\r\n\x1a\n"[..]), ("page.svg", b"<?xml"), ("page.pdf", b"%PDF-"), ("Loud.PNG", b"\x89PNG")] {
        let target = dir.file(name);
        let asked = Arc::new(Mutex::new(Vec::new()));
        let mut w = exporting_window(Some(target.clone()), &asked);
        let (revision, dirty) = (w.state().session().revision(), w.state().is_dirty());
        let history = w.state().session().history().map(|h| (h.undo_len(), h.redo_len()));
        open_file_view(&mut w);
        let entry = w.state().element("backstage.Export").expect("the File view has an Export entry");
        assert!(entry.enabled, "Export works where the app has a dialog and a drawing is open");
        press(&mut w, "backstage.Export");
        w.rest();
        assert_eq!(asked.lock().unwrap().as_slice(), ["Drawing1.png"], "it started with the drawing's name as a PNG");
        if name.ends_with("png") || name.ends_with("PNG") {
            accept_options(&mut w);
        }
        // A PDF asks Publish as PDF first.
        if name.ends_with("pdf") {
            press(&mut w, "publish.ok");
            w.rest();
        }
        let file = std::fs::read(&target).unwrap_or_else(|e| panic!("{name} was not written: {e}"));
        assert!(file.starts_with(magic), "{name} is the kind its extension says");
        assert!(w.state().notice().is_some_and(|n| n == format!("Exported {name}.")), "{:?}", w.state().notice());
        assert_eq!(w.state().session().revision(), revision, "an export is not an edit");
        assert_eq!(w.state().is_dirty(), dirty, "and does not mark the drawing saved or unsaved");
        assert_eq!(w.state().session().history().map(|h| (h.undo_len(), h.redo_len())), history, "and is no undo step");
        assert!(w.state().session().path().is_none(), "and gives the drawing no file");
        assert!(w.state().open_error().is_none());
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// A presentation is written with no card before it and holds every page, and the notice names the page whose slide is hidden.
#[test]
fn a_presentation_holds_every_page_and_the_notice_names_the_hidden_one() {
    let dir = TempDir::new("export-pptx");
    let target = dir.file("deck.pptx");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let mut w = exporting_window(Some(target.clone()), &asked);
    run_command(&mut w, "page.add", json!({"name": "Draft"}));
    run_command(&mut w, "sheet.set_cell", json!({"page": 2, "cell": "UIVisibility", "formula": "1"}));
    run_command(&mut w, "page.add", json!({"name": "Last"}));
    open_file_view(&mut w);
    press(&mut w, "backstage.Export");
    w.rest();
    assert_eq!(w.state().notice(), Some("Exported deck.pptx. One page is marked hidden, so its slide is hidden: Draft."));
    let package = diacraft_opc::Package::read(&std::fs::read(&target).unwrap(), &diacraft_opc::Limits::default()).unwrap();
    for (number, hidden) in [(1, false), (2, true), (3, false)] {
        let slide = String::from_utf8(package.part(&format!("/ppt/slides/slide{number}.xml")).unwrap().to_vec()).unwrap();
        assert_eq!(slide.contains(" show=\"0\""), hidden, "slide {number}");
    }
    assert!(w.state().open_error().is_none());
}

#[test]
fn a_stencil_cannot_be_exported_as_an_excalidraw_scene_through_the_window() {
    let dir = TempDir::new("export-stencil");
    let output = dir.file("stencil.excalidraw");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let mut w = exporting_window(Some(output.clone()), &asked);
    run_command(&mut w, "file.save_as", json!({"path": dir.file("source.diacraft-stencil")}));
    assert!(w.state().session().source().is_some_and(diacraft_engine::file::OpenFile::is_stencil));
    open_file_view(&mut w);
    press(&mut w, "backstage.Export");
    w.rest();
    assert!(!output.exists());
    assert!(w.state().open_error().is_some_and(|error| error.contains("a stencil is not saved as an Excalidraw scene")));
}

/// The drawing's own file is the drawing's while a master window is in front too: an export from there onto it is refused, and the file stays as it was saved.
#[test]
fn an_export_from_a_master_window_onto_the_drawings_own_file_is_refused() {
    let dir = TempDir::new("export-own-master");
    let own = dir.file("mine.drawio");
    let (saved, exported) = (own.clone(), own.clone());
    let mut w = edit_window_with([1280.0, 900.0], |app| {
        app.with_save_picker(Arc::new(move |_| Some(saved.clone()))).with_export_picker(Arc::new(move |_| Some(exported.clone())))
    });
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    crate::files::drawio_save_ui::save_as(&mut w);
    let before = std::fs::read(&own).expect("the drawing is saved as a diagram");
    let master = w.state().session().document().and_then(|doc| doc.masters.iter().next().map(|m| m.id)).expect("a master");
    run_command(&mut w, "master.edit", json!({"master": master}));
    crate::files::drawio_save_ui::export(&mut w);
    assert!(std::fs::read(&own).unwrap() == before, "the master was written over the drawing's own file");
    assert!(w.state().open_error().is_some_and(|e| e.contains("own file")), "{:?}", w.state().open_error());
}

/// The View tab's Export group has the same button.
#[test]
fn the_view_tabs_export_group_has_the_same_button() {
    let dir = TempDir::new("export-view");
    let target = dir.file("viewed.svg");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let mut w = exporting_window(Some(target.clone()), &asked);
    run_command(&mut w, "window.tab", json!({"tab": "View"}));
    let button = w.state().element("ribbon.View.ExportPicture").expect("the View tab has a Picture button in its Export group").clone();
    assert!(button.enabled);
    click(&mut w, button.rect.center());
    w.rest();
    assert!(std::fs::read(&target).unwrap().starts_with(b"<?xml"));
}

/// A name chosen without an extension gets .png; another extension is refused in words and nothing is written; a cancelled dialog does
/// nothing; a folder that is not there is a refusal in words too.
#[test]
fn a_name_with_no_extension_gets_png_and_a_name_the_engine_would_refuse_is_told_so_in_words() {
    let dir = TempDir::new("export-names");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let mut w = exporting_window(Some(dir.file("plain")), &asked);
    open_file_view(&mut w);
    press(&mut w, "backstage.Export");
    accept_options(&mut w);
    assert!(std::fs::read(dir.file("plain.png")).unwrap().starts_with(b"\x89PNG"), "plain became plain.png");
    assert!(!dir.file("plain").exists());
    assert_eq!(w.state().notice(), Some("Exported plain.png."));

    let mut w = exporting_window(Some(dir.file("photo.webp")), &asked);
    open_file_view(&mut w);
    press(&mut w, "backstage.Export");
    w.rest();
    let words = w.state().open_error().expect("a refusal is shown over the drawing").to_owned();
    assert!(
        words.starts_with(
            "photo.webp was not exported: Export writes a PNG, JPG, GIF, TIFF, BMP, SVG, EMF, WMF or PDF picture of a page, a .html web page or a .pptx presentation of the drawing"
        ),
        "{words}"
    );
    assert!(
        words.contains(".png, .jpg, .gif, .tif, .bmp, .svg, .svgz, .emf, .emz, .wmf, .wmz, .pdf, .html, .pptx, .drawio, .bpmn, .excalidraw or .mmd"),
        "{words}"
    );
    assert!(!dir.file("photo.webp").exists());
    assert!(!words.contains("file.export") && !words.contains("::") && !words.contains(dir.path().to_str().unwrap()), "{words}");

    let mut w = exporting_window(Some(dir.file("no such folder").join("x.png")), &asked);
    open_file_view(&mut w);
    press(&mut w, "backstage.Export");
    accept_options(&mut w);
    let words = w.state().open_error().expect("a failure is shown over the drawing").to_owned();
    assert!(words.starts_with("x.png was not exported. ") && words.ends_with("The drawing is as it was."), "{words}");
    assert!(!words.contains("file.export") && !words.contains(dir.path().to_str().unwrap()), "no command id and no folder: {words}");

    let mut w = exporting_window(None, &asked);
    open_file_view(&mut w);
    press(&mut w, "backstage.Export");
    w.rest();
    assert!(w.state().open_error().is_none() && w.state().notice().is_none(), "a cancelled dialog does nothing");
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1, "only plain.png was written");
}

/// An Export chooser that fails (panics) is said, not taken for Cancel.
#[test]
fn an_export_chooser_that_fails_is_said_and_does_not_look_like_cancel() {
    let failing: ExportPicker = Arc::new(|_| panic!("the dialog could not be started"));
    let mut w = exporting_window_with(failing);
    open_file_view(&mut w);
    press(&mut w, "backstage.Export");
    w.rest();
    assert_eq!(w.state().notice(), Some("The file chooser closed."));
    assert!(w.state().open_error().is_none(), "no file was named or written");
    assert_eq!(w.state().ui_panics(), 0);
}

/// An Export dialog is about the drawing in front, so no other comes to the front while it is up: New says so, and what is exported then is the drawing the name was chosen for.
#[test]
fn a_new_waits_for_the_export_dialog_and_its_name_is_for_the_drawing_it_was_chosen_for() {
    let dir = TempDir::new("export-after-new");
    let target = dir.file("old.svg");
    let (answer, waiting) = std::sync::mpsc::channel::<PathBuf>();
    let waiting = Mutex::new(waiting);
    let held: ExportPicker = Arc::new(move |_| waiting.lock().unwrap().recv().ok());
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_export_picker(held));
    let ctx = w.ctx.clone();
    w.state_mut().export_dialog(&ctx);
    w.rest_holding();
    assert!(w.state().export_dialog_open());
    key_without_waiting(&mut w, Key::N, ctrl());
    w.rest_holding();
    assert_eq!(w.state().window_title(), "Drawing1 - DiaCraft", "no drawing is made while the dialog is up");
    assert_eq!(w.state().notice(), Some("Finish or close what is open first."));
    answer.send(target.clone()).unwrap();
    w.rest();
    assert!(target.exists(), "the drawing on view is exported");
}

/// The page on view is the page written, and Export is dim where there is no dialog or no drawing.
#[test]
fn the_page_on_view_is_the_page_written_and_the_entry_is_dim_without_a_dialog() {
    let dir = TempDir::new("export-page");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let mut w = exporting_window(Some(dir.file("second.svg")), &asked);
    run_command(&mut w, "page.add", json!({"name": "Second"}));
    let second = w.state().session().document().unwrap().pages.iter().find(|p| &*p.name == "Second").unwrap().id;
    run_command(&mut w, "page.select", json!({"id": second}));
    open_file_view(&mut w);
    press(&mut w, "backstage.Export");
    w.rest();
    let svg = std::fs::read_to_string(dir.file("second.svg")).unwrap();
    assert!(svg.contains("Second"), "the page on view is the one written");
    // No dialog: the entry is quiet, and so is the button.
    let mut bare = edit_window_with([1280.0, 900.0], |app| app);
    open_file_view(&mut bare);
    assert!(!bare.state().element("backstage.Export").unwrap().enabled);
    assert!(!bare.state().can_export());
    bare.state_mut().export_dialog(&egui::Context::default());
    assert!(!bare.state().export_dialog_open(), "nothing opens");
    // Nothing in the engine's command changed: it is the registered one.
    assert!(diacraft_engine::find_command("file.export").is_some());
    key(&mut bare, Key::Escape, egui::Modifiers::NONE);
}

/// A window on a new drawing with a rectangle on it, whose files go through `page`, as a browser's do.
fn hosted_window(page: &Arc<Page>) -> Window {
    let host: Arc<dyn FileHost> = Arc::clone(page) as Arc<dyn FileHost>;
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_file_host(host));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    w
}

/// Drops a shape of `master` on the page `page` at (`x`, 3) that says `text`.
fn shape_on(w: &mut Window, page: u32, master: &str, x: f64, text: &str) {
    let dropped = w.state_mut().execute("shape.drop", &json!({"master": master, "page": page, "x": x, "y": 3.0})).unwrap();
    if !text.is_empty() {
        run_command(w, "shape.set_text", json!({"page": page, "id": dropped["id"], "text": text}));
    }
}

/// The Export dialog lists the flowchart under its label after the scenes, and Save As does not list it.
#[test]
fn the_export_dialog_lists_the_mermaid_flowchart_after_the_scenes_and_save_as_does_not() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = hosted_window(&page);
    start_export(&mut w);
    let top = |w: &Window, kind: &str| w.state().element(&format!("name_card.kind.{kind}")).unwrap_or_else(|| panic!("{kind}")).rect.top();
    for scene in ["excalidraw", "excalidraw.png", "excalidraw.svg"] {
        assert!(top(&w, "mmd") > top(&w, scene), "after {scene}");
    }
    assert!(w.query_by_label("Mermaid flowchart (.mmd)").is_some());
    press(&mut w, "name_card.cancel");

    let asked = Asked::default();
    let mut w = save_window(Vec::new(), vec![None], &asked);
    save(&mut w);
    let kinds = extensions(&last(&asked));
    assert!(!kinds.contains(&"mmd") && !kinds.contains(&"mermaid"), "a flowchart is no file of a drawing: {kinds:?}");
}

/// Export on the second page writes that page as a flowchart, the card says what was left out, and the drawing is as it was. A name that ends in `.mermaid` is taken too.
#[test]
fn export_writes_the_page_on_view_as_a_mermaid_flowchart_and_the_card_says_what_was_left_out() {
    for name in ["flow.mmd", "flow.mermaid"] {
        let dir = TempDir::new("export-mermaid");
        let target = dir.file(name);
        let asked = Arc::new(Mutex::new(Vec::new()));
        let mut w = exporting_window(Some(target.clone()), &asked);
        let first = w.state().session().document().unwrap().pages.get(0).unwrap().id;
        shape_on(&mut w, first, "process", 6.0, "First");
        run_command(&mut w, "page.add", json!({"name": "Detail"}));
        let second = w.state().session().document().unwrap().pages.iter().find(|p| &*p.name == "Detail").unwrap().id;
        shape_on(&mut w, second, "process", 3.0, "Second");
        shape_on(&mut w, second, "star_7", 6.0, "");
        run_command(&mut w, "page.select", json!({"id": second}));
        let before = (w.state().session().revision(), w.state().session().history().map(|h| (h.undo_len(), h.redo_len())));
        start_export(&mut w);
        let text = std::fs::read_to_string(&target).unwrap_or_else(|e| panic!("{name} was not written: {e}"));
        assert!(text.starts_with("flowchart ") && text.contains("[\"Second\"]") && !text.contains("First"), "{text}");
        assert_eq!(w.state().notice(), Some(format!("Exported {name}.").as_str()));
        assert_eq!(note(&w), ["1 shape with no text and no connector was left out."]);
        let after = (w.state().session().revision(), w.state().session().history().map(|h| (h.undo_len(), h.redo_len())));
        assert_eq!(after, before, "an export is no edit");
        assert!(w.state().session().path().is_none() && w.state().open_error().is_none(), "a copy");
    }
}

/// A stencil is not exported as a flowchart: the dialog does not offer it, and a name that asks for it is told so in words.
#[test]
fn a_stencil_is_not_exported_as_a_mermaid_flowchart_through_the_window() {
    let dir = TempDir::new("export-mermaid-stencil");
    let output = dir.file("stencil.mmd");
    let asked = Arc::new(Mutex::new(Vec::new()));
    let mut w = exporting_window(Some(output.clone()), &asked);
    run_command(&mut w, "file.save_as", json!({"path": dir.file("source.diacraft-stencil")}));
    assert!(w.state().session().is_stencil());
    start_export(&mut w);
    assert!(!output.exists());
    let said = w.state().open_error().unwrap_or_default().to_owned();
    assert!(said.contains("a stencil is not exported as a Mermaid flowchart"), "{said}");

    let page = Page::new();
    let mut w = hosted_window(&page);
    run_command(&mut w, "file.save_as", json!({"path": dir.file("card.diacraft-stencil")}));
    start_export(&mut w);
    assert!(w.state().element("name_card.kind.png").is_some(), "the card is up");
    assert!(w.state().element("name_card.kind.mmd").is_none(), "a stencil has no flowchart to offer");
}

/// In the browser the flowchart is a download.
#[test]
fn the_browser_downloads_the_mermaid_flowchart() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = hosted_window(&page);
    let shape = w.state().session().document().unwrap().pages.get(0).unwrap().shapes.iter().next().map(|s| s.id).unwrap();
    run_command(&mut w, "shape.set_text", json!({"id": shape, "text": "Pay"}));
    start_export(&mut w);
    press(&mut w, "name_card.kind.mmd");
    press(&mut w, "name_card.save");
    w.rest();
    assert_eq!(page.delivered_names(), ["Drawing1.mmd"]);
    let bytes: Value = json!(String::from_utf8(page.delivered()[0].1.clone()).unwrap());
    assert!(bytes.as_str().is_some_and(|t| t.starts_with("flowchart ") && t.contains("[\"Pay\"]")), "{bytes}");
    assert_eq!(w.state().notice(), Some("Exported Drawing1.mmd. Your browser has downloaded the file."));
}
