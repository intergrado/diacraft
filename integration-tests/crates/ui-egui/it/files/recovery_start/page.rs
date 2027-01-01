//! The recovery copies of a window in a page of a browser: the page gives the window a store, and a visit that ends without saving leaves its copies to the next. The store is the
//! tests' own over a map ([`Storage`], [`Visit`]), so nothing here needs a browser, and each window has the clock of its visit.

mod open_box;
mod options;
mod refusals;
mod storage;
mod stored;
mod visit;

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use diacraft_engine::Session;
use diacraft_engine::stencil::store::rows;
use diacraft_engine::test_support::first_rows;
use diacraft_ui_egui::edit::plain_text;
use diacraft_ui_egui::prefs_host::{LocaleSource, Profile, WindowPrefs};
use diacraft_ui_egui::{Asset, Browser, Delivered, DiacraftApp, Fetch, FileHost, PageHost, RecoveryStore, start_session};
use egui::os::OperatingSystem;
use egui::{Key, Modifiers, vec2};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use super::{SIZE, card_open, copies, shapes_on_view};
use crate::drawings::opening::titles;
use crate::drawings::strip::beside;
use crate::edit::text::editing::{at, click_at, key, type_text};
use crate::files::fixture;
use crate::files::saving::ctrl;
use crate::host::assets::Fake as Assets;
use crate::host::file_host::{Memory, Page as Files};
use crate::host::page_host::Page as WebPage;
use crate::stencils::master_rows;
use crate::support::{Rest, TempDir, Window, button, click, move_to, press, run_command, window};
use storage::Storage;
use visit::Visit;

/// The minutes between copies of a person in the browser who has set none.
const INTERVAL: u64 = 2;

/// A new visit of the browser whose storage is `storage`: its window, at rest, and its page. The page ends when both are dropped.
fn visit(storage: &Arc<Storage>) -> (Window, Arc<Visit>) {
    visit_with(storage, |app| app)
}

/// [`visit`], with `build` giving the window what else it has.
fn visit_with(storage: &Arc<Storage>, build: impl FnOnce(DiacraftApp) -> DiacraftApp) -> (Window, Arc<Visit>) {
    let (mut w, page) = visit_begun(storage, build);
    w.rest();
    (w, page)
}

/// [`visit_with`], where the window has not come to rest yet: it still waits for something the page is to answer.
fn visit_begun(storage: &Arc<Storage>, build: impl FnOnce(DiacraftApp) -> DiacraftApp) -> (Window, Arc<Visit>) {
    let page = Visit::of(storage);
    let store: Arc<dyn RecoveryStore> = page.clone();
    let prefs = Profile::<WindowPrefs>::in_memory(LocaleSource::Fixed(None));
    let app = DiacraftApp::new(start_session(), None).with_clock(page.clock()).with_prefs(prefs).with_recovery_store(store);
    let w = window(build(app), SIZE);
    w.ctx.set_os(OperatingSystem::Nix);
    (w, page)
}

/// [`visit`], where the page takes the files that are saved.
fn visit_with_files(storage: &Arc<Storage>, files: &Arc<Files>) -> (Window, Arc<Visit>) {
    let host: Arc<dyn FileHost> = files.clone();
    visit_with(storage, |app| app.with_file_host(host))
}

/// The page's side of the files, which answers a hand-over only when the test does ([`answer`]).
fn slow_files() -> Arc<Files> {
    let mut files = Files::new();
    Arc::get_mut(&mut files).expect("nothing else holds the page yet").delay_delivery = true;
    files
}

/// The browser's answer to the oldest hand-over that waits.
fn answer(files: &Files, answer: Result<Delivered, String>) {
    let waiting = files.delivery_answers.lock().unwrap().pop_front().expect("a file is handed over");
    waiting.send(answer).unwrap();
}

/// Drops a rectangle at `x` inches on the page of the drawing in front.
fn change(w: &mut Window, x: f64) {
    run_command(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 2.0}));
}

/// The id of the last shape on the first page of the drawing in front.
fn last_shape(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().shapes.iter().next_back().unwrap().id
}

/// Drops a rectangle at (`x`, 2), opens its text box and types `text`, leaving the box open. → the shape.
fn type_in_a_box(w: &mut Window, x: f64, text: &str) -> u32 {
    change(w, x);
    let id = last_shape(w);
    click_at(w, x, 2.0);
    key(w, Key::F2, Modifiers::NONE);
    type_text(w, text);
    assert!(w.state().edited_text().is_some(), "the text box is open");
    id
}

/// Runs the browser's `beforeunload` step as the page does: the store is closing round the step, and the person stays afterwards.
fn close_the_page(w: &mut Window, page: &Visit) {
    page.leave(true);
    page.set_closing(true);
    w.rest();
    page.set_closing(false);
    page.leave(false);
    w.rest();
}

/// The drawing of the copy `id` in `storage`, opened on its own.
fn copy_drawing(storage: &Storage, id: &str) -> Session {
    let bytes = storage.copies().get(id).expect("the copy is there").bytes.clone();
    let mut session = Session::new();
    let recovered = diacraft_engine::recovery::read_bytes(bytes).expect("the copy is read");
    session.accept_recovery(recovered).expect("the copy opens");
    session
}

/// Lets `time` of the window's clock go by, and what is due then be done.
fn pass(w: &mut Window, time: Duration) {
    w.advance(time);
    w.rest();
}

/// Lets the time between two copies go by.
fn pass_the_interval(w: &mut Window) {
    pass(w, Duration::from_secs(INTERVAL * 60));
}

/// Draws a few frames without waiting for anything to end.
fn frames(w: &mut Window) {
    for _ in 0..4 {
        w.step();
    }
}

/// Saves the drawing in front as a person does, under the name the window proposes when it has none.
fn save(w: &mut Window) {
    key(w, Key::S, ctrl());
    if w.state().element("name_card.save").is_some() {
        press(w, "name_card.save");
    }
    w.rest();
}

/// Leaves one copy in `storage`, of a drawing with one shape, as a page that dies does.
fn leave_a_copy(storage: &Arc<Storage>) {
    let before = storage.len();
    let (mut w, _page) = visit(storage);
    if card_open(&w) {
        press(&mut w, "recovery.later");
    }
    change(&mut w, 2.0);
    pass_the_interval(&mut w);
    assert_eq!(storage.len(), before + 1);
}

/// The whole way: a drawing is changed, the page dies with no word, and the next visit offers the drawing, which is then saved.
#[test]
fn a_page_that_dies_offers_its_drawing() {
    let _memory = Memory::on();
    let storage = Storage::new();
    let (mut w, page) = visit(&storage);
    change(&mut w, 2.0);
    pass(&mut w, Duration::from_secs(INTERVAL * 60 - 1));
    assert_eq!(storage.writes(), 0, "no copy before its time");
    pass(&mut w, Duration::from_secs(1));
    assert_eq!(storage.len(), 1);
    assert!(w.state().is_dirty(), "a copy is no save");
    drop((w, page));

    let (mut w, _page) = visit_with_files(&storage, &Files::new());
    assert_eq!(copies(&w), 1, "the next visit lists it");
    assert!(card_open(&w), "in a card over the new drawing");
    assert!(w.query_by_label_contains("Never saved").is_some());
    press(&mut w, "recovery.open.0");
    w.rest();
    assert!(!card_open(&w), "the card has nothing left to show");
    assert_eq!(shapes_on_view(&w), 1, "the shape is there");
    assert_eq!(titles(&w).len(), 1, "in the place of the drawing nobody touched");
    assert!(w.state().display_name().contains("(Recovered)"), "{}", w.state().display_name());
    assert!(w.state().is_dirty() && w.state().session().path().is_none(), "unsaved, with no file");
    assert_eq!(w.state().notice(), Some("Recovered drawing. Use Save As to give it a file."));
    assert_eq!(storage.len(), 1, "the copy stays until the drawing is saved");
    save(&mut w);
    assert!(!w.state().is_dirty());
    assert_eq!(storage.len(), 0);
    assert_eq!(w.state().ui_panics(), 0);
}

/// In the first moments of a visit the list of the built-in stencils' shapes has not come, without which no copy is read: the copies are offered when it has, or could not be had.
#[test]
fn the_copies_are_offered_once_the_list_of_shapes_has_come() {
    let _memory = Memory::on();
    let left = [(); 2].map(|()| {
        let storage = Storage::new();
        leave_a_copy(&storage);
        storage
    });
    first_rows::come_alone();
    // The list comes once in a process, so the visit that does not get it is the first.
    let answers = [Fetch::Failed("the server answered 404".to_owned()), master_rows::the_rows()];
    for (storage, answer) in left.iter().zip(answers) {
        rows::ask_again();
        let assets = Arc::new(Assets::default());
        let (mut w, _page) = visit_begun(storage, |app| app.with_asset_host(assets.clone()));
        frames(&mut w);
        w.advance(Duration::from_secs(10));
        frames(&mut w);
        assert_eq!((copies(&w), card_open(&w)), (0, false), "nothing is offered yet");
        let here = matches!(answer, Fetch::Ready(_));
        assets.answer(Asset::StencilMasters, answer);
        pass(&mut w, Duration::from_secs(1));
        assert_eq!((copies(&w), card_open(&w)), (1, true));
        if here {
            press(&mut w, "recovery.open.0");
            w.rest();
            assert_eq!(shapes_on_view(&w), 1, "the shape is there");
        }
    }
}

/// A drawing opened from a copy goes on in it: the next copy goes over the one it came from, and a page that dies again leaves one row and not two.
#[test]
fn a_recovered_drawing_has_one_copy() {
    let storage = Storage::new();
    leave_a_copy(&storage);
    let (mut w, page) = visit(&storage);
    press(&mut w, "recovery.open.0");
    w.rest();
    let before = storage.writes();
    pass_the_interval(&mut w);
    assert_eq!(storage.writes(), before, "the store holds this version already");
    change(&mut w, 4.0);
    pass_the_interval(&mut w);
    assert_eq!((storage.writes(), storage.len()), (before + 1, 1));
    drop((w, page));
    let (mut w, _page) = visit(&storage);
    press(&mut w, "recovery.open.0");
    w.rest();
    assert_eq!(shapes_on_view(&w), 2, "the copy is the newer one");
}

/// The browser takes the file later and may refuse it: the engine calls the drawing clean before that, and the copy stays all the same.
#[test]
fn a_save_the_browser_refuses_keeps_the_copy() {
    let _memory = Memory::on();
    let storage = Storage::new();
    let files = slow_files();
    let (mut w, page) = visit_with_files(&storage, &files);
    change(&mut w, 2.0);
    pass_the_interval(&mut w);
    save(&mut w);
    assert!(!w.state().session().is_dirty(), "the engine calls the drawing clean when the file is made");
    assert_eq!(storage.len(), 1, "the browser has not answered");
    answer(&files, Err("the disk is full.".to_owned()));
    w.rest();
    assert!(w.state().is_dirty(), "the drawing is not saved");
    assert_eq!(storage.len(), 1);
    drop((w, page));
    let (w, _page) = visit(&storage);
    assert_eq!(copies(&w), 1, "a page that dies now has lost nothing");
}

/// The copy goes when the browser has the file and not before. A page that is left meanwhile writes one, though the drawing has no unsaved changes.
#[test]
fn a_copy_stays_until_the_file_is_handed_over() {
    let _memory = Memory::on();
    let storage = Storage::new();
    let files = slow_files();
    let (mut w, page) = visit_with_files(&storage, &files);
    change(&mut w, 2.0);
    save(&mut w);
    assert!(!w.state().session().is_dirty());
    assert_eq!(storage.len(), 0, "no copy was due yet");
    page.leave(true);
    w.rest();
    assert_eq!(storage.len(), 1, "the file is in the page's memory alone");
    page.leave(false);
    w.rest();
    assert_eq!(storage.len(), 1);
    answer(&files, Ok(Delivered::Downloaded));
    w.rest();
    assert_eq!(storage.len(), 0, "the browser has the file");
}

/// A page that is hidden or left writes what no copy holds in the same frame, and each version once, however long it stays hidden.
#[test]
fn leaving_writes_at_once_and_once() {
    let storage = Storage::new();
    let (mut w, page) = visit(&storage);
    page.leave(true);
    w.rest();
    assert_eq!(storage.writes(), 0, "an untouched drawing has nothing to keep");
    page.leave(false);
    change(&mut w, 2.0);
    assert_eq!(storage.writes(), 0);
    page.leave(true);
    w.step();
    assert_eq!(storage.writes(), 1, "with no time gone by");
    pass_the_interval(&mut w);
    pass_the_interval(&mut w);
    assert_eq!(storage.writes(), 1, "the version is written once");
    change(&mut w, 4.0);
    assert_eq!((storage.writes(), storage.len()), (2, 1), "a new one goes over it");
    page.leave(false);
    pass_the_interval(&mut w);
    assert_eq!(storage.writes(), 2);
}

/// The store is told that a write will come as soon as there is something to keep, long before the copy is due, so that a page that is left then has it ready. A visit with nothing to keep, or
/// one that writes no copies, never tells it.
#[test]
fn the_store_is_told_of_a_write_to_come() {
    let storage = Storage::new();
    let (mut w, page) = visit(&storage);
    pass_the_interval(&mut w);
    assert!(!page.is_prepared.load(Ordering::SeqCst), "an untouched drawing has nothing to keep");
    run_command(&mut w, "window.recoveryInterval", json!({"minutes": 0}));
    change(&mut w, 2.0);
    pass(&mut w, Duration::from_secs(1));
    assert!(!page.is_prepared.load(Ordering::SeqCst), "no copies are written");
    run_command(&mut w, "window.recoveryInterval", json!({"minutes": 2}));
    pass(&mut w, Duration::from_secs(1));
    assert_eq!((page.is_prepared.load(Ordering::SeqCst), storage.writes()), (true, 0));
}

/// The window is on the page before the page looks for copies: one that was never drawn, as a page that is opened behind another, asks for nothing, and the list comes with its frames.
#[test]
fn the_list_is_asked_for_after_the_first_frame() {
    let page = Visit::of(&Storage::new());
    let store: Arc<dyn RecoveryStore> = page.clone();
    let mut app = DiacraftApp::new(start_session(), None).with_clock(page.clock()).with_recovery_store(store);
    let ctx = egui::Context::default();
    for _ in 0..3 {
        let _ = ctx.run_logic(&egui::RawInput::default(), |ctx| eframe::App::logic(&mut app, ctx, &mut eframe::Frame::_new_kittest()));
    }
    assert_eq!(page.lists.load(Ordering::SeqCst), 0);
    let _w = window(app, SIZE);
    assert_eq!(page.lists.load(Ordering::SeqCst), 1);
}

/// Every open drawing with changes has a copy of its own when the page is left, one behind too.
#[test]
fn leaving_writes_every_open_drawing() {
    let storage = Storage::new();
    let (mut w, page) = visit(&storage);
    change(&mut w, 2.0);
    beside(&mut w);
    change(&mut w, 2.0);
    page.leave(true);
    w.rest();
    assert_eq!(storage.len(), 2);
    drop((w, page));
    let (w, _page) = visit(&storage);
    assert_eq!(copies(&w), 2);
}

/// Presses on the shape at two inches and carries it to the right without letting it go. → where the pointer is.
fn drag_the_shape(w: &mut Window) -> egui::Pos2 {
    let from = at(w, 2.0, 2.0);
    for _ in 0..3 {
        move_to(w, from);
    }
    button(w, from, true);
    for step in 1..=5_u8 {
        move_to(w, from + vec2(8.0 * f32::from(step), 0.0));
    }
    from + vec2(40.0, 0.0)
}

/// Making a copy stops the page for a moment, so none is made while a shape is carried, for a minute at most.
#[test]
fn no_copy_during_a_drag_and_one_after_it() {
    let storage = Storage::new();
    let (mut w, _page) = visit(&storage);
    change(&mut w, 2.0);
    run_command(&mut w, "view.fitPage", json!({}));
    let end = drag_the_shape(&mut w);
    w.advance(Duration::from_secs(INTERVAL * 60 + 59));
    frames(&mut w);
    assert_eq!(storage.writes(), 0, "the shape is being carried");
    button(&mut w, end, false);
    w.rest();
    assert_eq!(storage.writes(), 1, "it was let go");

    let storage = Storage::new();
    let (mut w, _page) = visit(&storage);
    change(&mut w, 2.0);
    run_command(&mut w, "view.fitPage", json!({}));
    drag_the_shape(&mut w);
    w.advance(Duration::from_secs(INTERVAL * 60 + 60));
    frames(&mut w);
    assert_eq!(storage.writes(), 1, "a drag that never ends holds no copy for ever");
}

/// A dialog holds a copy as a drag does.
#[test]
fn no_copy_while_a_dialog_is_open() {
    let storage = Storage::new();
    let (mut w, _page) = visit(&storage);
    change(&mut w, 2.0);
    run_command(&mut w, "window.options", json!({}));
    pass_the_interval(&mut w);
    assert_eq!(storage.writes(), 0);
    press(&mut w, "options.cancel");
    w.rest();
    assert_eq!(storage.writes(), 1);
}

/// Making copies takes a hundredth of the time: after one that took two seconds of the window's clock the next comes 200 seconds later, and not at the interval.
#[test]
fn a_drawing_that_takes_long_is_copied_seldom() {
    let storage = Storage::new();
    let (mut w, page) = visit(&storage);
    page.takes(Duration::from_secs(2));
    change(&mut w, 2.0);
    pass_the_interval(&mut w);
    assert_eq!(storage.writes(), 1);
    change(&mut w, 4.0);
    pass_the_interval(&mut w);
    pass(&mut w, Duration::from_secs(79));
    assert_eq!(storage.writes(), 1, "199 seconds after the end of the last one");
    pass(&mut w, Duration::from_secs(1));
    assert_eq!(storage.writes(), 2);
}

/// What a person gives up on purpose is offered no more: Don't Save, Discard in the list and a new drawing in the place of the old one.
#[test]
fn dont_save_and_discard_take_it_away() {
    let storage = Storage::new();
    leave_a_copy(&storage);
    let (mut w, page) = visit(&storage);
    press(&mut w, "recovery.discard.0");
    w.rest();
    assert_eq!((copies(&w), storage.len()), (0, 0), "Discard");
    assert!(!card_open(&w));

    change(&mut w, 2.0);
    pass_the_interval(&mut w);
    assert_eq!(storage.len(), 1);
    run_command(&mut w, "file.new", json!({}));
    assert_eq!(storage.len(), 0, "a new drawing in its place");

    change(&mut w, 2.0);
    pass_the_interval(&mut w);
    assert_eq!(storage.len(), 1);
    run_command(&mut w, "window.backstage", json!({"page": "Home"}));
    press(&mut w, "backstage.Close");
    press(&mut w, "prompt.dont_save");
    w.rest();
    assert_eq!(storage.len(), 0, "Don't Save");
    drop((w, page));
    let (w, _page) = visit(&storage);
    assert_eq!(copies(&w), 0);
}

/// The window of a page that is closed with Don't Save takes the copies of its drawings away before it asks the browser to close, as the page may end there. A browser that then says that the
/// page is being left brings none of them back.
#[test]
fn closing_the_page_s_window_takes_the_copies_away() {
    let storage = Storage::new();
    let host = WebPage::new(Browser::Chromium);
    host.set_own_window(true);
    let given: Arc<dyn PageHost> = host.clone();
    let (mut w, page) = visit_with(&storage, |app| app.with_page_host(given));
    change(&mut w, 2.0);
    pass_the_interval(&mut w);
    assert_eq!(storage.len(), 1);
    run_command(&mut w, "app.closeWindow", json!({}));
    press(&mut w, "prompt.dont_save");
    w.rest();
    assert_eq!((host.closes(), storage.len()), (1, 0));
    page.leave(true);
    w.rest();
    assert_eq!(storage.len(), 0, "the person let the changes go");
}

/// The browser's own question does not say what the person answered: a page that ends after it keeps its copies, as one that dies does.
#[test]
fn the_browsers_own_question_keeps_it() {
    let storage = Storage::new();
    let host = WebPage::new(Browser::Chromium);
    let given: Arc<dyn PageHost> = host.clone();
    let (mut w, page) = visit_with(&storage, |app| app.with_page_host(given));
    change(&mut w, 2.0);
    assert!(host.guard_on(), "the browser asks before the page is left");
    page.leave(true);
    w.rest();
    eframe::App::on_exit(w.state_mut());
    drop((w, page));
    assert_eq!(storage.len(), 1);
    let (w, _page) = visit(&storage);
    assert_eq!(copies(&w), 1);
}

/// A drawing that a link brings is opened first and stays in front, and the card stands over it. Open then puts the copy in a tab of its own.
#[test]
fn a_drawing_of_a_link_comes_first_and_the_card_over_it() {
    let storage = Storage::new();
    leave_a_copy(&storage);
    let dir = TempDir::new("recovery-link");
    let plan = fixture::write(dir.path(), "plan.vsdx", &fixture::two_pages_vsdx());
    let (mut w, _page) = visit_with(&storage, |app| app.opening_at_start(plan));
    assert_eq!(titles(&w), ["plan.vsdx"]);
    assert!(card_open(&w));
    press(&mut w, "recovery.open.0");
    w.rest();
    assert_eq!(titles(&w).len(), 2);
    assert!(w.state().display_name().contains("(Recovered)"), "{}", w.state().display_name());
}

/// A drawing that is saved while its copy is on its way into the store has none in the end, and the next change has a new one.
#[test]
fn a_copy_that_is_overtaken_by_a_save_goes() {
    let dir = TempDir::new("recovery-overtaken");
    let storage = Storage::new();
    let (mut w, page) = visit(&storage);
    change(&mut w, 2.0);
    page.hold_answers();
    w.advance(Duration::from_secs(INTERVAL * 60));
    frames(&mut w);
    assert_eq!(storage.writes(), 1, "the copy is on its way");
    w.state_mut().execute("file.save_as", &json!({"path": dir.file("plan.diacraft")})).unwrap();
    frames(&mut w);
    page.give_answers();
    w.rest();
    assert_eq!(storage.len(), 0);
    change(&mut w, 4.0);
    pass_the_interval(&mut w);
    assert_eq!((storage.writes(), storage.len()), (2, 1));
}

/// A word typed in a text box that is still open is in the copy that closing the page leaves.
#[test]
fn closing_the_page_keeps_the_text_typed_in_a_box() {
    let storage = Storage::new();
    let (mut w, page) = visit(&storage);
    type_in_a_box(&mut w, 2.0, "One");
    close_the_page(&mut w, &page);
    drop((w, page));

    let (mut w, _page) = visit(&storage);
    assert_eq!(copies(&w), 1, "closing the page left a copy");
    press(&mut w, "recovery.open.0");
    w.rest();
    let doc = w.state().session().document().unwrap();
    let sheet = doc.pages.get(0).unwrap();
    assert_eq!(plain_text(doc, sheet.id, sheet.shapes.iter().next().unwrap().id), "One", "the copy holds the word typed in the box");
}

/// Hiding the page keeps the text box open with its word and cursor, and writes the drawing with that word, as leaving the box would.
#[test]
fn hiding_the_page_keeps_the_text_box_open_with_its_text_and_cursor() {
    let storage = Storage::new();
    let (mut w, page) = visit(&storage);
    type_in_a_box(&mut w, 2.0, "One");
    let cursor = w.state().edited_text_selection();
    page.leave(true);
    w.rest();
    assert_eq!(w.state().edited_text(), Some("One"), "the text box is still open");
    assert_eq!(w.state().edited_text_selection(), cursor, "with the same cursor");
    assert!(w.state().edited_text().is_some(), "the editor is open");
    let ids: Vec<String> = storage.copies().keys().cloned().collect();
    assert_eq!(ids.len(), 1, "hiding the page wrote its copy");
    let copy = copy_drawing(&storage, &ids[0]);
    let doc = copy.document().unwrap();
    let sheet = doc.pages.get(0).unwrap();
    assert_eq!(plain_text(doc, sheet.id, sheet.shapes.iter().next().unwrap().id), "One", "the copy holds the word typed in the open box");
    page.leave(false);
}

/// After the page is closed and the person stays, the word is in the shape as one undo step, and one Undo takes it back.
#[test]
fn staying_after_the_close_keeps_the_text_as_one_undo_step() {
    let storage = Storage::new();
    let (mut w, page) = visit(&storage);
    let id = type_in_a_box(&mut w, 2.0, "One");
    let before = w.state().session().history().unwrap().undo_len();
    close_the_page(&mut w, &page);
    w.rest();
    let after = w.state().session().history().unwrap().undo_len();
    assert!(w.state().edited_text().is_none(), "the text box is ended");
    {
        let doc = w.state().session().document().unwrap();
        let sheet = doc.pages.get(0).unwrap();
        assert_eq!(plain_text(doc, sheet.id, id), "One", "the shape holds the word after the person stays");
    }
    assert_eq!(after, before + 1, "the word is one undo step, not typed twice");
    run_command(&mut w, "edit.undo", json!({}));
    let doc = w.state().session().document().unwrap();
    let sheet = doc.pages.get(0).unwrap();
    assert_eq!(plain_text(doc, sheet.id, id), "", "one Undo takes the word back");
}

/// A width typed in the Size & Position pane and still open is in the copy that closing the page leaves.
#[test]
fn closing_the_page_keeps_a_width_typed_in_the_pane() {
    let storage = Storage::new();
    let (mut w, page) = visit(&storage);
    change(&mut w, 2.0);
    let id = last_shape(&w);
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": true}));
    w.rest();
    let at = w.state().element("pane.size.width").expect("the width field is drawn").rect.center();
    click(&mut w, at);
    w.rest();
    key(&mut w, Key::A, ctrl());
    type_text(&mut w, "2 in");
    assert_eq!(w.state().pane_edits_open(), 1, "the width is typed and not ended");
    close_the_page(&mut w, &page);
    drop((w, page));

    let (mut w, _page) = visit(&storage);
    press(&mut w, "recovery.open.0");
    w.rest();
    let doc = w.state().session().document().unwrap();
    let sheet = doc.pages.get(0).unwrap();
    let width = diacraft_engine::draw::shape_frame(doc, sheet.id, sheet.shapes.iter().next().unwrap().id).unwrap().width;
    assert!((width - 2.0).abs() < 1e-3, "the copy holds the new width: {width}");
}

/// With two drawings open, closing writes both copies, and the one in front holds the text typed in its open box.
#[test]
fn closing_the_page_writes_both_drawings_with_the_text_typed_in_front() {
    let storage = Storage::new();
    let (mut w, page) = visit(&storage);
    change(&mut w, 2.0);
    beside(&mut w);
    type_in_a_box(&mut w, 4.0, "One");
    close_the_page(&mut w, &page);
    drop((w, page));

    let ids: Vec<String> = storage.copies().keys().cloned().collect();
    assert_eq!(ids.len(), 2, "both drawings have a copy");
    let mut contents: Vec<(f64, String)> = ids
        .iter()
        .map(|id| {
            let session = copy_drawing(&storage, id);
            let doc = session.document().unwrap();
            let sheet = doc.pages.get(0).unwrap();
            let shape = sheet.shapes.iter().next().unwrap().id;
            let pin_x = diacraft_engine::draw::shape_frame(doc, sheet.id, shape).unwrap().pin_x;
            (pin_x, plain_text(doc, sheet.id, shape))
        })
        .collect();
    contents.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert!((contents[0].0 - 2.0).abs() < 1e-3 && contents[0].1.is_empty(), "the drawing behind has its own shape: {:?}", contents[0]);
    assert!((contents[1].0 - 4.0).abs() < 1e-3 && contents[1].1 == "One", "the drawing in front has its typed text: {:?}", contents[1]);
}

/// A clean drawing asks the browser's question while a text box holds typed words, and asks nothing for an empty box.
#[test]
fn a_clean_drawing_asks_about_typed_text_and_not_about_an_empty_box() {
    let dir = TempDir::new("recovery-clean-text");
    let storage = Storage::new();
    let host = WebPage::new(Browser::Chromium);
    let given: Arc<dyn PageHost> = host.clone();
    let (mut w, _page) = visit_with(&storage, |app| app.with_page_host(given));
    change(&mut w, 2.0);
    let id = last_shape(&w);
    w.state_mut().execute("file.save_as", &json!({"path": dir.file("plan.diacraft")})).unwrap();
    w.rest();
    assert!(!w.state().is_dirty(), "the drawing is clean");
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "One");
    assert!(host.guard_on(), "the page asks while typed words wait");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(host.guard_on(), "the ended word is a change");
    run_command(&mut w, "edit.undo", json!({}));
    assert!(!host.guard_on(), "nothing is typed and the drawing is clean");
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    key(&mut w, Key::F2, Modifiers::NONE);
    assert!(!w.state().has_unsent_text(), "the box is open with nothing typed");
    assert!(!host.guard_on(), "an empty box asks nothing");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!host.guard_on(), "ending an empty box changes nothing");
}
