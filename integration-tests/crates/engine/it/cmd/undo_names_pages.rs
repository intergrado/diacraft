//! The names of the steps of arranging, pages and the other tabs (the names of masters are), as a program reads them.

use serde_json::{Value, json};

use diacraft_engine::Session;

use crate::{blank_session, run};

/// Runs `id` and answers the name of the step it made; the test fails when it made none.
#[track_caller]
fn named(s: &mut Session, id: &str, params: Value) -> String {
    let steps = s.history().map_or(0, |history| history.undo_len());
    run(s, id, params);
    assert!(s.history().map_or(0, |history| history.undo_len()) > steps, "{id} made no step");
    s.history().and_then(|history| history.next_undo_label()).unwrap_or_default().to_owned()
}

/// Two rectangles that are not in line with each other.
fn two_rectangles() -> (Session, u64, u64) {
    let mut s = blank_session();
    let mut place = |x: f64, y: f64| run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": y}))["id"].as_u64().unwrap();
    let (a, b) = (place(2.0, 4.0), place(6.0, 5.0));
    (s, a, b)
}

#[test]
fn each_align_is_named_by_where_it_puts_the_shapes() {
    let cases = [
        ("left", "Align Left"),
        ("center", "Align Center"),
        ("right", "Align Right"),
        ("top", "Align Top"),
        ("middle", "Align Middle"),
        ("bottom", "Align Bottom"),
    ];
    for (how, name) in cases {
        let (mut s, a, b) = two_rectangles();
        assert_eq!(named(&mut s, "shape.align", json!({"ids": [a, b], "how": how})), name, "{how}");
    }
}

#[test]
fn auto_align_and_space_and_the_page_commands_take_their_read_names() {
    let (mut s, a, b) = two_rectangles();
    // Auto Align & Space lines up shapes that a connector joins.
    run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}));
    assert_eq!(named(&mut s, "shape.autoalign_space", json!({"ids": [a, b]})), "Auto Align and Space");
    assert_eq!(named(&mut s, "page.orientation", json!({"page": 1, "orientation": "portrait"})), "Page Orientation");
    assert_eq!(named(&mut s, "page.ruler_grid", json!({"page": 1, "ruler_zero_x": 1.0, "ruler_zero_y": 1.0, "grid_follows": true})), "Ruler & Grid");
    assert_eq!(named(&mut s, "page.ruler_grid", json!({"page": 1, "ruler_zero_x": 2.0})), "Ruler & Grid", "typed");
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert_eq!(named(&mut s, "theme.variant", json!({"colors": 2})), "Apply Theme Variant");
}

#[test]
fn replace_all_lock_containers_report_and_gantt_chart() {
    let (mut s, a, _) = two_rectangles();
    run(&mut s, "shape.set_text", json!({"id": a, "text": "one one"}));
    assert_eq!(named(&mut s, "edit.replace", json!({"what": "one", "with": "two", "scope": "all"})), "Replace");
    let container = run(&mut s, "container.add", json!({"x": 4, "y": 8}))["id"].as_u64().unwrap();
    assert_eq!(named(&mut s, "container.lock", json!({"ids": [container]})), "Lock Containers", "locked");
    assert_eq!(named(&mut s, "container.lock", json!({"ids": [container]})), "Lock Containers", "unlocked");
    assert_eq!(named(&mut s, "report.run", json!({"report": "inventory", "place": true})), "Report");
    let chart = run(&mut s, "shape.drop", json!({"master": "gantt.gantt-chart-frame", "page": 1, "x": 3, "y": 6}))["id"].as_u64().unwrap();
    let ask = json!({"id": chart, "tasks": 3, "start": "2028-02-01", "finish": "2028-02-15"});
    assert_eq!(named(&mut s, "gantt.chart", ask), "Create Gantt Chart");
}

#[test]
fn protection_callout_and_picture_take_their_read_names() {
    let (mut s, a, b) = two_rectangles();
    assert_eq!(named(&mut s, "shape.protect", json!({"ids": [a], "locks": {"width": true}})), "Protection Properties");
    assert_eq!(named(&mut s, "callout.insert", json!({"ids": [b]})), "Drop Callout", "for a shape");
    assert_eq!(named(&mut s, "callout.insert", json!({"x": 4, "y": 7})), "Drop Callout", "with nothing selected");
    let folder = std::env::temp_dir();
    let png = folder.join(format!("diacraft-undo-names-{}.png", std::process::id()));
    let svg = folder.join(format!("diacraft-undo-names-{}.svg", std::process::id()));
    std::fs::write(&png, crate::draw::pictures::pictures::real_png(8, 8)).unwrap();
    std::fs::write(&svg, "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"8\" height=\"8\"><rect width=\"8\" height=\"8\"/></svg>").unwrap();
    for picture in [png, svg] {
        assert_eq!(named(&mut s, "insert.picture", json!({"path": picture.to_str().unwrap()})), "Insert", "{}", picture.display());
        std::fs::remove_file(&picture).unwrap();
    }
}

#[test]
fn a_paste_is_paste_unless_the_call_names_it() {
    let (mut s, a, _) = two_rectangles();
    run(&mut s, "edit.copy", json!({"ids": [a]}));
    assert_eq!(named(&mut s, "edit.paste", json!({})), "Paste");
    assert_eq!(named(&mut s, "edit.paste", json!({"label": "Paste Special"})), "Paste Special");
}

#[test]
fn masters_are_named_as_the_master_editor_says() {
    let (mut s, a, b) = two_rectangles();
    assert_eq!(named(&mut s, "master.rename", json!({"master": "Rectangle", "name": "Box"})), "Master Properties");
    assert_eq!(named(&mut s, "master.from_shapes", json!({"page": 1, "shapes": [a]})), "Drop On Stencil");
    assert_eq!(named(&mut s, "master.from_shapes", json!({"page": 1, "shapes": [b]})), "Drop On Stencil", "a second");
    assert_eq!(named(&mut s, "master.copy_to", json!({"from": "basic", "masters": ["5-Point Star"]})), "Drop On Stencil");
}

#[test]
fn a_step_of_a_page_change_can_be_named_for_the_key_that_made_it() {
    let mut s = blank_session();
    let second = u32::try_from(run(&mut s, "page.add", json!({"name": "Second"}))["id"].as_u64().unwrap()).unwrap();
    s.note_page_shown_as(1, second, "Next Page");
    assert_eq!(s.history().and_then(|history| history.next_undo_label()), Some("Next Page"));
    s.note_page_shown(second, 1);
    assert_eq!(s.history().and_then(|history| history.next_undo_label()), Some("Go To Page"));
}
