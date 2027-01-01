//! A line's end on a level or an upright guide: let go on the guide it is held by it, both cells of the end by
//! the guide and the place where the end stopped, with one `Connect` row for each cell to the guide's `Angle`. It follows the guide, and is free when it is let go elsewhere. Lengths are paper
//! inches.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::snap::OPTIONS;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape_with};
use serde_json::{Map, Value, json};

use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run};

/// The page part of a one-page `.vsdx` package.
const PAGE_PART: &str = concat!("/vi", "sio/pages/page1.xml");

/// One `Connect` row from a line: `(FromCell, FromPart, ToSheet, ToCell, ToPart)`.
pub(super) type RowOf = (String, u32, u32, String, u32);

pub(super) fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

pub(super) fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

pub(super) fn near_p(a: (f64, f64), b: (f64, f64)) -> bool {
    near(a.0, b.0) && near(a.1, b.1)
}

/// A session where nothing pulls but guides.
pub(super) fn guides_only() -> Session {
    let mut s = blank_session();
    run(&mut s, "snap.set", json!({"grid": false, "ruler": false, "dynamic_grid": false}));
    s
}

pub(super) fn guide(s: &mut Session, orientation: &str, at: f64) -> u32 {
    id_of(&run(s, "guide.add", json!({"page": 1, "orientation": orientation, "at": at})))
}

/// A line of the Line tool from `from` to `to`.
pub(super) fn line(s: &mut Session, from: (f64, f64), to: (f64, f64)) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[from.0, from.1], [to.0, to.1]]})))
}

/// The end `end` of line `id` let go at `to`, with the snap.
pub(super) fn let_go(s: &mut Session, id: u32, end: &str, to: (f64, f64)) -> Value {
    run(s, "connector.reconnect", json!({"id": id, "end": end, "target": {"x": to.0, "y": to.1}, "snap": true}))
}

/// The drawing as it is, to compare with what an Undo brings back.
pub(super) fn drawing(s: &Session) -> Document {
    s.document().unwrap().clone()
}

pub(super) fn first_page(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id
}

pub(super) fn value(s: &Session, id: u32, name: &str) -> f64 {
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(first_page(s)), id).unwrap());
    Resolver::new(doc).resolve(&sheet, &CellAddr::direct(name)).and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
}

pub(super) fn formula(s: &Session, id: u32, name: &str) -> Option<String> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(first_page(s)), id).unwrap();
    doc.shape(&at).unwrap().sheet.cell(name).and_then(|c| c.formula.text()).map(str::to_owned)
}

pub(super) fn begin(s: &Session, id: u32) -> (f64, f64) {
    (value(s, id, "BeginX"), value(s, id, "BeginY"))
}

pub(super) fn end(s: &Session, id: u32) -> (f64, f64) {
    (value(s, id, "EndX"), value(s, id, "EndY"))
}

/// The `Connect` rows from shape `id`, in order of the part.
pub(super) fn rows(s: &Session, id: u32) -> Vec<RowOf> {
    let page = s.document().unwrap().page(first_page(s)).unwrap();
    let mut out: Vec<RowOf> = page
        .connects
        .iter()
        .filter(|c| c.from_sheet == id)
        .map(|c| {
            let text = |t: Option<&str>| t.unwrap_or("").to_owned();
            (text(c.from_cell.as_deref()), c.from_part.unwrap_or(0), c.to_sheet, text(c.to_cell.as_deref()), c.to_part.unwrap_or(0))
        })
        .collect();
    out.sort_by_key(|row| row.1);
    out
}

/// The two rows of an end held by guide `g`.
fn held_rows(end: &str, parts: [u32; 2], g: u32) -> Vec<RowOf> {
    ["X", "Y"].iter().zip(parts).map(|(axis, part)| (format!("{end}{axis}"), part, g, "Angle".to_owned(), 4)).collect()
}

/// The formula of a cell held by guide `g` through the place (`x`, `y`), as a file holds the numbers.
fn held(func: &str, g: u32, (x, y): (&str, &str)) -> Option<String> {
    Some(format!("{func}(Sheet.{g}!PinX,Sheet.{g}!PinY,Sheet.{g}!Angle,{x} DL,{y} DL,Sheet.{g}!Angle+90 deg)"))
}

/// Whether the guide holds a Connection Points section with a row.
fn has_points(s: &Session, g: u32) -> bool {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(first_page(s)), g).unwrap();
    doc.shape(&at).unwrap().sheet.sections.iter().any(|section| section.name.as_str() == "Connection" && !section.rows.is_empty())
}

/// A line from (2, 6) whose end is held by a level guide at y 3, at (7, 3). → (session, guide, line).
fn held_by_its_end() -> (Session, u32, u32) {
    let mut s = guides_only();
    let g = guide(&mut s, "horizontal", 3.0);
    let id = line(&mut s, (2.0, 6.0), (7.0, 6.0));
    let_go(&mut s, id, "end", (7.0, 3.02));
    assert_eq!(rows(&s, id).len(), 2, "the end is held");
    (s, g, id)
}

pub(super) fn undo(s: &mut Session) {
    run(s, "edit.undo", json!({}));
}

#[test]
fn an_end_let_go_on_a_level_guide_is_held_by_it_and_follows_it_in_one_step() {
    let mut s = guides_only();
    let g = guide(&mut s, "horizontal", 3.0);
    let id = line(&mut s, (2.0, 6.0), (7.0, 6.0));
    let free = drawing(&s);
    let answer = let_go(&mut s, id, "end", (7.0, 3.02));
    assert!(near_p(end(&s, id), (7.0, 3.0)), "{:?}", end(&s, id));
    assert_eq!(formula(&s, id, "EndX"), held("INTERSECTX", g, ("7", "3")), "{answer}");
    assert_eq!(formula(&s, id, "EndY"), held("INTERSECTY", g, ("7", "3")));
    assert_eq!(rows(&s, id), held_rows("End", [10, 11], g));
    assert!(!has_points(&s, g), "the guide gains no connection point");
    assert_eq!((answer["begin"].clone(), answer["end"].clone()), (Value::Null, json!({"guides": [g]})), "{answer}");
    // The pane types the guide's pin: the end goes with it, and the begin stays.
    run(&mut s, "guide.move", json!({"id": g, "pin": {"y": 3.5}}));
    assert!(near_p(end(&s, id), (7.0, 3.5)) && near_p(begin(&s, id), (2.0, 6.0)), "{:?}", end(&s, id));
    assert!(near(value(&s, id, "Width"), 5.0f64.hypot(2.5)), "the line is as long as its ends are apart");
    undo(&mut s);
    undo(&mut s);
    assert_eq!(drawing(&s), free, "one Undo takes the hold back");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn both_ends_let_go_on_an_upright_guide_are_held_by_it() {
    let mut s = guides_only();
    let g = guide(&mut s, "vertical", 6.0);
    let id = line(&mut s, (2.0, 2.0), (3.0, 2.0));
    let_go(&mut s, id, "begin", (6.02, 4.0));
    assert!(near_p(begin(&s, id), (6.0, 4.0)) && near_p(end(&s, id), (3.0, 2.0)));
    let answer = let_go(&mut s, id, "end", (5.98, 6.0));
    assert!(near_p(begin(&s, id), (6.0, 4.0)) && near_p(end(&s, id), (6.0, 6.0)), "{:?} {:?}", begin(&s, id), end(&s, id));
    let mut want = held_rows("Begin", [7, 8], g);
    want.extend(held_rows("End", [10, 11], g));
    assert_eq!(rows(&s, id), want);
    assert_eq!(formula(&s, id, "BeginX"), held("INTERSECTX", g, ("6", "4")));
    assert_eq!(formula(&s, id, "BeginY"), held("INTERSECTY", g, ("6", "4")));
    assert_eq!(formula(&s, id, "EndX"), held("INTERSECTX", g, ("6", "6")));
    assert_eq!(formula(&s, id, "EndY"), held("INTERSECTY", g, ("6", "6")));
    assert_eq!((answer["begin"].clone(), answer["end"].clone()), (json!({"guides": [g]}), json!({"guides": [g]})), "{answer}");
    assert!(!has_points(&s, g));
    run(&mut s, "guide.move", json!({"id": g, "at": 5.0}));
    assert!(near_p(begin(&s, id), (5.0, 4.0)) && near_p(end(&s, id), (5.0, 6.0)), "both ends follow");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_begin_let_go_on_a_level_guide_is_held_by_it() {
    let mut s = guides_only();
    let g = guide(&mut s, "horizontal", 3.0);
    let id = line(&mut s, (2.0, 6.0), (7.0, 6.0));
    let_go(&mut s, id, "begin", (2.5, 2.98));
    assert_eq!(rows(&s, id), held_rows("Begin", [7, 8], g));
    run(&mut s, "guide.move", json!({"id": g, "at": 4.0}));
    assert!(near_p(begin(&s, id), (2.5, 4.0)) && near_p(end(&s, id), (7.0, 6.0)));
}

#[test]
fn a_line_drawn_between_guides_is_held_by_both_in_the_step_that_draws_it() {
    let mut s = guides_only();
    let (level, upright) = (guide(&mut s, "horizontal", 3.0), guide(&mut s, "vertical", 6.0));
    let empty = drawing(&s);
    let answer = run(
        &mut s,
        "shape.draw",
        json!({"page": 1, "tool": "line", "points": [[2.0, 3.01], [5.99, 7.0]], "begin": {"guides": [level]}, "end": {"guides": [upright]}}),
    );
    let id = id_of(&answer);
    assert_eq!((answer["begin"].clone(), answer["end"].clone()), (json!({"guides": [level]}), json!({"guides": [upright]})), "{answer}");
    assert!(near_p(begin(&s, id), (2.0, 3.0)) && near_p(end(&s, id), (6.0, 7.0)), "{:?} {:?}", begin(&s, id), end(&s, id));
    let mut want = held_rows("Begin", [7, 8], level);
    want.extend(held_rows("End", [10, 11], upright));
    assert_eq!(rows(&s, id), want);
    assert_eq!(s.history().and_then(|h| h.next_undo_label()), Some("Add 1-D Shape"));
    undo(&mut s);
    assert_eq!(drawing(&s), empty, "one Undo takes the line and its holds back");
}

#[test]
fn a_guide_that_is_not_there_leaves_the_drawn_end_free_and_says_why() {
    let mut s = guides_only();
    let answer = run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[2.0, 3.0], [6.0, 7.0]], "end": {"guides": [77]}}));
    assert_eq!(answer["end"], Value::Null, "{answer}");
    assert!(answer["notes"][0].as_str().is_some_and(|words| words.contains("page 1 has no guide 77")), "{answer}");
    assert!(rows(&s, id_of(&answer)).is_empty());
}

#[test]
fn an_end_let_go_where_two_guides_cross_is_held_by_both() {
    let mut s = guides_only();
    let (upright, level) = (guide(&mut s, "vertical", 6.0), guide(&mut s, "horizontal", 3.0));
    let id = line(&mut s, (2.0, 6.0), (7.0, 6.0));
    let answer = let_go(&mut s, id, "end", (6.02, 2.98));
    assert!(near_p(end(&s, id), (6.0, 3.0)));
    assert_eq!(answer["end"], json!({"guides": [upright, level]}), "{answer}");
    let row = |cell: &str, part: u32, to: u32| (cell.to_owned(), part, to, "Angle".to_owned(), 4);
    assert_eq!(rows(&s, id), vec![row("EndX", 10, upright), row("EndY", 11, level)]);
    run(&mut s, "guide.move", json!({"id": upright, "at": 5.0}));
    run(&mut s, "guide.move", json!({"id": level, "at": 4.0}));
    assert!(near_p(end(&s, id), (5.0, 4.0)), "it follows both: {:?}", end(&s, id));
}

/// Catches a ruler or a grid that moves an end along the guide it is named with.
#[test]
fn an_end_put_on_a_guide_by_name_stays_at_its_place_whatever_else_pulls() {
    let mut s = blank_session();
    let g = guide(&mut s, "vertical", 5.0);
    let id = line(&mut s, (2.0, 6.11), (4.0, 7.0));
    let before = drawing(&s);
    let answer = run(&mut s, "connector.reconnect", json!({"id": id, "end": "end", "target": {"guides": [g], "x": 5.02, "y": 6.11}}));
    assert_eq!(answer["end"], json!({"guides": [g]}));
    assert!(near_p(end(&s, id), (5.0, 6.11)), "{:?}", end(&s, id));
    assert_eq!(rows(&s, id), held_rows("End", [10, 11], g));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(drawing(&s), before, "one step");
    for target in [json!({"guides": [99], "x": 5.0, "y": 6.0}), json!({"guides": [g]}), json!({"guides": [g], "id": id, "x": 5.0, "y": 6.0})] {
        assert!(s.execute("connector.reconnect", &json!({"id": id, "end": "end", "target": target})).is_err(), "{target}");
        assert_eq!(drawing(&s), before, "a refusal changes nothing");
    }
}

#[test]
fn an_end_let_go_elsewhere_is_free_again() {
    let (mut s, g, id) = held_by_its_end();
    let answer = let_go(&mut s, id, "end", (7.0, 5.0));
    assert_eq!(answer["end"], Value::Null, "{answer}");
    assert!(rows(&s, id).is_empty() && formula(&s, id, "EndX").is_none() && formula(&s, id, "EndY").is_none());
    run(&mut s, "guide.move", json!({"id": g, "at": 4.0}));
    assert!(near_p(end(&s, id), (7.0, 5.0)), "it stays when the guide moves");
    // From one guide to another: held by the new one alone.
    let (mut s, _, id) = held_by_its_end();
    let other = guide(&mut s, "vertical", 8.0);
    let_go(&mut s, id, "end", (8.01, 5.0));
    assert_eq!(rows(&s, id), held_rows("End", [10, 11], other));
}

#[test]
fn an_end_is_not_held_with_glue_off_or_with_no_snap() {
    for off in [json!({"glue": false}), json!({"glue": true, "glue_guides": false})] {
        let mut s = guides_only();
        guide(&mut s, "horizontal", 3.0);
        run(&mut s, "snap.set", off.clone());
        let id = line(&mut s, (2.0, 6.0), (7.0, 6.0));
        let answer = let_go(&mut s, id, "end", (7.0, 3.02));
        assert!(rows(&s, id).is_empty() && answer["end"].is_null(), "{off}: {answer}");
        assert!(near_p(end(&s, id), (7.0, 3.0)), "{off}: still pulled onto the guide");
    }
    let mut s = guides_only();
    guide(&mut s, "horizontal", 3.0);
    let id = line(&mut s, (2.0, 6.0), (7.0, 6.0));
    run(&mut s, "connector.reconnect", json!({"id": id, "end": "end", "target": {"x": 7.0, "y": 3.0}}));
    assert!(rows(&s, id).is_empty(), "a place given with no snap is a place");
}

/// The corners of the route of connector `id`, checked: it runs between its ends by level and upright legs.
pub(super) fn route(s: &Session, id: u32) -> Vec<(f64, f64)> {
    let points = crate::draw::shapes::edit::route(s.document().unwrap(), id);
    let square = points.windows(2).all(|w| near(w[0].0, w[1].0) || near(w[0].1, w[1].1));
    assert!(square, "a slanted leg in {points:?}");
    assert!(
        near_p(points[0], begin(s, id)) && near_p(points[points.len() - 1], end(s, id)),
        "{points:?} from {:?} to {:?}",
        begin(s, id),
        end(s, id)
    );
    points
}

#[test]
fn the_free_end_of_a_connector_is_held_too_and_its_route_follows() {
    for (orientation, at, let_go_at, held_at) in [("horizontal", 3.0, (7.0, 3.02), (7.0, 3.0)), ("vertical", 7.0, (7.02, 3.0), (7.0, 3.0))] {
        let mut s = guides_only();
        let g = guide(&mut s, orientation, at);
        let shape = id_of(&run(&mut s, "shape.drop", json!({"master": "legacy.rectangle", "page": 1, "x": 3.0, "y": 6.0})));
        // Drawn by the Connector tool from the middle of the rectangle's right side onto the guide.
        let to = json!({"x": let_go_at.0, "y": let_go_at.1});
        let answer = run(&mut s, "connector.add", json!({"from": {"id": shape, "point": 3}, "to": to, "context": "tool", "snap": true}));
        let wire = id_of(&answer);
        assert_eq!(answer["end"], json!({"guides": [g]}), "{orientation}: {answer}");
        assert_eq!(rows(&s, wire).split_off(1), held_rows("End", [10, 11], g), "{orientation}");
        let from = begin(&s, wire);
        assert!(near_p(end(&s, wire), held_at), "{orientation}: {:?}", end(&s, wire));
        route(&s, wire);
        // The guide takes the end along, the route is made again, and the end on the rectangle stays.
        run(&mut s, "guide.move", json!({"id": g, "at": at - 1.0}));
        let moved = if orientation == "horizontal" { (held_at.0, held_at.1 - 1.0) } else { (held_at.0 - 1.0, held_at.1) };
        assert!(near_p(end(&s, wire), moved) && near_p(begin(&s, wire), from), "{orientation}: {:?} {:?}", begin(&s, wire), end(&s, wire));
        route(&s, wire);
        // Let go elsewhere it is free, and dragged back it is held again.
        let_go(&mut s, wire, "end", (8.0, 8.0));
        assert_eq!(rows(&s, wire).len(), 1, "{orientation}");
        let_go(&mut s, wire, "end", (moved.0 + 0.01, moved.1 + 0.01));
        assert_eq!(rows(&s, wire).split_off(1), held_rows("End", [10, 11], g), "{orientation}");
        assert_eq!(check_session(&s), Ok(()), "{orientation}");
    }
}

#[test]
fn a_connector_split_by_a_shape_keeps_its_far_end_held() {
    let mut s = guides_only();
    run(&mut s, "page.set_routing", json!({"split": true}));
    let g = guide(&mut s, "vertical", 9.0);
    let wire = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"x": 2.0, "y": 6.0}, "to": {"x": 9.01, "y": 6.0}, "snap": true})));
    let dropped = run(&mut s, "shape.drop", json!({"master": "legacy.rectangle", "page": 1, "x": 5.0, "y": 6.0}));
    let added = u32::try_from(dropped["split"]["added"].as_u64().unwrap_or_else(|| panic!("{dropped}"))).unwrap();
    assert!(rows(&s, wire).iter().all(|row| row.2 != g) && rows(&s, added).iter().filter(|row| row.2 == g).count() == 2, "{:?}", rows(&s, added));
    run(&mut s, "guide.move", json!({"id": g, "at": 8.0}));
    assert!(near_p(end(&s, added), (8.0, 6.0)), "{:?}", end(&s, added));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_guide_that_goes_leaves_the_held_end_where_it_is_and_one_undo_brings_the_hold_back() {
    for (command, params) in [("guide.delete", "id"), ("shape.delete", "ids")] {
        let (mut s, g, id) = held_by_its_end();
        let before = drawing(&s);
        let asked = if params == "id" { json!({"id": g}) } else { json!({"ids": [g]}) };
        run(&mut s, command, asked);
        assert!(s.document().unwrap().find_shape(Owner::Page(1), id).is_some(), "{command}: the line stays");
        assert!(near_p(end(&s, id), (7.0, 3.0)) && near_p(begin(&s, id), (2.0, 6.0)), "{command}");
        assert!(rows(&s, id).is_empty() && formula(&s, id, "EndX").is_none() && formula(&s, id, "EndY").is_none(), "{command}");
        assert_eq!(check_session(&s), Ok(()), "{command}");
        undo(&mut s);
        assert_eq!(drawing(&s), before, "{command}: one Undo");
    }
}

/// An upright guide at x 6 and a level one at y 3, and a line whose end or begin (`which`) is held where they cross. → (session, upright, level, line).
fn held_at_a_crossing(which: &str) -> (Session, u32, u32, u32) {
    let mut s = guides_only();
    let (upright, level) = (guide(&mut s, "vertical", 6.0), guide(&mut s, "horizontal", 3.0));
    let id = line(&mut s, (2.0, 6.0), (8.0, 7.0));
    let_go(&mut s, id, which, (6.02, 2.98));
    assert_eq!(rows(&s, id).iter().map(|row| row.2).collect::<Vec<_>>(), [upright, level], "held by both");
    (s, upright, level, id)
}

/// One of the two guides that hold an end where they cross goes, by any command that takes a guide: the end stays where it is, and the other guide holds it as if it had been let go there on
/// that guide alone. One Undo brings both holds back.
#[test]
fn a_guide_of_a_crossing_that_goes_leaves_the_end_held_by_the_other() {
    for (which, name, parts) in [("end", "End", [10, 11]), ("begin", "Begin", [7, 8])] {
        for command in ["guide.delete", "shape.delete", "edit.cut"] {
            for upright_goes in [true, false] {
                let (mut s, upright, level, id) = held_at_a_crossing(which);
                let (gone, left) = if upright_goes { (upright, level) } else { (level, upright) };
                let place = |s: &Session| if which == "end" { end(s, id) } else { begin(s, id) };
                let (before, what) = (drawing(&s), format!("{command} of the {} guide, the {which}", if upright_goes { "upright" } else { "level" }));
                run(&mut s, command, json!({"ids": [gone]}));
                assert!(near_p(place(&s), (6.0, 3.0)), "{what}: it stays: {:?}", place(&s));
                assert_eq!(rows(&s, id), held_rows(name, parts, left), "{what}");
                for (axis, function) in [("X", "INTERSECTX"), ("Y", "INTERSECTY")] {
                    assert_eq!(formula(&s, id, &format!("{name}{axis}")), held(function, left, ("6", "3")), "{what}");
                }
                run(&mut s, "guide.move", json!({"id": left, "at": 4.5}));
                let follows = if upright_goes { (6.0, 4.5) } else { (4.5, 3.0) };
                assert!(near_p(place(&s), follows), "{what}: it follows the guide that is left: {:?}", place(&s));
                assert_eq!(check_session(&s), Ok(()), "{what}");
                undo(&mut s);
                undo(&mut s);
                assert_eq!(drawing(&s), before, "{what}: one Undo brings both holds back");
            }
        }
    }
}

#[test]
fn both_guides_of_a_crossing_that_go_together_leave_the_end_free() {
    let (mut s, upright, level, id) = held_at_a_crossing("end");
    run(&mut s, "guide.delete", json!({"ids": [upright, level]}));
    assert!(near_p(end(&s, id), (6.0, 3.0)) && rows(&s, id).is_empty(), "{:?}", rows(&s, id));
    assert!(formula(&s, id, "EndX").is_none() && formula(&s, id, "EndY").is_none());
    assert_eq!(check_session(&s), Ok(()));
}

/// The free end of a connector is held by the guide that is left too, and the route follows it; so is the end of a line when a guide is put in a group.
#[test]
fn a_connector_at_a_crossing_and_a_guide_put_in_a_group_leave_the_end_to_the_other_guide() {
    let mut s = guides_only();
    let (upright, level) = (guide(&mut s, "vertical", 6.0), guide(&mut s, "horizontal", 3.0));
    let shape = id_of(&run(&mut s, "shape.drop", json!({"master": "legacy.rectangle", "page": 1, "x": 2.0, "y": 8.0})));
    let wire = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": shape}, "to": {"x": 6.02, "y": 2.98}, "snap": true})));
    run(&mut s, "guide.delete", json!({"id": upright}));
    assert_eq!(rows(&s, wire).into_iter().filter(|row| row.2 != shape).collect::<Vec<_>>(), held_rows("End", [10, 11], level));
    run(&mut s, "guide.move", json!({"id": level, "at": 4.0}));
    assert!(near_p(end(&s, wire), (6.0, 4.0)) && near_p(*route(&s, wire).last().unwrap(), (6.0, 4.0)), "{:?}", route(&s, wire));
    assert_eq!(check_session(&s), Ok(()));
    let (mut s, upright, level, id) = held_at_a_crossing("end");
    let other = id_of(&run(&mut s, "shape.drop", json!({"master": "legacy.rectangle", "page": 1, "x": 2.0, "y": 8.0})));
    run(&mut s, "shape.group", json!({"ids": [upright, other]}));
    assert_eq!(rows(&s, id), held_rows("End", [10, 11], level));
    assert!(near_p(end(&s, id), (6.0, 3.0)));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_deleted_line_takes_its_rows_and_frees_the_guide() {
    let (mut s, g, id) = held_by_its_end();
    run(&mut s, "shape.delete", json!({"ids": [id]}));
    assert!(s.document().unwrap().page(1).unwrap().connects.is_empty());
    run(&mut s, "guide.move", json!({"id": g, "at": 4.0}));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_moved_line_keeps_its_held_end_and_a_reversed_one_is_held_by_the_other() {
    let (mut s, g, id) = held_by_its_end();
    // As with any glued end, a move takes the free end.
    run(&mut s, "shape.move", json!({"ids": [id], "dx": 0.5, "dy": 0.25}));
    assert!(near_p(begin(&s, id), (2.5, 6.25)) && near_p(end(&s, id), (7.0, 3.0)), "{:?} {:?}", begin(&s, id), end(&s, id));
    assert_eq!(rows(&s, id), held_rows("End", [10, 11], g));
    run(&mut s, "connector.reverse_ends", json!({"id": id}));
    assert_eq!(rows(&s, id), held_rows("Begin", [7, 8], g));
    assert!(near_p(begin(&s, id), (7.0, 3.0)) && near_p(end(&s, id), (2.5, 6.25)));
    run(&mut s, "guide.move", json!({"id": g, "at": 4.0}));
    assert!(near_p(begin(&s, id), (7.0, 4.0)) && near_p(end(&s, id), (2.5, 6.25)));
}

#[test]
fn a_copy_of_a_held_line_is_free_with_its_guide_copied_too() {
    let (mut s, g, id) = held_by_its_end();
    for ids in [vec![id], vec![g, id]] {
        let copied = run(&mut s, "shape.duplicate", json!({"ids": ids, "dx": 1.0, "dy": 0.5}));
        let copy = copied["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).next_back().unwrap();
        assert!(near_p(end(&s, copy), (8.0, 3.5)) && near_p(begin(&s, copy), (3.0, 6.5)), "{ids:?}: {:?}", end(&s, copy));
        assert!(rows(&s, copy).is_empty() && formula(&s, copy, "EndX").is_none() && formula(&s, copy, "EndY").is_none(), "{ids:?}");
    }
    assert_eq!(rows(&s, id), held_rows("End", [10, 11], g), "the original is held as before");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_line_or_a_guide_put_in_a_group_lets_the_end_go_where_it_is() {
    for with_guide in [false, true] {
        let (mut s, g, id) = held_by_its_end();
        let other = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 8.0})));
        let grouped = if with_guide { g } else { id };
        run(&mut s, "shape.group", json!({"ids": [grouped, other]}));
        assert!(rows(&s, id).is_empty(), "with_guide {with_guide}: {:?}", rows(&s, id));
        assert!(formula(&s, id, "EndX").is_none_or(|f| !f.contains("INTERSECT")), "with_guide {with_guide}");
        let r = diacraft_engine::snap::box_of(s.document().unwrap(), 1, &[id]).unwrap();
        assert!(near(r.x0, 2.0) && near(r.x1, 7.0) && near(r.y0, 3.0) && near(r.y1, 6.0), "with_guide {with_guide}: the line is where it was: {r:?}");
        assert_eq!(check_session(&s), Ok(()), "with_guide {with_guide}");
    }
}

#[test]
fn a_page_that_grows_carries_the_held_end_with_its_guide() {
    let (mut s, g, id) = held_by_its_end();
    let free = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 5.0, "y": 8.0})));
    run(&mut s, "page.auto_size", json!({"on": true}));
    run(&mut s, "shape.move", json!({"ids": [free], "dx": -6.5, "dy": -10.0}));
    let up = value(&s, g, "PinY") - 3.0;
    let across = begin(&s, id).0 - 2.0;
    assert!(up > 1.0 && across > 1.0, "the page grew at the left and at the bottom: {across} {up}");
    assert!(near_p(begin(&s, id), (2.0 + across, 6.0 + up)), "{:?}", begin(&s, id));
    assert!(near_p(end(&s, id), (7.0 + across, 3.0 + up)), "the held end is carried along the guide too: {:?}", end(&s, id));
    assert_eq!(rows(&s, id), held_rows("End", [10, 11], g));
    run(&mut s, "guide.move", json!({"id": g, "at": 4.0 + up}));
    assert!(near_p(end(&s, id), (7.0 + across, 4.0 + up)), "and still follows it");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_scaled_drawing_holds_the_place_in_drawing_units() {
    let mut s = guides_only();
    run(&mut s, "page.scale", json!({"preset": "metric_1_100"}));
    let g = guide(&mut s, "horizontal", 3.0);
    let id = line(&mut s, (2.0, 6.0), (7.0, 6.0));
    let_go(&mut s, id, "end", (7.0, 3.02));
    assert_eq!(formula(&s, id, "EndX"), held("INTERSECTX", g, ("700", "300")));
    run(&mut s, "guide.move", json!({"id": g, "at": 4.0}));
    assert!(near_p(end(&s, id), (700.0, 400.0)), "{:?}", end(&s, id));
}

#[test]
fn a_held_end_comes_back_from_every_format_and_still_follows() {
    for extension in ["vsdx", "diacraft", "odg"] {
        let dir = Dir::new();
        let path = dir.path(&format!("held.{extension}"));
        let (mut s, g, id) = held_by_its_end();
        let_go(&mut s, id, "begin", (2.0, 6.0));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({"path": path}));
        let page = first_page(&t);
        assert_eq!(rows(&t, id), held_rows("End", [10, 11], g), "{extension}");
        assert!((end(&t, id).0 - 7.0).abs() < 1.0e-3 && (end(&t, id).1 - 3.0).abs() < 1.0e-3, "{extension}: {:?}", end(&t, id));
        run(&mut t, "guide.move", json!({"page": page, "id": g, "at": 4.0}));
        assert!((end(&t, id).1 - 4.0).abs() < 1.0e-3 && (begin(&t, id).1 - 6.0).abs() < 1.0e-3, "{extension}: {:?}", end(&t, id));
        run(&mut t, "file.save", json!({}));
        let mut u = Session::isolated();
        run(&mut u, "file.open", json!({"path": path}));
        assert_eq!(rows(&u, id), held_rows("End", [10, 11], g), "{extension}: saved again");
        assert!((end(&u, id).1 - 4.0).abs() < 1.0e-3, "{extension}: {:?}", end(&u, id));
        assert_eq!(check_session(&u), Ok(()), "{extension}");
    }
}

/// The text of the page part of the drawing at `path`.
fn page_xml(path: &str) -> String {
    let bytes = std::fs::read(path).unwrap();
    let pkg = diacraft_opc::Package::read(&bytes, &diacraft_opc::Limits::default()).unwrap();
    String::from_utf8(pkg.part(PAGE_PART).unwrap().to_vec()).unwrap()
}

fn element(xml: &str, start: &str, end: &str) -> String {
    let from = xml.find(start).unwrap_or_else(|| panic!("no {start} in {xml}"));
    let to = xml[from..].find(end).unwrap() + from + end.len();
    xml[from..to].to_owned()
}

#[test]
fn a_file_s_held_end_keeps_its_bytes_through_an_unrelated_edit_and_follows_its_guide() {
    let guide_cells = r#"<Cell N="PinX" V="0"/><Cell N="PinY" V="3"/><Cell N="Width" V="0"/><Cell N="Height" V="0"/><Cell N="LocPinX" V="0"/><Cell N="LocPinY" V="0"/><Cell N="Angle" V="0"/><Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Row T="InfiniteLine" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/><Cell N="A" V="1"/><Cell N="B" V="0"/></Row></Section>"#;
    let through = |f: &str| format!("{f}(Sheet.7!PinX,Sheet.7!PinY,Sheet.7!Angle,7 DL,3 DL,Sheet.7!Angle+90 deg)");
    let line_cells = format!(
        r#"<Cell N="PinX" V="4.5" F="(BeginX+EndX)/2"/><Cell N="PinY" V="4.5" F="(BeginY+EndY)/2"/><Cell N="Width" V="5.8309518948453" F="SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"/><Cell N="Height" V="0"/><Cell N="LocPinX" V="2.91547594742265" F="Width*0.5"/><Cell N="LocPinY" V="0"/><Cell N="Angle" V="-0.540419500270584" F="ATAN2(EndY-BeginY,EndX-BeginX)"/><Cell N="BeginX" V="2"/><Cell N="BeginY" V="6"/><Cell N="EndX" V="7" F="{}"/><Cell N="EndY" V="3" F="{}"/>"#,
        through("INTERSECTX"),
        through("INTERSECTY")
    );
    let square = r#"<Cell N="PinX" V="7"/><Cell N="PinY" V="9"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/>"#;
    let shapes = format!("{}{}{}", shape_with(7, r#" Type="Guide""#, guide_cells), shape_with(1, "", &line_cells), shape_with(3, "", square));
    let connects = r#"<Connect FromSheet="1" FromCell="EndX" FromPart="10" ToSheet="7" ToCell="Angle" ToPart="4"/><Connect FromSheet="1" FromCell="EndY" FromPart="11" ToSheet="7" ToCell="Angle" ToPart="4"/>"#;
    let dir = Dir::new();
    let (path, copy) = (dir.path("file.vsdx"), dir.path("copy.vsdx"));
    std::fs::write(&path, VsdxBuilder::new().page(PageSpec::new(1, "Page-1").shapes(&shapes).connects(connects)).build()).unwrap();
    let original = page_xml(&path);
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    run(&mut s, "shape.move", json!({"ids": [3], "dx": 0.5, "dy": 0.0}));
    run(&mut s, "file.save_as", json!({"path": copy}));
    let saved = page_xml(&copy);
    for start in [r#"<Shape ID="1""#, r#"<Shape ID="7""#] {
        assert_eq!(element(&saved, start, "</Shape>"), element(&original, start, "</Shape>"), "{start}");
    }
    assert_eq!(element(&saved, "<Connects>", "</Connects>"), element(&original, "<Connects>", "</Connects>"));
    run(&mut s, "guide.move", json!({"id": 7, "at": 4.0}));
    assert!(near_p(end(&s, 1), (7.0, 4.0)), "{:?}", end(&s, 1));
}

/// A line selected with the guide that holds one end goes whole, whichever end that is: the held end with the guide and the free end by the same distance.
#[test]
fn a_line_moved_together_with_its_guide_goes_whole() {
    for which in ["begin", "end"] {
        let mut s = guides_only();
        let (g, id) = (guide(&mut s, "vertical", 3.0), line(&mut s, (4.0, 4.0), (6.0, 6.0)));
        let_go(&mut s, id, which, (3.02, 5.0));
        let was = (begin(&s, id), end(&s, id));
        run(&mut s, "guide.move", json!({"page": 1, "ids": [g], "shapes": [id], "dx": 1.0, "dy": 0.0}));
        assert!(near_p(begin(&s, id), (was.0.0 + 1.0, was.0.1)), "{which} held: the begin is at {:?} and was at {:?}", begin(&s, id), was.0);
        assert!(near_p(end(&s, id), (was.1.0 + 1.0, was.1.1)), "{which} held: the end is at {:?} and was at {:?}", end(&s, id), was.1);
        assert_eq!(rows(&s, id).len(), 2, "{which}: still held");
        check_session(&s).unwrap();
    }
}

/// What a shape takes goes before a guide through the same place, whether the guides show or not: a connector's end at a corner takes the whole of the shape and one on an edge its place there,
/// and no guide holds either. Beside the shape the guide takes the end, when it shows.
#[test]
fn an_end_that_a_shape_takes_is_held_by_no_guide() {
    for shown in [true, false] {
        let mut s = guides_only();
        run(&mut s, "snap.set", json!({"glue_guides": true, "glue_geometry": true}));
        let shape = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[2.0, 4.5], [4.0, 5.5]]})));
        let (upright, level) = (guide(&mut s, "vertical", 4.0), guide(&mut s, "horizontal", 5.5));
        let beside = if shown { json!({"guides": [level]}) } else { Value::Null };
        for (to, takes) in
            [((4.02, 5.53), json!({"id": shape, "point": null})), ((2.6, 5.53), json!({"id": shape, "point": 0})), ((6.0, 5.53), beside)]
        {
            let snap = json!({"zoom": 100.0, "guides_shown": shown});
            let ends = json!({"page": 1, "from": {"x": 1.0, "y": 8.0}, "to": {"x": to.0, "y": to.1}, "snap": snap});
            let answer = run(&mut s, "connector.add", ends);
            assert_eq!(answer["end"], takes, "at {to:?}, the guides shown: {shown}: {answer}");
            let held = rows(&s, id_of(&answer)).iter().filter(|row| [upright, level].contains(&row.2)).count();
            assert_eq!(held, if takes["guides"].is_null() { 0 } else { 2 }, "at {to:?}, the guides shown: {shown}");
        }
        assert_eq!(check_session(&s), Ok(()));
    }
}

/// A session with Guides and Shape vertices alone ticked under Snap to and Guides alone under Glue to, and a line from (2, 6) whose end a level guide holds at (7, 3). → (session, guide, line).
fn held_among_vertices() -> (Session, u32, u32) {
    let mut s = blank_session();
    let ticked = ["snap", "glue", "guides", "snap_vertices", "glue_guides"];
    let boxes: Map<String, Value> = OPTIONS.iter().map(|o| (o.name.to_owned(), json!(ticked.contains(&o.name)))).collect();
    run(&mut s, "snap.set", Value::Object(boxes));
    let g = guide(&mut s, "horizontal", 3.0);
    let id = line(&mut s, (2.0, 6.0), (7.0, 6.0));
    let_go(&mut s, id, "end", (7.0, 3.02));
    assert_eq!(rows(&s, id), held_rows("End", [10, 11], g), "the guide holds the line");
    (s, g, id)
}

/// Whether the end `which` of line `id` is free: no row goes from it and neither cell of it names a shape.
pub(super) fn is_free(s: &Session, id: u32, which: &str) -> bool {
    let plain = |axis: &str| formula(s, id, &format!("{which}{axis}")).is_none_or(|f| !f.contains("Sheet."));
    rows(s, id).iter().all(|row| !row.0.starts_with(which)) && plain("X") && plain("Y")
}

/// An end let go on the end of another line that a guide holds goes to that vertex and is held by nothing: it stays when the guide moves, and the end of the other line goes along. Beside the
/// vertex the guide holds it.
#[test]
fn an_end_let_go_on_the_held_end_of_another_line_is_free_and_stays_when_the_guide_moves() {
    let (mut s, g, first) = held_among_vertices();
    let second = line(&mut s, (3.0, 1.0), (5.0, 1.0));
    let answer = let_go(&mut s, second, "end", (7.0, 3.0));
    let hit = &answer["snap"]["hits"][0];
    assert_eq!((&hit["target"], &hit["shape"], &answer["end"]), (&json!("vertex"), &json!(first), &Value::Null), "{answer}");
    assert!(near_p(end(&s, second), (7.0, 3.0)) && is_free(&s, second, "End"), "{:?} {:?}", end(&s, second), rows(&s, second));
    assert_eq!((formula(&s, second, "EndX"), formula(&s, second, "EndY")), (None, None), "plain numbers");
    run(&mut s, "guide.move", json!({"id": g, "at": 4.0}));
    assert!(near_p(end(&s, first), (7.0, 4.0)), "the first line follows: {:?}", end(&s, first));
    assert!(near_p(end(&s, second), (7.0, 3.0)), "the second stays: {:?}", end(&s, second));
    let_go(&mut s, second, "end", (5.0, 4.02));
    assert_eq!(rows(&s, second), held_rows("End", [10, 11], g), "beside the vertex the guide holds it");
    assert_eq!(check_session(&s), Ok(()));
}

/// The end of a connector is no more held there than that of a line, dragged there or drawn there by the Connector tool, from it or onto it. Where no vertex stands, and with Shape vertices clear,
/// the guide holds it.
#[test]
fn a_connector_s_end_put_on_the_held_end_of_a_line_is_free_and_stays_when_the_guide_moves() {
    let (mut s, g, first) = held_among_vertices();
    let on = (7.0, 3.0);
    let dragged = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"x": 3.0, "y": 1.0}, "to": {"x": 5.0, "y": 1.0}})));
    let answer = let_go(&mut s, dragged, "end", (7.03, 2.98));
    let hit = &answer["snap"]["hits"][0];
    assert_eq!((&hit["target"], &hit["shape"], &answer["end"]), (&json!("vertex"), &json!(first), &Value::Null), "{answer}");
    let tool = |s: &mut Session, from: (f64, f64), to: (f64, f64)| {
        let (from, to) = (json!({"x": from.0, "y": from.1}), json!({"x": to.0, "y": to.1}));
        id_of(&run(s, "connector.add", json!({"page": 1, "from": from, "to": to, "context": "tool", "snap": true})))
    };
    let (onto, away) = (tool(&mut s, (4.0, 8.0), on), tool(&mut s, on, (9.5, 7.0)));
    let places = |s: &Session| [("dragged", end(s, dragged)), ("onto", end(s, onto)), ("away", begin(s, away))];
    assert!(places(&s).iter().all(|(_, at)| near_p(*at, on)), "{:?}", places(&s));
    for (id, which) in [(dragged, "End"), (onto, "End"), (away, "Begin")] {
        assert!(is_free(&s, id, which), "{which} of {id}: {:?}", rows(&s, id));
    }
    run(&mut s, "guide.move", json!({"id": g, "at": 4.0}));
    assert!(near_p(end(&s, first), (7.0, 4.0)), "the line follows: {:?}", end(&s, first));
    assert!(places(&s).iter().all(|(_, at)| near_p(*at, on)), "the connectors stay: {:?}", places(&s));
    for at in [(5.0, 4.02), (7.0, 4.0)] {
        run(&mut s, "snap.set", json!({"snap_vertices": at.0 < 6.0}));
        let_go(&mut s, dragged, "end", at);
        assert_eq!(rows(&s, dragged), held_rows("End", [10, 11], g), "let go at {at:?}");
    }
    assert_eq!(check_session(&s), Ok(()));
}
