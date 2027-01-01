//! Drops at an edge that grows the page, with Auto Size on: the drop still sees what it was let go on, and the page grows with its own place carried.

use diacraft_doc::{CellName, Owner, RowKey, SectionKey};
use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use serde_json::{Value, json};

use crate::{run, snapshot};

fn new_drawing() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    run(&mut s, "page.orientation", json!({"orientation": "landscape"}));
    s
}

fn new_drawing_at_twelve_to_one() -> Session {
    let mut s = new_drawing();
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "drawing": 12.0}));
    s
}

fn page_size(s: &mut Session) -> (f64, f64) {
    let setup = run(s, "page.setup", json!({}));
    (setup["width"].as_f64().unwrap(), setup["height"].as_f64().unwrap())
}

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn drop_at(s: &mut Session, master: &str, x: f64, y: f64) -> Value {
    run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y}))
}

fn drop_from(s: &mut Session, stencil: &str, master: &str, x: f64, y: f64) -> Value {
    run(s, "shape.drop", json!({"stencil": stencil, "master": master, "page": 1, "x": x, "y": y}))
}

fn cell_value(s: &mut Session, id: u32, cell: &str) -> Value {
    run(s, "sheet.cell", json!({"id": id, "page": 1, "cell": cell}))["value"].clone()
}

fn cell_number(s: &mut Session, id: u32, cell: &str) -> f64 {
    cell_value(s, id, cell).as_f64().unwrap()
}

fn day_text(s: &mut Session, id: u32, cell: &str) -> String {
    cell_value(s, id, cell).as_str().unwrap_or_default().chars().take(10).collect()
}

fn named(s: &mut Session, id: u32, row: &str) -> u32 {
    let value = cell_value(s, id, &format!("User.{row}")).as_f64().unwrap_or_default();
    format!("{value}").parse().unwrap_or_default()
}

fn first_day_centre(s: &Session, calendar: u32) -> (f64, f64) {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), calendar).unwrap();
    let group = doc.shape(&at).unwrap();
    let (id, _) = group
        .children
        .iter()
        .filter_map(|member| {
            let serial = member
                .sheet
                .section(&SectionKey::new("User", None))
                .and_then(|section| section.row(&RowKey::name("CalDay"))?.cells.get(&CellName::new("Value"))?.value.as_ref()?.number())?;
            Some((member.id, serial))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap();
    let corners = shape_corners(doc, 1, id).unwrap();
    let x = corners.iter().map(|p| p.0).sum::<f64>() / 4.0;
    let y = corners.iter().map(|p| p.1).sum::<f64>() / 4.0;
    (x, y)
}

fn calendar_at(s: &mut Session, x: f64) -> u32 {
    let id = id_of(&drop_at(s, "calendar.month", x, 4.0));
    run(s, "calendar.configure", json!({"id": id, "page": 1, "month": 2, "year": 2027, "first_weekday": "monday"}));
    id
}

fn timeline_at(s: &mut Session, x: f64) -> u32 {
    let id = id_of(&drop_at(s, "timeline.block-timeline", x, 4.0));
    run(s, "timeline.configure", json!({"id": id, "page": 1, "start": "2027-01-04", "finish": "2027-03-01"}));
    id
}

fn pipeline_between(s: &mut Session, from: f64, to: f64) -> u32 {
    let id = id_of(&drop_from(s, "pe-pipelines", "pe-pipelines.major-pipeline", 5.5, 4.0));
    run(s, "connector.style", json!({"ids": [id], "style": "straight"}));
    for (end, x) in [("begin", from), ("end", to)] {
        run(s, "connector.reconnect", json!({"id": id, "end": end, "page": 1, "target": {"x": x, "y": 4.0}}));
    }
    id
}

fn drain_pipe_between(s: &mut Session, from: f64, to: f64) -> u32 {
    let id = id_of(&drop_at(s, "dwv-fittings.pipe", 5.5, 4.0));
    for (end, x) in [("begin", from), ("end", to)] {
        run(s, "connector.reconnect", json!({"id": id, "end": end, "page": 1, "target": {"x": x, "y": 4.0}}));
    }
    id
}

#[test]
fn a_position_dropped_at_the_left_edge_reports_to_the_executive() {
    let mut s = new_drawing();
    let boss = id_of(&drop_at(&mut s, "orgchart.executive", 1.0, 8.0));
    let before = snapshot(&s);
    let answer = drop_at(&mut s, "orgchart.position", 0.4, 8.0);
    assert_eq!(answer["reports_to"].as_u64(), Some(u64::from(boss)), "{answer}");
    assert!(answer["connector"].as_u64().is_some(), "{answer}");
    assert_eq!(page_size(&mut s).0, 21.5, "the page grew a sheet to the left");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
    assert_eq!(page_size(&mut s).0, 11.0);
}

#[test]
fn a_position_dropped_at_the_lower_edge_reports_to_the_executive() {
    let mut s = new_drawing();
    let boss = id_of(&drop_at(&mut s, "orgchart.executive", 4.0, 0.5));
    let before = snapshot(&s);
    let answer = drop_at(&mut s, "orgchart.position", 4.0, 0.2);
    assert_eq!(answer["reports_to"].as_u64(), Some(u64::from(boss)), "{answer}");
    assert_eq!(page_size(&mut s).1, 16.5, "the page grew a sheet below");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
    assert_eq!(page_size(&mut s).1, 8.5);
}

#[test]
fn an_appointment_on_the_first_day_of_a_calendar_at_the_left_edge_takes_that_day() {
    let mut s = new_drawing();
    let calendar = calendar_at(&mut s, 5.2);
    let (x, y) = first_day_centre(&s, calendar);
    let before = snapshot(&s);
    let answer = drop_at(&mut s, "calendar.appointment", x, y);
    let appointment = id_of(&answer);
    assert_eq!(day_text(&mut s, appointment, "Prop.Date"), "2027-02-01", "{answer}");
    assert_eq!(page_size(&mut s).0, 21.5, "the appointment grew the page a sheet to the left");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
    assert_eq!(page_size(&mut s).0, 11.0);
}

#[test]
fn an_interval_on_the_left_end_of_a_timeline_at_the_left_edge_is_on_the_timeline() {
    let mut s = new_drawing();
    let line = timeline_at(&mut s, 4.5);
    let (x, y) = (cell_number(&mut s, line, "BeginX"), cell_number(&mut s, line, "BeginY"));
    let before = snapshot(&s);
    let answer = drop_at(&mut s, "timeline.block-interval", x, y);
    let interval = id_of(&answer);
    assert_eq!(named(&mut s, interval, "Timeline"), line, "{answer}");
    assert_eq!(day_text(&mut s, interval, "Prop.Start"), "2027-01-04");
    assert_eq!(page_size(&mut s).0, 21.5, "the interval grew the page a sheet to the left");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
    assert_eq!(page_size(&mut s).0, 11.0);
}

#[test]
fn a_drain_part_dropped_at_the_left_edge_joins_the_pipe() {
    let mut s = new_drawing_at_twelve_to_one();
    let pipe = drain_pipe_between(&mut s, 0.05, 2.05);
    let before = snapshot(&s);
    let answer = drop_at(&mut s, "dwv-fittings.quarter-bend", 0.05, 4.0);
    assert_eq!(answer["fitted"]["to"].as_u64(), Some(u64::from(pipe)), "{answer}");
    assert_eq!(page_size(&mut s).0, 21.5, "the bend grew the page a sheet to the left");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
    assert_eq!(page_size(&mut s).0, 11.0);
}

#[test]
fn a_drain_part_from_a_stencil_file_at_the_left_edge_joins_the_pipe() {
    let mut s = new_drawing_at_twelve_to_one();
    let stencil = run(&mut s, "stencil.new", json!({"units": "us"}))["id"].as_str().unwrap().to_owned();
    run(&mut s, "master.copy_to", json!({"from": "dwv-fittings", "masters": ["1/4 Bend"], "stencil": stencil}));
    let pipe = drain_pipe_between(&mut s, 0.05, 2.05);
    let before = snapshot(&s);
    let answer = drop_from(&mut s, &stencil, "1/4 Bend", 0.05, 4.0);
    assert_eq!(answer["fitted"]["to"].as_u64(), Some(u64::from(pipe)), "{answer}");
    assert_eq!(page_size(&mut s).0, 21.5, "the bend grew the page a sheet to the left");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
    assert_eq!(page_size(&mut s).0, 11.0);
}

#[test]
fn a_valve_dropped_at_the_left_edge_splits_the_pipe() {
    let mut s = new_drawing();
    let pipe = pipeline_between(&mut s, 0.05, 4.05);
    let before = snapshot(&s);
    let answer = drop_from(&mut s, "pe-valves-fittings", "pe-valves-fittings.gate-valve", 0.05, 4.0);
    assert_eq!(answer["split"]["cut"].as_u64(), Some(u64::from(pipe)), "{answer}");
    assert!(answer["split"]["added"].as_u64().is_some(), "{answer}");
    assert_eq!(page_size(&mut s).0, 21.5, "the valve grew the page a sheet to the left");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
    assert_eq!(page_size(&mut s).0, 11.0);
}

#[test]
fn drops_away_from_the_edge_or_with_auto_size_off_keep_working() {
    for (auto_size, boss_at, position_at) in [(true, (5.5, 4.0), (5.5, 4.0)), (false, (1.0, 8.0), (0.4, 8.0))] {
        let mut s = new_drawing();
        if !auto_size {
            run(&mut s, "page.auto_size", json!({"on": false}));
        }
        let boss = id_of(&drop_at(&mut s, "orgchart.executive", boss_at.0, boss_at.1));
        let before = snapshot(&s);
        let answer = drop_at(&mut s, "orgchart.position", position_at.0, position_at.1);
        assert_eq!(answer["reports_to"].as_u64(), Some(u64::from(boss)), "auto_size {auto_size}: {answer}");
        assert_eq!(page_size(&mut s), (11.0, 8.5), "auto_size {auto_size}: the page stays as it is");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(snapshot(&s).document, before.document);
    }
}

#[test]
fn a_calendar_appointment_away_from_the_edge_or_with_auto_size_off_takes_its_day() {
    for (auto_size, x) in [(true, 5.5), (false, 5.2)] {
        let mut s = new_drawing();
        if !auto_size {
            run(&mut s, "page.auto_size", json!({"on": false}));
        }
        let calendar = calendar_at(&mut s, x);
        let (day_x, day_y) = first_day_centre(&s, calendar);
        let before = snapshot(&s);
        let answer = drop_at(&mut s, "calendar.appointment", day_x, day_y);
        let appointment = id_of(&answer);
        assert_eq!(day_text(&mut s, appointment, "Prop.Date"), "2027-02-01", "auto_size {auto_size}: {answer}");
        assert_eq!(page_size(&mut s), (11.0, 8.5), "auto_size {auto_size}: the page stays as it is");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(snapshot(&s).document, before.document);
    }
}

#[test]
fn a_timeline_interval_away_from_the_edge_or_with_auto_size_off_is_on_the_timeline() {
    for (auto_size, x) in [(true, 5.5), (false, 4.49)] {
        let mut s = new_drawing();
        if !auto_size {
            run(&mut s, "page.auto_size", json!({"on": false}));
        }
        let line = timeline_at(&mut s, x);
        let (begin_x, begin_y) = (cell_number(&mut s, line, "BeginX"), cell_number(&mut s, line, "BeginY"));
        let before = snapshot(&s);
        let answer = drop_at(&mut s, "timeline.block-interval", begin_x, begin_y);
        let interval = id_of(&answer);
        assert_eq!(named(&mut s, interval, "Timeline"), line, "auto_size {auto_size}: {answer}");
        assert_eq!(day_text(&mut s, interval, "Prop.Start"), "2027-01-04", "auto_size {auto_size}");
        assert_eq!(page_size(&mut s), (11.0, 8.5), "auto_size {auto_size}: the page stays as it is");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(snapshot(&s).document, before.document);
    }
}

#[test]
fn drain_parts_away_from_the_edge_or_with_auto_size_off_keep_joining() {
    for (auto_size, from, to, at) in [(true, 3.0, 5.0, 3.0), (false, 0.05, 2.05, 0.05)] {
        let mut s = new_drawing_at_twelve_to_one();
        if !auto_size {
            run(&mut s, "page.auto_size", json!({"on": false}));
        }
        let pipe = drain_pipe_between(&mut s, from, to);
        let before = snapshot(&s);
        let answer = drop_at(&mut s, "dwv-fittings.quarter-bend", at, 4.0);
        assert_eq!(answer["fitted"]["to"].as_u64(), Some(u64::from(pipe)), "auto_size {auto_size}: {answer}");
        assert_eq!(page_size(&mut s), (11.0, 8.5), "auto_size {auto_size}: the page stays as it is");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(snapshot(&s).document, before.document);
    }
}

#[test]
fn valves_away_from_the_edge_or_with_auto_size_off_keep_splitting_pipes() {
    for (auto_size, from, to, at) in [(true, 2.05, 6.05, 2.05), (false, 0.05, 4.05, 0.05)] {
        let mut s = new_drawing();
        if !auto_size {
            run(&mut s, "page.auto_size", json!({"on": false}));
        }
        let pipe = pipeline_between(&mut s, from, to);
        let before = snapshot(&s);
        let answer = drop_from(&mut s, "pe-valves-fittings", "pe-valves-fittings.gate-valve", at, 4.0);
        assert_eq!(answer["split"]["cut"].as_u64(), Some(u64::from(pipe)), "auto_size {auto_size}: {answer}");
        assert!(answer["split"]["added"].as_u64().is_some(), "auto_size {auto_size}: {answer}");
        assert_eq!(page_size(&mut s), (11.0, 8.5), "auto_size {auto_size}: the page stays as it is");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(snapshot(&s).document, before.document);
    }
}
