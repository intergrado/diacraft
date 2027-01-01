//! The member by which a frame, a lane and a phase in a file tell other programs where their titles are: what it holds and where
//! it stands. What a reader makes of it is in `headings/reading.rs`, and what stays when another program changed it in `headings/changed.rs`.

pub(crate) mod changed;
pub(crate) mod reading;

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Shape, ShapeType, Value};
use serde_json::json;

use super::masters::{file, row};
use super::parts::{Parts, flowchart, near, shape};
use super::save_as;
use crate::draw::container::lanes::swimlane::structure;
use crate::draw::container::lanes::swimlane_cells::opened;
use crate::draw::shapes::edit::doc;
use crate::support::odg_build::Dir;
use crate::{blank_session, run};

pub(crate) const KINDS: [(&str, &str); 4] = [("us", "horizontal"), ("us", "vertical"), ("metric", "horizontal"), ("metric", "vertical")];

/// Left, bottom, right and top, in the part's own coordinates.
type Box4 = [f64; 4];

/// The parts of a flowchart whose titles other programs ask for.
pub(crate) fn titled(parts: &Parts) -> Vec<u32> {
    [parts.frame].into_iter().chain(parts.lanes.iter().copied()).chain(parts.phases.iter().copied()).collect()
}

fn cell(shape: &Shape, name: &str) -> f64 {
    shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number).unwrap_or(f64::NAN)
}

fn formula(shape: &Shape, name: &str) -> String {
    match shape.sheet.cell(name).map(|cell| &cell.formula) {
        Some(FormulaSlot::Local(formula)) => formula.source.to_string(),
        _ => String::new(),
    }
}

/// The box that four cells and a turn of a quarter or none make, under the names of a shape's own box or of its text block.
fn box_of(shape: &Shape, names: [&str; 7]) -> Box4 {
    let [px, py, w, h, lx, ly, angle] = names.map(|name| cell(shape, name));
    let turned = |x: f64, y: f64| (px + (x - lx) * angle.cos() - (y - ly) * angle.sin(), py + (x - lx) * angle.sin() + (y - ly) * angle.cos());
    let (a, b) = (turned(0.0, 0.0), turned(w, h));
    [a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1)]
}

/// The heading member of the part: the only member it has.
pub(crate) fn heading(part: &Shape) -> &Arc<Shape> {
    assert_eq!(part.children.len(), 1, "shape {}: {:?}", part.id, part.kind);
    part.children.get(0).unwrap()
}

/// The part `id` of the drawing is a group whose one member shows nothing and has the box of the title as the part's own cells draw it. → the side of the title.
pub(crate) fn assert_heading(d: &Document, id: u32, at: &str) -> &'static str {
    let part = shape(d, id);
    let at = format!("{at}, shape {id}");
    assert_eq!(part.kind, ShapeType::Group, "{at}");
    let member = heading(part);
    assert_eq!((member.kind.clone(), member.master), (ShapeType::Shape, None), "{at}");
    assert!(member.text.is_none() && member.children.is_empty(), "{at}");
    assert!(member.sheet.sections.iter().all(|section| section.name.as_str() == "User"), "{at}: no figure");
    assert_eq!((cell(member, "FillPattern"), cell(member, "LinePattern")), (0.0, 0.0), "{at}");
    assert_eq!(row(member, "msvStructureType"), "\"Heading\"", "{at}");
    let title = box_of(part, ["TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight", "TxtLocPinX", "TxtLocPinY", "TxtAngle"]);
    let room = box_of(member, ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle"]);
    let (w, h) = (cell(part, "Width"), cell(part, "Height"));
    let near_all = |a: Box4, b: Box4| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1.0e-6);
    assert!(near_all(room, title), "{at}: the member is at {room:?}, the title at {title:?} of {w} by {h}");
    assert!(near(cell(member, "Width"), if near(room[2] - room[0], w) && !near(room[3] - room[1], h) { w } else { h }), "{at}: as long as its side");
    let (side, edge) = if near(room[3], h) && near(room[2] - room[0], w) {
        ("top", "Bottom")
    } else if near(room[0], 0.0) {
        ("left", "Right")
    } else {
        ("right", "Left")
    };
    assert_eq!(row(member, "msvSDContainerHeadingEdge"), format!("\"{edge}\""), "{at}: {side}");
    side
}

/// **The law of the member's place**: across the group and along it, and its length, are formulas and never plain numbers, on every page and in every master, whatever the file's way there was.
pub(crate) fn assert_law(d: &Document, at: &str) -> usize {
    let lists = d.pages.iter().map(|page| &page.shapes).chain(d.masters.iter().map(|master| &master.shapes));
    let mut held = 0;
    for part in lists.flat_map(|list| list.walk()).map(|(shape, _)| shape) {
        for member in part.children.iter().filter(|member| row(member, "msvStructureType") == "\"Heading\"" && member.text.is_none()) {
            held += 1;
            let group = format!("Sheet.{}!", part.id);
            let [x, y, length] = ["PinX", "PinY", "Width"].map(|name| formula(member, name));
            assert!(!x.is_empty() && !y.is_empty(), "{at}: shape {} is at ({x:?}, {y:?}) of shape {}", member.id, part.id);
            assert!(length.starts_with(&group), "{at}: shape {} is as long as {length:?}", member.id);
            assert!(x.starts_with(&group) || y.starts_with(&group), "{at}: shape {} is at ({x}, {y})", member.id);
        }
    }
    held
}

/// Every part of the structure in the drawing's file has its member, and the lists have none.
fn assert_all(d: &Document, parts: &Parts, at: &str) -> Vec<&'static str> {
    for list in [parts.lane_list, parts.phase_list] {
        assert_eq!((shape(d, list).kind.clone(), shape(d, list).children.len()), (ShapeType::Shape, 0), "{at}: list {list}");
    }
    let mut numbers: Vec<u32> = d.page(1).unwrap().shapes.walk().map(|(shape, _)| shape.id).collect();
    let count = numbers.len();
    numbers.sort_unstable();
    numbers.dedup();
    assert_eq!(numbers.len(), count, "{at}: every shape has a number of its own");
    titled(parts).into_iter().map(|id| assert_heading(d, id, at)).collect()
}

#[test]
fn the_frame_each_lane_and_each_phase_in_a_file_hold_a_member_that_has_the_box_of_the_title() {
    let dir = Dir::new();
    for (units, orientation) in KINDS {
        for ext in ["vsdx", "vsdm", "vstx", "vstm"] {
            let at = format!("{units}, {orientation}, {ext}");
            let (mut s, parts) = flowchart(units, orientation);
            let path = dir.path(&format!("{units}-{orientation}.{ext}"));
            save_as(&mut s, &path);
            let d = file(&path);
            let want = if orientation == "horizontal" { ["top", "left", "left", "top", "top"] } else { ["top", "top", "top", "left", "left"] };
            assert_eq!(assert_all(&d, &parts, &at), want, "{at}");
            assert_eq!(assert_law(&d, &at), 5 + 3, "{at}: five parts and three masters");
            let depths = titled(&parts).into_iter().map(|id| cell(heading(shape(&d, id)), "Height")).collect::<Vec<f64>>();
            let (title, band) = if units == "us" { (0.5, 0.25) } else { (10.0 / 25.4, depths[3]) };
            assert!(depths.iter().zip([title, title, title, band, band]).all(|(a, b)| near(*a, b)), "{at}: {depths:?}");
        }
    }
}

/// The cells of the member as other programs were seen to take it, in a part and in its master.
#[test]
fn the_member_holds_these_cells_and_stands_for_the_member_of_the_master() {
    let dir = Dir::new();
    let (mut s, parts) = flowchart("us", "horizontal");
    let path = dir.path("lanes.vsdx");
    save_as(&mut s, &path);
    let d = file(&path);
    let across = [("PinX", "#Width*0.5"), ("PinY", "#Height-Height*0.5"), ("Width", "#Width*1")];
    let down = [("PinX", "Height*0.5"), ("PinY", "#Height*0.5"), ("Width", "#Height*1")];
    for (id, name, place) in [(parts.frame, "CFF Container", across), (parts.lanes[1], "Swimlane", down), (parts.phases[1], "Separator", across)] {
        let master = d.masters.iter().find(|master| master.name_u.as_deref() == Some(name)).unwrap();
        let held = master.shapes.get(0).unwrap();
        assert_eq!((held.id, held.kind.clone(), master.shapes.len()), (5, ShapeType::Group, 1), "{name}");
        assert_eq!(shape(&d, id).master, Some(master.id), "{name}");
        for (group, member) in [(held, heading(held)), (&Arc::new(shape(&d, id).clone()), heading(shape(&d, id)))] {
            for (cell, want) in place {
                assert_eq!(formula(member, cell), want.replace('#', &format!("Sheet.{}!", group.id)), "{name}: {cell} of shape {}", member.id);
            }
            assert_eq!((formula(member, "LocPinX"), formula(member, "LocPinY")), ("Width*0.5".to_owned(), "Height*0.5".to_owned()), "{name}");
            let cells: Vec<&str> = member.sheet.cells.keys().map(|name| name.as_str()).collect();
            assert_eq!(cells, ["Angle", "FillPattern", "Height", "LinePattern", "LocPinX", "LocPinY", "ObjType", "PinX", "PinY", "Width"], "{name}");
            assert_eq!(cell(member, "ObjType"), 4.0, "{name}");
        }
        assert_eq!((heading(held).id, heading(held).master_shape), (6, None), "{name}");
        assert_eq!(heading(shape(&d, id)).master_shape, Some(6), "{name}");
        let links = heading(held).sheet.links;
        assert_eq!((links.line, links.fill, links.text), (Some(0), Some(0), Some(0)), "{name}");
    }
}

/// The drawing with the words of the shape `id` not shown. No command hides them; a file may.
fn with_words_hidden(d: &Document, id: u32) -> Document {
    let mut d = d.clone();
    let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
    let at = page.shapes.iter().position(|shape| shape.id == id).unwrap();
    let sheet = &mut Arc::make_mut(page.shapes.get_mut(at).unwrap()).sheet;
    Arc::make_mut(sheet).set_cell(&CellAddr::direct("HideText"), Cell::constant(Value::from_number(1.0).unwrap())).unwrap();
    d
}

/// The real sizes: in every look of a flowchart, for lanes from the left and from the right, with a title made taller and one that is turned or not shown.
#[test]
fn the_member_has_the_real_size_of_the_title_in_every_style_and_after_every_change_of_a_title() {
    let dir = Dir::new();
    let path = dir.path("lanes.vsdx");
    for (units, orientation) in KINDS {
        for style in &diacraft_engine::draw::container::swimlane_style::FLOWCHART_STYLES {
            let at = format!("{units}, {orientation}, {}", style.id);
            let (mut s, parts) = flowchart(units, orientation);
            run(&mut s, "swimlane.style", json!({"style": style.id}));
            for direction in ["left_to_right", "right_to_left"] {
                run(&mut s, "swimlane.direction", json!({"direction": direction}));
                save_as(&mut s, &path);
                let sides = assert_all(&file(&path), &parts, &format!("{at}, {direction}"));
                assert_eq!(sides[0] == "top", !style.side_title, "{at}, {direction}: {sides:?}");
                assert_law(&file(&path), &at);
            }
        }
        let at = format!("{units}, {orientation}");
        let (mut s, parts) = flowchart(units, orientation);
        run(&mut s, "sheet.set_cell", json!({"id": parts.frame, "cell": "User.visHeadingHeight.Value", "formula": "0.75"}));
        run(&mut s, "swimlane.style", json!({"style": "fill-1"}));
        run(&mut s, "swimlane.rotate_label", json!({"ids": [parts.frame]}));
        let (mut s, _dir, _path) = opened(&with_words_hidden(doc(&s), parts.lanes[0]));
        save_as(&mut s, &path);
        let d = file(&path);
        assert!(near(cell(heading(shape(&d, parts.frame)), "Height"), 0.75), "{at}: a taller title");
        assert_all(&d, &parts, &format!("{at}, a taller title, a turned label and one not shown"));
    }
}

/// A lane added, one moved and a phase dragged, all after a save and an open.
#[test]
fn the_members_follow_what_a_person_does_to_a_flowchart_that_was_opened() {
    let dir = Dir::new();
    for (units, orientation) in KINDS {
        let at = format!("{units}, {orientation}");
        let (mut s, parts) = flowchart(units, orientation);
        let path = dir.path("lanes.vsdx");
        save_as(&mut s, &path);
        let first = file(&path);
        let mut back = super::reopened(&path);
        let new = u32::try_from(run(&mut back, "swimlane.insert", json!({"lane": parts.lanes[0]}))["id"].as_u64().unwrap()).unwrap();
        run(&mut back, "swimlane.move", json!({"lane": parts.lanes[1], "to": 0}));
        run(&mut back, "swimlane.resize", json!({"id": parts.phases[0], "size": 3.5}));
        let saved = run(&mut back, "file.save", json!({}));
        assert_eq!(saved["checked"]["classes"], json!([]), "{at}: {saved}");
        let d = file(&path);
        let lanes: Vec<u32> =
            structure(&mut back)["lanes"].as_array().unwrap().iter().map(|lane| u32::try_from(lane["id"].as_u64().unwrap()).unwrap()).collect();
        assert_eq!(lanes, [parts.lanes[1], parts.lanes[0], new], "{at}");
        let now = Parts { lanes, ..parts };
        assert_all(&d, &now, &at);
        assert_eq!(assert_law(&d, &at), 6 + 3, "{at}");
        assert_eq!(d.masters, first.masters, "{at}: the masters are as they were");
    }
}

/// The frame and the lanes of a pool, lying and standing, and those of the pools of a template. The list has none.
#[test]
fn a_pool_and_its_lanes_have_a_heading_member_and_the_list_has_none() {
    let dir = Dir::new();
    let mut lying = blank_session();
    run(&mut lying, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 5.0, "y": 5.0}));
    let lane = pools(doc(&lying))[0].1[0];
    run(&mut lying, "swimlane.insert", json!({"lane": lane}));
    let mut standing = blank_session();
    run(&mut standing, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 5.0, "y": 5.0}));
    run(&mut standing, "swimlane.orientation", json!({"orientation": "vertical"}));
    let mut template = blank_session();
    run(&mut template, "file.new", json!({"template": "bpmn_leave_request"}));
    for (what, s, side, count) in
        [("lying", &mut lying, "left", 1), ("standing", &mut standing, "top", 1), ("the template", &mut template, "left", 2)]
    {
        let path = dir.path("pool.vsdx");
        save_as(s, &path);
        let d = file(&path);
        let held = pools(&d);
        assert_eq!((held.len(), &held), (count, &pools(doc(s))), "{what}");
        for (frame, lanes) in &held {
            for id in [frame].into_iter().chain(lanes) {
                assert_eq!(assert_heading(&d, *id, what), side, "{what}: shape {id}");
                assert!(near(cell(heading(shape(&d, *id)), "Height"), 0.5), "{what}: shape {id} has a strip of half an inch");
            }
        }
        let parts: usize = held.iter().map(|(_, lanes)| 1 + lanes.len()).sum();
        // (The frame's master and the lanes'.)
        assert_eq!(assert_law(&d, what), parts + 2, "{what}: no other shape has one");
        let back = super::reopened(&path);
        assert_eq!(assert_law(doc(&back), what), 0, "{what}: opened again");
        assert_eq!(doc(&back).page(1).unwrap().shapes.walk().count(), doc(s).page(1).unwrap().shapes.walk().count(), "{what}: opened again");
        let _ = std::fs::remove_file(&path);
    }
}

/// The frames of the pools on the first page, each with its lanes.
fn pools(d: &Document) -> Vec<(u32, Vec<u32>)> {
    let role = |shape: &Shape| row(shape, "DiaCraftSwimlane");
    let shapes = &d.page(1).unwrap().shapes;
    let inside = |frame: &Shape, lane: &Shape| {
        let half = |shape: &Shape, side: &str| cell(shape, side) / 2.0;
        let apart = |pin: &str, side: &str| (cell(frame, pin) - cell(lane, pin)).abs() <= half(frame, side) - half(lane, side) + 1.0e-6;
        apart("PinX", "Width") && apart("PinY", "Height")
    };
    let mut held: Vec<(u32, Vec<u32>)> = shapes
        .iter()
        .filter(|shape| role(shape) == "\"pool\"")
        .map(|frame| (frame.id, shapes.iter().filter(|lane| role(lane) == "\"lane\"" && inside(frame, lane)).map(|lane| lane.id).collect()))
        .collect();
    held.sort_unstable();
    held
}
