//! The number by which other programs know the style of a flowchart with lanes (setting 1): the frame's `User.visCFFStyle`, the settings text of its
//! lanes, and the container style of a lane.

use diacraft_engine::Session;
use diacraft_engine::draw::container::swimlane_style::FLOWCHART_STYLES;
use serde_json::json;

use super::parts::{Parts, flowchart, number};
use super::{reopened, save_as};
use crate::draw::container::lanes::swimlane::{structure, user_text};
use crate::draw::container::lanes::swimlane_cells::opened;
use crate::draw::shapes::edit::doc;
use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run};

/// The style's number and the container style of its lanes, by its id.
const NUMBERS: [(&str, f64, f64); 12] = [
    ("no-fill-1", 1.0, 1.0),
    ("no-fill-2", 2.0, 4.0),
    ("no-fill-3", 3.0, 2.0),
    ("fill-1", 4.0, 1.0),
    ("fill-2", 5.0, 4.0),
    ("fill-3", 6.0, 2.0),
    ("side-no-fill-1", 7.0, 1.0),
    ("side-no-fill-2", 8.0, 4.0),
    ("side-no-fill-3", 9.0, 2.0),
    ("side-fill-1", 10.0, 1.0),
    ("side-fill-2", 11.0, 4.0),
    ("side-fill-3", 12.0, 2.0),
];

/// The frame says `style`, each lane says it in its settings text, and has the container style `lane`.
fn assert_numbers(s: &Session, parts: &Parts, (style, lane): (f64, f64), at: &str) {
    let d = doc(s);
    assert_eq!(number(d, parts.frame, "visCFFStyle"), style, "{at}");
    assert_eq!(number(d, parts.frame, "msvSDContainerStyle"), 1.0, "{at}: the frame's own container style");
    for id in &parts.lanes {
        let settings = user_text(d, *id, "visCFFSettings");
        assert!(settings.starts_with(&format!("/stg1={style}, ")), "{at}: shape {id}: {settings}");
        assert_eq!(number(d, *id, "msvSDContainerStyle"), lane, "{at}: shape {id}");
    }
}

#[test]
fn each_style_gives_the_frame_its_number_and_the_lanes_theirs_and_a_file_keeps_them() {
    let dir = Dir::new();
    assert_eq!(NUMBERS.map(|(id, ..)| id), FLOWCHART_STYLES.each_ref().map(|style| style.id), "the order of the gallery");
    for orientation in ["horizontal", "vertical"] {
        let (mut s, parts) = flowchart("us", orientation);
        assert_numbers(&s, &parts, (1.0, 1.0), "a new flowchart");
        let mut before = (1.0, 1.0);
        for (id, style, lane) in NUMBERS.into_iter().skip(1).chain([NUMBERS[0]]) {
            let at = format!("{orientation}, {id}");
            run(&mut s, "swimlane.style", json!({"id": parts.frame, "style": id}));
            assert_numbers(&s, &parts, (style, lane), &at);
            run(&mut s, "edit.undo", json!({}));
            assert_numbers(&s, &parts, before, &format!("{at}, undone"));
            run(&mut s, "edit.redo", json!({}));
            assert_numbers(&s, &parts, (style, lane), &format!("{at}, done again"));
            let path = dir.path("style.vsdx");
            save_as(&mut s, &path);
            let mut back = reopened(&path);
            assert_numbers(&back, &parts, (style, lane), &format!("{at}, opened"));
            assert_eq!(structure(&mut back)["style"], json!(id), "{at}");
            before = (style, lane);
        }
        check_session(&s).unwrap();
    }
}

#[test]
fn a_flowchart_made_with_a_style_has_its_number_and_so_has_a_lane_that_is_added() {
    for (id, style, lane) in NUMBERS {
        let mut s = blank_session();
        let made = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 7.0, "length": 5.0, "lanes": 2, "phases": 1, "style": id}));
        let mut parts = Parts::of(&made);
        assert_numbers(&s, &parts, (style, lane), id);
        let new = run(&mut s, "swimlane.insert", json!({}))["id"].as_u64().unwrap();
        parts.lanes.push(u32::try_from(new).unwrap());
        assert_numbers(&s, &parts, (style, lane), &format!("{id}, a lane added"));
    }
}

/// A drawing of an earlier build says 1 whatever its style is, and gets the number with its next save; a number that another program put there stays until a person chooses a style.
#[test]
fn an_older_drawing_gets_the_number_and_one_of_another_program_stays() {
    let dir = Dir::new();
    let (mut s, parts) = flowchart("us", "horizontal");
    run(&mut s, "swimlane.style", json!({"style": "fill-3"}));
    let with = |held: f64| {
        let mut d = doc(&s).clone();
        let page = std::sync::Arc::make_mut(d.pages.get_mut(0).unwrap());
        for at in 0..page.shapes.len() {
            let shape = std::sync::Arc::make_mut(page.shapes.get_mut(at).unwrap());
            let row = |name: &str| diacraft_doc::CellAddr::in_row("User", None, diacraft_doc::RowKey::name(name), "Value");
            let cell = |n: f64| diacraft_doc::Cell::constant(diacraft_doc::Value::from_number(n).unwrap());
            if shape.id == parts.frame {
                std::sync::Arc::make_mut(&mut shape.sheet).set_cell(&row("visCFFStyle"), cell(held)).unwrap();
            }
            if parts.lanes.contains(&shape.id) {
                std::sync::Arc::make_mut(&mut shape.sheet).set_cell(&row("msvSDContainerStyle"), cell(1.0)).unwrap();
            }
        }
        d
    };
    let (mut older, _dir, _path) = opened(&with(1.0));
    save_as(&mut older, &dir.path("older.vsdx"));
    assert_numbers(&older, &parts, (6.0, 2.0), "an older drawing");
    let (mut theirs, _dir, _path) = opened(&with(9.0));
    run(&mut theirs, "swimlane.insert", json!({}));
    save_as(&mut theirs, &dir.path("theirs.vsdx"));
    assert_numbers(&theirs, &parts, (9.0, 1.0), "another program's number");
    run(&mut theirs, "swimlane.style", json!({"style": "fill-2"}));
    assert_numbers(&theirs, &parts, (5.0, 4.0), "a style chosen here");
}

#[test]
fn a_pool_keeps_its_number() {
    let dir = Dir::new();
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 5.0, "y": 5.0}));
    let st = structure(&mut s);
    let frame = u32::try_from(st["frame"].as_u64().unwrap()).unwrap();
    save_as(&mut s, &dir.path("pool.vsdx"));
    assert_eq!((number(doc(&s), frame, "visCFFStyle"), number(doc(&s), frame, "msvSDContainerStyle")), (7.0, 1.0));
}
