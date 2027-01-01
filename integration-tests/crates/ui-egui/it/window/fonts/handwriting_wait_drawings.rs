//! What happens to a print, an export or a copy that waits for the handwriting face (`handwriting_waits.rs`) when its drawing goes behind another tab, is closed
//! or is being saved. What waits holds all it writes, and a file picked for it in a browser is let go on each way out.

use std::sync::Arc;
use std::time::{Duration, Instant};

use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{Asset, DiacraftApp, Fetch, FileHost, PreviewHold};
use egui::Key;
use serde_json::json;

use super::handwriting::{SIZE, answer, asked, hit, the_face};
use super::handwriting_waits::{FAILURE, clipboard_svg, drawing, export, holds, look_at_page_2, picker, save_as_pdf, shapes, shown, trial, written};
use crate::drawings::opening::titles;
use crate::drawings::strip::{beside, show, windows_of};
use crate::edit::clipboard::clipboard_shapes::{Host, Shared};
use crate::edit::text::editing::key_without_waiting;
use crate::files::saving::ctrl;
use crate::host::assets::Fake;
use crate::host::file_host::{Memory, Page};
use crate::support::{Rest, TempDir, Window, fast_window, run_command};

/// How long a save that was let go may take to end.
const SAVE_BOUND: Duration = Duration::from_secs(30);

const KEPT: &str = "The shapes were not cut and stay on the page: ";

/// Selects the handwritten label of page 2, on view, and copies or cuts it.
fn take_the_label(w: &mut Window, command: &str) {
    look_at_page_2(w);
    w.state_mut().select(&[1]);
    w.rest();
    run_command(w, command, json!({}));
}

/// A window on [`drawing`] in a page of a browser, whose files go through `files`.
fn page_window(host: &Arc<Fake>, files: &Arc<Page>) -> Window {
    let assets = Arc::clone(host);
    let files: Arc<dyn FileHost> = Arc::clone(files) as Arc<dyn FileHost>;
    let app = DiacraftApp::new(drawing(), None).with_inline_pictures(bundled_drawer()).with_asset_host(assets).with_file_host(files);
    let mut w = fast_window(app, SIZE);
    w.rest();
    w
}

/// Opens another drawing in front and closes the first.
fn close_the_first_drawing(w: &mut Window) {
    beside(w);
    run_command(w, "window.closeDrawing", json!({"drawing": 1, "discard": true}));
    w.rest();
    assert_eq!(titles(w).len(), 1);
}

fn name_next(files: &Page, name: &str) {
    files.save_names.lock().unwrap().push_back(Some(name.to_owned()));
}

/// The names of the files the window told the page to let go of, in order.
fn released_names(files: &Page) -> Vec<String> {
    let released = files.released.lock().unwrap();
    released.iter().filter_map(|path| path.file_name()).map(|name| name.to_string_lossy().into_owned()).collect()
}

#[test]
fn a_copy_made_before_another_tab_came_to_the_front_still_reaches_the_clipboard() {
    let mut t = trial("unused");
    take_the_label(&mut t.w, "clipboard.copy");
    // A second copy: the drawing's count of copies is now another than that of the tab that takes the copy over.
    run_command(&mut t.w, "clipboard.copy", json!({}));
    beside(&mut t.w);
    answer(&mut t.w, &t.host, the_face());
    assert!(holds(&clipboard_svg(&t.desk).expect("the picture of the copy"), "Caveat"));
}

#[test]
fn a_cut_whose_drawing_went_behind_keeps_its_shapes_and_copies_them() {
    let mut t = trial("unused");
    take_the_label(&mut t.w, "clipboard.copy");
    run_command(&mut t.w, "clipboard.cut", json!({}));
    let first = windows_of(&t.w)[0][0];
    beside(&mut t.w);
    answer(&mut t.w, &t.host, the_face());
    assert!(holds(&clipboard_svg(&t.desk).expect("the picture of the cut"), "Caveat"));
    assert_eq!(t.w.state().notice(), Some(format!("{KEPT}another drawing is open").as_str()));
    show(&mut t.w, first);
    assert_eq!(shapes(&t.w), 1);
}

#[test]
fn a_copy_still_reaches_the_clipboard_when_its_drawing_is_closed_while_it_waits() {
    let mut t = trial("unused");
    take_the_label(&mut t.w, "clipboard.copy");
    run_command(&mut t.w, "clipboard.copy", json!({}));
    close_the_first_drawing(&mut t.w);
    answer(&mut t.w, &t.host, the_face());
    assert!(holds(&clipboard_svg(&t.desk).expect("the picture of the copy"), "Caveat"));
}

#[test]
fn an_export_is_made_though_its_drawing_is_closed_while_it_waits() {
    let _memory = Memory::on();
    let (host, files) = (Arc::new(Fake::default()), Page::naming());
    let mut w = page_window(&host, &files);
    name_next(&files, "deck.pptx");
    export(&mut w);
    assert!(asked(&host) && files.delivered_names().is_empty());
    close_the_first_drawing(&mut w);
    assert!(shown(&w, "facewait.export.cancel"), "the export was asked for and still waits");
    answer(&mut w, &host, the_face());
    assert_eq!(files.delivered_names(), ["deck.pptx"], "it is handed over, and the page keeps nothing of it");
}

#[test]
fn a_cancelled_export_or_pdf_lets_go_of_the_file_picked_for_it_after_its_drawing_is_closed() {
    let _memory = Memory::on();
    let (host, files) = (Arc::new(Fake::default()), Page::naming());
    let mut w = page_window(&host, &files);
    name_next(&files, "deck.pptx");
    export(&mut w);
    name_next(&files, "print.pdf");
    save_as_pdf(&mut w);
    close_the_first_drawing(&mut w);
    hit(&mut w, "facewait.export.cancel");
    assert_eq!(released_names(&files), ["deck.pptx"]);
    hit(&mut w, "facewait.pdf.cancel");
    assert_eq!(released_names(&files), ["deck.pptx", "print.pdf"]);
}

#[test]
fn what_takes_the_place_of_one_that_failed_lets_go_of_its_file() {
    let _memory = Memory::on();
    let (host, files) = (Arc::new(Fake::default()), Page::naming());
    let mut w = page_window(&host, &files);
    name_next(&files, "first.pptx");
    export(&mut w);
    answer(&mut w, &host, Fetch::Failed(FAILURE.to_owned()));
    assert!(released_names(&files).is_empty(), "it can still be tried again");
    host.answer(Asset::Handwriting, Fetch::Waiting);
    name_next(&files, "second.pptx");
    export(&mut w);
    assert_eq!(released_names(&files), ["first.pptx"]);
    hit(&mut w, "facewait.export.cancel");
    name_next(&files, "first.pdf");
    save_as_pdf(&mut w);
    answer(&mut w, &host, Fetch::Failed(FAILURE.to_owned()));
    host.answer(Asset::Handwriting, Fetch::Waiting);
    name_next(&files, "second.pdf");
    save_as_pdf(&mut w);
    assert_eq!(released_names(&files), ["first.pptx", "second.pptx", "first.pdf"]);
}

/// A window whose saves wait at `hold`, on [`drawing`] saved to a file and changed since, with `target` for its exports.
fn saving_window(host: &Arc<Fake>, hold: &Arc<PreviewHold>, dir: &TempDir, desk: &Shared) -> Window {
    let assets = Arc::clone(host);
    let app = DiacraftApp::new(drawing(), None)
        .with_inline_pictures(bundled_drawer())
        .with_asset_host(assets)
        .with_export_picker(picker(&dir.file("plan.svg")))
        .with_system_clipboard(Box::new(Host(1, Arc::clone(desk))))
        .with_save_hold(Arc::clone(hold));
    let mut w = fast_window(app, SIZE);
    w.rest();
    run_command(&mut w, "file.save_as", json!({"path": dir.file("plan.diacraft")}));
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0}));
    w
}

/// Saves, with the thread held, then lets the face come: what waited goes on before the save ends.
fn save_and_bring_the_face(w: &mut Window, host: &Fake) {
    key_without_waiting(w, Key::S, ctrl());
    assert!(w.state().saving_now());
    answer(w, host, the_face());
    assert!(w.state().saving_now());
}

/// Lets the save that is held go and waits for its end.
fn end_the_save(w: &mut Window, hold: &PreviewHold) {
    hold.open();
    let start = Instant::now();
    while w.state().saving_now() {
        assert!(start.elapsed() < SAVE_BOUND, "the save did not end");
        w.step();
    }
}

#[test]
fn an_export_that_waited_is_written_while_a_save_is_still_under_way() {
    let (host, desk, hold, dir) = (Arc::new(Fake::default()), Shared::default(), PreviewHold::closed(), TempDir::new("face-wait-save"));
    let mut w = saving_window(&host, &hold, &dir, &desk);
    look_at_page_2(&mut w);
    export(&mut w);
    save_and_bring_the_face(&mut w, &host);
    assert!(holds(&written(&dir.file("plan.svg")), "Caveat"), "the export is of its own copy");
    end_the_save(&mut w, &hold);
}

#[test]
fn a_cut_that_waited_keeps_its_shapes_while_a_save_is_still_under_way() {
    let (host, desk, hold, dir) = (Arc::new(Fake::default()), Shared::default(), PreviewHold::closed(), TempDir::new("face-wait-save-cut"));
    let mut w = saving_window(&host, &hold, &dir, &desk);
    take_the_label(&mut w, "clipboard.cut");
    save_and_bring_the_face(&mut w, &host);
    assert!(holds(&clipboard_svg(&desk).expect("the picture of the cut"), "Caveat"));
    assert_eq!(w.state().notice(), Some(format!("{KEPT}A save is under way. Try again when it has ended.").as_str()));
    assert_eq!(shapes(&w), 1, "a drawing that is being saved takes no changes");
    end_the_save(&mut w, &hold);
}
