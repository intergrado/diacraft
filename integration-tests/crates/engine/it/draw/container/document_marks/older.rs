//! What a save gives the parts of a flowchart with lanes that an older build made, and what it leaves as it is (vectors).

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Lookup, RawAttrs, RowKey, Value};
use diacraft_engine::Session;
use serde_json::json;

use super::parts::{Parts, assert_v7, flowchart, number, unique};
use super::{assert_marked, assert_unmarked, drawing_parts, reopened, save_as};
use crate::draw::container::container::boxed;
use crate::draw::container::lanes::swimlane::{codes, ids, role, structure, user_text};
use crate::draw::container::lanes::swimlane_cells::{opened, tied};
use crate::draw::shapes::edit::doc;
use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run, snapshot};

/// The drawing as a build before the marks wrote it: no row, cell or `UniqueID` of the marks on a part, and the constants that build wrote.
pub(crate) fn before_the_marks(d: &Document) -> Document {
    let mut out = d.clone();
    let row = |name: &str| CellAddr::in_row("User", None, RowKey::name(name), "Value");
    let length = |mm: f64| Cell::constant(Value::from_number(mm / 25.4).unwrap()).with_unit("IN");
    let plain = |text: &str| Cell::constant(Value::from_text(text));
    for at in 0..out.pages.len() {
        let page = Arc::make_mut(out.pages.get_mut(at).unwrap());
        for at in 0..page.shapes.len() {
            let Some(shape) = page.shapes.get_mut(at) else { continue };
            let text = |name: &str| match shape.sheet.lookup(&row(name)) {
                Lookup::Found(cell) => cell.value.as_ref().map(|v| v.text().to_owned()),
                _ => None,
            };
            let Some(role) = text("DiaCraftSwimlane") else { continue };
            let pool = text("visMasterStencil").as_deref() == Some("bpmn_u.vssx");
            let id = shape.id;
            let shape = Arc::make_mut(shape);
            shape.raw = RawAttrs::from_pairs(shape.raw.iter().filter(|(name, _)| *name != "UniqueID"));
            let sheet = Arc::make_mut(&mut shape.sheet);
            for name in ["ShapePlaceStyle", "DisplayLevel", "EventDrop", "EventMultiDrop"] {
                sheet.cells.remove(name);
            }
            for section in sheet.sections.iter_mut().filter(|section| section.name.as_str() == "User") {
                Arc::make_mut(section).retain_rows(|row| !matches!(row.name.as_deref(), Some("visVersion" | "visCFFSettings")));
            }
            let mut set = |name: &str, cell: Cell| sheet.set_cell(&row(name), cell).unwrap();
            if !pool {
                set("visMasterStencil", Cell::with_formula("\"xfunc_m.vss\"", Some(Value::from_text("xfunc_m.vss"))).with_unit("STR"));
            }
            match role.as_str() {
                "frame" | "pool" => {
                    set("numLanes", plain("0"));
                    set("CFFVertical", plain("0"));
                }
                "lane" => {
                    let guid = "{D1AC0007-0000-4000-9000-000000000001}";
                    set("SwimlaneListGUID", Cell::with_formula(&format!("\"{guid}\""), Some(Value::from_text(guid))).with_unit("STR"));
                }
                "phase" => {
                    set("CFFVertical", plain("0"));
                    set("msvSDContainerMargin", length(7.5));
                }
                "lanes" if !pool => {
                    set("visHeadingHeight", length(10.0));
                }
                "phases" => {
                    set("visHeadingHeight", length(5.0));
                    set("msvSDContainerLocked", plain("0").with_unit("BOOL"));
                }
                _ => {}
            }
            let ties: Vec<(u32, Vec<u32>)> = codes(d, id).into_iter().filter(|(code, _)| *code != 11).collect();
            let ties: Vec<(u32, &[u32])> = ties.iter().map(|(code, ids)| (*code, ids.as_slice())).collect();
            *shape = tied(shape.clone(), &ties);
        }
    }
    out
}

/// The parts of the first structure of the page, by a query.
fn parts_of(s: &mut Session) -> Parts {
    let st = structure(s);
    let id = |key: &str| u32::try_from(st[key].as_u64().unwrap()).unwrap();
    let list = |key: &str| st[key].as_array().unwrap().iter().map(|part| u32::try_from(part["id"].as_u64().unwrap()).unwrap()).collect();
    Parts { frame: id("frame"), lane_list: id("lane_list"), lanes: list("lanes"), phase_list: id("phase_list"), phases: list("phases") }
}

#[test]
fn a_flowchart_with_lanes_saved_in_each_of_the_four_formats_marks_the_document_and_comes_back_whole() {
    let dir = Dir::new();
    for units in ["us", "metric"] {
        for orientation in ["horizontal", "vertical"] {
            for ext in ["vsdx", "vsdm", "vstx", "vstm"] {
                let (mut s, parts) = flowchart(units, orientation);
                assert_unmarked(doc(&s), "before a save");
                let path = dir.path(&format!("{units}-{orientation}.{ext}"));
                save_as(&mut s, &path);
                assert_marked(doc(&s), ext);
                assert!(!s.is_dirty(), "{ext}: the drawing is saved");
                let back = reopened(&path);
                assert_marked(doc(&back), ext);
                assert_v7(doc(&back), &parts, units, orientation);
                for id in parts.all() {
                    assert_eq!(unique(doc(&back), id), unique(doc(&s), id), "{ext}: shape {id}");
                    assert!(!unique(doc(&back), id).is_empty());
                }
                check_session(&s).unwrap();
            }
        }
    }
}

#[test]
fn a_save_as_diacraft_or_odg_gives_an_old_flowchart_and_its_document_nothing() {
    let dir = Dir::new();
    let (s, parts) = flowchart("us", "horizontal");
    let old = before_the_marks(doc(&s));
    for ext in ["diacraft", "odg"] {
        let (mut s, _dir, _path) = opened(&old);
        run(&mut s, "file.save_as", json!({ "path": dir.path(&format!("old.{ext}")) }));
        let back = reopened(&dir.path(&format!("old.{ext}")));
        for d in [doc(&s), doc(&back)] {
            assert_unmarked(d, ext);
            assert_eq!(user_text(d, parts.frame, "numLanes"), "0", "{ext}");
            assert!(parts.all().iter().all(|id| unique(d, *id).is_empty()), "{ext}");
        }
    }
}

/// A drawing of an older build is as it was until it is saved, edited or not; the save gives it the marks and changes nothing a person sees; the next save changes nothing.
#[test]
fn an_older_drawing_is_unchanged_when_it_opens_and_is_completed_once_by_the_next_save() {
    let dir = Dir::new();
    for (units, orientation) in [("us", "horizontal"), ("us", "vertical"), ("metric", "horizontal")] {
        let at = format!("{units}, {orientation}");
        let (s, parts) = flowchart(units, orientation);
        let old = before_the_marks(doc(&s));
        let (mut s, _dir, path) = opened(&old);
        let first = snapshot(&s);
        assert!(!s.is_dirty() && first.undo_steps == 0, "{at}: an opened drawing is unchanged");
        assert_unmarked(doc(&s), &at);
        assert_eq!(user_text(doc(&s), parts.frame, "numLanes"), "0", "{at}: the fixture is an older drawing's");
        let picture = |s: &mut Session, name: &str| {
            let file = dir.path(name);
            run(s, "file.export", json!({ "path": file }));
            std::fs::read(&file).unwrap()
        };
        let (was, boxes) = (picture(&mut s, "before.png"), parts.all().iter().map(|id| boxed(doc(&s), *id)).collect::<Vec<_>>());
        let saved = dir.path(&format!("{units}-{orientation}.vsdx"));
        save_as(&mut s, &saved);
        assert_eq!(snapshot(&s).undo_steps, 0, "{at}: the marks are no undo step");
        assert!(!s.is_dirty(), "{at}");
        assert_marked(doc(&s), &at);
        let mut back = reopened(&saved);
        assert_marked(doc(&back), &at);
        let read = parts_of(&mut back);
        assert_v7(doc(&back), &read, units, orientation);
        assert_eq!(parts.all().iter().map(|id| boxed(doc(&back), *id)).collect::<Vec<_>>(), boxes, "{at}: no shape moved");
        assert!(picture(&mut back, "after.png") == was, "{at}: the picture is as it was");
        // Saved once more, by the session that saved it and by one that opened it.
        let once = drawing_parts(&std::fs::read(&saved).unwrap());
        assert!(once.len() >= 2, "{at}: {:?}", once.iter().map(|(name, _)| name).collect::<Vec<_>>());
        for session in [&mut s, &mut back] {
            run(session, "file.save", json!({"force": true}));
            assert!(drawing_parts(&std::fs::read(&saved).unwrap()) == once, "{at}: a second save changed the drawing's parts");
        }
        // The older file itself, saved in its place with no edit.
        let mut own = reopened(&path);
        run(&mut own, "file.save", json!({}));
        assert_v7(doc(&reopened(&path)), &parts, units, orientation);
        assert_marked(doc(&reopened(&path)), &at);
    }
}

#[test]
fn a_length_that_a_person_set_stays_when_an_older_us_drawing_is_completed() {
    let (s, parts) = flowchart("us", "horizontal");
    let mut old = before_the_marks(doc(&s));
    let page = Arc::make_mut(old.pages.get_mut(0).unwrap());
    let at = |id: u32| page.shapes.iter().position(|shape| shape.id == id).unwrap();
    let (list, phase) = (at(parts.lane_list), at(parts.phases[0]));
    for (at, row, inches) in [(list, "visHeadingHeight", "0.7"), (phase, "msvSDContainerMargin", "0.6")] {
        let sheet = Arc::make_mut(&mut Arc::make_mut(page.shapes.get_mut(at).unwrap()).sheet);
        sheet
            .set_cell(&CellAddr::in_row("User", None, RowKey::name(row), "Value"), Cell::constant(Value::from_text(inches)).with_unit("IN"))
            .unwrap();
    }
    let (mut s, dir, _path) = opened(&old);
    save_as(&mut s, &dir.path("completed.vsdx"));
    assert_eq!(number(doc(&s), parts.lane_list, "visHeadingHeight"), 0.7);
    assert_eq!(number(doc(&s), parts.phases[0], "msvSDContainerMargin"), 0.6);
    assert_eq!(number(doc(&s), parts.phase_list, "visHeadingHeight"), 0.25, "the constant is the US length now");
    assert_eq!(number(doc(&s), parts.phases[1], "msvSDContainerMargin"), 0.25);
}

#[test]
fn a_flowchart_pasted_into_a_drawing_without_one_a_pool_and_a_page_copied_mark_the_drawing_they_are_in() {
    let dir = Dir::new();
    // Pasted into a drawing that holds none, and that was given no marks before.
    let (mut s, parts) = flowchart("us", "horizontal");
    run(&mut s, "edit.copy", json!({"ids": [parts.frame], "page": 1}));
    run(&mut s, "page.add", json!({}));
    run(&mut s, "shape.delete", json!({"ids": parts.all(), "page": 1}));
    run(&mut s, "edit.paste", json!({"page": 1}));
    save_as(&mut s, &dir.path("pasted.vsdx"));
    assert_marked(doc(&s), "pasted");
    let pasted = parts_of(&mut s);
    assert_v7(doc(&s), &pasted, "us", "horizontal");
    // A pool of BPMN.
    let mut pool = blank_session();
    run(&mut pool, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 5.0, "y": 5.0}));
    save_as(&mut pool, &dir.path("pool.vsdx"));
    assert_marked(doc(&pool), "a pool");
    // A page copied: no two parts of the drawing have one `UniqueID` between them.
    let copy = u32::try_from(run(&mut s, "page.duplicate", json!({"id": 1}))["id"].as_u64().unwrap()).unwrap();
    save_as(&mut s, &dir.path("copied.vsdx"));
    let d = doc(&s);
    let of =
        |page: u32| -> Vec<String> { d.page(page).unwrap().shapes.iter().filter_map(|shape| shape.raw.get("UniqueID").map(str::to_owned)).collect() };
    let (one, two) = (of(1), of(copy));
    assert_eq!((one.len(), two.len()), (7, 7));
    assert_eq!(one.iter().chain(&two).collect::<BTreeSet<_>>().len(), 14, "{one:?} {two:?}");
}

/// A flowchart made in a drawing of a file keeps its marks in step with the edits between the saves, each a splice into the file.
#[test]
fn a_lane_added_between_two_saves_into_the_file_is_counted_in_the_file() {
    let dir = Dir::new();
    let path = dir.path("lanes.vsdx");
    let (mut s, parts) = flowchart("metric", "horizontal");
    save_as(&mut s, &path);
    let new = run(&mut s, "swimlane.insert", json!({}))["id"].clone();
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(saved["checked"]["classes"], json!([]), "{saved}");
    let back = reopened(&path);
    assert_eq!(user_text(doc(&back), parts.frame, "numLanes"), "3");
    for lane in parts.lanes.iter().copied().chain(ids(&json!([new]))) {
        assert_eq!(role(doc(&back), lane), "lane");
        assert!(user_text(doc(&back), lane, "visCFFSettings").contains("/stg4=3, "));
        assert_eq!(user_text(doc(&back), lane, "SwimlaneListGUID"), unique(doc(&back), parts.lane_list));
    }
}
