//! The pictures of the shapes of a bundled stencil that is not open, among the results of a search: its file is read beside the window's thread, two files at a time, and a tile is a box
//! until its file has been read.

use diacraft_engine::stencil::{bundled_rows, models_parsed};
use serde_json::json;

use super::search_for;
use crate::edit::text::editing::edit_window_with;
use crate::stencils::stencil_files::reading::HeldReads;
use crate::support::{Rest, Window, run_command};

/// Tall enough that the first tiles of every stencil found are in view.
const TALL: [f32; 2] = [1280.0, 1600.0];
const CHILD: &str = "DIACRAFT_UI_SEARCH_READ_CHILD";

/// Whether this is the process of its own the test `name` runs in; where it is not, runs it in one and fails if it fails. The count of parsed stencils is a total of the process.
fn alone(name: &str) -> bool {
    if std::env::var(CHILD).is_ok_and(|child| child == name) {
        return true;
    }
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &format!("stencils::shape_search::beside::{name}"), "--nocapture", "--test-threads=1"])
        .env(CHILD, name)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success() && stdout.contains("1 passed"), "the child failed:\n{stdout}\n{}", String::from_utf8_lossy(&out.stderr));
    false
}

/// The first shape a search for `words` finds in each bundled stencil: the stencil's id and the master's.
fn found_in(w: &mut Window, words: &str) -> Vec<(String, String)> {
    let answer = w.state_mut().execute("stencil.search", &json!({"text": words})).unwrap();
    let groups = answer["results"].as_array().unwrap().iter();
    let bundled = groups.filter(|group| group["id"].as_str().is_some_and(|id| bundled_rows::find(id).is_some()));
    bundled.map(|group| (group["id"].as_str().unwrap().to_owned(), group["masters"][0]["id"].as_str().unwrap().to_owned())).collect()
}

/// What the tiles of `shapes` were drawn from.
fn art(w: &Window, shapes: &[(String, String)]) -> Vec<Option<&'static str>> {
    shapes.iter().map(|(stencil, master)| w.state().tile_art(Some(stencil), master)).collect()
}

#[test]
fn the_first_picture_of_a_result_is_read_beside_the_window() {
    if !alone("the_first_picture_of_a_result_is_read_beside_the_window") {
        return;
    }
    let held = HeldReads::default();
    let runner = held.runner();
    let mut w = edit_window_with(TALL, |app| app.with_stencil_reads_run_by(runner));
    let parsed = models_parsed();
    search_for(&mut w, "crops");
    assert_eq!(models_parsed(), parsed, "no frame parsed a stencil");
    assert_eq!(held.len(), 2, "two stencils are read at once");
    let found = found_in(&mut w, "crops");
    assert!(found.len() > 2, "more stencils than are read at once: {found:?}");
    assert!(art(&w, &found).iter().all(Option::is_none), "the tiles are boxes: {:?}", art(&w, &found));
    let mut rounds = 0;
    while held.let_go() > 0 {
        w.rest();
        rounds += 1;
        assert!(rounds <= found.len(), "the reads do not end");
    }
    assert!(art(&w, &found).iter().all(|drawn| *drawn == Some("icon")), "and then pictures: {found:?} {:?}", art(&w, &found));
    let read = models_parsed() - parsed;
    assert_eq!(read, u64::try_from(found.len()).unwrap(), "each stencil in view was read once");

    run_command(&mut w, "shapes.search", json!({"text": ""}));
    search_for(&mut w, "crops");
    assert_eq!((held.len(), models_parsed() - parsed), (0, read), "the next search in the same stencils reads nothing");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_new_search_leaves_no_read_waiting() {
    let held = HeldReads::default();
    let runner = held.runner();
    let mut w = edit_window_with(TALL, |app| app.with_stencil_reads_run_by(runner));
    search_for(&mut w, "crops");
    assert_eq!(held.len(), 2);
    run_command(&mut w, "shapes.search", json!({"text": "no shape has this name"}));
    held.let_go();
    w.rest();
    assert_eq!(held.len(), 0, "no other stencil is read: the new search asked for none");
    assert_eq!(w.state().ui_panics(), 0);
}
