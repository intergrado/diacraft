//! AutoConnect ("Drop a master on an AutoConnect arrow"): `connector.autoconnect`.

use diacraft_doc::{CellAddr, CellEdit, Document, Owner, Resolver, SectionKey, SheetRef, Value, WriteOrigin};
use diacraft_engine::EngineError;
use diacraft_engine::Session;
use diacraft_engine::draw::route::Dir;
use diacraft_engine::draw::{autoconnect_centre, connection_points, shape_corners};
use serde_json::json;

use crate::draw::connect::connectors::connect_style::cell;
use crate::draw::shapes::edit::{doc, drop_shape, id_of, route};
use crate::stencil::store::stencil_open::with_stencil;
use crate::{blank_session, check_session, run, sideways_borderless_session, snapshot};

type P = (f64, f64);

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

fn near_point(a: P, b: P) -> bool {
    near(a.0, b.0) && near(a.1, b.1)
}

/// The box of a shape on the page: left, bottom, right, top.
fn bounds(d: &Document, id: u32) -> (f64, f64, f64, f64) {
    let c = shape_corners(d, 1, id).unwrap();
    let (xs, ys): (Vec<f64>, Vec<f64>) = c.iter().copied().unzip();
    (
        xs.iter().copied().fold(f64::INFINITY, f64::min),
        ys.iter().copied().fold(f64::INFINITY, f64::min),
        xs.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        ys.iter().copied().fold(f64::NEG_INFINITY, f64::max),
    )
}

fn centre(d: &Document, id: u32) -> P {
    let b = bounds(d, id);
    ((b.0 + b.2) / 2.0, (b.1 + b.3) / 2.0)
}

#[test]
fn an_arrow_makes_a_copy_beside_the_shape_and_a_connector_glued_to_the_whole_of_each() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    let r = run(&mut s, "connector.autoconnect", json!({"from": a, "direction": "right"}));
    let (shape, connector) = (u32::try_from(r["id"].as_u64().unwrap()).unwrap(), u32::try_from(r["connector"].as_u64().unwrap()).unwrap());
    assert_eq!((shape, connector), (2, 3));
    // The rectangle is 1.5 by 1 at (3, 4): its box ends at x 3.75, the gap is 0.75, the copy is as wide and centred on the same height.
    assert_eq!(r["begin"], json!({"id": 1, "point": null}));
    assert_eq!(r["end"], json!({"id": 2, "point": null}));
    assert_eq!((r["width"].as_f64(), r["height"].as_f64()), (Some(1.5), Some(1.0)));
    assert!(near(r["x"].as_f64().unwrap(), 5.25) && near(r["y"].as_f64().unwrap(), 4.0), "{r}");
    let d = doc(&s);
    assert!(near_point(centre(d, shape), (5.25, 4.0)));
    assert_eq!(
        d.page(1).unwrap().shapes.iter().find(|s| s.id == shape).unwrap().master,
        d.page(1).unwrap().shapes.iter().find(|s| s.id == a).unwrap().master,
        "a copy is of the same master"
    );
    // The connector runs from the right side of the first to the left side of the copy, one leg of three quarters of an inch.
    let r = route(d, connector);
    assert!(near_point(r[0], (3.75, 4.0)) && near_point(r[r.len() - 1], (4.5, 4.0)), "{r:?}");
    assert_eq!(r.len(), 2);
    assert_eq!(cell(d, connector, "EndArrow"), Some(4.0));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn each_of_the_four_arrows_goes_its_own_way_and_its_connector_runs_between_the_sides_that_face_each_other() {
    for (direction, want) in [("right", (5.25, 4.0)), ("left", (0.75, 4.0)), ("up", (3.0, 5.75)), ("down", (3.0, 2.25))] {
        let mut s = blank_session();
        let a = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
        let r = run(&mut s, "connector.autoconnect", json!({"from": a, "direction": direction}));
        let d = doc(&s);
        let shape = u32::try_from(r["id"].as_u64().unwrap()).unwrap();
        // 1.5 wide and 1 high: a gap of 0.75 and half the width (or the height) to the centre of the copy.
        assert!(near_point(centre(d, shape), want), "{direction}: {:?} for {want:?}", centre(d, shape));
        assert_eq!((&r["begin"], &r["end"]), (&json!({"id": a, "point": null}), &json!({"id": shape, "point": null})), "{direction}: {r}");
        // From the middle of the side the arrow is on, straight, and the same length as the gap.
        let (from, to) = match direction {
            "right" => ((3.75, 4.0), (4.5, 4.0)),
            "left" => ((2.25, 4.0), (1.5, 4.0)),
            "up" => ((3.0, 4.5), (3.0, 5.25)),
            _ => ((3.0, 3.5), (3.0, 2.75)),
        };
        let line = route(d, u32::try_from(r["connector"].as_u64().unwrap()).unwrap());
        assert_eq!(line.len(), 2, "{direction}: {line:?}");
        assert!(near_point(line[0], from) && near_point(line[1], to), "{direction}: {line:?}");
    }
}

#[test]
fn a_chosen_master_is_dropped_beside_the_shape_as_shape_drop_would_and_the_page_gap_is_used() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    // The page's AvenueSizeX is 2: the gap there.
    s.edit("avenue", |d| {
        d.write_cell(&diacraft_doc::SheetRef::Page(1), &CellAddr::direct("AvenueSizeX"), CellEdit::Value(Value::from_text("2")), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
    let r = run(&mut s, "connector.autoconnect", json!({"from": a, "direction": "right", "master": "legacy.ellipse"}));
    assert_eq!(r["name"], "Legacy Ellipse");
    assert_eq!((r["width"].as_f64(), r["height"].as_f64()), (Some(1.5), Some(1.0)));
    let shape = u32::try_from(r["id"].as_u64().unwrap()).unwrap();
    let d = doc(&s);
    assert!(near_point(centre(d, shape), (3.75 + 2.0 + 0.75, 4.0)), "{:?}", centre(d, shape));
    // The master is the document's now, and the shape an instance of it, as a drop leaves it.
    assert!(d.masters.iter().any(|m| m.name.as_deref() == Some("Legacy Ellipse")));
    // A master of the flowchart stencil, named with its stencil.
    let r = run(&mut s, "connector.autoconnect", json!({"from": shape, "direction": "down", "master": "Decision", "stencil": "flowchart"}));
    assert_eq!(r["name"], "Decision");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_master_of_an_opened_stencil_is_dropped_the_way_shape_drop_drops_it() {
    let (mut s, _dir) = with_stencil();
    let a = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    let r = run(&mut s, "connector.autoconnect", json!({"from": a, "direction": "right", "master": "Process", "stencil": "file-1"}));
    assert!(near(r["width"].as_f64().unwrap(), 1.5) && near(r["height"].as_f64().unwrap(), 0.8), "{r}");
    let shape = u32::try_from(r["id"].as_u64().unwrap()).unwrap();
    let d = doc(&s);
    assert!(near_point(centre(d, shape), (5.25, 4.0)), "{:?}", centre(d, shape));
    assert_eq!((&r["begin"], &r["end"]), (&json!({"id": a, "point": null}), &json!({"id": shape, "point": null})), "{r}");
    let e = s.execute("connector.autoconnect", &json!({"from": a, "direction": "right", "master": "Nothing", "stencil": "file-1"})).unwrap_err();
    assert!(e.to_string().contains("no master"), "{e}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_second_arrow_on_the_same_side_makes_the_next_shape_beside_the_first_and_not_on_top_of_it() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    let first = u32::try_from(run(&mut s, "connector.autoconnect", json!({"from": a, "direction": "right"}))["id"].as_u64().unwrap()).unwrap();
    let second = u32::try_from(run(&mut s, "connector.autoconnect", json!({"from": a, "direction": "right"}))["id"].as_u64().unwrap()).unwrap();
    let third = u32::try_from(run(&mut s, "connector.autoconnect", json!({"from": a, "direction": "right"}))["id"].as_u64().unwrap()).unwrap();
    let d = doc(&s);
    let boxes = [bounds(d, first), bounds(d, second), bounds(d, third)];
    for (i, p) in boxes.iter().enumerate() {
        for q in boxes.iter().skip(i + 1) {
            assert!(p.2 <= q.0 + 1e-9 || q.2 <= p.0 + 1e-9 || p.3 <= q.1 + 1e-9 || q.3 <= p.1 + 1e-9, "{p:?} over {q:?}");
        }
    }
    // They are in one column, a box and a gap apart: 1 + 0.75 high.
    let ys: Vec<f64> = [first, second, third].iter().map(|id| centre(d, *id).1).collect();
    assert!(near(ys[0], 4.0) && near(ys[1], 5.75) && near(ys[2], 2.25), "{ys:?}");
    assert!([first, second, third].iter().all(|id| near(centre(d, *id).0, 5.25)));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn the_arrow_of_a_turned_or_flipped_shape_leaves_it_by_the_side_that_faces_that_way_on_the_page() {
    for (what, command) in [
        ("turned a quarter", json!({"ids": [1], "by": 90})),
        ("turned half", json!({"ids": [1], "by": 180})),
        ("flipped", json!({"ids": [1], "axis": "horizontal"})),
    ] {
        let mut s = blank_session();
        let a = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
        if what == "flipped" {
            run(&mut s, "shape.flip", command);
        } else {
            run(&mut s, "shape.rotate", command);
        }
        let r = run(&mut s, "connector.autoconnect", json!({"from": a, "direction": "right"}));
        let d = doc(&s);
        assert_eq!(r["begin"], json!({"id": a, "point": null}), "{what}: {r}");
        let line = route(d, u32::try_from(r["connector"].as_u64().unwrap()).unwrap());
        let box_a = bounds(d, a);
        assert!(near_point(line[0], (box_a.2, 4.0)), "{what}: it leaves the right side of the box: {line:?}");
        assert!(line[1].0 > line[0].0 && near(line[1].1, line[0].1), "{what}: and runs to the right: {line:?}");
        let shape = u32::try_from(r["id"].as_u64().unwrap()).unwrap();
        assert!(near(bounds(d, shape).0, box_a.2 + 0.75), "{what}: the gap is from the box on the page");
    }
}

#[test]
fn a_copy_has_the_look_and_the_size_of_the_shape_and_not_its_words() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.ellipse", 3.0, 4.0);
    run(&mut s, "shape.set_text", json!({"id": a, "text": "Start"}));
    run(&mut s, "shape.format", json!({"ids": [a], "fill": "#336699", "weight": 2}));
    run(&mut s, "shape.resize", json!({"id": a, "x": 2.0, "y": 3.5, "width": 2.0, "height": 1.0}));
    let r = run(&mut s, "connector.autoconnect", json!({"from": a, "direction": "down"}));
    let shape = u32::try_from(r["id"].as_u64().unwrap()).unwrap();
    let d = doc(&s);
    assert_eq!((r["width"].as_f64(), r["height"].as_f64()), (Some(2.0), Some(1.0)), "the size of the shape as it is");
    let text_of = |id: u32| d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap().text.is_some();
    assert!(text_of(a) && !text_of(shape), "the copy is made to be written in");
    let s_after = run(&mut s, "shape.formatting", json!({"ids": [a, shape]}));
    assert_eq!(s_after["shapes"][0]["fill"], s_after["shapes"][1]["fill"], "the same fill");
    assert_eq!(s_after["shapes"][0]["weight"], s_after["shapes"][1]["weight"], "the same line");
}

#[test]
fn a_shape_with_no_connection_point_is_glued_to_as_a_whole_like_connector_add_glues_it() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 2.0, 4.0);
    let b = drop_shape(&mut s, "legacy.ellipse", 3.5, 4.0);
    // A group has no connection point of its own: the connector is glued to the whole of it, as connector.add glues it.
    let group = u32::try_from(run(&mut s, "shape.group", json!({"ids": [a, b]}))["id"].as_u64().unwrap()).unwrap();
    assert!(connection_points(doc(&s), 1, group).is_empty());
    let shapes_before = doc(&s).page(1).unwrap().shapes.len();
    let made = run(&mut s, "connector.autoconnect", json!({"from": group, "direction": "right"}));
    assert_eq!(made["begin"], json!({"id": group, "point": null}), "{made}");
    assert_eq!(made["end"], json!({"id": made["id"], "point": null}), "the copy of a group is a group, glued to as a whole too: {made}");
    assert_eq!(doc(&s).page(1).unwrap().shapes.len(), shapes_before + 2, "the copy and the connector");
    // The connector leaves the group's right side, level with it, and is glued to it by a row of the page.
    let d = doc(&s);
    let connector = u32::try_from(made["connector"].as_u64().unwrap()).unwrap();
    let rows: Vec<(u32, u32)> =
        d.page(1).unwrap().connects.iter().filter(|c| c.from_sheet == connector).map(|c| (c.to_sheet, c.to_part.unwrap_or(0))).collect();
    assert!(rows.contains(&(group, 3)), "{rows:?}");
    let group_box = bounds(d, group);
    assert!(near(cell(d, connector, "BeginX").unwrap(), group_box.2), "the begin is on the group's right side: {group_box:?}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_refused_arrow_changes_nothing_and_says_why() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    let b = drop_shape(&mut s, "legacy.ellipse", 6.0, 4.0);
    let c = crate::draw::shapes::edit::id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    let was = snapshot(&s);
    for (what, params, words) in [
        ("a connector", json!({"from": c, "direction": "right"}), "connector"),
        ("a shape that is not there", json!({"from": 99, "direction": "right"}), "no shape 99"),
        ("a direction that is not one", json!({"from": a, "direction": "northwest"}), "direction"),
        ("no direction", json!({"from": a}), "direction"),
        ("a master that is not there", json!({"from": a, "direction": "up", "master": "nothing"}), "no master"),
        ("a stencil without a master", json!({"from": a, "direction": "up", "stencil": "basic"}), "stencil"),
        ("a stencil that is not open", json!({"from": a, "direction": "up", "master": "x", "stencil": "file-9"}), "no stencil"),
        ("a page that is not there", json!({"from": a, "direction": "up", "page": 9}), "page"),
    ] {
        let e = s.execute("connector.autoconnect", &params).unwrap_err();
        assert!(e.to_string().contains(words), "{what}: {e}");
        assert_eq!(snapshot(&s), was, "{what}");
    }
}

#[test]
fn it_is_one_undo_step_and_the_ids_are_never_given_twice() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    let before = snapshot(&s);
    let r = run(&mut s, "connector.autoconnect", json!({"from": a, "direction": "right"}));
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "the shape, its move and the connector come back together");
    let again = run(&mut s, "connector.autoconnect", json!({"from": a, "direction": "right"}));
    assert!(again["id"].as_u64() > r["id"].as_u64(), "an id the session gave is not given again: {r} then {again}");
    assert!(again["connector"].as_u64() > r["connector"].as_u64());
}

#[test]
fn a_window_asks_where_a_shape_of_a_size_would_go_for_its_preview() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    let c = autoconnect_centre(doc(&s), 1, a, Dir::Up, (1.0, 0.5)).unwrap();
    assert!(near_point(c, (3.0, 4.5 + 0.75 + 0.25)), "{c:?}");
    let r = run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"x": 9, "y": 9}}));
    assert_eq!(autoconnect_centre(doc(&s), 1, crate::draw::shapes::edit::id_of(&r), Dir::Up, (1.0, 1.0)), None, "a connector has no arrows");
    assert_eq!(autoconnect_centre(doc(&s), 1, 99, Dir::Up, (1.0, 1.0)), None);
}

#[test]
fn a_shape_made_past_the_edge_of_a_page_with_auto_size_grows_the_page_in_the_same_undo_step() {
    use crate::draw::connect::connectors::connect_style::page_cell;
    // To the right: the new shape's box reaches 12.5 past the edge at 11, and the page takes a sheet (11 inches) more; nothing is moved.
    let mut s = sideways_borderless_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 9.5, 4.0);
    run(&mut s, "page.auto_size", json!({"on": true}));
    let before = snapshot(&s);
    let r = run(&mut s, "connector.autoconnect", json!({"from": a, "direction": "right"}));
    let d = doc(&s);
    assert_eq!(page_cell(d, "PageWidth"), Some(22.0));
    assert!(
        near_point(centre(d, a), (9.5, 4.0)) && near_point(centre(d, u32::try_from(r["id"].as_u64().unwrap()).unwrap()), (11.75, 4.0)),
        "nothing moved"
    );
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1, "the shape, the connector and the growth are one step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
    assert_eq!(check_session(&s), Ok(()));

    // To the left: the box reaches -2 and the page grows on its left, which moves everything on it a sheet to the right, the new shape and
    // its connector with it; the answer says where the shape is now.
    let mut s = sideways_borderless_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 1.0, 4.0);
    run(&mut s, "page.auto_size", json!({"on": true}));
    let before = snapshot(&s);
    let r = run(&mut s, "connector.autoconnect", json!({"from": a, "direction": "left"}));
    let (shape, connector) = (u32::try_from(r["id"].as_u64().unwrap()).unwrap(), u32::try_from(r["connector"].as_u64().unwrap()).unwrap());
    let d = doc(&s);
    assert_eq!(page_cell(d, "PageWidth"), Some(22.0));
    assert!(near_point(centre(d, a), (12.0, 4.0)), "the old shape was carried by the growth: {:?}", centre(d, a));
    assert!(near_point(centre(d, shape), (9.75, 4.0)), "{:?}", centre(d, shape));
    assert!(near(r["x"].as_f64().unwrap(), 9.75) && near(r["y"].as_f64().unwrap(), 4.0), "the answer is read after the growth: {r}");
    let line = route(d, connector);
    assert!(near_point(line[0], (11.25, 4.0)) && near_point(line[line.len() - 1], (10.5, 4.0)), "the connector runs across the gap: {line:?}");
    assert_eq!(line.len(), 2);
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
    // With Auto Size off the page stays and the shape is off it.
    let mut s = sideways_borderless_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 1.0, 4.0);
    let r = run(&mut s, "connector.autoconnect", json!({"from": a, "direction": "left"}));
    assert_eq!(page_cell(doc(&s), "PageWidth"), Some(11.0));
    assert!(near(r["x"].as_f64().unwrap(), -1.25), "{r}");
}

/// The connection points of shape `id` on page 1, as `X`, `Y`, `DirX` and `DirY`.
fn points_of(d: &Document, id: u32) -> Vec<(String, String, f64, f64)> {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let Some(rows) = Resolver::new(d).effective_rows(&SheetRef::Shape(at), &SectionKey::new("Connection", None)) else { return Vec::new() };
    rows.iter()
        .map(|row| {
            let cell = |name: &str| row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(_, found)| found.value.cell);
            let number = |name: &str| cell(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(0.0);
            let said = |name: &str| cell(name).and_then(|c| c.formula.text()).map_or_else(|| number(name).to_string(), str::to_owned);
            (said("X"), said("Y"), number("DirX"), number("DirY"))
        })
        .collect()
}

fn formula_of(d: &Document, id: u32, name: &str) -> Option<String> {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    Resolver::new(d)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct(name))
        .and_then(|found| found.value.cell.and_then(|c| c.formula.text().map(str::to_owned)))
}

/// The `Connect` row of the end of connector `id`: its shape and its `ToPart`.
fn end_connect(d: &Document, id: u32) -> Option<(u32, Option<u32>)> {
    d.page(1)?.connects.iter().find(|c| c.from_sheet == id && c.from_cell.as_deref() == Some("EndX")).map(|c| (c.to_sheet, c.to_part))
}

fn drawn_box(s: &mut Session, tool: &str, points: [[f64; 2]; 2]) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": points})))
}

/// Two drawings of one source shape and one drawn target shape.
fn pair(tool: &str, points: [[f64; 2]; 2]) -> (Session, Session, u32, u32) {
    let build = || {
        let mut s = blank_session();
        let from = drop_shape(&mut s, "legacy.rectangle", 1.0, 2.0);
        let to = drawn_box(&mut s, tool, points);
        (s, from, to)
    };
    let (auto, from, to) = build();
    let (add, from_add, to_add) = build();
    assert_eq!((from, to), (from_add, to_add));
    (auto, add, from, to)
}

/// `connector.autoconnect` with `at` gives the same end cells, connect row and new connection point as `connector.add` with `{id, x, y}`.
fn assert_at_as_add(mut auto: Session, mut add: Session, from: u32, to: u32, at: P) {
    let made = run(&mut auto, "connector.autoconnect", json!({"from": from, "direction": "right", "to": to, "at": [at.0, at.1]}));
    let added = run(&mut add, "connector.add", json!({"page": 1, "from": {"id": from}, "to": {"id": to, "x": at.0, "y": at.1}}));
    assert_eq!(made["end"], added["end"], "the same end in the answer");
    let (made_id, added_id) = (u32::try_from(made["connector"].as_u64().unwrap()).unwrap(), u32::try_from(added["id"].as_u64().unwrap()).unwrap());
    let (d_made, d_added) = (doc(&auto), doc(&add));
    for name in ["BeginX", "BeginY", "EndX", "EndY"] {
        assert_eq!(
            (formula_of(d_made, made_id, name), cell(d_made, made_id, name)),
            (formula_of(d_added, added_id, name), cell(d_added, added_id, name)),
            "{name}"
        );
    }
    assert_eq!(end_connect(d_made, made_id), end_connect(d_added, added_id), "the same connect row");
    assert_eq!(points_of(d_made, to), points_of(d_added, to), "the same connection point");
    assert!(!points_of(d_made, to).is_empty(), "a connection point is there");
    assert_eq!(check_session(&auto), Ok(()));
    assert_eq!(check_session(&add), Ok(()));
}

#[test]
fn at_on_a_rectangles_right_edge_at_a_third_of_its_height_glues_as_connector_add() {
    let (auto, add, from, to) = pair("rectangle", [[2.0, 4.0], [4.0, 6.0]]);
    assert_at_as_add(auto, add, from, to, (4.0, 4.0 + 2.0 / 3.0));
}

#[test]
fn at_on_an_ellipse_glues_as_connector_add() {
    let (auto, add, from, to) = pair("ellipse", [[2.0, 4.0], [6.0, 6.0]]);
    assert_at_as_add(auto, add, from, to, (6.0, 5.0));
}

#[test]
fn at_on_a_containers_edge_glues_as_connector_add() {
    let build = || {
        let mut s = blank_session();
        let from = drop_shape(&mut s, "legacy.rectangle", 1.0, 2.0);
        let inner = drawn_box(&mut s, "rectangle", [[4.0, 4.0], [6.0, 6.0]]);
        let to = id_of(&run(&mut s, "container.add", json!({"page": 1, "ids": [inner]})));
        (s, from, to)
    };
    let (auto, from, to) = build();
    let (add, from_add, to_add) = build();
    assert_eq!((from, to), (from_add, to_add));
    let (_, bottom, right, top) = bounds(doc(&auto), to);
    assert_at_as_add(auto, add, from, to, (right, bottom + (top - bottom) / 3.0));
}

#[test]
fn at_on_a_shape_that_draws_no_edge_is_refused_in_the_same_words_as_connector_add() {
    let build = || {
        let mut s = blank_session();
        let from = drop_shape(&mut s, "legacy.rectangle", 1.0, 2.0);
        let first = drawn_box(&mut s, "rectangle", [[4.0, 4.0], [6.0, 6.0]]);
        let second = drawn_box(&mut s, "rectangle", [[7.0, 4.0], [9.0, 6.0]]);
        let to = id_of(&run(&mut s, "shape.group", json!({"ids": [first, second]})));
        (s, from, to)
    };
    let (mut auto, from, to) = build();
    let (mut add, _, _) = build();
    let before = snapshot(&auto);
    let refused =
        auto.execute("connector.autoconnect", &json!({"from": from, "direction": "right", "to": to, "at": [5.0, 5.0]})).unwrap_err().to_string();
    let as_add =
        add.execute("connector.add", &json!({"page": 1, "from": {"id": from}, "to": {"id": to, "x": 5.0, "y": 5.0}})).unwrap_err().to_string();
    let wanted = format!("shape {to} draws no edge to glue to");
    assert!(refused.ends_with(&wanted), "{refused}");
    assert!(as_add.ends_with(&wanted), "{as_add}");
    assert_eq!(snapshot(&auto).document, before.document);
}

#[test]
fn without_at_a_shape_is_still_joined_as_a_whole() {
    let mut s = blank_session();
    let from = drop_shape(&mut s, "legacy.rectangle", 1.0, 2.0);
    let to = drawn_box(&mut s, "rectangle", [[4.0, 4.0], [6.0, 6.0]]);
    let made = run(&mut s, "connector.autoconnect", json!({"from": from, "direction": "right", "to": to}));
    assert_eq!(made["end"], json!({"id": to, "point": null}));
    let connector = u32::try_from(made["connector"].as_u64().unwrap()).unwrap();
    let d = doc(&s);
    assert_eq!(end_connect(d, connector), Some((to, Some(3))));
    assert_eq!(points_of(d, to), []);
    assert_eq!(check_session(&s), Ok(()));
}
