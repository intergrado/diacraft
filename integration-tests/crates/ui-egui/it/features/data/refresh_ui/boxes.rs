//! What the boxes of refreshing show and how often they read the drawing: the values of the rows Select Matching Row offers far down a table, the menu
//! of a table that Refresh Data does not list, and the Refresh Data box, which reads the drawing when what it shows changes and not at every frame. All values are invented.

use std::sync::Arc;

use diacraft_ui_egui::work;
use egui::{Event, Modifiers, PointerButton, Pos2, pos2};
use serde_json::json;

use super::{COSTS, Costs, click_on, drawn, enabled, import, painted_texts, refresh, window_of};
use crate::support::{Rest, TempDir, Window, move_to, run_command};

/// `ID,Name,Cost` with `count` rows, row `n` being `n,Item n,n`.
fn table(count: u32) -> String {
    let rows: String = (1..=count).map(|n| format!("{n},Item {n},{n}\n")).collect();
    format!("ID,Name,Cost\n{rows}")
}

#[test]
fn select_matching_row_shows_the_values_of_rows_far_down_a_table() {
    let dir = TempDir::new("refresh-far-rows");
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let set = import(&mut s, &dir, "parts.csv", &table(3_000));
    let mut c = Costs { w: window_of(s), dir, set };
    let shape = c.linked(2.0, 2_400);
    // Row 2900 takes the key of row 2400, so the shape's row cannot be told from it.
    std::fs::write(c.dir.file("parts.csv"), table(3_000).replace("\n2900,Item 2900,2900\n", "\n2400,Spare,7\n")).unwrap();
    c.refresh_all();
    let listed = refresh(&c.w)["conflicts"]["listed"].clone();
    assert_eq!((listed[0]["kind"].clone(), listed[0]["rows"].clone()), (json!("repeated_row"), json!([2_400, 3_001])), "{listed}");
    c.cmd("window.selectMatchingRow", json!({"set": set, "shape": shape, "page": 1}));
    c.w.rest();
    let texts = painted_texts(&c.w);
    for words in ["Row 2400: 2400, Item 2400, 2400", "Row 3001: 2400, Spare, 7"] {
        assert!(texts.iter().any(|t| t == words), "{words} is not among {texts:?}");
    }
}

/// A right press and release at `at`.
fn right_click(w: &mut Window, at: Pos2) {
    for _ in 0..3 {
        move_to(w, at);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos: at, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

/// The pointer comes to rest on `at`, long enough for a tooltip.
fn rest_at(w: &mut Window, at: Pos2) {
    move_to(w, pos2(640.0, 300.0));
    for _ in 0..3 {
        w.step();
    }
    move_to(w, at);
    for _ in 0..120 {
        w.step();
    }
}

#[test]
fn a_table_left_out_of_refresh_data_has_its_menu_entry_greyed_and_says_why() {
    let dir = TempDir::new("refresh-left-out");
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let set = import(&mut s, &dir, "costs.csv", COSTS);
    // `Options` bit 2, which a file gives a data set that Refresh Data does not list.
    s.edit("test: not listed", |doc| {
        Arc::make_mut(&mut doc.data_sets).get_mut(set).unwrap().settings_mut().options |= 2;
        Ok(())
    })
    .unwrap();
    let mut w = window_of(s);
    run_command(&mut w, "window.externalData", json!({"shown": true}));
    w.rest();
    let line = drawn(&w, "externaldata.line.1").rect.center();
    right_click(&mut w, line);
    assert!(!enabled(&w, "externaldata.rowmenu.refresh"), "Refresh Data... would do nothing but a notice");
    assert!(enabled(&w, "externaldata.rowmenu.configure_refresh"), "how it refreshes can still be set");
    let entry = drawn(&w, "externaldata.rowmenu.refresh").rect.center();
    rest_at(&mut w, entry);
    let tip = "This table is not in the Refresh Data list.";
    assert!(painted_texts(&w).iter().any(|t| t == tip), "{:?}", painted_texts(&w));
    let why = w.state_mut().execute("window.refreshData", &json!({"set": set})).unwrap_err().to_string();
    assert!(why.contains("no data set listed in Refresh Data has id 1"), "{why}");
}

/// The rows of the list as the window says them: each `(name, last refreshed)`.
fn listed_rows(w: &Window) -> Vec<(String, String)> {
    let sets = refresh(w)["dialog"]["sets"].clone();
    let text = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_owned();
    sets.as_array().unwrap().iter().map(|s| (text(&s["name"]), text(&s["lastRefreshed"]))).collect()
}

fn thirty_frames(w: &mut Window) {
    for _ in 0..30 {
        w.step();
    }
}

#[test]
fn the_box_reads_the_drawing_when_what_it_shows_changes_and_not_at_every_frame() {
    let dir = TempDir::new("refresh-reads");
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let set = import(&mut s, &dir, "costs.csv", COSTS);
    s.edit("test: last read long ago", |doc| {
        Arc::make_mut(&mut doc.data_sets).get_mut(set).unwrap().settings_mut().time_refreshed = Some(Arc::from("2020-01-02T03:04:05"));
        Ok(())
    })
    .unwrap();
    let mut c = Costs { w: window_of(s), dir, set };
    work::reset();
    c.cmd("window.refreshData", json!({}));
    thirty_frames(&mut c.w);
    assert_eq!(work::work().refresh_line_reads, 1, "the box was open for 30 frames and nothing changed");
    assert_eq!(listed_rows(&c.w), [("costs".to_owned(), "2020-01-02 03:04 UTC".to_owned())]);
    assert!(painted_texts(&c.w).iter().any(|t| t == "2020-01-02 03:04 UTC"));

    c.refresh_all();
    thirty_frames(&mut c.w);
    assert_eq!(work::work().refresh_line_reads, 2, "the refresh ended: read once more");
    let shown = listed_rows(&c.w)[0].1.clone();
    assert!(shown.ends_with(" UTC") && !shown.starts_with("2020"), "{shown}");
    assert!(painted_texts(&c.w).contains(&shown), "the new time is painted");

    // A change of the drawing under the box.
    c.cmd("data.set", json!({"set": set, "rename": "Prices"}));
    thirty_frames(&mut c.w);
    assert_eq!(work::work().refresh_line_reads, 3);
    assert_eq!(listed_rows(&c.w)[0].0, "Prices");
    // The box's own box of the drawing, which is no step of Undo and moves no revision: ticked by its press and unticked by a command.
    click_on(&mut c.w, "refreshdata.show_on_open");
    thirty_frames(&mut c.w);
    assert_eq!(refresh(&c.w)["dialog"]["showOnOpen"], json!(true));
    run_command(&mut c.w, "data.view", json!({"refresh_on_open": false}));
    thirty_frames(&mut c.w);
    assert_eq!(refresh(&c.w)["dialog"]["showOnOpen"], json!(false));
    assert_eq!(work::work().refresh_line_reads, 5);
}
