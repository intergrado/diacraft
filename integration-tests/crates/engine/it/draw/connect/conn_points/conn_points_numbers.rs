//! The connection points of a shape are numbered 0, 1, 2 with no gap, whatever deletes or adds one, and everything that names a point follows it.
//!
//! The shape of most tests here is an instance of a master with seven points: the points behind a deleted one move up as the shape's own rows with every cell, and
//! the rows that the master gives past the last point are marked deleted. A file of the drawing holds it so.

use std::collections::BTreeMap;

use diacraft_doc::{CellAddr, Resolver, RowKey, SheetRef};
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use diacraft_testkit::package::{PageSpec, VsdxBuilder};
use proptest::prelude::*;
use serde_json::json;

use crate::draw::connect::conn_points::conn_points::{Pt, formula_of, own_connection_rows, points, put_point, shape_at, undo_steps};
use crate::draw::connect::conn_points::conn_points_edges::{point, rectangle, session_with};
use crate::draw::shapes::edit::{doc, id_of, num};
use crate::support::native_common::{Dir, opened};
use crate::support::sheet_files_world::parts_of;
use crate::{check_session, run, snapshot};

/// The master's seven points: place, direction.
const SEVEN: [(f64, f64, f64, f64); 7] = [
    (1.0, 1.0, 0.0, 1.0),
    (0.0, 0.5, -1.0, 0.0),
    (1.0, 0.0, 0.0, -1.0),
    (2.0, 0.5, 1.0, 0.0),
    (1.5, 1.0, 0.0, 1.0),
    (0.5, 1.0, 0.0, 1.0),
    (0.5, 0.0, 0.0, -1.0),
];

/// The points whose X is a share of the width, by number: their formula.
const SHARES: [(u32, &str); 3] = [(4, "Width*0.75"), (5, "Width*0.25"), (6, "Width*0.25")];

/// The id of the instance.
const BOX: u32 = 5;

/// The words the seventh point carries as its prompt.
const PROMPT: &str = "low left";

/// What a person does to the points of the shape.
#[derive(Clone, Debug)]
enum Act {
    Delete(usize),
    Add(Option<usize>),
}

/// The rectangle 2 by 1 in with the seven points.
fn seven_master() -> ShapeBuilder {
    let mut shape = rectangle(1, 2.0, 1.0);
    for (ix, (x, y, dx, dy)) in SEVEN.into_iter().enumerate() {
        let ix = u32::try_from(ix).unwrap();
        let key = RowKey::Ix(ix);
        shape = point(shape, ix, x, y).row_cell("Connection", None, key.clone(), "DirX", &dx.to_string()).row_cell(
            "Connection",
            None,
            key,
            "DirY",
            &dy.to_string(),
        );
    }
    for (ix, formula) in SHARES {
        let value = SEVEN[ix as usize].0.to_string();
        shape = shape.row_formula("Connection", None, RowKey::Ix(ix), "X", formula, &value);
    }
    shape.row_cell("Connection", None, RowKey::Ix(6), "Prompt", PROMPT)
}

/// The instance of the seven-point master at the page's origin.
fn instance() -> ShapeBuilder {
    ShapeBuilder::new(BOX).master(1).cell("PinX", "0").cell("PinY", "0")
}

/// A drawing with the instance on its first page.
fn seven() -> Session {
    let master = MasterBuilder::new().shape(seven_master());
    session_with(DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(instance())).build())
}

/// The free end of the line of point `k`.
fn away(k: usize) -> (f64, f64) {
    (4.0 + 0.5 * k as f64, 4.0)
}

/// A line from each point of `of` to a free place.
fn lines(s: &mut Session, of: &[usize]) -> BTreeMap<usize, u32> {
    of.iter()
        .map(|&k| {
            let (x, y) = away(k);
            (k, id_of(&run(s, "connector.add", json!({"from": {"id": BOX, "point": k}, "to": {"x": x, "y": y}}))))
        })
        .collect()
}

fn delete_point(s: &mut Session, id: u32, ix: u32) {
    run(s, "sheet.delete_row", json!({"page": 1, "id": id, "section": "Connections", "row": ix + 1}));
}

fn add_point(s: &mut Session, id: u32) {
    run(s, "sheet.add_row", json!({"page": 1, "id": id, "section": "Connections"}));
}

/// The numbers of the points that `formula` names as `Connections.X<n>` or `Connections.Y<n>`, each less one.
fn named(formula: &str) -> Vec<u32> {
    ["Connections.X", "Connections.Y"]
        .iter()
        .flat_map(|head| formula.match_indices(head).map(|(at, _)| at + head.len()))
        .filter_map(|at| formula[at..].chars().take_while(char::is_ascii_digit).collect::<String>().parse::<u32>().ok())
        .map(|n| n - 1)
        .collect()
}

/// The `Connect` row of the begin of `line`, if it has one: the shape, the part and the cell.
fn connect_of(s: &Session, line: u32) -> Option<(u32, u32, String)> {
    doc(s)
        .page(1)
        .unwrap()
        .connects
        .iter()
        .find(|c| c.from_sheet == line && c.from_cell.as_deref() == Some("BeginX"))
        .map(|c| (c.to_sheet, c.to_part.unwrap(), c.to_cell.as_deref().unwrap_or("").to_owned()))
}

/// The point that the begin of `line` is glued to, which its `Connect` row and its formulas name alike. `None` when the end is free.
fn glued_to(s: &Session, line: u32) -> Option<u32> {
    let formulas: Vec<u32> =
        ["BeginX", "BeginY"].iter().filter_map(|cell| formula_of(s, line, &CellAddr::direct(cell))).flat_map(|formula| named(&formula)).collect();
    let Some((_, part, cell)) = connect_of(s, line) else {
        assert_eq!(formulas, Vec::<u32>::new(), "line {line} is free and its formulas name a point");
        return None;
    };
    let ix = part - 100;
    assert_eq!(cell, format!("Connections.X{}", ix + 1), "line {line}: the cell of its connect row and its part");
    assert!(!formulas.is_empty() && formulas.iter().all(|n| *n == ix), "line {line}: its part is {part}, its formulas name {formulas:?}");
    Some(ix)
}

fn begin(s: &Session, line: u32) -> (f64, f64) {
    (num(doc(s), line, "BeginX"), num(doc(s), line, "BeginY"))
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1.0e-3 && (a.1 - b.1).abs() < 1.0e-3
}

/// The points of the shape are numbered 0, 1, 2 ... with no gap, and the rows that mark a deleted point stand behind the last one.
fn assert_numbered(what: &str, s: &Session, id: u32) {
    let numbers: Vec<u32> = points(s, id).iter().map(|p| p.ix).collect();
    let count = u32::try_from(numbers.len()).unwrap();
    assert_eq!(numbers, (0..count).collect::<Vec<u32>>(), "{what}: the numbers of the points of shape {id}");
    for (ix, del) in own_connection_rows(s, id) {
        let ix = ix.expect("a numbered row");
        assert_eq!(del, ix >= count, "{what}: row {ix} of shape {id}, of {count} points");
    }
}

/// The drawing after the points `gone` of the seven are deleted: the points left, in their order, and every line `from` of its point.
fn assert_deleted(what: &str, s: &Session, id: u32, from: &BTreeMap<usize, u32>, gone: &[usize]) {
    let left: Vec<usize> = (0..SEVEN.len()).filter(|k| !gone.contains(k)).collect();
    assert_numbered(what, s, id);
    let now = points(s, id);
    assert_eq!(now.len(), left.len(), "{what}: {now:?}");
    for (p, &k) in now.iter().zip(&left) {
        let (x, y, dx, dy) = SEVEN[k];
        assert!(near((p.x, p.y), (x, y)) && near(p.dir, (dx, dy)), "{what}: point {} is {p:?}, wanted the old {k}", p.ix);
        let share = SHARES.iter().find(|(ix, _)| *ix as usize == k).map(|(_, formula)| *formula);
        assert_eq!(p.x_formula.as_deref(), share, "{what}: the X formula of the old point {k}");
        let prompt = formula_text(s, id, p.ix, "Prompt");
        assert_eq!(prompt.as_deref(), (k == 6).then_some(PROMPT), "{what}: the prompt of the old point {k}");
    }
    for (&k, &line) in from {
        let want = left.iter().position(|&old| old == k).map(|ix| u32::try_from(ix).unwrap());
        assert_eq!(glued_to(s, line), want, "{what}: the line from the old point {k}");
        assert!(near(begin(s, line), (SEVEN[k].0, SEVEN[k].1)), "{what}: the end of the line from the old point {k} is at {:?}", begin(s, line));
    }
}

/// The text of cell `name` of point `ix` of shape `id`.
fn formula_text(s: &Session, id: u32, ix: u32, name: &str) -> Option<String> {
    let addr = CellAddr::in_row("Connection", None, RowKey::Ix(ix), name);
    let found = Resolver::new(doc(s)).resolve(&SheetRef::Shape(shape_at(s, id)), &addr)?;
    found.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).filter(|text| !text.is_empty())
}

#[test]
fn a_deleted_point_of_the_master_leaves_no_gap() {
    for gone in [&[5][..], &[0], &[6], &[5, 1], &[1, 5], &[0, 1, 2, 3, 4, 5, 6]] {
        let mut s = seven();
        let from = lines(&mut s, &[1, 4, 5, 6]);
        let steps = undo_steps(&s);
        // The numbers move up, so a later deletion names a point by its number now.
        let mut done: Vec<usize> = Vec::new();
        for &k in gone {
            let now = k - done.iter().filter(|&&d| d < k).count();
            let before = snapshot(&s);
            delete_point(&mut s, BOX, u32::try_from(now).unwrap());
            done.push(k);
            run(&mut s, "edit.undo", json!({}));
            assert_eq!(snapshot(&s).document, before.document, "{gone:?}: one undo takes the deletion of {k} back whole");
            run(&mut s, "edit.redo", json!({}));
        }
        assert_eq!(undo_steps(&s), steps + gone.len(), "{gone:?}: one step a deletion");
        assert_deleted(&format!("{gone:?}"), &s, BOX, &from, gone);
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn the_marks_of_deleted_points_stand_behind_the_last_point() {
    let mut s = seven();
    delete_point(&mut s, BOX, 5);
    // The sixth holds what the seventh held, as the shape's own row, and the seventh is marked.
    assert_eq!(own_connection_rows(&s, BOX), [(Some(5), false), (Some(6), true)]);
    delete_point(&mut s, BOX, 1);
    assert_eq!(
        own_connection_rows(&s, BOX),
        [(Some(1), false), (Some(2), false), (Some(3), false), (Some(4), false), (Some(5), true), (Some(6), true)]
    );
}

#[test]
fn a_point_added_after_a_deleted_one_takes_the_first_number_free() {
    let mut s = seven();
    delete_point(&mut s, BOX, 5);
    add_point(&mut s, BOX);
    assert_eq!(points(&s, BOX).iter().map(|p| p.ix).collect::<Vec<_>>(), (0..7).collect::<Vec<_>>());
    assert_numbered("added", &s, BOX);
    assert!(own_connection_rows(&s, BOX).iter().all(|(_, del)| !del), "no mark is left");
}

#[test]
fn a_point_added_in_the_middle_after_a_deletion_stands_at_the_place_asked_for() {
    let mut s = seven();
    let from = lines(&mut s, &[1, 6]);
    delete_point(&mut s, BOX, 3);
    run(&mut s, "sheet.add_row", json!({"page": 1, "id": BOX, "section": "Connections", "before": 2}));
    assert_numbered("inserted", &s, BOX);
    assert_eq!(points(&s, BOX).len(), 7);
    assert_eq!(glued_to(&s, from[&1]), Some(2));
    assert_eq!(glued_to(&s, from[&6]), Some(6));
    assert!(near(begin(&s, from[&1]), (0.0, 0.5)) && near(begin(&s, from[&6]), (0.5, 0.0)));
}

#[test]
fn a_point_that_glue_adds_after_a_deletion_takes_the_first_number_free_and_goes_with_its_line() {
    let mut s = seven();
    let from = lines(&mut s, &[6]);
    delete_point(&mut s, BOX, 5);
    let line = id_of(&run(&mut s, "connector.add", json!({"from": {"id": BOX, "x": 0.25, "y": 0.0}, "to": {"x": 1.0, "y": -3.0}})));
    assert_eq!(glued_to(&s, line), Some(6), "the new point is the seventh");
    assert_eq!(glued_to(&s, from[&6]), Some(5));
    assert_numbered("glued", &s, BOX);
    assert!(near(begin(&s, line), (0.25, 0.0)));
    run(&mut s, "shape.delete", json!({"ids": [line]}));
    assert_eq!(points(&s, BOX).len(), 6, "the point that glue made goes with its last line");
    assert_numbered("line deleted", &s, BOX);
    assert_eq!(glued_to(&s, from[&6]), Some(5));
}

#[test]
fn a_point_that_glue_made_goes_and_the_points_behind_it_move_up() {
    let mut s = seven();
    let glued = id_of(&run(&mut s, "connector.add", json!({"from": {"id": BOX, "x": 0.25, "y": 0.0}, "to": {"x": 1.0, "y": -3.0}})));
    assert_eq!(glued_to(&s, glued), Some(7));
    delete_point(&mut s, BOX, 6);
    assert_eq!(glued_to(&s, glued), Some(6));
    let behind = id_of(&run(&mut s, "connector.add", json!({"from": {"id": BOX, "x": 1.75, "y": 0.0}, "to": {"x": 3.0, "y": -3.0}})));
    assert_eq!(glued_to(&s, behind), Some(7));
    run(&mut s, "shape.delete", json!({"ids": [glued]}));
    assert_eq!(points(&s, BOX).len(), 7);
    assert_eq!(glued_to(&s, behind), Some(6));
    assert_numbered("first of two glue points gone", &s, BOX);
    assert!(near(begin(&s, behind), (1.75, 0.0)));
}

#[test]
fn a_doubling_after_a_deletion_numbers_every_point_without_a_gap() {
    let mut s = seven();
    let from = lines(&mut s, &[6]);
    delete_point(&mut s, BOX, 5);
    run(&mut s, "shape.connection_points", json!({"id": BOX, "action": "double"}));
    assert_numbered("doubled", &s, BOX);
    let ix = glued_to(&s, from[&6]).unwrap();
    let p = points(&s, BOX).into_iter().find(|p| p.ix == ix).unwrap();
    assert!(near((p.x, p.y), (0.5, 0.0)), "the line is at the point it was at: {p:?}");
    run(&mut s, "shape.connection_points", json!({"id": BOX, "action": "halve"}));
    assert_numbered("halved", &s, BOX);
    assert_eq!(points(&s, BOX).len(), 6);
    assert_eq!(glued_to(&s, from[&6]), Some(5));
}

/// The shape that is no line, and the line drawn from each point, by where its free end is.
fn parts(s: &Session, of: &[usize]) -> (u32, BTreeMap<usize, u32>) {
    let page = doc(s).pages.get(0).unwrap();
    let is_line = |id: u32| {
        let found = Resolver::new(doc(s)).resolve(&SheetRef::Shape(shape_at(s, id)), &CellAddr::direct("BeginX"));
        found.is_some_and(|found| found.value.cell.is_some())
    };
    let ids: Vec<u32> = page.shapes.iter().map(|shape| shape.id).collect();
    let boxes: Vec<u32> = ids.iter().copied().filter(|&id| !is_line(id)).collect();
    assert_eq!(boxes.len(), 1, "one box: {boxes:?}");
    let from = of
        .iter()
        .map(|&k| {
            let free = |id: u32| near((num(doc(s), id, "EndX"), num(doc(s), id, "EndY")), away(k));
            (k, ids.iter().copied().find(|&id| is_line(id) && free(id)).expect("its line"))
        })
        .collect();
    (boxes[0], from)
}

#[test]
fn a_saved_drawing_holds_points_numbered_without_a_gap() {
    for gone in [&[5][..], &[0, 5], &[6]] {
        let mut s = seven();
        lines(&mut s, &[1, 4, 6]);
        let mut done: Vec<usize> = Vec::new();
        for &k in gone {
            let now = k - done.iter().filter(|&&d| d < k).count();
            delete_point(&mut s, BOX, u32::try_from(now).unwrap());
            done.push(k);
        }
        for extension in ["vsdx", "odg", "diacraft"] {
            let dir = Dir::new();
            let path = dir.path(&format!("points.{extension}"));
            run(&mut s, "file.save_as", json!({"path": path}));
            let mut again = opened(&path);
            let (id, from) = parts(&again, &[1, 4, 6]);
            let what = format!("{gone:?} {extension}");
            assert_deleted(&what, &again, id, &from, gone);
            // The ends follow the shape.
            run(&mut again, "shape.move", json!({"ids": [id], "dx": 1.0, "dy": 0.5}));
            for (&k, &line) in &from {
                if !gone.contains(&k) {
                    let want = (SEVEN[k].0 + 1.0, SEVEN[k].1 + 0.5);
                    assert!(near(begin(&again, line), want), "{what}: the line from the old point {k} is at {:?}", begin(&again, line));
                }
            }
        }
    }
}

#[test]
fn a_point_deleted_from_a_group_member_leaves_no_gap() {
    let master = MasterBuilder::new().shape(seven_master());
    let group = ShapeBuilder::new(3)
        .group()
        .cell("PinX", "3")
        .cell("PinY", "3")
        .cell("Width", "2")
        .cell("Height", "1")
        .cell("LocPinX", "1")
        .cell("LocPinY", "0.5")
        .child(instance());
    let mut s = session_with(DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(group)).build());
    delete_point(&mut s, BOX, 2);
    assert_numbered("member", &s, BOX);
    assert_eq!(points(&s, BOX).len(), 6);
}

#[test]
fn a_shape_keeps_the_points_it_holds_when_its_master_is_changed() {
    let mut s = seven();
    delete_point(&mut s, BOX, 5);
    let window = run(&mut s, "master.edit", json!({"master": 1}))["document"].as_str().unwrap().to_owned();
    let inside = doc(&s).pages.get(0).unwrap().shapes.iter().next().unwrap().id;
    add_point(&mut s, inside);
    put_point(&mut s, inside, 7, (1.0, 0.5), (0.0, 0.0));
    run(&mut s, "master.close", json!({"update": true, "document": window}));
    assert_numbered("master changed", &s, BOX);
    let places: Vec<(f64, f64)> = points(&s, BOX).iter().map(|p| (p.x, p.y)).collect();
    assert_eq!(places.len(), 7, "the master's new point follows the points the shape holds: {places:?}");
    assert!(near(places[5], (0.5, 0.0)) && near(places[6], (1.0, 0.5)), "{places:?}");
}

/// A shape as another program writes it: one point, which is its second and has a name, and a line glued to it by the name.
fn named_point_drawing() -> Vec<u8> {
    let shape = r#"<Shape ID="1" Type="Shape"><Cell N="PinX" V="2"/><Cell N="PinY" V="2"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/>
<Cell N="LocPinX" V="1" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/>
<Section N="Connection"><Row N="Input" IX="1"><Cell N="X" V="0" F="Width*0"/><Cell N="Y" V="0.5" F="Height*0.5"/><Cell N="DirX" V="-1"/><Cell N="DirY" V="0"/><Cell N="Type" V="0"/></Row></Section></Shape>"#;
    let line = r#"<Shape ID="2" Type="Shape"><Cell N="PinX" V="0.5"/><Cell N="PinY" V="2"/><Cell N="Width" V="1" F="SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"/><Cell N="Height" V="0"/>
<Cell N="BeginX" V="1" F="PAR(PNT(Sheet.1!Connections.Input.X,Sheet.1!Connections.Input.Y))"/><Cell N="BeginY" V="2" F="PAR(PNT(Sheet.1!Connections.Input.X,Sheet.1!Connections.Input.Y))"/>
<Cell N="EndX" V="0"/><Cell N="EndY" V="2"/></Shape>"#;
    let connect = r#"<Connect FromSheet="2" FromCell="BeginX" FromPart="9" ToSheet="1" ToCell="Connections.Input.X" ToPart="100"/>"#;
    VsdxBuilder::new().page(PageSpec::new(1, "Page-1").shapes(&format!("{shape}{line}")).connects(connect)).build()
}

#[test]
fn a_line_glued_by_name_to_a_point_of_its_own_number_stays_glued() {
    let dir = Dir::new();
    let original = named_point_drawing();
    let path = dir.write("named.vsdx", &original);
    let mut s = opened(&path);
    run(&mut s, "file.save", json!({}));
    let first = dir.read("named.vsdx");
    // A save writes the name of the program into the parts of the document's properties. Every other part is as it was.
    let drawn = |bytes: &[u8]| {
        let mut parts = parts_of(bytes);
        parts.retain(|name, _| !name.starts_with("/docProps/"));
        parts
    };
    assert_eq!(drawn(&first), drawn(&original), "the parts of the drawing are as they were");
    run(&mut s, "file.save", json!({}));
    assert_eq!(dir.read("named.vsdx"), first, "a save with no edit writes the same bytes");
    run(&mut s, "shape.move", json!({"ids": [1], "dx": 1.0, "dy": 1.0}));
    assert!(near(begin(&s, 2), (2.0, 3.0)), "the line follows its box: {:?}", begin(&s, 2));
}

fn act() -> impl Strategy<Value = Act> {
    prop_oneof![3 => (0..12_usize).prop_map(Act::Delete), 2 => proptest::option::of(0..12_usize).prop_map(Act::Add)]
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 48, ..ProptestConfig::default() })]

    #[test]
    fn points_stay_numbered_without_a_gap_whatever_is_deleted_or_added(acts in proptest::collection::vec(act(), 1..10)) {
        let mut s = seven();
        let from = lines(&mut s, &[1, 3, 6]);
        // The places of the points in their order, and the place each line's point had.
        let mut model: Vec<(f64, f64)> = SEVEN.iter().map(|p| (p.0, p.1)).collect();
        let mut held: BTreeMap<u32, Option<(f64, f64)>> = from.iter().map(|(&k, &line)| (line, Some((SEVEN[k].0, SEVEN[k].1)))).collect();
        for (step, act) in acts.into_iter().enumerate() {
            match act {
                Act::Delete(pick) if !model.is_empty() => {
                    let ix = pick % model.len();
                    let gone = model.remove(ix);
                    delete_point(&mut s, BOX, u32::try_from(ix).unwrap());
                    held.values_mut().for_each(|place| *place = place.filter(|p| *p != gone));
                }
                Act::Delete(_) => continue,
                Act::Add(before) => {
                    let ix = before.filter(|_| !model.is_empty()).map_or(model.len(), |pick| pick % model.len());
                    let params = if ix == model.len() {
                        json!({"page": 1, "id": BOX, "section": "Connections"})
                    } else {
                        json!({"page": 1, "id": BOX, "section": "Connections", "before": ix + 1})
                    };
                    run(&mut s, "sheet.add_row", params);
                    let place = (3.0 + step as f64, 7.0);
                    model.insert(ix, place);
                    put_point(&mut s, BOX, u32::try_from(ix).unwrap(), place, (0.0, 0.0));
                }
            }
            assert_numbered("property", &s, BOX);
            let places: Vec<(f64, f64)> = points(&s, BOX).iter().map(|p: &Pt| (p.x, p.y)).collect();
            prop_assert!(places.len() == model.len() && places.iter().zip(&model).all(|(a, b)| near(*a, *b)), "{places:?} against {model:?}");
            for (&line, &place) in &held {
                let want = place.map(|p| u32::try_from(model.iter().position(|q| *q == p).unwrap()).unwrap());
                prop_assert_eq!(glued_to(&s, line), want, "line {}", line);
            }
        }
    }
}
