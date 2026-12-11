//! In the window: Review > Reports > Shape Reports opens DiaCraft's Reports dialog; Run places the chosen report's
//! table on the page on view as one undo step and selects it; a report that matches nothing says so in the dialog and changes nothing; Close and
//! Escape change nothing. A drop of a report master's tile places the table at the drop point, or says in the status bar that nothing matched.
//! The shapes come from the tests' own fixture family (`stencil::synthetic::reports`), installed on the test's thread before the window is made.

use diacraft_engine::stencil::synthetic::{Installed, reports};
use egui::{Key, Modifiers};
use serde_json::{Value, json};

use crate::editing::{drag_tile_to, edit_window, key, shape_ids};
use crate::support::{Rest, Window, press, run_command};

fn window_with_fixtures() -> (Installed, Window) {
    let held = reports::install();
    let w = edit_window([1400.0, 900.0]);
    (held, w)
}

fn chosen(w: &Window) -> Value {
    w.state().window_state()["shapeReports"].clone()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn page(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

/// A shape of the fixture family dropped by the command, with a Shape Data value set: its `ID`.
fn dropped_with(w: &mut Window, master: &str, row: &str, value: &str, x: f64) -> u32 {
    let page = page(w);
    let made = w.state_mut().execute("shape.drop", &json!({"master": master, "page": page, "x": x, "y": 2.0})).unwrap();
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    w.state_mut().execute("shapedata.set", &json!({"id": id, "row": row, "value": value})).unwrap();
    w.rest();
    id
}

fn open_from_ribbon(w: &mut Window) {
    run_command(w, "window.tab", json!({"tab": "Review"}));
    assert!(chosen(w).is_null(), "closed to begin with");
    let control = w.state().element("ribbon.Review.ShapeReports").expect("Shape Reports is drawn").clone();
    assert!(control.enabled, "Shape Reports works with a drawing open");
    press(w, "ribbon.Review.ShapeReports");
    w.rest();
}

#[test]
fn shape_reports_opens_the_dialog_with_the_built_in_reports_and_changes_nothing() {
    let (_held, mut w) = window_with_fixtures();
    let revision = w.state().session().revision();
    open_from_ribbon(&mut w);
    assert_eq!(chosen(&w), "door-schedule", "the first report is chosen");
    let mut tops = Vec::new();
    for r in diacraft_engine::report::REPORTS {
        let e = w.state().element(&format!("reports.item.{}", r.id)).unwrap_or_else(|| panic!("{} is not listed", r.id)).clone();
        tops.push(e.rect.min.y);
    }
    assert!(tops.windows(2).all(|p| p[0] < p[1]), "listed in order: {tops:?}");
    for name in ["reports.description", "reports.columns", "reports.run", "reports.close"] {
        assert!(w.state().element(name).is_some(), "{name} is drawn");
    }
    // A click on another report chooses it.
    press(&mut w, "reports.item.valve-list");
    w.rest();
    assert_eq!(chosen(&w), "valve-list");
    // Close changes nothing, nor does Escape.
    press(&mut w, "reports.close");
    w.rest();
    assert!(chosen(&w).is_null());
    run_command(&mut w, "window.shapeReports", json!({"report": "Space report"}));
    assert_eq!(chosen(&w), "space-report", "the command chooses a report by its name");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(chosen(&w).is_null(), "Escape is Close");
    run_command(&mut w, "window.shapeReports", json!({}));
    run_command(&mut w, "window.shapeReports", json!({"close": true}));
    assert!(chosen(&w).is_null(), "the command closes it");
    assert!(w.state_mut().execute("window.shapeReports", &json!({"report": "no such report"})).is_err());
    assert_eq!(w.state().session().revision(), revision, "the drawing was never touched");
}

#[test]
fn run_places_the_chosen_reports_table_and_selects_it() {
    let (_held, mut w) = window_with_fixtures();
    dropped_with(&mut w, reports::VESSEL, "Description", "V1", 2.0);
    let steps = undo_steps(&w);
    let shapes = shape_ids(&w).len();
    open_from_ribbon(&mut w);
    press(&mut w, "reports.item.equipment-list");
    w.rest();
    press(&mut w, "reports.run");
    w.rest();
    assert!(chosen(&w).is_null(), "the dialog closes once the table is placed");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), shapes + 1, "the table is added");
    let table = *ids.last().unwrap();
    assert_eq!(w.state().window_state()["selection"], json!([table]), "the table is selected");
    assert!(w.state().notice().is_some_and(|n| n.contains("Equipment list")), "{:?}", w.state().notice());
    // Undo takes it away.
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(shape_ids(&w).len(), shapes);
}

#[test]
fn run_of_a_report_that_matches_nothing_says_so_and_changes_nothing() {
    let (_held, mut w) = window_with_fixtures();
    let revision = w.state().session().revision();
    open_from_ribbon(&mut w);
    press(&mut w, "reports.item.pipeline-list");
    w.rest();
    press(&mut w, "reports.run");
    w.rest();
    assert_eq!(chosen(&w), "pipeline-list", "the dialog stays open");
    let said = w.state().window_state()["shapeReportsMessage"].as_str().unwrap_or_default().to_owned();
    assert!(said.contains("Pipeline list"), "{said}");
    assert!(w.state().element("reports.message").is_some());
    assert_eq!(w.state().session().revision(), revision, "nothing changed");
}

#[test]
fn a_drop_of_a_report_master_tile_places_the_table_or_says_nothing_matched() {
    let _held = reports::install();
    // Tall enough that every tile of the fixture stencil is in view.
    let mut w = edit_window([1400.0, 1600.0]);
    w.state_mut().execute("stencil.open", &json!({"id": reports::STENCIL})).unwrap();
    assert!(w.state_mut().show_stencil(reports::STENCIL));
    w.rest();
    for tile in ["shapes.tile.Fixture Pipeline list", "shapes.tile.Fixture Valve list"] {
        let rect = w.state().element(tile).unwrap_or_else(|| panic!("{tile} is drawn")).rect;
        assert!(rect.max.y < 1600.0, "{tile} is in view: {rect:?}");
    }
    // Nothing of the class: the status bar says so and the page is as it was.
    let revision = w.state().session().revision();
    let before = shape_ids(&w);
    drag_tile_to(&mut w, "Fixture Pipeline list", 6.0, 4.0);
    assert_eq!(shape_ids(&w), before);
    assert_eq!(w.state().session().revision(), revision);
    assert!(w.state().notice().is_some_and(|n| n.contains("Pipeline list")), "{:?}", w.state().notice());
    // A valve on the page: the drop places the table where it fell, and nothing else.
    dropped_with(&mut w, reports::VALVE, "Description", "Gate", 2.0);
    let before = shape_ids(&w);
    let steps = undo_steps(&w);
    drag_tile_to(&mut w, "Fixture Valve list", 6.0, 4.0);
    let after = shape_ids(&w);
    let journal: Vec<_> = w.state().session().journal().iter().rev().take(3).cloned().collect();
    assert_eq!(after.len(), before.len() + 1, "the table alone: notice {:?}, journal {journal:?}", w.state().notice());
    assert_eq!(undo_steps(&w), steps + 1);
    let table = *after.last().unwrap();
    let frame = crate::editing::frame_of(&w, table);
    let centre = (frame.0 + frame.2 / 2.0, frame.1 + frame.3 / 2.0);
    assert!((centre.0 - 6.0).abs() < 0.3 && (centre.1 - 4.0).abs() < 0.3, "at the drop point: {centre:?}");
}
