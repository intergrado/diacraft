//! What a window in a page says of a store that is full, forbidden or fails, and of copies that cannot be read: in words, once, and with nothing else stopped.

use diacraft_engine::memory::Budget;
use diacraft_ui_egui::StoreRefusal;
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use super::storage::Storage;
use super::{change, leave_a_copy, pass_the_interval, visit};
use crate::drawings::strip::beside;
use crate::files::recovery_start::{card_open, copies, shapes_on_view};
use crate::support::{Rest, Window, press, run_command};

/// What is said of a drawing for whose copy there is no room.
const FULL: &str = "This browser has no room for a recovery copy of ";

/// What the card says of a copy whose details cannot be read.
const UNREADABLE: &str = "Recovery details unreadable";

/// The details of a copy as a page writes them, of the drawing `title` and written at `saved`.
fn details(title: &str, original: Option<&str>, saved: &str, kind: &str) -> String {
    json!({"title": title, "original": original, "saved": saved, "kind": kind}).to_string()
}

/// The words in the status bar. Those of a time before are gone when the interval has passed, by the window's clock.
fn said(w: &Window) -> String {
    w.state().notice().unwrap_or_default().to_owned()
}

/// Changes the drawing in front, and lets the next copy come. → what the status bar says then.
fn change_and_wait(w: &mut Window, x: f64) -> String {
    change(w, x);
    pass_the_interval(w);
    said(w)
}

/// A store with no room gives up the oldest copy that no page holds, and the write works at the second try. Nobody is told.
#[test]
fn a_full_store_gives_up_its_oldest_free_copy() {
    let storage = Storage::new();
    storage.put("old", Some(details("Old", None, "2026-01-02T09:00:00Z", "drawing")), vec![1]);
    storage.put("older", Some(details("Older", None, "2026-01-01T09:00:00Z", "drawing")), vec![1]);
    storage.set_room(2);
    let (mut w, _page) = visit(&storage);
    assert_eq!(copies(&w), 2);
    press(&mut w, "recovery.later");
    let said = change_and_wait(&mut w, 2.0);
    assert!(!said.contains(FULL), "{said}");
    assert_eq!((storage.writes(), storage.len()), (2, 2));
    assert!(storage.has("old") && !storage.has("older"));
    assert_eq!(copies(&w), 1, "the list has lost its row");
}

/// Where pages hold every copy there is, the window says so once for each drawing, and not at every interval.
#[test]
fn a_store_full_of_held_copies_is_said_once_for_each_drawing() {
    let storage = Storage::new();
    storage.set_room(0);
    let (mut w, _page) = visit(&storage);
    let first = change_and_wait(&mut w, 2.0);
    assert!(first.starts_with(FULL) && first.ends_with("Save it to keep your changes."), "{first}");
    let again = change_and_wait(&mut w, 4.0);
    assert!(!again.contains(FULL), "said already: {again}");
    beside(&mut w);
    let other = change_and_wait(&mut w, 2.0);
    assert!(other.starts_with(FULL), "{other}");
    assert_ne!(other, first, "it names the other drawing");
    let again = change_and_wait(&mut w, 4.0);
    assert!(!again.contains(FULL), "{again}");
    assert_eq!(storage.len(), 0);
}

/// A browser that keeps nothing for the page is told of once in a visit, whatever is open, and is not asked again.
#[test]
fn a_forbidden_store_is_said_once_in_a_visit() {
    let storage = Storage::new();
    storage.refuse_writes(Some(StoreRefusal::Forbidden));
    let (mut w, _page) = visit(&storage);
    let words = "This browser keeps no recovery copies here. Save often.";
    assert_eq!(change_and_wait(&mut w, 2.0), words);
    for _ in 0..2 {
        beside(&mut w);
        let said = change_and_wait(&mut w, 2.0);
        assert!(!said.contains(words), "{said}");
    }
    assert_eq!(storage.writes(), 1);
}

/// Any other failure is said with the browser's reason, once, and the next write may work.
#[test]
fn a_write_that_fails_is_said_once_and_tried_again() {
    let storage = Storage::new();
    storage.refuse_writes(Some(StoreRefusal::Failed("the disk is gone".to_owned())));
    let (mut w, _page) = visit(&storage);
    let said = change_and_wait(&mut w, 2.0);
    assert!(said.starts_with("The recovery copy of ") && said.ends_with(" could not be written: the disk is gone"), "{said}");
    let again = change_and_wait(&mut w, 4.0);
    assert!(!again.contains("could not be written"), "{again}");
    storage.refuse_writes(None);
    change_and_wait(&mut w, 6.0);
    assert_eq!((storage.writes(), storage.len()), (3, 1));
}

/// A drawing for whose copy the memory does not last is too large for one: that is said once, and a copy is made once there is room.
#[test]
fn a_drawing_too_large_for_a_copy_is_said_once() {
    let storage = Storage::new();
    let (mut w, _page) = visit(&storage);
    change(&mut w, 2.0);
    // The process holds all the memory a save may use (each test runs in a process of its own).
    let held = Budget::process().hold(1 << 40);
    pass_the_interval(&mut w);
    let first = said(&w);
    assert!(first.ends_with(" is too large for a recovery copy in the browser. Save it to keep your changes."), "{first}");
    pass_the_interval(&mut w);
    let again = said(&w);
    assert!(!again.contains("too large"), "{again}");
    drop(held);
    pass_the_interval(&mut w);
    assert_eq!((storage.writes(), storage.len()), (1, 1));
}

/// A copy with something wrong stays in the list with words of its own until it is discarded, and the copy beside it opens.
#[test]
fn each_broken_copy_says_what_is_wrong_and_stops_no_other() {
    let source = Storage::new();
    leave_a_copy(&source);
    let (info, drawing) = source.copies().values().map(|copy| (copy.info.clone(), copy.bytes.clone())).next().unwrap();
    let plan = |kind: &str| Some(details("Plan", None, "2026-01-02T09:00:00Z", kind));
    let no_drawing = b"PK\x03\x04 not a drawing".to_vec();
    let refused = |bytes: &[u8]| diacraft_engine::recovery::read_bytes(bytes.to_vec()).err().unwrap();
    let newer = "This copy was made by a newer DiaCraft. Open it there.".to_owned();
    // What is broken, the details, the bytes, what the row says, and the words that Open gets where the drawing does not open.
    let broken = [
        ("no details", None, drawing.clone(), UNREADABLE, None),
        ("details of a megabyte", Some("x".repeat(1 << 20)), drawing.clone(), UNREADABLE, None),
        ("no bytes", plan("drawing"), Vec::new(), "Plan", Some(refused(&[]))),
        ("bytes of no drawing", plan("drawing"), no_drawing.clone(), "Plan", Some(refused(&no_drawing))),
        ("a kind nobody knows", plan("hologram"), drawing.clone(), "Plan", Some(newer)),
    ];
    for (what, details, bytes, row, refusal) in broken {
        let storage = Storage::new();
        storage.put("broken", details, bytes);
        storage.put("good", info.clone(), drawing.clone());
        let (mut w, _page) = visit(&storage);
        assert_eq!(copies(&w), 2, "{what}");
        assert!(w.query_by_label(row).is_some(), "{what}: the row says {row:?}");
        // The good copy is the newer one, so the broken one is the second row.
        press(&mut w, "recovery.open.1");
        w.rest();
        match refusal {
            None => assert_eq!((copies(&w), shapes_on_view(&w)), (1, 1), "{what}: the drawing opens"),
            Some(words) => {
                assert_eq!((copies(&w), shapes_on_view(&w)), (2, 0), "{what}: the copy stays in the list");
                assert!(w.query_by_label_contains(&words).is_some(), "{what}: {words}");
                press(&mut w, "recovery.discard.1");
                w.rest();
                assert_eq!((copies(&w), storage.has("broken")), (1, false), "{what}: Discard takes it away");
            }
        }
        press(&mut w, "recovery.open.0");
        w.rest();
        assert_eq!((copies(&w), shapes_on_view(&w)), (0, 1), "{what}: the other copy opens");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// A copy that another page has taken since the list was made is not opened: the reason is said, and the list is asked for again.
#[test]
fn a_copy_that_another_page_took_leaves_the_list() {
    let storage = Storage::new();
    leave_a_copy(&storage);
    let (mut w, _page) = visit(&storage);
    storage.copies().values_mut().for_each(|copy| copy.holder = Some(u32::MAX));
    press(&mut w, "recovery.open.0");
    w.rest();
    assert_eq!((copies(&w), card_open(&w), shapes_on_view(&w)), (0, false, 0));
    assert_eq!(w.state().notice(), Some("The copy is open in another page."));
    assert_eq!(storage.len(), 1, "it stays with that page");
}

/// A page knows no folders: a row names the file alone, whatever its details hold, and a drawing with no file is Never saved. Later closes the card, and File, Recover opens it again.
#[test]
fn a_row_names_the_file_without_its_folder() {
    let storage = Storage::new();
    for (id, file) in [("a", Some("/home/ana/plans/house.vsdx")), ("b", Some("C:\\plans\\barn.vsdx")), ("c", None)] {
        storage.put(id, Some(details(id, file, "2026-01-02T09:00:00Z", "drawing")), vec![1]);
    }
    let (mut w, _page) = visit(&storage);
    for file in ["house.vsdx — ", "barn.vsdx — ", "Never saved — "] {
        assert!(w.query_by_label_contains(file).is_some(), "{file}");
    }
    assert!(w.query_by_label_contains("plans").is_none(), "no folder is shown");
    press(&mut w, "recovery.later");
    assert!(!card_open(&w));
    run_command(&mut w, "window.recover", json!({}));
    assert!(card_open(&w));
}

/// What a page writes beside a drawing names no folder either.
#[test]
fn the_details_of_a_copy_name_no_folder() {
    let dir = crate::support::TempDir::new("recovery-details");
    let storage = Storage::new();
    let (mut w, _page) = visit(&storage);
    change(&mut w, 2.0);
    run_command(&mut w, "file.save_as", json!({"path": dir.file("plan.diacraft")}));
    change(&mut w, 4.0);
    pass_the_interval(&mut w);
    let info = storage.copies().values().next().and_then(|copy| copy.info.clone()).unwrap();
    let info: Value = serde_json::from_str(&info).unwrap();
    assert_eq!((&info["original"], &info["kind"]), (&json!("plan.diacraft"), &json!("drawing")));
}
