//! The marks by which other programs know a flowchart with lanes (vectors): the rows, cells and
//! `UniqueID`s of its parts, as they are made and as the commands on lanes change them, in the undo step of each.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Owner, RowKey, Shape, Value};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::older::before_the_marks;
use crate::draw::container::lanes::swimlane::{codes, ids, role, structure, user_text};
use crate::draw::container::lanes::swimlane_cells::{opened, sample};
use crate::draw::shapes::edit::{doc, num};
use crate::{check_session, run};

/// The parts of a structure, as `swimlane.create` answers them.
pub(crate) struct Parts {
    pub(crate) frame: u32,
    pub(crate) lane_list: u32,
    pub(crate) lanes: Vec<u32>,
    pub(crate) phase_list: u32,
    pub(crate) phases: Vec<u32>,
}

impl Parts {
    pub(crate) fn of(made: &Json) -> Parts {
        let id = |key: &str| u32::try_from(made[key].as_u64().unwrap()).unwrap();
        Parts {
            frame: id("frame"),
            lane_list: id("lane_list"),
            lanes: ids(&made["lanes"]),
            phase_list: id("phase_list"),
            phases: ids(&made["phases"]),
        }
    }

    pub(crate) fn all(&self) -> Vec<u32> {
        [self.frame, self.lane_list, self.phase_list].into_iter().chain(self.lanes.iter().copied()).chain(self.phases.iter().copied()).collect()
    }
}

/// A new drawing in `units` with a flowchart of two lanes and two phases, its lanes `orientation`.
pub(crate) fn flowchart(units: &str, orientation: &str) -> (Session, Parts) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": units}));
    let made = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 7.0, "length": 5.0, "lanes": 2, "phases": 2, "orientation": orientation}));
    (s, Parts::of(&made))
}

pub(crate) fn number(d: &Document, id: u32, row: &str) -> f64 {
    user_text(d, id, row).parse().unwrap_or_else(|_| panic!("shape {id} holds no number in {row}: {:?}", user_text(d, id, row)))
}

pub(crate) fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

pub(crate) fn shape(d: &Document, id: u32) -> &Shape {
    d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap()
}

/// The `UniqueID` of the shape `id`, empty for none.
pub(crate) fn unique(d: &Document, id: u32) -> String {
    shape(d, id).raw.get("UniqueID").unwrap_or("").to_owned()
}

/// The formula of the shape's own cell `name`, empty for none.
fn formula(d: &Document, id: u32, name: &str) -> String {
    match shape(d, id).sheet.cell(name).map(|cell| &cell.formula) {
        Some(FormulaSlot::Local(formula)) => formula.source.to_string(),
        _ => String::new(),
    }
}

/// What expects of a flowchart in `units` whose lanes are `orientation`.
pub(crate) fn assert_v7(d: &Document, parts: &Parts, units: &str, orientation: &str) {
    let at = format!("{units}, {orientation}");
    let us = units == "us";
    let upright = if orientation == "vertical" { "1" } else { "0" };
    assert_eq!(user_text(d, parts.frame, "numLanes"), "2", "{at}");
    for id in std::iter::once(&parts.frame).chain(&parts.phases) {
        assert_eq!(user_text(d, *id, "CFFVertical"), upright, "{at}: shape {id}");
    }
    for id in parts.all() {
        assert_eq!(user_text(d, id, "visMasterStencil"), if us { "xfunc_u.vss" } else { "xfunc_m.vss" }, "{at}: {}", role(d, id));
        assert_eq!(user_text(d, id, "visVersion"), "15", "{at}: {}", role(d, id));
    }
    let (lanes, phases, margin) = if us { (0.5, 0.25, 0.25) } else { (10.0 / 25.4, 5.0 / 25.4, 7.5 / 25.4) };
    assert!(near(number(d, parts.lane_list, "visHeadingHeight"), lanes), "{at}: {}", number(d, parts.lane_list, "visHeadingHeight"));
    assert!(near(number(d, parts.phase_list, "visHeadingHeight"), phases), "{at}: {}", number(d, parts.phase_list, "visHeadingHeight"));
    for id in &parts.phases {
        assert!(near(number(d, *id, "msvSDContainerMargin"), margin), "{at}: {}", number(d, *id, "msvSDContainerMargin"));
    }
    let inches = if us { "0.2500" } else { "0.2953" };
    for id in &parts.lanes {
        assert_eq!(user_text(d, *id, "visCFFSettings"), format!("/stg1=1, /stg2=1, /stg3=1, /stg4=2, /stg5={inches}, /stg6=0"), "{at}");
    }
    assert_eq!(number(d, parts.phase_list, "msvSDContainerLocked"), 1.0, "{at}: the list of phases is locked");
}

#[test]
fn a_new_flowchart_holds_the_rows_that_say_what_it_is_in_each_unit_and_each_way() {
    for units in ["us", "metric"] {
        for orientation in ["horizontal", "vertical"] {
            let (s, parts) = flowchart(units, orientation);
            assert_v7(doc(&s), &parts, units, orientation);
            check_session(&s).unwrap();
        }
    }
}

#[test]
fn every_part_holds_its_place_style_its_band_and_its_event_cells_and_none_of_the_cells_of_a_group() {
    let (s, parts) = flowchart("us", "horizontal");
    let d = doc(&s);
    for id in parts.all() {
        let role = role(d, id);
        assert_eq!(num(d, id, "ShapePlaceStyle"), 15.0, "{role}");
        let level = match role.as_str() {
            "frame" | "lanes" => -30_080.0,
            "lane" => -30_040.0,
            _ => -30_020.0,
        };
        assert_eq!(num(d, id, "DisplayLevel"), level, "{role}");
        let event = if matches!(role.as_str(), "lanes" | "phases") { "" } else { "RUNADDONWARGS(\"CFF14\",\"/cmd=20001\")" };
        assert_eq!((formula(d, id, "EventDrop").as_str(), formula(d, id, "EventMultiDrop").as_str()), (event, event), "{role}");
        for name in ["IsTextEditTarget", "DontMoveChildren", "NoObjHandles"] {
            assert!(shape(d, id).sheet.cell(name).is_none(), "{role} is a single shape, and holds {name}");
        }
    }
}

#[test]
fn a_lane_added_deleted_or_turned_is_counted_on_the_frame_and_in_every_lane_in_one_undo_step() {
    let (mut s, parts) = flowchart("us", "horizontal");
    let settings = |s: &Session, lanes: &[u32]| lanes.iter().map(|id| user_text(doc(s), *id, "visCFFSettings")).collect::<Vec<_>>();
    let new = u32::try_from(run(&mut s, "swimlane.insert", json!({"lane": parts.lanes[0]}))["id"].as_u64().unwrap()).unwrap();
    let three = [parts.lanes[0], parts.lanes[1], new];
    assert_eq!(user_text(doc(&s), parts.frame, "numLanes"), "3");
    assert!(settings(&s, &three).iter().all(|text| text.contains("/stg4=3, ")), "{:?}", settings(&s, &three));
    assert_eq!(user_text(doc(&s), new, "SwimlaneListGUID"), unique(doc(&s), parts.lane_list), "the new lane names the list");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(user_text(doc(&s), parts.frame, "numLanes"), "2", "one step takes back both");
    assert!(settings(&s, &parts.lanes).iter().all(|text| text.contains("/stg4=2, ")));
    assert!(doc(&s).find_shape(Owner::Page(1), new).is_none());
    run(&mut s, "swimlane.orientation", json!({"id": parts.frame, "orientation": "vertical"}));
    for id in std::iter::once(&parts.frame).chain(&parts.phases) {
        assert_eq!(user_text(doc(&s), *id, "CFFVertical"), "1", "shape {id} of the turned flowchart");
    }
    run(&mut s, "shape.delete", json!({"ids": [parts.lanes[1]]}));
    assert_eq!(user_text(doc(&s), parts.frame, "numLanes"), "1");
    assert!(settings(&s, &parts.lanes[..1])[0].contains("/stg4=1, "), "{:?}", settings(&s, &parts.lanes[..1]));
    check_session(&s).unwrap();
}

#[test]
fn a_margin_and_a_turned_label_are_written_in_the_settings_of_every_lane_and_a_phase_keeps_the_frames_margin() {
    let (mut s, parts) = flowchart("us", "horizontal");
    run(&mut s, "container.margin", json!({"ids": [parts.frame], "margin": 0.5}));
    for id in &parts.lanes {
        assert_eq!(user_text(doc(&s), *id, "visCFFSettings"), "/stg1=1, /stg2=1, /stg3=1, /stg4=2, /stg5=0.5000, /stg6=0");
    }
    for id in &parts.phases {
        assert!(near(number(doc(&s), *id, "msvSDContainerMargin"), 0.5), "phase {id}");
    }
    // A phase added later takes the frame's margin too.
    let new = u32::try_from(run(&mut s, "swimlane.insert_phase", json!({"phase": parts.phases[0]}))["id"].as_u64().unwrap()).unwrap();
    assert!(near(number(doc(&s), new, "msvSDContainerMargin"), 0.5));
    // One label turned is no turned list; all of them are.
    run(&mut s, "swimlane.rotate_label", json!({"ids": [parts.lanes[0]]}));
    assert_eq!(user_text(doc(&s), parts.lane_list, "visRotateLabel"), "0");
    run(&mut s, "swimlane.rotate_label", json!({"ids": [parts.lanes[1]]}));
    assert_eq!(user_text(doc(&s), parts.lane_list, "visRotateLabel"), "1");
    for id in &parts.lanes {
        assert_eq!(user_text(doc(&s), *id, "visCFFSettings"), "/stg1=1, /stg2=1, /stg3=1, /stg4=2, /stg5=0.5000, /stg6=1");
    }
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(user_text(doc(&s), parts.lane_list, "visRotateLabel"), "0", "the step of the turn takes the settings back");
    // A style says its number.
    run(&mut s, "swimlane.style", json!({"id": parts.frame, "style": "fill-3"}));
    assert!(user_text(doc(&s), parts.lanes[0], "visCFFSettings").starts_with("/stg1=6, "));
    check_session(&s).unwrap();
}

#[test]
fn every_part_has_a_unique_id_and_a_lane_names_its_lists() {
    let (s, parts) = flowchart("us", "horizontal");
    let d = doc(&s);
    let all: BTreeSet<String> = parts.all().iter().map(|id| unique(d, *id)).collect();
    assert_eq!(all.len(), 7, "{all:?}");
    assert!(all.iter().all(|id| id.len() == 38 && id.starts_with('{') && id.ends_with('}')), "{all:?}");
    for lane in &parts.lanes {
        assert_eq!(user_text(d, *lane, "SwimlaneListGUID"), unique(d, parts.lane_list));
    }
    // The two lists name each other as lists that overlap.
    assert_eq!(codes(d, parts.lane_list).get(&11), Some(&vec![parts.phase_list]));
    assert_eq!(codes(d, parts.phase_list).get(&11), Some(&vec![parts.lane_list]));
}

#[test]
fn a_flowchart_duplicated_has_unique_ids_of_its_own_and_its_lanes_name_its_own_list() {
    let (mut s, parts) = flowchart("us", "horizontal");
    let before: BTreeSet<u32> = doc(&s).page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
    run(&mut s, "shape.duplicate", json!({"ids": [parts.frame], "dx": 0.0, "dy": -4.0}));
    let copies: Vec<u32> = doc(&s).page(1).unwrap().shapes.iter().map(|shape| shape.id).filter(|id| !before.contains(id)).collect();
    assert_eq!(copies.len(), 7);
    let all: BTreeSet<String> = parts.all().iter().chain(&copies).map(|id| unique(doc(&s), *id)).collect();
    assert_eq!(all.len(), 14, "{all:?}");
    let list = *copies.iter().find(|id| role(doc(&s), **id) == "lanes").unwrap();
    let other = *copies.iter().find(|id| role(doc(&s), **id) == "phases").unwrap();
    for lane in copies.iter().filter(|id| role(doc(&s), **id) == "lane") {
        assert_eq!(user_text(doc(&s), *lane, "SwimlaneListGUID"), unique(doc(&s), list));
    }
    assert_eq!(codes(doc(&s), list).get(&11), Some(&vec![other]), "the copy's lists name each other");
    check_session(&s).unwrap();
}

#[test]
fn a_pool_counts_its_lanes_and_keeps_its_own_file_name_heading_and_style() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 5.5, "y": 4.25}));
    run(&mut s, "swimlane.insert", json!({}));
    let st = structure(&mut s);
    let (frame, list) = (u32::try_from(st["frame"].as_u64().unwrap()).unwrap(), u32::try_from(st["lane_list"].as_u64().unwrap()).unwrap());
    let d = doc(&s);
    assert_eq!((user_text(d, frame, "numLanes"), user_text(d, frame, "CFFVertical")), ("2".to_owned(), "0".to_owned()));
    for id in [frame, list] {
        assert_eq!(user_text(d, id, "visMasterStencil"), "bpmn_u.vssx");
        assert!(near(number(d, id, "visHeadingHeight"), 0.5), "shape {id}");
    }
    assert_eq!(user_text(d, frame, "msvShapeCategories"), "CFF Container;Pool");
    for lane in st["lanes"].as_array().unwrap() {
        let lane = u32::try_from(lane["id"].as_u64().unwrap()).unwrap();
        assert_eq!(user_text(d, lane, "visCFFSettings"), "/stg1=7, /stg2=0, /stg3=1, /stg4=2, /stg5=0.2500, /stg6=0");
        assert_eq!(user_text(d, lane, "SwimlaneListGUID"), unique(d, list));
        assert_eq!(user_text(d, lane, "visMasterStencil"), "bpmn_u.vssx");
    }
}

/// A frame another program made is told how many lanes it has, and no other row of it, nor any of another part, changes; a lane DiaCraft adds names the file's list.
#[test]
fn a_flowchart_of_another_program_keeps_what_it_says_but_for_the_count_of_its_lanes() {
    let mut d = sample(true);
    let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
    for at in 0..page.shapes.len() {
        let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
        let row = |name: &str| CellAddr::in_row("User", None, RowKey::name(name), "Value");
        match shape.id {
            1 => {
                Arc::make_mut(&mut shape.sheet).set_cell(&row("numLanes"), Cell::constant(Value::from_text("3"))).unwrap();
            }
            2 => shape.raw.push("UniqueID", "{0F0E0D0C-0B0A-4908-8706-050403020100}"),
            _ => {}
        }
    }
    let (mut s, _dir, _path) = opened(&d);
    let rows = |s: &Session, id: u32| shape(doc(s), id).sheet.sections.iter().find(|x| x.name.as_str() == "User").cloned();
    let before: Vec<_> = (2..=8).map(|id| rows(&s, id)).collect();
    let new = u32::try_from(run(&mut s, "swimlane.insert", json!({}))["id"].as_u64().unwrap()).unwrap();
    assert_eq!(user_text(doc(&s), 1, "numLanes"), "4");
    assert_eq!(user_text(doc(&s), new, "SwimlaneListGUID"), "{0F0E0D0C-0B0A-4908-8706-050403020100}");
    assert_eq!((2..=8).map(|id| rows(&s, id)).collect::<Vec<_>>(), before, "the file's own parts");
    assert_eq!(rows(&s, 1).unwrap().rows.len(), 1, "the frame has no other row of its own");
    assert_eq!((1..=8).filter(|id| !unique(doc(&s), *id).is_empty()).collect::<Vec<_>>(), [2], "and no part a new `UniqueID`");
    run(&mut s, "shape.delete", json!({"ids": [4]}));
    assert_eq!(user_text(doc(&s), 1, "numLanes"), "3");
}

/// An edit of another shape leaves an older flowchart as it is: its marks are given at a save.
#[test]
fn an_edit_of_a_shape_in_a_lane_writes_nothing_on_the_flowchart() {
    let (mut s, parts) = flowchart("us", "horizontal");
    let dropped = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.5}))["id"].clone();
    let old = before_the_marks(doc(&s));
    let (mut s, _dir, _path) = opened(&old);
    run(&mut s, "shape.move", json!({"ids": [dropped], "dx": 0.25, "dy": 0.0}));
    assert_eq!(user_text(doc(&s), parts.frame, "numLanes"), "0");
    assert!(parts.all().iter().all(|id| unique(doc(&s), *id).is_empty()));
}
