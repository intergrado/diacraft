//! The recovery copies of several drawings: each with changes has one, whichever is in front, and after a crash each is offered again and opens in a tab of its own. The stores are folders
//! of the test, and the interval passes when the test says so (`files/recovery_start.rs`).

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use diacraft_engine::Session;
use diacraft_ui_egui::start_session;
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::files::recovery_start::{card_open, close_the_window, copies, copies_on_disk, let_the_interval_pass, shapes_on_view, start};
use crate::support::{Rest, TempDir, Window, press, run_command};

/// A window with a drawing for each of `names`, saved in `own` under that name and then changed: the first has two shapes, and each next one shape more. The last is in front.
fn changed_drawings(root: &Path, own: &TempDir, names: &[&str]) -> Window {
    let mut w = start(root);
    for (at, name) in names.iter().enumerate() {
        if at > 0 {
            beside(&mut w, start_session());
        }
        drop_one(&mut w);
        run_command(&mut w, "file.save_as", json!({"path": own.file(name)}));
        for _ in 0..=at {
            drop_one(&mut w);
        }
    }
    w
}

fn beside(w: &mut Window, session: Session) {
    w.state_mut().open_beside(session).unwrap();
    w.rest();
}

fn drop_one(w: &mut Window) {
    run_command(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0}));
}

/// The window ends, and its locks with it. With no question answered before, it ends as `app.quit` ends it.
fn end(mut w: Window) {
    eframe::App::on_exit(w.state_mut());
    drop(w);
}

fn drawings(w: &Window) -> Vec<Value> {
    w.state().window_state()["drawings"]["list"].as_array().unwrap().clone()
}

/// The names of the open drawings in the order of the row.
fn titles(w: &Window) -> Vec<String> {
    drawings(w).iter().map(|drawing| drawing["title"].as_str().unwrap().to_owned()).collect()
}

/// Brings the drawing named `title` to the front.
fn show(w: &mut Window, title: &str) {
    let drawing = drawings(w).into_iter().find(|drawing| drawing["title"] == title).unwrap_or_else(|| panic!("no drawing {title} is open"));
    run_command(w, "window.showView", json!({"view": drawing["views"][0]}));
}

/// The folder of the copy in `root` of the drawing named `title`, and the count of shapes in what it holds.
fn copy_of(root: &Path, title: &str) -> Option<(PathBuf, usize)> {
    std::fs::read_dir(root).unwrap().flatten().map(|entry| entry.path()).find_map(|slot| {
        let pair = [("drawing.json", "drawing.diacraft"), ("drawing-next.json", "drawing-next.diacraft")];
        pair.iter().find_map(|(info, drawing)| {
            let info: Value = serde_json::from_slice(&std::fs::read(slot.join(info)).ok()?).unwrap();
            let mut read = Session::new();
            (info["title"] == title).then(|| read.execute("file.open", &json!({"path": slot.join(drawing)})).unwrap())?;
            Some((slot.clone(), read.document().unwrap().first_foreground_page().unwrap().shapes.len()))
        })
    })
}

/// Every file of the store with the time it was written.
fn files(root: &Path) -> Vec<(PathBuf, SystemTime)> {
    let slots = std::fs::read_dir(root).unwrap().flatten().filter(|entry| entry.file_type().unwrap().is_dir());
    let files = slots.flat_map(|slot| std::fs::read_dir(slot.path()).unwrap().flatten());
    let mut found: Vec<_> = files.map(|file| (file.path(), file.metadata().unwrap().modified().unwrap())).collect();
    found.sort();
    found
}

/// Three drawings with changes, and the program ends with no question: the next start offers three, each opens in a tab of its own with three presses in one card, and saving each empties
/// the store.
#[test]
fn three_changed_drawings_are_three_copies_and_three_rows() {
    let (root, own) = (TempDir::new("tabs-three"), TempDir::new("tabs-three-own"));
    let names = ["alpha.diacraft", "beta.diacraft", "gamma.diacraft"];
    let mut w = changed_drawings(root.path(), &own, &names);
    let_the_interval_pass(&mut w);
    assert_eq!(copies_on_disk(root.path()), 3, "each drawing has a copy");
    end(w);

    let mut w = start(root.path());
    assert_eq!((copies(&w), card_open(&w)), (3, true));
    let rows: Vec<bool> = names.iter().map(|name| w.query_by_label(name).is_some()).collect();
    assert_eq!(rows, [true; 3], "a row for each, by its name");
    for left in [2, 1, 0] {
        press(&mut w, "recovery.open.0");
        w.rest();
        assert_eq!((copies(&w), card_open(&w)), (left, left > 0), "the card stays for the copies that are left");
    }
    let mut open = titles(&w);
    open.sort();
    assert_eq!(open, ["alpha.diacraft (Recovered)", "beta.diacraft (Recovered)", "gamma.diacraft (Recovered)"], "and no blank drawing beside them");
    assert_eq!(copies_on_disk(root.path()), 3, "each is still in the store, once");
    for (at, name) in names.iter().enumerate() {
        show(&mut w, &format!("{name} (Recovered)"));
        assert_eq!(shapes_on_view(&w), at + 2, "{name}");
        assert!(w.state().is_dirty() && w.state().session().path().is_none(), "{name} is unsaved and has no file");
        run_command(&mut w, "file.save_as", json!({"path": own.file(&format!("kept-{name}"))}));
    }
    assert_eq!(copies_on_disk(root.path()), 0, "the store is empty");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn saving_one_drawing_retires_its_copy_alone() {
    let (root, own) = (TempDir::new("tabs-save"), TempDir::new("tabs-save-own"));
    let mut w = changed_drawings(root.path(), &own, &["alpha.diacraft", "beta.diacraft", "gamma.diacraft"]);
    let_the_interval_pass(&mut w);
    show(&mut w, "beta.diacraft");
    run_command(&mut w, "file.save", json!({}));
    assert_eq!(copies_on_disk(root.path()), 2);
    assert_eq!(copy_of(root.path(), "beta.diacraft"), None);
    end(w);
    assert_eq!(copies(&start(root.path())), 2, "the two with changes are offered");
}

/// A drawing that goes to the back is written at once, and stands: nothing of the store is written again while nobody changes it.
#[test]
fn a_hidden_drawing_is_written_once_and_not_again() {
    let (root, own) = (TempDir::new("tabs-hidden"), TempDir::new("tabs-hidden-own"));
    let mut w = changed_drawings(root.path(), &own, &["alpha.diacraft"]);
    assert_eq!(copies_on_disk(root.path()), 0, "no interval has passed");
    beside(&mut w, start_session());
    assert_eq!(copy_of(root.path(), "alpha.diacraft").map(|(_, shapes)| shapes), Some(2), "it is written as it went to the back");
    let before = files(root.path());
    for _ in 0..10 {
        let_the_interval_pass(&mut w);
    }
    assert_eq!(files(root.path()), before);
}

/// A drawing nobody sees is changed by a program: its copy follows, no sooner than an interval after the last, and stands again.
#[test]
fn a_program_s_edit_of_a_hidden_drawing_is_written() {
    let (root, own) = (TempDir::new("tabs-program"), TempDir::new("tabs-program-own"));
    let mut w = changed_drawings(root.path(), &own, &["alpha.diacraft"]);
    let first = u32::try_from(drawings(&w)[0]["drawing"].as_u64().unwrap()).unwrap();
    beside(&mut w, start_session());
    let shapes = |root: &TempDir| copy_of(root.path(), "alpha.diacraft").map(|(_, shapes)| shapes);
    assert_eq!(shapes(&root), Some(2));
    let params = json!({"master": "rectangle", "page": 1, "x": 5.0, "y": 5.0});
    w.state_mut().execute_behind(first, "shape.drop", &params).unwrap();
    let_the_interval_pass(&mut w);
    assert_eq!(shapes(&root), Some(3));
    let before = files(root.path());
    let_the_interval_pass(&mut w);
    assert_eq!(files(root.path()), before);
    // The last copy is an interval old: the next change is written at once.
    w.state_mut().execute_behind(first, "shape.drop", &params).unwrap();
    w.rest();
    assert_eq!(shapes(&root), Some(4));
}

/// A drawing that was saved, went to the back and is changed there by a program has no copy yet: it gets one at once.
#[test]
fn a_program_s_first_edit_of_a_hidden_drawing_is_written_at_once() {
    let root = TempDir::new("tabs-first-edit");
    let mut w = start(root.path());
    let first = u32::try_from(drawings(&w)[0]["drawing"].as_u64().unwrap()).unwrap();
    beside(&mut w, start_session());
    let_the_interval_pass(&mut w);
    assert_eq!(copies_on_disk(root.path()), 0, "a drawing with no changes has no copy");
    w.state_mut().execute_behind(first, "shape.drop", &json!({"master": "rectangle", "page": 1, "x": 5.0, "y": 5.0})).unwrap();
    w.rest();
    assert_eq!(copy_of(root.path(), "Drawing1").map(|(_, shapes)| shapes), Some(1));
}

#[test]
fn closing_one_tab_with_dont_save_takes_its_copy_away_and_leaves_the_others() {
    let (root, own) = (TempDir::new("tabs-close"), TempDir::new("tabs-close-own"));
    let mut w = changed_drawings(root.path(), &own, &["alpha.diacraft", "beta.diacraft", "gamma.diacraft"]);
    // With no version kept, a drawing that is let go leaves no folder.
    run_command(&mut w, "window.keepLastVersion", json!({"on": false}));
    let_the_interval_pass(&mut w);
    let beta = drawings(&w)[1]["drawing"].clone();
    run_command(&mut w, "window.closeDrawing", json!({"drawing": beta, "discard": true}));
    assert_eq!((copies_on_disk(root.path()), copy_of(root.path(), "beta.diacraft")), (2, None), "one that is behind");
    let gamma = drawings(&w)[1]["drawing"].clone();
    run_command(&mut w, "window.closeDrawing", json!({"drawing": gamma, "discard": true}));
    assert_eq!((copies_on_disk(root.path()), copy_of(root.path(), "gamma.diacraft")), (1, None), "and the one in front");
    end(w);
    assert_eq!(copies(&start(root.path())), 1, "the one that was open is offered");
}

/// The program is closed and each of its drawings is asked about: Don't Save lets the copy of each go, the one that went to the back after its answer too.
#[test]
fn dont_save_to_each_drawing_at_the_close_empties_the_store() {
    let (root, own) = (TempDir::new("tabs-answered"), TempDir::new("tabs-answered-own"));
    let mut w = changed_drawings(root.path(), &own, &["alpha.diacraft", "beta.diacraft"]);
    run_command(&mut w, "window.keepLastVersion", json!({"on": false}));
    let_the_interval_pass(&mut w);
    close_the_window(&mut w);
    w.rest();
    for name in ["beta.diacraft", "alpha.diacraft"] {
        assert!(w.query_by_label_contains(&format!("save changes to {name}")).is_some(), "{name} is asked about");
        press(&mut w, "prompt.dont_save");
        w.rest();
    }
    assert_eq!(copies_on_disk(root.path()), 2, "nothing is thrown away before the window ends");
    end(w);
    assert_eq!(copies_on_disk(root.path()), 0);
}

/// The write of one drawing fails (here a folder stands where its file is staged): the notice names it, the next is written all the same, and the notice comes once.
#[test]
fn a_write_that_fails_for_one_drawing_is_said_with_its_name_and_the_next_is_written() {
    let (root, own) = (TempDir::new("tabs-fails"), TempDir::new("tabs-fails-own"));
    let mut w = changed_drawings(root.path(), &own, &["alpha.diacraft", "beta.diacraft"]);
    let_the_interval_pass(&mut w);
    let (slot, _) = copy_of(root.path(), "beta.diacraft").expect("the one in front has a copy");
    std::fs::create_dir(slot.join("pending.diacraft")).unwrap();
    let alpha = u32::try_from(drawings(&w)[0]["drawing"].as_u64().unwrap()).unwrap();
    drop_one(&mut w);
    w.state_mut().execute_behind(alpha, "shape.drop", &json!({"master": "rectangle", "page": 1, "x": 5.0, "y": 5.0})).unwrap();
    let_the_interval_pass(&mut w);
    let said = w.state().notice().unwrap_or_default().to_owned();
    assert!(said.starts_with("The recovery copy of beta.diacraft could not be written: "), "{said}");
    assert_eq!(copy_of(root.path(), "alpha.diacraft").map(|(_, shapes)| shapes), Some(3), "the next was written");
    assert_eq!(copy_of(root.path(), "beta.diacraft").map(|(_, shapes)| shapes), Some(3), "and the last good copy of the other stays");
    // The notice goes in its time, and the next failure for the same reason brings none.
    let_the_interval_pass(&mut w);
    let_the_interval_pass(&mut w);
    assert_eq!(w.state().notice(), None);
    std::fs::remove_dir(slot.join("pending.diacraft")).unwrap();
    let_the_interval_pass(&mut w);
    assert_eq!(copy_of(root.path(), "beta.diacraft").map(|(_, shapes)| shapes), Some(4), "it is tried at every interval");
}

/// A window whose drawing has unsaved changes opens a copy beside it: the drawing stays as it is, and the start's drawing that nobody touched is the only one that gives way.
#[test]
fn a_copy_opens_beside_a_drawing_with_changes() {
    let (root, own) = (TempDir::new("tabs-beside"), TempDir::new("tabs-beside-own"));
    let mut w = changed_drawings(root.path(), &own, &["alpha.diacraft"]);
    let_the_interval_pass(&mut w);
    end(w);
    let mut w = start(root.path());
    w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 4.0})).unwrap();
    w.rest();
    assert!(w.state().element("recovery.open.0").unwrap().enabled, "changes on view do not stop Open");
    press(&mut w, "recovery.open.0");
    w.rest();
    assert_eq!(titles(&w), ["Drawing1", "alpha.diacraft (Recovered)"]);
    assert_eq!((shapes_on_view(&w), w.state().is_dirty()), (2, true), "the copy is in front");
    show(&mut w, "Drawing1");
    assert_eq!((shapes_on_view(&w), w.state().is_dirty()), (1, true), "and the drawing that was there has its change");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The same with a master window of the drawing in front: the copy cannot take the drawing's place, and need not. The master window stays open with its changes.
#[test]
fn a_copy_opens_beside_a_drawing_with_a_master_window() {
    let (root, own) = (TempDir::new("tabs-master"), TempDir::new("tabs-master-own"));
    let mut w = changed_drawings(root.path(), &own, &["alpha.diacraft"]);
    let_the_interval_pass(&mut w);
    end(w);
    let mut w = start(root.path());
    press(&mut w, "recovery.later");
    drop_one(&mut w);
    let master = w.state().session().document().and_then(|doc| doc.masters.iter().next().map(|master| master.id)).expect("a master");
    run_command(&mut w, "master.edit", json!({"master": master}));
    let shape = w.state().session().document().unwrap().pages.iter().next().unwrap().shapes.iter().next().unwrap().id;
    run_command(&mut w, "sheet.set_cell", json!({"id": shape, "page": 1, "cell": "FillForegnd", "formula": "4"}));
    let named = w.state().display_name();
    run_command(&mut w, "window.recover", json!({}));
    press(&mut w, "recovery.open.0");
    w.rest();
    assert_eq!(titles(&w), ["Drawing1", "alpha.diacraft (Recovered)"]);
    run_command(&mut w, "window.closeDrawing", json!({"discard": true}));
    assert_eq!(titles(&w), ["Drawing1"]);
    assert_eq!(
        (w.state().display_name(), w.state().session().is_dirty()),
        (named, true),
        "the master window is in front of its drawing, with its change"
    );
    assert_eq!(w.state().ui_panics(), 0);
}

/// Twenty drawings are the most: the copy past them stays in the card, which says why.
#[test]
fn a_copy_past_the_most_drawings_stays_in_the_card() {
    let (root, own) = (TempDir::new("tabs-most"), TempDir::new("tabs-most-own"));
    let mut w = changed_drawings(root.path(), &own, &["alpha.diacraft"]);
    let_the_interval_pass(&mut w);
    end(w);
    let mut w = start(root.path());
    press(&mut w, "recovery.later");
    drop_one(&mut w);
    for _ in 1..20 {
        w.state_mut().open_beside(start_session()).unwrap();
    }
    run_command(&mut w, "window.recover", json!({}));
    press(&mut w, "recovery.open.0");
    w.rest();
    assert_eq!((copies(&w), card_open(&w), titles(&w).len()), (1, true, 20));
    assert!(w.query_by_label("20 drawings are open. Close one to open another.").is_some(), "the card says why");
}

/// A drawing whose Refresh Data box shows when it is opened: the card waits behind the box, and goes on with the copies that are left once it is answered.
#[test]
fn the_card_waits_for_a_box_of_the_drawing_it_opened() {
    let (root, own) = (TempDir::new("tabs-refresh"), TempDir::new("tabs-refresh-own"));
    let mut w = changed_drawings(root.path(), &own, &["alpha.diacraft"]);
    std::fs::write(own.file("costs.csv"), "ID,Cost\n1,20\n").unwrap();
    let mut linked = start_session();
    linked.execute("data.import", &json!({"kind": "csv", "path": own.file("costs.csv"), "key": ["ID"]})).unwrap();
    linked.execute("data.view", &json!({"refresh_on_open": true})).unwrap();
    beside(&mut w, linked);
    let_the_interval_pass(&mut w);
    end(w);

    let mut w = start(root.path());
    assert_eq!(copies(&w), 2);
    // The newest copy is first, that of the drawing with the data.
    press(&mut w, "recovery.open.0");
    w.rest();
    assert!(w.state().element("refreshdata.close").is_some(), "the box is up");
    assert!(w.state().element("recovery.later").is_none(), "and the card is not over it");
    press(&mut w, "refreshdata.close");
    w.rest();
    press(&mut w, "recovery.open.0");
    w.rest();
    assert_eq!(titles(&w), ["Drawing2 (Recovered)", "alpha.diacraft (Recovered)"]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// Three rounds of recover, change and lose, for drawings in front and behind, with a file and without: each comes back with its name and the word once, and its copy and the card
/// keep the name without it.
#[test]
fn a_drawing_recovered_again_and_again_says_so_once() {
    let (root, own) = (TempDir::new("tabs-again"), TempDir::new("tabs-again-own"));
    let mut w = start(root.path());
    drop_one(&mut w);
    beside(&mut w, start_session());
    drop_one(&mut w);
    run_command(&mut w, "file.save_as", json!({"path": own.file("alpha.diacraft")}));
    drop_one(&mut w);
    beside(&mut w, start_session());
    drop_one(&mut w);
    let mut plain = titles(&w);
    plain.sort();
    let told: Vec<String> = plain.iter().map(|name| format!("{name} (Recovered)")).collect();
    for round in 1..=3 {
        let_the_interval_pass(&mut w);
        let kept = plain.iter().filter(|name| copy_of(root.path(), name).is_some()).count();
        assert_eq!(kept, 3, "round {round}: each copy keeps the name without the word, of {plain:?}");
        end(w);
        w = start(root.path());
        assert_eq!(copies(&w), 3, "round {round}");
        assert!(told.iter().all(|name| w.query_all_by_label(name).next().is_none()), "round {round}: the card names each drawing without the word");
        for _ in 0..3 {
            press(&mut w, "recovery.open.0");
            w.rest();
        }
        let mut open = titles(&w);
        open.sort();
        assert_eq!(open, told, "round {round}");
        for name in &told {
            show(&mut w, name);
            drop_one(&mut w);
        }
    }
    assert_eq!(w.state().ui_panics(), 0);
}
