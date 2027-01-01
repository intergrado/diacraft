//! A line's end on a guide point (`docs/commands/page.md`): let go on the point it is held by it, goes along with it both ways in the step that moves it, and is free when it is let go
//! elsewhere or the point goes. The end of a connector lands on the point and stays free, but one that a file holds goes on being held. Lengths are paper inches.

use diacraft_doc::Owner;
use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape_with};
use serde_json::{Value, json};

use super::line_ends::{
    begin, drawing, end, first_page, formula, guide, guides_only, id_of, is_free, let_go, line, near, near_p, route, rows, undo, value,
};
use crate::support::odg_build::Dir;
use crate::{check_session, run};

/// The cells of a guide point at (7, 3), and those of a routed connector from (2, 6) whose end a file glues to it: guide 7 and shape 1.
const POINT_CELLS: &str = r#"<Cell N="PinX" V="7"/><Cell N="PinY" V="3"/><Cell N="Width" V="0"/><Cell N="Height" V="0"/><Cell N="LocPinX" V="0"/><Cell N="LocPinY" V="0"/><Cell N="Angle" V="0"/>"#;
const WIRE_CELLS: &str = r#"<Cell N="PinX" V="4.5" F="GUARD((BeginX+EndX)/2)"/><Cell N="PinY" V="4.5" F="GUARD((BeginY+EndY)/2)"/><Cell N="Width" V="5" F="GUARD(EndX-BeginX)"/><Cell N="Height" V="-3" F="GUARD(EndY-BeginY)"/><Cell N="LocPinX" V="2.5" F="GUARD(Width*0.5)"/><Cell N="LocPinY" V="-1.5" F="GUARD(Height*0.5)"/><Cell N="Angle" V="0" F="GUARD(0DA)"/><Cell N="BeginX" V="2"/><Cell N="BeginY" V="6"/><Cell N="EndX" V="7" F="Sheet.7!PinX"/><Cell N="EndY" V="3" F="Sheet.7!PinY"/><Cell N="ObjType" V="2"/><Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="5"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="3"><Cell N="X" V="5"/><Cell N="Y" V="-3"/></Row></Section>"#;

/// A guide point at `at`.
pub(super) fn point(s: &mut Session, at: (f64, f64)) -> u32 {
    let page = first_page(s);
    id_of(&run(s, "guide.add", json!({"page": page, "x": at.0, "y": at.1})))
}

/// Moves the guide point `g` to `to`.
pub(super) fn move_point(s: &mut Session, g: u32, to: (f64, f64)) {
    let page = first_page(s);
    run(s, "guide.move", json!({"page": page, "id": g, "x": to.0, "y": to.1}));
}

/// Whether the `Begin` or the `End` of line `id` (`which`) is held by guide `g`: a row from the end goes to the guide.
fn holds(s: &Session, id: u32, which: &str, g: u32) -> bool {
    rows(s, id).iter().any(|row| row.0.starts_with(which) && row.2 == g)
}

/// A line from (2, 6) whose end is held by a guide point at (7, 3). → (session, guide point, line).
fn held_by_its_end() -> (Session, u32, u32) {
    let mut s = guides_only();
    let g = point(&mut s, (7.0, 3.0));
    let id = line(&mut s, (2.0, 6.0), (7.0, 6.0));
    let_go(&mut s, id, "end", (7.02, 3.01));
    assert!(holds(&s, id, "End", g), "the end is held: {:?}", rows(&s, id));
    (s, g, id)
}

/// The two cells of the end are the point's own pins, each with a row to that pin, and nothing else of the line says that it is glued.
#[test]
fn the_cells_of_a_held_end_are_the_pins_of_the_point() {
    for (which, name, parts) in [("end", "End", [10, 11]), ("begin", "Begin", [7, 8])] {
        let mut s = guides_only();
        let g = point(&mut s, (7.0, 3.0));
        let id = line(&mut s, (2.0, 6.0), (5.0, 6.0));
        let_go(&mut s, id, which, (7.02, 2.98));
        for (axis, at) in [("X", 7.0), ("Y", 3.0)] {
            let cell = format!("{name}{axis}");
            assert_eq!((formula(&s, id, &cell), value(&s, id, &cell)), (Some(format!("Sheet.{g}!Pin{axis}")), at));
        }
        let row = |axis: &str, part: u32, to: u32| (format!("{name}{axis}"), part, g, format!("Pin{axis}"), to);
        assert_eq!(rows(&s, id), [row("X", parts[0], 1), row("Y", parts[1], 2)]);
        assert_eq!(value(&s, id, "GlueType"), 0.0);
        let doc = s.document().unwrap();
        let sheet = &doc.shape(&doc.find_shape(Owner::Page(1), g).unwrap()).unwrap().sheet;
        assert!(sheet.sections.is_empty(), "the point gains no connection point");
    }
}

#[test]
fn an_end_let_go_on_a_guide_point_is_held_by_it_and_follows_it_both_ways_in_one_step() {
    for (which, name) in [("end", "End"), ("begin", "Begin")] {
        let mut s = guides_only();
        let g = point(&mut s, (7.0, 3.0));
        let id = line(&mut s, (2.0, 6.0), (5.0, 6.0));
        let free = drawing(&s);
        let answer = let_go(&mut s, id, which, (7.02, 2.98));
        let places = |s: &Session| if which == "end" { (end(s, id), begin(s, id)) } else { (begin(s, id), end(s, id)) };
        let (held, other) = places(&s);
        assert!(near_p(held, (7.0, 3.0)), "{which}: {held:?}");
        assert!(holds(&s, id, name, g), "{which}: {answer}");
        assert_eq!(answer[which], json!({"guides": [g]}), "{answer}");
        assert_eq!(answer[if which == "end" { "begin" } else { "end" }], Value::Null, "{answer}");
        // The point goes both ways and takes the end along; the other end stays.
        let steps = s.history().unwrap().undo_len();
        move_point(&mut s, g, (6.5, 4.25));
        assert!(near_p(places(&s).0, (6.5, 4.25)) && near_p(places(&s).1, other), "{which}: {:?}", places(&s));
        assert_eq!(s.history().unwrap().undo_len(), steps + 1, "{which}: one step");
        let long = (6.5 - other.0).hypot(4.25 - other.1);
        assert!(near(value(&s, id, "Width"), long), "{which}: the line is as long as its ends are apart");
        assert_eq!(check_session(&s), Ok(()), "{which}");
        undo(&mut s);
        undo(&mut s);
        assert_eq!(drawing(&s), free, "{which}: one Undo takes the hold back");
    }
}

#[test]
fn a_line_drawn_from_one_guide_point_to_another_is_held_by_both_in_the_step_that_draws_it() {
    let mut s = guides_only();
    let (first, second) = (point(&mut s, (2.0, 3.0)), point(&mut s, (6.0, 7.0)));
    let empty = drawing(&s);
    let asked = json!({"page": 1, "tool": "line", "points": [[2.01, 3.01], [5.9, 7.1]], "begin": {"guides": [first]}, "end": {"guides": [second]}});
    let answer = run(&mut s, "shape.draw", asked);
    let id = id_of(&answer);
    assert_eq!((answer["begin"].clone(), answer["end"].clone()), (json!({"guides": [first]}), json!({"guides": [second]})), "{answer}");
    assert!(near_p(begin(&s, id), (2.0, 3.0)) && near_p(end(&s, id), (6.0, 7.0)), "{:?} {:?}", begin(&s, id), end(&s, id));
    assert!(holds(&s, id, "Begin", first) && holds(&s, id, "End", second), "{:?}", rows(&s, id));
    move_point(&mut s, first, (1.0, 2.0));
    move_point(&mut s, second, (8.0, 6.0));
    assert!(near_p(begin(&s, id), (1.0, 2.0)) && near_p(end(&s, id), (8.0, 6.0)), "{:?} {:?}", begin(&s, id), end(&s, id));
    assert_eq!(check_session(&s), Ok(()));
    for _ in 0..3 {
        undo(&mut s);
    }
    assert_eq!(drawing(&s), empty, "one Undo takes the line and its holds back");
}

/// A guide point holds an end by itself: named with a line guide it leaves the end free, and the answer says why.
#[test]
fn a_guide_point_named_with_a_line_guide_holds_no_end() {
    let mut s = guides_only();
    let (g, upright) = (point(&mut s, (6.0, 7.0)), guide(&mut s, "vertical", 6.0));
    let answer = run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[2, 3], [6, 7]], "end": {"guides": [upright, g]}}));
    assert_eq!(answer["end"], Value::Null, "{answer}");
    assert!(answer["notes"][0].as_str().is_some_and(|words| words.contains("give an upright one and a level one")), "{answer}");
    assert!(is_free(&s, id_of(&answer), "End"));
}

/// A guide point goes before the guides that cross on it.
#[test]
fn a_guide_point_goes_before_the_guides_through_it() {
    let mut s = guides_only();
    let (upright, level) = (guide(&mut s, "vertical", 7.0), guide(&mut s, "horizontal", 3.0));
    let g = point(&mut s, (7.0, 3.0));
    let id = line(&mut s, (2.0, 6.0), (7.0, 6.0));
    let answer = let_go(&mut s, id, "end", (7.01, 3.01));
    assert_eq!(answer["end"], json!({"guides": [g]}), "{answer}");
    assert!(!holds(&s, id, "End", upright) && !holds(&s, id, "End", level), "{:?}", rows(&s, id));
    // Away from the point the guide has it, and back on the point the point.
    let_go(&mut s, id, "end", (7.01, 5.0));
    assert!(holds(&s, id, "End", upright) && !holds(&s, id, "End", g), "{:?}", rows(&s, id));
    let_go(&mut s, id, "end", (7.01, 3.01));
    assert!(holds(&s, id, "End", g) && !holds(&s, id, "End", upright), "{:?}", rows(&s, id));
    run(&mut s, "guide.move", json!({"id": upright, "at": 5.0}));
    assert!(near_p(end(&s, id), (7.0, 3.0)), "the guide takes nothing along: {:?}", end(&s, id));
    assert_eq!(check_session(&s), Ok(()));
}

/// Lines that are let go on one guide point are all held by it, though the end of the first is a vertex there that pulls the next.
#[test]
fn several_lines_let_go_on_one_guide_point_are_all_held() {
    let (mut s, g, first) = held_by_its_end();
    let others = [line(&mut s, (2.0, 2.0), (4.0, 2.0)), line(&mut s, (9.0, 6.0), (9.0, 5.0))];
    for id in others {
        let answer = let_go(&mut s, id, "end", (7.02, 2.98));
        assert_eq!(answer["end"], json!({"guides": [g]}), "{answer}");
    }
    move_point(&mut s, g, (6.0, 4.0));
    for id in [first, others[0], others[1]] {
        assert!(near_p(end(&s, id), (6.0, 4.0)) && holds(&s, id, "End", g), "{:?}", end(&s, id));
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// Of the path of a line and a guide point that are both in reach the point takes the end, though the path is nearer; away from the point the end is glued to the line. The end of the line is a
/// vertex, and goes before a guide point beside it.
#[test]
fn a_guide_point_goes_before_the_path_of_a_line_and_after_its_end() {
    let mut s = guides_only();
    run(&mut s, "snap.set", json!({"snap_geometry": true, "snap_vertices": true, "glue_geometry": true}));
    let other = line(&mut s, (2.0, 3.05), (9.0, 3.05));
    let (on_the_way, at_its_end) = (point(&mut s, (7.0, 3.0)), point(&mut s, (9.0, 3.1)));
    let id = line(&mut s, (2.0, 6.0), (7.0, 6.0));
    let answer = let_go(&mut s, id, "end", (7.0, 3.04));
    assert!(near_p(end(&s, id), (7.0, 3.0)) && answer["end"] == json!({"guides": [on_the_way]}), "{answer}");
    let answer = let_go(&mut s, id, "end", (5.0, 3.07));
    assert!(near_p(end(&s, id), (5.0, 3.05)) && answer["end"]["id"] == json!(other), "{answer}");
    let answer = let_go(&mut s, id, "end", (9.0, 3.08));
    assert!(near_p(end(&s, id), (9.0, 3.05)) && answer["end"].is_null(), "{answer}");
    assert!(!holds(&s, id, "End", at_its_end) && !holds(&s, id, "End", other), "{:?}", rows(&s, id));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn an_end_let_go_elsewhere_is_free_again() {
    let (mut s, g, id) = held_by_its_end();
    let answer = let_go(&mut s, id, "end", (7.0, 5.0));
    assert!(answer["end"].is_null() && is_free(&s, id, "End"), "{answer}");
    move_point(&mut s, g, (6.0, 4.0));
    assert!(near_p(end(&s, id), (7.0, 5.0)), "it stays when the point moves");
}

#[test]
fn an_end_is_not_held_with_glue_off_with_the_guides_hidden_or_with_no_snap() {
    for (off, command) in
        [(json!({"glue": false}), "snap.set"), (json!({"glue_guides": false}), "snap.set"), (json!({"guides": false}), "window.settings.set")]
    {
        let mut s = guides_only();
        point(&mut s, (7.0, 3.0));
        run(&mut s, command, off.clone());
        let id = line(&mut s, (2.0, 6.0), (7.0, 6.0));
        let answer = let_go(&mut s, id, "end", (7.01, 3.01));
        assert!(is_free(&s, id, "End") && answer["end"].is_null(), "{off}: {answer}");
        assert!(near_p(end(&s, id), (7.0, 3.0)), "{off}: still pulled onto the point");
    }
    let mut s = guides_only();
    point(&mut s, (7.0, 3.0));
    let id = line(&mut s, (2.0, 6.0), (7.0, 6.0));
    run(&mut s, "connector.reconnect", json!({"id": id, "end": "end", "target": {"x": 7.0, "y": 3.0}}));
    assert!(is_free(&s, id, "End"), "a place given with no snap is a place");
}

/// What a shape takes goes before a guide point at the same place.
#[test]
fn an_end_that_a_shape_takes_is_held_by_no_guide_point() {
    let mut s = guides_only();
    let shape = id_of(&run(&mut s, "shape.drop", json!({"master": "legacy.rectangle", "page": 1, "x": 3.0, "y": 6.0})));
    let probe = json!({"page": 1, "from": {"x": 8.0, "y": 8.0}, "to": {"id": shape, "point": 3}});
    let wire = id_of(&run(&mut s, "connector.add", probe));
    let at = end(&s, wire);
    let g = point(&mut s, at);
    let ends = json!({"page": 1, "from": {"x": 8.0, "y": 7.0}, "to": {"x": at.0 + 0.01, "y": at.1}, "snap": true});
    let answer = run(&mut s, "connector.add", ends);
    assert_eq!(answer["end"], json!({"id": shape, "point": 3}), "{answer}");
    assert!(!holds(&s, id_of(&answer), "End", g));
}

/// The free end of a connector lands on the point with plain numbers and does not follow it, drawn there or dragged there. A line guide holds it as before.
#[test]
fn the_free_end_of_a_connector_lands_on_a_guide_point_and_stays_free() {
    let mut s = guides_only();
    let g = point(&mut s, (7.0, 3.0));
    let shape = id_of(&run(&mut s, "shape.drop", json!({"master": "legacy.rectangle", "page": 1, "x": 3.0, "y": 6.0})));
    let ends = json!({"from": {"id": shape, "point": 3}, "to": {"x": 7.02, "y": 3.01}, "context": "tool", "snap": true});
    let answer = run(&mut s, "connector.add", ends);
    let wire = id_of(&answer);
    assert!(near_p(end(&s, wire), (7.0, 3.0)) && is_free(&s, wire, "End") && answer["end"].is_null(), "{answer}");
    route(&s, wire);
    move_point(&mut s, g, (8.0, 2.0));
    assert!(near_p(end(&s, wire), (7.0, 3.0)), "it stays: {:?}", end(&s, wire));
    let answer = let_go(&mut s, wire, "end", (8.01, 2.01));
    assert!(near_p(end(&s, wire), (8.0, 2.0)) && is_free(&s, wire, "End") && answer["end"].is_null(), "{answer}");
    let upright = guide(&mut s, "vertical", 9.0);
    let_go(&mut s, wire, "end", (9.01, 4.0));
    assert!(holds(&s, wire, "End", upright), "{:?}", rows(&s, wire));
    assert_eq!(check_session(&s), Ok(()));
}

/// The end of a line that the point holds is a vertex there. A connector's end that comes to it lands on the point too, free, and stays when the point takes the line along.
#[test]
fn a_connector_s_end_at_a_guide_point_that_holds_a_line_is_free_too() {
    let (mut s, g, held) = held_by_its_end();
    let wire = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"x": 9.5, "y": 7.0}, "to": {"x": 7.02, "y": 2.99}, "snap": true})));
    assert!(near_p(end(&s, wire), (7.0, 3.0)) && is_free(&s, wire, "End"), "{:?} {:?}", end(&s, wire), rows(&s, wire));
    move_point(&mut s, g, (6.0, 4.0));
    assert!(near_p(end(&s, held), (6.0, 4.0)) && near_p(end(&s, wire), (7.0, 3.0)), "{:?} {:?}", end(&s, held), end(&s, wire));
}

/// Opens a file with guide point 7 at (7, 3) and shape 1, of the cells `cells`, whose end the rows `to` (each its `FromCell`, `FromPart`, `ToCell` and `ToPart`) glue to the point.
fn opened_with(cells: &str, to: &[(&str, u32, &str, u32)], dir: &Dir) -> Session {
    let shapes = format!("{}{}", shape_with(7, r#" Type="Guide""#, POINT_CELLS), shape_with(1, "", cells));
    let row = |(from, from_part, cell, part): &(&str, u32, &str, u32)| {
        format!(r#"<Connect FromSheet="1" FromCell="{from}" FromPart="{from_part}" ToSheet="7" ToCell="{cell}" ToPart="{part}"/>"#)
    };
    let connects: String = to.iter().map(row).collect();
    let path = dir.path("file.vsdx");
    let sheet = r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#;
    std::fs::write(&path, VsdxBuilder::new().page(PageSpec::new(1, "Page-1").sheet(sheet).shapes(&shapes).connects(&connects)).build()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    run(&mut s, "snap.set", json!({"glue": true, "glue_guides": true, "grid": false, "ruler": false, "dynamic_grid": false}));
    s
}

/// A connector whose end a file glues to a guide point keeps the glue through an edit of something else, a save and a split, and its route follows the point. Only what is let go here is free.
#[test]
fn a_connector_that_a_file_glues_to_a_guide_point_keeps_the_glue() {
    let dir = Dir::new();
    let mut s = opened_with(WIRE_CELLS, &[("EndX", 10, "PinX", 1), ("EndY", 11, "PinY", 2)], &dir);
    run(&mut s, "shape.drop", json!({"master": "legacy.rectangle", "page": 1, "x": 9.5, "y": 7.5}));
    let copy = dir.path("copy.vsdx");
    run(&mut s, "file.save_as", json!({"path": copy}));
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": copy}));
    let cells = |s: &Session, id: u32| (formula(s, id, "EndX"), formula(s, id, "EndY"));
    let glued = (Some("Sheet.7!PinX".to_owned()), Some("Sheet.7!PinY".to_owned()));
    assert_eq!((cells(&s, 1), holds(&s, 1, "End", 7)), (glued.clone(), true), "{:?}", rows(&s, 1));
    move_point(&mut s, 7, (8.0, 2.0));
    assert!(near_p(end(&s, 1), (8.0, 2.0)) && near_p(begin(&s, 1), (2.0, 6.0)), "{:?}", end(&s, 1));
    route(&s, 1);
    // Its other end is dragged, and the one on the point stays glued.
    let answer = let_go(&mut s, 1, "begin", (2.0, 5.0));
    assert_eq!((answer["end"].clone(), cells(&s, 1)), (json!({"guides": [7]}), glued.clone()), "{answer}");
    // A shape let go on it splits it, and the part that goes to the point has the glue.
    run(&mut s, "page.set_routing", json!({"split": true}));
    let path = route(&s, 1);
    let (x, y) = ((path[0].0 + path[1].0) / 2.0, (path[0].1 + path[1].1) / 2.0);
    let split = run(&mut s, "shape.drop", json!({"master": "legacy.rectangle", "page": 1, "x": x, "y": y}));
    let added = u32::try_from(split["split"]["added"].as_u64().unwrap_or_else(|| panic!("{split} on {path:?}"))).unwrap();
    assert!(!holds(&s, 1, "End", 7) && holds(&s, added, "End", 7) && cells(&s, added) == glued, "{:?}", rows(&s, added));
    undo(&mut s);
    // Dragged off the point and back onto it, it is free.
    for to in [(8.0, 4.0), (8.01, 2.01)] {
        let_go(&mut s, 1, "end", to);
        assert!(is_free(&s, 1, "End"), "{to:?}: {:?}", rows(&s, 1));
    }
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_guide_point_that_goes_leaves_the_end_where_it_is_and_one_undo_brings_the_hold_back() {
    for command in ["guide.delete", "shape.delete", "edit.cut"] {
        let (mut s, g, id) = held_by_its_end();
        let before = drawing(&s);
        run(&mut s, command, json!({"ids": [g]}));
        assert!(s.document().unwrap().find_shape(Owner::Page(1), id).is_some(), "{command}: the line stays");
        assert!(near_p(end(&s, id), (7.0, 3.0)) && near_p(begin(&s, id), (2.0, 6.0)), "{command}");
        assert!(is_free(&s, id, "End"), "{command}: {:?}", rows(&s, id));
        assert_eq!(check_session(&s), Ok(()), "{command}");
        undo(&mut s);
        assert_eq!(drawing(&s), before, "{command}: one Undo");
    }
}

#[test]
fn a_deleted_line_takes_its_rows_and_leaves_the_guide_point() {
    let (mut s, g, id) = held_by_its_end();
    run(&mut s, "shape.delete", json!({"ids": [id]}));
    assert!(s.document().unwrap().page(1).unwrap().connects.is_empty());
    move_point(&mut s, g, (6.0, 4.0));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_moved_line_keeps_its_held_end_and_a_reversed_one_is_held_by_the_other() {
    let (mut s, g, id) = held_by_its_end();
    run(&mut s, "shape.move", json!({"ids": [id], "dx": 0.5, "dy": 0.25}));
    assert!(near_p(begin(&s, id), (2.5, 6.25)) && near_p(end(&s, id), (7.0, 3.0)), "{:?} {:?}", begin(&s, id), end(&s, id));
    assert!(holds(&s, id, "End", g));
    run(&mut s, "connector.reverse_ends", json!({"id": id}));
    assert!(holds(&s, id, "Begin", g) && !holds(&s, id, "End", g), "{:?}", rows(&s, id));
    assert!(near_p(begin(&s, id), (7.0, 3.0)) && near_p(end(&s, id), (2.5, 6.25)));
    move_point(&mut s, g, (6.0, 4.0));
    assert!(near_p(begin(&s, id), (6.0, 4.0)) && near_p(end(&s, id), (2.5, 6.25)));
    assert_eq!(check_session(&s), Ok(()));
}

/// A line selected with the point that holds one end goes whole: the held end with the point and the free end by the same distance.
#[test]
fn a_line_moved_together_with_its_guide_point_goes_whole() {
    for which in ["begin", "end"] {
        let mut s = guides_only();
        let (g, id) = (point(&mut s, (3.0, 5.0)), line(&mut s, (4.0, 4.0), (6.0, 6.0)));
        let_go(&mut s, id, which, (3.02, 5.0));
        let was = (begin(&s, id), end(&s, id));
        run(&mut s, "guide.move", json!({"page": 1, "ids": [g], "shapes": [id], "dx": 1.0, "dy": -0.5}));
        assert!(near_p(begin(&s, id), (was.0.0 + 1.0, was.0.1 - 0.5)), "{which} held: the begin is at {:?} and was at {:?}", begin(&s, id), was.0);
        assert!(near_p(end(&s, id), (was.1.0 + 1.0, was.1.1 - 0.5)), "{which} held: the end is at {:?} and was at {:?}", end(&s, id), was.1);
        assert!(holds(&s, id, if which == "end" { "End" } else { "Begin" }, g), "{which}: still held");
        assert_eq!(check_session(&s), Ok(()), "{which}");
    }
}

#[test]
fn a_copy_of_a_held_line_is_free_with_its_guide_point_copied_too() {
    let (mut s, g, id) = held_by_its_end();
    for ids in [vec![id], vec![g, id]] {
        let copied = run(&mut s, "shape.duplicate", json!({"ids": ids, "dx": 1.0, "dy": 0.5}));
        let copy = copied["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).next_back().unwrap();
        assert!(near_p(end(&s, copy), (8.0, 3.5)) && near_p(begin(&s, copy), (3.0, 6.5)), "{ids:?}: {:?}", end(&s, copy));
        assert!(is_free(&s, copy, "End"), "{ids:?}: {:?}", rows(&s, copy));
    }
    assert!(holds(&s, id, "End", g), "the original is held as before");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_line_or_a_guide_point_put_in_a_group_lets_the_end_go_where_it_is() {
    for with_point in [false, true] {
        let (mut s, g, id) = held_by_its_end();
        let other = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 8.0})));
        let grouped = if with_point { g } else { id };
        run(&mut s, "shape.group", json!({"ids": [grouped, other]}));
        assert!(rows(&s, id).iter().all(|row| row.2 != g), "with the point {with_point}: {:?}", rows(&s, id));
        let named = format!("Sheet.{g}!");
        assert!(formula(&s, id, "EndX").is_none_or(|f| !f.contains(&named)), "with the point {with_point}");
        let r = diacraft_engine::snap::box_of(s.document().unwrap(), 1, &[id]).unwrap();
        assert!(near(r.x0, 2.0) && near(r.x1, 7.0) && near(r.y0, 3.0) && near(r.y1, 6.0), "with the point {with_point}: the line stays: {r:?}");
        assert_eq!(check_session(&s), Ok(()), "with the point {with_point}");
    }
}

#[test]
fn a_page_that_grows_carries_the_held_end_with_its_guide_point() {
    let (mut s, g, id) = held_by_its_end();
    let free = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 5.0, "y": 8.0})));
    run(&mut s, "page.auto_size", json!({"on": true}));
    run(&mut s, "shape.move", json!({"ids": [free], "dx": -6.5, "dy": -10.0}));
    let (across, up) = (value(&s, g, "PinX") - 7.0, value(&s, g, "PinY") - 3.0);
    assert!(up > 1.0 && across > 1.0, "the page grew at the left and at the bottom: {across} {up}");
    assert!(near_p(begin(&s, id), (2.0 + across, 6.0 + up)), "{:?}", begin(&s, id));
    assert!(near_p(end(&s, id), (7.0 + across, 3.0 + up)), "the held end is carried once: {:?}", end(&s, id));
    assert!(holds(&s, id, "End", g));
    move_point(&mut s, g, (6.0 + across, 4.0 + up));
    assert!(near_p(end(&s, id), (6.0 + across, 4.0 + up)), "and still follows the point: {:?}", end(&s, id));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn in_a_scaled_drawing_the_end_is_at_the_point_in_drawing_units() {
    let mut s = guides_only();
    run(&mut s, "page.scale", json!({"preset": "metric_1_100"}));
    let g = point(&mut s, (7.0, 3.0));
    let id = line(&mut s, (2.0, 6.0), (7.0, 6.0));
    let_go(&mut s, id, "end", (7.0, 3.02));
    assert!(near_p(end(&s, id), (700.0, 300.0)) && holds(&s, id, "End", g), "{:?}", end(&s, id));
    move_point(&mut s, g, (6.5, 4.0));
    assert!(near_p(end(&s, id), (650.0, 400.0)), "{:?}", end(&s, id));
}

#[test]
fn a_held_end_comes_back_from_every_format_and_still_follows() {
    for extension in ["vsdx", "diacraft", "odg"] {
        let dir = Dir::new();
        let path = dir.path(&format!("held.{extension}"));
        let (mut s, g, id) = held_by_its_end();
        let was = rows(&s, id);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({"path": path}));
        assert_eq!(rows(&t, id), was, "{extension}");
        let near_by = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 1.0e-3 && (a.1 - b.1).abs() < 1.0e-3;
        assert!(near_by(end(&t, id), (7.0, 3.0)), "{extension}: {:?}", end(&t, id));
        move_point(&mut t, g, (6.5, 4.0));
        assert!(near_by(end(&t, id), (6.5, 4.0)) && near_by(begin(&t, id), (2.0, 6.0)), "{extension}: {:?}", end(&t, id));
        run(&mut t, "file.save", json!({}));
        let mut u = Session::isolated();
        run(&mut u, "file.open", json!({"path": path}));
        assert_eq!(rows(&u, id), was, "{extension}: saved again");
        assert!(near_by(end(&u, id), (6.5, 4.0)), "{extension}: {:?}", end(&u, id));
        assert_eq!(check_session(&u), Ok(()), "{extension}");
    }
}

/// A file's end counts as held by a guide point when a row from it goes to the point, whatever part of the point the row names: the answers say so, it follows the point, its copy is free, and it
/// stays where it is when the point goes.
#[test]
fn a_file_s_end_with_a_row_to_a_guide_point_is_held_by_it() {
    let line_cells = r#"<Cell N="PinX" V="4.5" F="(BeginX+EndX)/2"/><Cell N="PinY" V="4.5" F="(BeginY+EndY)/2"/><Cell N="Width" V="5.8309518948453" F="SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"/><Cell N="Height" V="0"/><Cell N="LocPinX" V="2.91547594742265" F="Width*0.5"/><Cell N="LocPinY" V="0" F="Height*0.5"/><Cell N="Angle" V="-0.54041950027058" F="ATAN2(EndY-BeginY,EndX-BeginX)"/><Cell N="BeginX" V="2"/><Cell N="BeginY" V="6"/><Cell N="EndX" V="7" F="Sheet.7!PinX"/><Cell N="EndY" V="3" F="Sheet.7!PinY"/><Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="5.8309518948453" F="Width"/><Cell N="Y" V="0"/></Row></Section>"#;
    let as_a_line_guide = [("EndX", 10, "Angle", 4), ("EndY", 11, "Angle", 4)];
    for (part, to) in [(1, &[("EndX", 10, "PinX", 1), ("EndY", 11, "PinY", 2)][..]), (4, &as_a_line_guide[..]), (3, &[("EndX", 12, "PinX", 3)][..])] {
        let mut s = opened_with(line_cells, to, &Dir::new());
        let answer = let_go(&mut s, 1, "begin", (2.0, 7.0));
        assert_eq!(answer["end"], json!({"guides": [7]}), "part {part}: {answer}");
        move_point(&mut s, 7, (6.0, 4.0));
        assert!(near_p(end(&s, 1), (6.0, 4.0)), "part {part}: {:?}", end(&s, 1));
        let copied = run(&mut s, "shape.duplicate", json!({"ids": [1], "dx": 1.0, "dy": 0.5}));
        let copy = u32::try_from(copied["ids"][0].as_u64().unwrap()).unwrap();
        assert!(is_free(&s, copy, "End") && near_p(end(&s, copy), (7.0, 4.5)), "part {part}: {:?}", rows(&s, copy));
        run(&mut s, "guide.delete", json!({"id": 7}));
        assert!(is_free(&s, 1, "End") && near_p(end(&s, 1), (6.0, 4.0)), "part {part}: {:?}", end(&s, 1));
        assert_eq!(check_session(&s), Ok(()), "part {part}");
    }
}

/// On a page that lets nothing snap a guide point neither pulls an end nor holds it.
#[test]
fn a_page_that_lets_nothing_snap_leaves_the_end_free() {
    let mut s = guides_only();
    let g = point(&mut s, (7.0, 3.0));
    let id = line(&mut s, (2.0, 6.0), (7.0, 6.0));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "cell": "InhibitSnap", "formula": "1"}));
    let_go(&mut s, id, "end", (7.01, 3.01));
    assert!(!holds(&s, id, "End", g) && near_p(end(&s, id), (7.01, 3.01)), "{:?}", end(&s, id));
}
