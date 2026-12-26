//! A print, an export and a copy of words drawn in a handwriting face that a window with a host for its files has not got yet (`hand-drawn.md`), as the
//! web build runs: each fetches the face and waits for it, and writes nothing in another face unless the person says so. A window with no host carries the face.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{Asset, DiacraftApp, ExportPicker, Fetch};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use super::handwriting::{SIZE, answer, asked, hit, run, the_face};
use crate::edit::clipboard::clipboard_shapes::{Host, Shared};
use crate::host::assets::Fake;
use crate::support::{Rest, TempDir, Window, fast_window, run_command};

pub(super) const FAILURE: &str = "the typeface could not be fetched (the server answered 404)";
const SVG: &str = "image/svg+xml";

/// A new host, desk and window that writes to `name` in a folder of its own.
pub(super) struct Trial {
    pub(super) host: Arc<Fake>,
    pub(super) desk: Shared,
    _dir: TempDir,
    target: PathBuf,
    pub(super) w: Window,
}

/// A drawing whose page 1 holds a plain label and whose page 2, which a window does not show, holds one that names a face the handwriting one stands in for.
pub(super) fn drawing() -> Session {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session.execute("page.add", &json!({"name": "Notes"})).unwrap();
    for (page, text) in [(1, "Plain label"), (2, "Written by hand")] {
        let drawn = session.execute("shape.draw", &json!({"page": page, "tool": "rectangle", "points": [[2, 4], [6, 5]]})).unwrap();
        session.execute("shape.set_text", &json!({"id": drawn["id"], "page": page, "text": text})).unwrap();
        if page == 2 {
            session.execute("text.format", &json!({"ids": [drawn["id"]], "page": page, "font": "Virgil"})).unwrap();
        }
    }
    session
}

pub(super) fn picker(target: &Path) -> ExportPicker {
    let target = target.to_path_buf();
    Arc::new(move |_| Some(target.clone()))
}

/// A window on [`drawing`] that fetches its files from `host`, whose Export and Save as PDF dialogs answer `target`.
fn waiting_window(host: &Arc<Fake>, target: &Path, desk: &Shared) -> Window {
    let assets = Arc::clone(host);
    let app = DiacraftApp::new(drawing(), None)
        .with_inline_pictures(bundled_drawer())
        .with_asset_host(assets)
        .with_export_picker(picker(target))
        .with_print_pdf_picker(picker(target))
        .with_system_clipboard(Box::new(Host(1, Arc::clone(desk))));
    let mut w = fast_window(app, SIZE);
    w.rest();
    assert_eq!(w.state_mut().current_page(), Some(1));
    assert!(!asked(host), "page 2 has not been looked at, and page 1 is plain");
    w
}

pub(super) fn trial(name: &str) -> Trial {
    let (host, desk, dir) = (Arc::new(Fake::default()), Shared::default(), TempDir::new("face-wait"));
    let target = dir.file(name);
    let w = waiting_window(&host, &target, &desk);
    Trial { host, desk, _dir: dir, target, w }
}

/// The File view's Export entry: an SVG is of the page on view, a presentation of every page.
pub(super) fn export(w: &mut Window) {
    run_command(w, "window.backstage", json!({"page": "Home"}));
    hit(w, "backstage.Export");
}

pub(super) fn written(target: &Path) -> Vec<u8> {
    std::fs::read(target).unwrap_or_else(|e| panic!("{} was not written: {e}", target.display()))
}

pub(super) fn holds(bytes: &[u8], part: &str) -> bool {
    bytes.windows(part.len()).any(|at| at == part.as_bytes())
}

pub(super) fn shown(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

/// Shows page 2, which asks for the face.
pub(super) fn look_at_page_2(w: &mut Window) {
    run(w, "page.select", json!({"id": 2}));
}

/// The host is slow, then has the face.
#[test]
fn an_export_waits_for_the_face_and_is_of_the_drawing_as_it_was_asked_for() {
    let mut t = trial("plan.svg");
    look_at_page_2(&mut t.w);
    export(&mut t.w);
    assert!(asked(&t.host) && !t.target.exists(), "nothing is written while the face is on its way");
    assert!(shown(&t.w, "facewait.export.cancel") && !shown(&t.w, "facewait.export.standin"), "the card says what waits");
    // The window stays usable, and what is done meanwhile is not in the export that was asked for before it.
    run(&mut t.w, "shape.set_text", json!({"id": 1, "page": 2, "text": "Changed since"}));
    answer(&mut t.w, &t.host, the_face());
    let svg = written(&t.target);
    assert!(holds(&svg, "Caveat") && !holds(&svg, "Changed since"), "{}", String::from_utf8_lossy(&svg));
    // The label names a face this window has not got, which the hand's stands in for.
    assert_eq!(t.w.state().notice(), Some("Exported plan.svg. One kind of thing on the page was left out or drawn approximately."));
    assert!(!shown(&t.w, "facewait.export.cancel"));
    assert_eq!(t.w.state().ui_panics(), 0);
}

#[test]
fn an_export_of_every_page_fetches_the_face_for_a_page_nobody_has_looked_at() {
    let mut t = trial("deck.pptx");
    export(&mut t.w);
    assert!(asked(&t.host) && !t.target.exists(), "page 2 is in the presentation");
    assert!(shown(&t.w, "facewait.export.cancel"));
    answer(&mut t.w, &t.host, the_face());
    assert!(written(&t.target).starts_with(b"PK"));
    assert!(t.w.state().notice().is_some_and(|words| words.starts_with("Exported deck.pptx.")), "{:?}", t.w.state().notice());
}

/// With the face here, nothing waits.
#[test]
fn an_export_after_the_face_has_come_is_made_at_once() {
    let mut t = trial("plan.svg");
    look_at_page_2(&mut t.w);
    answer(&mut t.w, &t.host, the_face());
    export(&mut t.w);
    assert!(holds(&written(&t.target), "Caveat"));
    assert!(!shown(&t.w, "facewait.export.cancel"));
}

#[test]
fn an_export_that_cannot_have_the_face_says_so_and_takes_the_stand_in_only_when_told() {
    let mut t = trial("plan.svg");
    look_at_page_2(&mut t.w);
    export(&mut t.w);
    answer(&mut t.w, &t.host, Fetch::Failed(FAILURE.to_owned()));
    assert!(!t.target.exists(), "no other face is written in silence");
    let words = "The handwriting typeface could not be loaded, so plan.svg was not exported. Try again, or export it with the stand-in typeface.";
    assert!(t.w.query_by_label(words).is_some(), "the card says what is missing and what can be done");
    assert!(shown(&t.w, "facewait.export.again") && shown(&t.w, "facewait.export.cancel"));
    hit(&mut t.w, "facewait.export.standin");
    let svg = written(&t.target);
    assert!(holds(&svg, "Written") && !holds(&svg, "Caveat"));
    assert!(!shown(&t.w, "facewait.export.cancel"));
}

#[test]
fn try_again_fetches_the_face_again_and_the_export_follows() {
    let mut t = trial("plan.svg");
    look_at_page_2(&mut t.w);
    export(&mut t.w);
    answer(&mut t.w, &t.host, Fetch::Failed(FAILURE.to_owned()));
    let wanted = t.host.wanted(Asset::Handwriting);
    t.host.answer(Asset::Handwriting, Fetch::Waiting);
    hit(&mut t.w, "facewait.export.again");
    assert!(t.host.wanted(Asset::Handwriting) > wanted, "it is asked for again");
    assert!(t.host.taken(Asset::Handwriting) > 0, "and the host lets go of the failure, so that it fetches the file");
    assert!(!t.target.exists() && !shown(&t.w, "facewait.export.again"), "the card says it waits again");
    answer(&mut t.w, &t.host, the_face());
    assert!(holds(&written(&t.target), "Caveat"));
}

#[test]
fn a_cancelled_wait_writes_nothing_and_the_next_export_is_made() {
    let mut t = trial("plan.svg");
    look_at_page_2(&mut t.w);
    export(&mut t.w);
    hit(&mut t.w, "facewait.export.cancel");
    assert!(!shown(&t.w, "facewait.export.cancel"));
    answer(&mut t.w, &t.host, the_face());
    assert!(!t.target.exists(), "what was cancelled is not written when the face comes");
    export(&mut t.w);
    assert!(holds(&written(&t.target), "Caveat"));
}

#[test]
fn a_window_that_carries_the_face_exports_at_once() {
    let dir = TempDir::new("face-carried");
    let target = dir.file("deck.pptx");
    let app = DiacraftApp::new(drawing(), None).with_inline_pictures(bundled_drawer()).with_export_picker(picker(&target));
    let mut w = fast_window(app, SIZE);
    w.rest();
    export(&mut w);
    assert!(written(&target).starts_with(b"PK"));
    assert!(!shown(&w, "facewait.export.cancel"));
}

/// The Print page's Save as PDF, of every page.
pub(super) fn save_as_pdf(w: &mut Window) {
    run_command(w, "window.backstage", json!({"page": "Print"}));
    hit(w, "print.start");
}

#[test]
fn save_as_pdf_waits_for_the_face() {
    let mut t = trial("plan.pdf");
    save_as_pdf(&mut t.w);
    assert!(asked(&t.host) && !t.target.exists() && !t.w.state().printing_now());
    assert!(shown(&t.w, "facewait.pdf.cancel"));
    answer(&mut t.w, &t.host, the_face());
    assert!(holds(&written(&t.target), "Caveat"));
    assert!(t.w.state().notice().is_some_and(|words| words.starts_with("Saved the print of")), "{:?}", t.w.state().notice());
}

#[test]
fn save_as_pdf_that_cannot_have_the_face_says_so_and_can_be_made_in_the_stand_in() {
    let mut t = trial("plan.pdf");
    save_as_pdf(&mut t.w);
    answer(&mut t.w, &t.host, Fetch::Failed(FAILURE.to_owned()));
    assert!(!t.target.exists() && shown(&t.w, "facewait.pdf.again"));
    hit(&mut t.w, "facewait.pdf.standin");
    let pdf = written(&t.target);
    assert!(pdf.starts_with(b"%PDF-") && !holds(&pdf, "Caveat"));
}

#[test]
fn a_cancelled_save_as_pdf_writes_nothing() {
    let mut t = trial("plan.pdf");
    save_as_pdf(&mut t.w);
    hit(&mut t.w, "facewait.pdf.cancel");
    answer(&mut t.w, &t.host, the_face());
    assert!(!t.target.exists() && !shown(&t.w, "facewait.pdf.cancel"));
}

/// The SVG the system clipboard holds, if it holds one.
pub(super) fn clipboard_svg(desk: &Shared) -> Option<Vec<u8>> {
    desk.lock().unwrap().held.get(SVG).cloned()
}

fn copy_page_2(w: &mut Window) {
    run_command(w, "window.copyPagePicture", json!({"page": 2}));
}

#[test]
fn copy_page_as_picture_waits_for_the_face() {
    let mut t = trial("unused");
    copy_page_2(&mut t.w);
    assert!(asked(&t.host) && clipboard_svg(&t.desk).is_none(), "nothing goes to the clipboard in another face");
    assert!(shown(&t.w, "facewait.copy.cancel"));
    answer(&mut t.w, &t.host, the_face());
    assert!(holds(&clipboard_svg(&t.desk).expect("the picture"), "Caveat"));
    assert_eq!(t.w.state().notice(), Some("Copied page Notes as a picture"));
}

#[test]
fn a_copy_that_cannot_have_the_face_says_so_and_can_take_the_stand_in() {
    let mut t = trial("unused");
    copy_page_2(&mut t.w);
    answer(&mut t.w, &t.host, Fetch::Failed(FAILURE.to_owned()));
    assert!(clipboard_svg(&t.desk).is_none() && shown(&t.w, "facewait.copy.again"));
    hit(&mut t.w, "facewait.copy.standin");
    let svg = clipboard_svg(&t.desk).expect("the picture");
    assert!(holds(&svg, "Written") && !holds(&svg, "Caveat"));
}

#[test]
fn a_cancelled_copy_leaves_the_system_clipboard_alone() {
    let mut t = trial("unused");
    copy_page_2(&mut t.w);
    hit(&mut t.w, "facewait.copy.cancel");
    answer(&mut t.w, &t.host, the_face());
    assert!(clipboard_svg(&t.desk).is_none() && !shown(&t.w, "facewait.copy.cancel"));
}

/// The shapes of page 2, on view.
pub(super) fn shapes(w: &Window) -> usize {
    w.state().session().document().and_then(|doc| doc.page(2)).map_or(0, |page| page.shapes.iter().filter(|s| !s.del).count())
}

#[test]
fn a_copy_of_shapes_waits_and_a_paste_takes_them_meanwhile() {
    let mut t = trial("unused");
    look_at_page_2(&mut t.w);
    t.w.state_mut().select(&[1]);
    t.w.rest();
    run_command(&mut t.w, "clipboard.copy", json!({}));
    assert!(clipboard_svg(&t.desk).is_none() && shown(&t.w, "facewait.copy.cancel"));
    run_command(&mut t.w, "clipboard.paste", json!({}));
    assert_eq!(shapes(&t.w), 2, "DiaCraft's own copy is there at once");
    answer(&mut t.w, &t.host, the_face());
    assert!(holds(&clipboard_svg(&t.desk).expect("the picture of the copy"), "Caveat"));
}

#[test]
fn a_cut_keeps_its_shapes_until_the_face_has_come_and_the_clipboard_has_them() {
    let mut t = trial("unused");
    look_at_page_2(&mut t.w);
    t.w.state_mut().select(&[1]);
    t.w.rest();
    run_command(&mut t.w, "clipboard.cut", json!({}));
    assert_eq!(shapes(&t.w), 1, "nothing is taken off while the copy waits");
    answer(&mut t.w, &t.host, the_face());
    assert_eq!(shapes(&t.w), 0);
    assert!(holds(&clipboard_svg(&t.desk).expect("the picture of the cut"), "Caveat"));
}

/// The sheet of page 2 in the Print page's preview, with page 1 on view.
fn preview_page_2(w: &mut Window) {
    run_command(w, "window.backstage", json!({"page": "Print"}));
    hit(w, "print.next");
}

#[test]
fn the_print_preview_of_a_page_waits_for_the_face() {
    let mut t = trial("unused");
    run_command(&mut t.w, "window.backstage", json!({"page": "Print"}));
    assert!(!asked(&t.host), "the first sheet is of the plain page");
    hit(&mut t.w, "print.next");
    assert!(asked(&t.host) && shown(&t.w, "print.sheet.waiting"), "no sheet in another face");
    answer(&mut t.w, &t.host, the_face());
    assert!(shown(&t.w, "print.sheet") && !shown(&t.w, "print.sheet.waiting") && !shown(&t.w, "print.sheet.standin"));
}

#[test]
fn the_print_preview_says_when_it_is_in_the_stand_in() {
    let mut t = trial("unused");
    preview_page_2(&mut t.w);
    answer(&mut t.w, &t.host, Fetch::Failed(FAILURE.to_owned()));
    assert!(shown(&t.w, "print.sheet.standin") && !shown(&t.w, "print.sheet.waiting"));
}
