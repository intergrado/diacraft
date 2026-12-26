//! The tests of the writes of several drawings' copies by the one worker of the window.

use std::path::PathBuf;

use super::*;
use crate::files::recovery::store;
use crate::files::recovery::tests::{LONG, Scratch, change_a_stencil, finish, slots, with_a_copy, with_copies, write_all};
use diacraft_testkit::fixtures::blank_session;
use serde_json::json;

fn drop_one(app: &mut DiacraftApp) {
    app.execute("shape.drop", &json!({"page":1,"master":"rectangle","x":4,"y":4})).unwrap();
}

/// The names of the copies that a start would offer, once the window is gone.
fn offered(root: &Path) -> Vec<String> {
    let mut names: Vec<String> = store::list(root).unwrap().into_iter().map(|record| record.info.unwrap().title).collect();
    names.sort();
    names
}

/// The store's limit is of the copies of every open drawing. The words name the drawing that has none, and a second interval does not say them again.
#[test]
fn a_store_with_no_room_is_said_with_the_name_of_the_drawing() {
    let root = Scratch::new("no-room");
    // Other open drawings hold as many copies as the store takes.
    let mut open = Vec::new();
    while open.len() < 32 {
        let mut slot = Slot::create(root.path()).unwrap();
        let snapshot = Snapshot { title: "Other".to_owned(), original: None, saved: "2026-12-12T00:00:00Z".to_owned(), ..Snapshot::default() };
        slot.write(&snapshot, |path| std::fs::write(path, b"copy")).unwrap();
        open.push(slot);
    }
    let (mut app, ctx, clock) = with_a_copy(root.path());
    let words = "The copies of the drawings that are open need more room than the recovery store gives. Save Drawing1 to keep its changes.";
    assert_eq!(app.notice(), Some(words));
    app.set_notice("something else");
    clock.advance(Duration::from_secs(600));
    app.advance_recovery(&ctx);
    finish(&mut app);
    assert_eq!(app.notice(), Some("something else"), "it is said once");
    drop(open);
}

/// The title of a copy is the name of its own drawing, in front or behind, and each goes to a folder of its own.
#[test]
fn each_drawing_is_written_under_its_own_name() {
    let root = Scratch::new("names");
    let (app, _ctx, _clock) = with_copies(root.path(), 3);
    drop(app);
    assert_eq!(offered(root.path()), ["Drawing1", "Drawing2", "Drawing3"]);
}

/// With every write due at once, the one in front goes first and the others follow in the order of the row, one at a time.
#[test]
fn the_one_in_front_is_written_first() {
    let root = Scratch::new("order");
    let (mut app, ctx, clock) = with_copies(root.path(), 3);
    let row = app.drawings.row().to_vec();
    app.switch_drawing(row[1]).unwrap();
    for id in &row {
        app.in_drawing(*id, drop_one).unwrap();
    }
    clock.advance(Duration::from_secs(600));
    let mut order = Vec::new();
    app.advance_recovery(&ctx);
    while app.recovery.worker.is_some() {
        order.extend(row.iter().position(|id| app.session_and_copy(*id).is_some_and(|(_, copy)| copy.is_writing())));
        finish(&mut app);
        app.advance_recovery(&ctx);
    }
    assert_eq!(order, [1, 0, 2]);
}

/// The drawings go before the stencils that are open in them, whichever drawing a stencil is open in.
#[test]
fn the_drawings_are_written_before_the_stencils() {
    let root = Scratch::new("stencils-after");
    let (mut app, ctx, clock) = with_copies(root.path(), 2);
    let row = app.drawings.row().to_vec();
    app.switch_drawing(row[1]).unwrap();
    for id in &row {
        app.in_drawing(*id, drop_one).unwrap();
        app.in_drawing(*id, change_a_stencil).unwrap();
    }
    app.advance_recovery(&ctx);
    if app.recovery.worker.is_some() {
        // The first copies of the drawing behind are due at once; what follows is about all of them together.
        write_all(&mut app, &ctx);
    }
    for id in &row {
        app.in_drawing(*id, drop_one).unwrap();
        app.in_drawing(*id, |app| {
            let stencil = app.session.editable_stencils().next().unwrap().id.to_owned();
            app.execute("master.new", &json!({"stencil": stencil})).unwrap();
        })
        .unwrap();
    }
    clock.advance(Duration::from_secs(600));
    let mut order = Vec::new();
    app.advance_recovery(&ctx);
    while app.recovery.worker.is_some() {
        let copies = app.every_copied();
        order.extend(copies.iter().position(|of| app.copy_of(of).is_some_and(|copy| copy.is_writing())));
        finish(&mut app);
        app.advance_recovery(&ctx);
    }
    assert_eq!(order, [1, 0, 2, 3], "the drawing in front, the one behind, and then the stencil of each");
}

/// A stencil of a drawing behind has its copy at once, as nobody works on it. It comes to the front with its drawing, and goes when the drawing is taken out of the window.
#[test]
fn the_copy_of_a_stencil_goes_with_its_drawing() {
    let root = Scratch::new("stencil-behind");
    let (mut app, ctx, _clock) = with_copies(root.path(), 2);
    let row = app.drawings.row().to_vec();
    app.switch_drawing(row[1]).unwrap();
    let stencil = app.in_drawing(row[0], change_a_stencil).unwrap();
    write_all(&mut app, &ctx);
    assert_eq!(slots(root.path()).len(), 3);
    app.switch_drawing(row[0]).unwrap();
    assert!(app.recovery.stencils.is_stored(&stencil), "its copy came with it");
    write_all(&mut app, &ctx);
    assert_eq!(slots(root.path()).len(), 3, "and is not written into another folder");
    app.remove_drawing(row[0]).unwrap();
    assert!(app.recovery.cleaning.wait(store::Deadline::after(LONG)));
    drop(app);
    assert_eq!(offered(root.path()), ["Drawing2"], "the drawing that is open has its copy");
}

/// A copy of a stencil that is let go for a drawing's leaves the place it stood at, which its Save As starts from.
#[test]
fn a_stencil_that_gives_way_keeps_the_place_it_stood_at() {
    let root = Scratch::new("stencil-gives-way");
    let (mut app, ctx, clock) = with_a_copy(root.path());
    let stencil = change_a_stencil(&mut app);
    app.advance_recovery(&ctx);
    clock.advance(Duration::from_secs(600));
    write_all(&mut app, &ctx);
    app.recovery.stencils.stood_at(&stencil, PathBuf::from("Parts.vssx"));
    assert!(app.leave_a_stencil_out());
    assert!(!app.recovery.stencils.is_stored(&stencil));
    assert_eq!(app.recovery.stencils.place(&stencil), Some(Path::new("Parts.vssx")));
    assert!(!app.leave_a_stencil_out(), "no other stencil has a copy");
    assert!(app.recovery.copy.slot.is_some(), "the drawing's stays");
}

/// A copy that has no change to keep asks for no frame and is not written, however long the window stands idle.
#[test]
fn a_copy_that_holds_its_drawing_asks_for_nothing() {
    let root = Scratch::new("idle");
    let (mut app, ctx, clock) = with_copies(root.path(), 2);
    clock.advance(Duration::from_secs(6_000));
    let asked = Arc::new(Mutex::new(0_usize));
    let seen = Arc::clone(&asked);
    ctx.set_repaint_observer(move |_| *seen.lock().unwrap() += 1);
    app.advance_recovery(&ctx);
    assert!(app.recovery.worker.is_none());
    assert_eq!(*asked.lock().unwrap(), 0);
}

/// A drawing that is opened from a copy is in the store until it is changed: it has no second copy. Its first own copy takes the place of the old one, so that a start offers it once.
#[test]
fn a_recovered_drawing_has_one_copy_in_the_store() {
    let root = Scratch::new("recovered");
    let (app, _ctx, _clock) = with_a_copy(root.path());
    drop(app);
    let clock = crate::clock::Clock::manual();
    let mut app = DiacraftApp::new(blank_session(), None).with_clock(clock.clone()).with_recovery(root.path().to_path_buf());
    let ctx = Context::default();
    app.advance_recovery(&ctx);
    finish(&mut app);
    let record = app.recovery.records[0].clone();
    let old = record.drawing.parent().unwrap().to_path_buf();
    app.recovery_finished(crate::files::recovery::open_copy(root.path(), record));
    let recovered = app.drawings.held().unwrap();
    app.add_drawing(blank_session()).unwrap();
    for _ in 0..3 {
        clock.advance(Duration::from_secs(600));
        write_all(&mut app, &ctx);
    }
    assert_eq!(slots(root.path()), std::slice::from_ref(&old), "the copy it came from holds it");
    app.in_drawing(recovered, drop_one).unwrap();
    clock.advance(Duration::from_secs(600));
    write_all(&mut app, &ctx);
    assert!(app.recovery.cleaning.wait(store::Deadline::after(crate::files::recovery::tests::LONG)));
    let now: Vec<PathBuf> = slots(root.path());
    assert!(now.len() == 1 && now[0] != old, "{now:?}");
}

#[test]
fn a_hidden_character_of_a_drawing_name_is_written_as_an_escape_in_what_is_said_of_a_copy() {
    let why = std::io::Error::other("disk gone");
    let words = NotWritten::of("pl\u{200b}an", &why).words;
    assert!(words.contains("pl\\u{200b}an") && !words.contains('\u{200b}'), "{words}");
}
