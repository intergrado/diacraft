//! An attached event in the files: each format keeps it attached, and a VSDX file holds it as the two formulas of its pin. An event of a file may be glued by
//! its text handle instead, with a record; a record whose handle stands elsewhere is dropped when the file is opened.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellEdit, Connect, Connects, Document, Owner, RowKey, SheetRef, Value, WriteOrigin};
use diacraft_engine::Session;
use diacraft_engine::draw::attached::{Side, attached_events, attached_to};
use serde_json::json;

use super::{FREE, Held, assert_at, glued_at, handle, middle_on, pin};
use crate::draw::alt_text::alt_text_files::{first_page, ids, reopened};
use crate::draw::container::lanes::swimlane::codes;
use crate::draw::shapes::edit::doc;
use crate::io::formats::odgfile::odg_file::save_clean;
use crate::run;
use crate::support::odg_build::Dir;

/// The whole point in both cells of the handle, and each cell with its part of it, as DiaCraft wrote it once.
const POINTS: [[&str; 2]; 2] = [["LOC(#)", "LOC(#)"], ["PNTX(LOC(#))", "PNTY(LOC(#))"]];

/// The first page of a VSDX file, with one kind of quotes.
fn first_page_in(bytes: &[u8]) -> String {
    let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    let name = package.parts().find(|part| part.ends_with("/pages/page1.xml")).expect("the first page").to_owned();
    String::from_utf8(package.part(&name).unwrap().to_vec()).unwrap().replace('\'', "\"")
}

/// The `Connect` tags of the first page of a VSDX file that are from the text handle of a shape.
fn records_in(bytes: &[u8]) -> Vec<String> {
    let text = first_page_in(bytes);
    let tags = text.split("<Connect ").skip(1).map(|rest| rest.split('>').next().unwrap_or_default().to_owned());
    tags.filter(|tag| tag.contains("FromCell=\"Controls.Row_1\"")).collect()
}

/// Glues `event` of page 1, which a command attached to `activity`, by its text handle in place of its pin, as an event of a file may be: the record, and the formula `formula` in both cells of the handle, in
/// which `#` stands for the point 11 of the activity.
pub(crate) fn glue_the_handle(d: &mut Document, event: u32, activity: u32, formula: [&str; 2]) {
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), event).unwrap());
    let place = middle_on(d, 1, event);
    for (cell, at) in [("PinX", place.0), ("PinY", place.1)] {
        d.write_cell(&sheet, &CellAddr::direct(cell), CellEdit::Value(Value::from_text(&at.to_string())), WriteOrigin::Automation).unwrap();
    }
    let point = format!("PNT(Sheet.{activity}!Connections.X11,Sheet.{activity}!Connections.Y11)");
    for (cell, formula) in ["X", "Y"].into_iter().zip(formula) {
        let addr = CellAddr::in_row("Control", None, RowKey::name("Row_1"), cell);
        let cell = Cell::with_formula(&formula.replace('#', &point), Some(Value::from_text("0")));
        d.write_cell(&sheet, &addr, CellEdit::Cell(cell), WriteOrigin::Automation).unwrap();
    }
    let at = d.pages.iter().position(|page| page.id == 1).unwrap();
    let page = Arc::make_mut(d.pages.get_mut(at).unwrap());
    let record = Connect {
        from_sheet: event,
        from_cell: Some("Controls.Row_1".into()),
        from_part: Some(100),
        to_sheet: activity,
        to_cell: Some("Connections.X11".into()),
        to_part: Some(110),
        ..Connect::default()
    };
    page.connects = Connects::from_vec(page.connects.iter().filter(|row| row.from_sheet != event).cloned().chain([record]).collect());
}

/// Gives the handle of `event` the formulas of an event that is attached to nothing, and leaves the record.
pub(crate) fn free_the_handle(d: &mut Document, event: u32) {
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), event).unwrap());
    for (cell, formula) in ["X", "Y"].into_iter().zip(FREE) {
        let addr = CellAddr::in_row("Control", None, RowKey::name("Row_1"), cell);
        let cell = Cell::with_formula(formula, Some(Value::from_text("0"))).with_unit("IN");
        d.write_cell(&sheet, &addr, CellEdit::Cell(cell), WriteOrigin::Automation).unwrap();
    }
}

/// Leaves the first page with no glue at all.
pub(crate) fn take_the_records_out(d: &mut Document) {
    let at = d.pages.iter().position(|page| page.id == 1).unwrap();
    Arc::make_mut(d.pages.get_mut(at).unwrap()).connects = Connects::from_vec(Vec::new());
}

#[test]
fn an_attached_event_is_attached_after_a_save_in_each_format() {
    for file in ["pair.vsdx", "pair.diacraft", "pair.odg"] {
        for (edge, side) in [("bottom", Side::Bottom), ("left", Side::Left)] {
            let mut held = Held::new("bpmn.task", edge, 0.3);
            let dir = Dir::new();
            let path = dir.path(file);
            held.run("file.save_as", json!({ "path": path }));
            let again = reopened(&path);
            let (page, shapes) = (first_page(&again), ids(&again));
            let [activity, event] = shapes[..] else { panic!("{file}: {shapes:?}") };
            let at = attached_to(doc(&again), page, event).unwrap_or_else(|| panic!("{file}, {edge}: attached to nothing"));
            assert_eq!((at.activity, at.side), (activity, side), "{file}, {edge}");
            assert!((at.along - 0.3).abs() < 1e-3, "{file}, {edge}: {at:?}");
            glued_at(doc(&again), page, event, (activity, at.point), &format!("{file}, {edge}"));
            assert_eq!(attached_events(doc(&again), page, activity), [event], "{file}, {edge}");
        }
    }
}

#[test]
fn an_attached_event_follows_its_activity_in_a_drawing_opened_from_a_file() {
    for file in ["pair.vsdx", "pair.diacraft", "pair.odg"] {
        let mut held = Held::new("bpmn.task", "bottom", 0.3);
        let dir = Dir::new();
        let path = dir.path(file);
        held.run("file.save_as", json!({ "path": path }));
        let mut again = reopened(&path);
        let (page, shapes) = (first_page(&again), ids(&again));
        run(&mut again, "shape.move", json!({"ids": [shapes[0]], "dx": 0.5, "dy": 0.5, "page": page}));
        run(&mut again, "file.save", json!({}));
        let last = reopened(&path);
        let at = attached_to(doc(&last), first_page(&last), ids(&last)[1]).unwrap_or_else(|| panic!("{file}: attached to nothing"));
        assert_eq!(at.side, Side::Bottom, "{file}");
        assert!((at.along - 0.3).abs() < 1e-3, "{file}: {at:?}");
    }
}

#[test]
fn a_save_in_an_open_odg_file_after_the_activity_moved_differs_from_the_drawing_in_nothing() {
    let mut held = Held::new("bpmn.task", "right", 0.3);
    let dir = Dir::new();
    let path = dir.path("pair.odg");
    held.run("file.save_as", json!({ "path": path }));
    let mut again = reopened(&path);
    let (page, shapes) = (first_page(&again), ids(&again));
    run(&mut again, "shape.move", json!({"ids": [shapes[0]], "dx": 0.5, "dy": 0.25, "page": page}));
    save_clean(&mut again);
}

/// The tags of the cells of the pin of the shape `event`, as the page `page` of a VSDX file writes them.
fn pin_tags(page: &str, event: u32) -> [String; 2] {
    let shape = page.split(&format!("<Shape ID=\"{event}\"")).nth(1).expect("the event");
    ["PinX", "PinY"].map(|cell| {
        let tag = shape.split("<Cell ").find(|tag| tag.starts_with(&format!("N=\"{cell}\""))).expect("the cell");
        tag.split('>').next().unwrap().to_owned()
    })
}

/// The middle of the event on the point 11 of the task, and 0.05 inches to the right of its point 12.
#[test]
fn a_vsdx_file_holds_an_attached_event_as_the_formulas_of_its_pin_and_no_record() {
    for (along, point, across, x) in [(0.5, 11, "0", 4.0), (0.3, 12, "0.05", 3.8)] {
        let mut held = Held::new("bpmn.task", "bottom", along);
        let dir = Dir::new();
        let path = dir.path("pair.vsdx");
        held.run("file.save_as", json!({ "path": path }));
        let bytes = std::fs::read(&path).unwrap();
        let page = first_page_in(&bytes);
        assert!(!page.contains("<Connect "), "the point {point}: a record is worked out from the formulas");
        let task = held.activity;
        let glue = format!("LOCTOPAR(PNT(Sheet.{task}!Connections.X{point},Sheet.{task}!Connections.Y{point}),Sheet.{task}!EventXFMod,EventXFMod)");
        let wanted = [("PinX", "PNTX", across, x), ("PinY", "PNTY", "0", 4.625)];
        for (tag, (cell, part, off, number)) in pin_tags(&page, held.event).iter().zip(wanted) {
            let value = tag.split("V=\"").nth(1).and_then(|rest| rest.split('"').next()).unwrap();
            assert!((value.parse::<f64>().unwrap() - number).abs() < 1e-9, "the point {point}: {tag}");
            assert_eq!(*tag, format!("N=\"{cell}\" V=\"{value}\" U=\"IN\" F=\"{part}({glue})+{off}DL\"/"), "the point {point}");
        }
        assert_eq!(handle(doc(&held.s), held.event), FREE, "the point {point}: the name of the event stays under it");
    }
}

#[test]
fn a_vsdx_file_holds_an_event_on_an_edge_of_an_expanded_sub_process_as_a_member_under_both_codes() {
    let mut held = Held::new("bpmn.expanded-sub-process", "bottom", 0.8);
    let dir = Dir::new();
    let path = dir.path("edge.vsdx");
    held.run("file.save_as", json!({ "path": path }));
    assert!(records_in(&std::fs::read(&path).unwrap()).is_empty());
    let mut again = reopened(&path);
    let shapes = ids(&again);
    let sheet = SheetRef::Shape(doc(&again).find_shape(Owner::Page(first_page(&again)), shapes[1]).unwrap());
    let ties = diacraft_doc::Resolver::new(doc(&again)).resolve(&sheet, &CellAddr::direct("Relationships"));
    let text = ties.and_then(|found| found.formula.cell.and_then(|cell| cell.formula.text().map(str::to_owned))).unwrap();
    assert!(text.contains("DEPENDSON(4,") && text.contains("DEPENDSON(10,"), "{text}");
    assert_eq!(codes(doc(&held.s), held.event).len(), 2);
    // It is one member, and goes with the sub-process.
    let page = first_page(&again);
    let was = super::middle_on(doc(&again), page, shapes[1]);
    run(&mut again, "shape.move", json!({"ids": [shapes[0]], "dx": 0.5, "dy": 0.0, "page": page}));
    let now = super::middle_on(doc(&again), page, shapes[1]);
    super::assert_at(now, (was.0 + 0.5, was.1), "with the sub-process");
}

#[test]
fn only_a_record_with_a_handle_that_stands_at_its_point_attaches_the_event_of_a_file() {
    // The record and the formulas, the record alone, the formulas alone, and neither: is the event attached, and how many records does the drawing have once it is open?
    let states = [
        ("both", true, true, true, 1),
        ("the record alone", true, false, false, 0),
        ("the formulas alone", false, true, false, 0),
        ("neither", false, false, false, 0),
    ];
    for (formula, (what, has_record, has_formulas, is_attached, left)) in POINTS.into_iter().flat_map(|formula| states.map(|state| (formula, state)))
    {
        let what = format!("{what}, {formula:?}");
        let held = Held::new("bpmn.task", "bottom", 0.3);
        let mut d = doc(&held.s).clone();
        glue_the_handle(&mut d, held.event, held.activity, formula);
        if !has_formulas {
            free_the_handle(&mut d, held.event);
        }
        if !has_record {
            take_the_records_out(&mut d);
        }
        let dir = Dir::new();
        let path = dir.path("states.vsdx");
        let bytes = diacraft_vsdx::write(&d, None).unwrap();
        assert_eq!(records_in(&bytes).len(), usize::from(has_record), "{what}: the file");
        std::fs::write(&path, &bytes).unwrap();
        let mut again = reopened(&path);
        let (page, shapes) = (first_page(&again), ids(&again));
        let by_pin = |s: &Session| attached_to(doc(s), page, shapes[1]).map(|at| at.is_by_pin);
        assert_eq!(by_pin(&again), is_attached.then_some(false), "{what}");
        assert_eq!(doc(&again).page(page).unwrap().connects.len(), left, "{what}: the records of the drawing");
        // An edit that takes the event along glues it by its pin, and a save after it has no record.
        let was = middle_on(doc(&again), page, shapes[1]);
        run(&mut again, "shape.move", json!({"ids": [shapes[0]], "dx": 0.5, "dy": 0.0, "page": page}));
        assert_eq!(by_pin(&again), is_attached.then_some(true), "{what}: moved");
        assert_at(middle_on(doc(&again), page, shapes[1]), (was.0 + if is_attached { 0.5 } else { 0.0 }, was.1), &what);
        run(&mut again, "file.save", json!({}));
        assert!(records_in(&std::fs::read(&path).unwrap()).is_empty(), "{what}: the records of the file after a save");
        assert_eq!(by_pin(&reopened(&path)), is_attached.then_some(true), "{what}: opened again");
    }
}

/// The event keeps its glue as the file has it while nothing moves.
#[test]
fn an_event_glued_by_its_handle_stays_so_until_it_is_moved() {
    let mut held = Held::new("bpmn.task", "bottom", 0.3);
    let (event, activity) = (held.event, held.activity);
    let by_hand = |d: &mut Document| {
        glue_the_handle(d, event, activity, POINTS[0]);
        Ok(())
    };
    held.s.edit("test edit", by_hand).unwrap();
    held.run("shape.set_text", json!({"id": held.activity, "text": "Check the order"}));
    assert_eq!(attached_to(doc(&held.s), 1, held.event).map(|at| at.is_by_pin), Some(false));
    assert_eq!(pin(doc(&held.s), 1, held.event), [None, None]);
    held.run("bpmn.detach_event", json!({"id": held.event}));
    held.is_free("detached");
}
