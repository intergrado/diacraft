//! Reverse Ends on a shape that has a figure of its own: one whose path is worked out from its handles, its data or its text
//! (`docs/commands/connectors.md`, "Reverse Ends"). Such a shape is turned over whole. Only its ends swap: the figure, its handles and its words keep their
//! places in the frame, so the handles move the figure afterwards as they did before, and a second reversal gives the shape that was there.

mod every_master;
mod saved;

use std::collections::BTreeSet;

use diacraft_doc::{Cell, CellAddr, Cells, Document, FormulaSlot, Owner, Resolver, Shape, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::controls::{Controls, controls_of};
use diacraft_engine::draw::text_block_place;
use serde_json::json;

use crate::draw::connect::connectors::connect_style::z_pair;
use crate::draw::shapes::edit::{doc, drop_shape, id_of, num, shown_words};
use crate::{blank_session, check_session, run, snapshot};

const ID: &str = "connector.reverse_ends";

/// The cells of a `Geometry` row that say a place.
const PLACE: [&str; 7] = ["X", "Y", "A", "B", "C", "D", "E"];

/// A cell of a shape's paths that says a place, or whether its section shows.
#[derive(Debug, Clone, PartialEq)]
struct PathCell {
    section: usize,
    row: usize,
    name: String,
    /// The formula it has, its own or its master's.
    formula: Option<String>,
    value: f64,
}

type P = (f64, f64);

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
}

fn sheet_of(d: &Document, id: u32) -> SheetRef {
    SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap())
}

/// The cells of every path of shape `id` that say a place, section by section and row by row, with the sections' `NoShow`. A place that a row says as a share of the size is given as the length
/// that it is.
fn path_cells(d: &Document, id: u32) -> Vec<PathCell> {
    let (sheet, res) = (sheet_of(d, id), Resolver::new(d));
    let size = (num(d, id, "Width"), num(d, id, "Height"));
    let mut out = Vec::new();
    for (section, key) in res.effective_sections(&sheet, "Geometry").unwrap_or_default().iter().enumerate() {
        let hidden = res.resolve(&sheet, &CellAddr::in_section(key.name.as_str(), key.ix, "NoShow"));
        let hidden = hidden.and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap_or(0.0);
        out.push(PathCell { section, row: 0, name: "NoShow".to_owned(), formula: None, value: hidden });
        for (row, held) in res.effective_rows(&sheet, key).unwrap_or_default().iter().enumerate() {
            let shares = held.row_type.as_deref().is_some_and(|kind| kind.starts_with("Rel"));
            for (name, found) in held.cells.iter().filter(|(name, _)| PLACE.contains(&name.as_str())) {
                let whole = if !shares {
                    1.0
                } else if matches!(name.as_str(), "X" | "A" | "C") {
                    size.0
                } else {
                    size.1
                };
                out.push(PathCell {
                    section,
                    row: row + 1,
                    name: name.as_str().to_owned(),
                    formula: found.formula.cell.and_then(|cell| cell.formula.text().map(str::to_owned)),
                    value: whole * found.value.cell.and_then(|cell| cell.value.as_ref()?.number()).unwrap_or(0.0),
                });
            }
        }
    }
    out
}

/// The handles of shape `id`, and the map from its frame to the page.
fn handles(d: &Document, id: u32) -> Controls {
    controls_of(d, 1, id).unwrap()
}

/// Where the row `row` (from 1) of the path `section` (from 0) of shape `id` ends on the page.
fn point(d: &Document, id: u32, section: usize, row: usize) -> P {
    let cells = path_cells(d, id);
    let at = |name: &str| cells.iter().find(|c| (c.section, c.row, c.name.as_str()) == (section, row, name)).map_or(0.0, |c| c.value);
    handles(d, id).frame.to_page((at("X"), at("Y")))
}

/// Where each row of each path of shape `id` ends on the page.
fn points(d: &Document, id: u32) -> Vec<P> {
    let mut rows: Vec<(usize, usize)> = path_cells(d, id).iter().filter(|c| c.row > 0).map(|c| (c.section, c.row)).collect();
    rows.dedup();
    rows.into_iter().map(|(section, row)| point(d, id, section, row)).collect()
}

/// The handle `row` of shape `id` on the page.
fn handle(d: &Document, id: u32, row: &str) -> P {
    handles(d, id).handles.iter().find(|h| h.label() == row).unwrap_or_else(|| panic!("shape {id} has no handle {row}")).at
}

fn ends(d: &Document, id: u32) -> (P, P) {
    ((num(d, id, "BeginX"), num(d, id, "BeginY")), (num(d, id, "EndX"), num(d, id, "EndY")))
}

/// Puts the begin and the end of shape `id`.
fn put_ends(s: &mut Session, id: u32, begin: P, end: P) {
    let write = |cell: &str, at: f64| json!({"cell": cell, "formula": format!("{at} in")});
    let writes = json!([write("BeginX", begin.0), write("BeginY", begin.1), write("EndX", end.0), write("EndY", end.1)]);
    run(s, "sheet.set_cells", json!({"id": id, "page": 1, "writes": writes}));
}

/// The four corners of the text block of shape `id` in the shape's own frame.
fn block_in_frame(d: &Document, id: u32) -> Vec<P> {
    let frame = handles(d, id).frame;
    let place = text_block_place(d, 1, id).unwrap();
    place.corners.iter().map(|p| frame.to_local(*p).unwrap()).collect()
}

/// Whether two blocks fill the same box, whichever way the words run in it: each corner of the one is a corner of the other, to a distance of `most`.
fn same_box(a: &[P], b: &[P], most: f64) -> bool {
    let held = |p: &P, corners: &[P]| corners.iter().any(|q| (p.0 - q.0).abs() < most && (p.1 - q.1).abs() < most);
    a.iter().all(|p| held(p, b)) && b.iter().all(|p| held(p, a))
}

/// The way the words of shape `id` run on the page, as a point of the unit circle.
fn direction(d: &Document, id: u32) -> P {
    let direction = text_block_place(d, 1, id).unwrap().direction;
    (direction.cos(), direction.sin())
}

/// Asserts that no row of the paths of shape `id` was written: each cell has in `now` the formula that it had in `was`.
fn assert_same_rows(was: &Document, now: &Document, id: u32) {
    let formulas = |d: &Document| path_cells(d, id).into_iter().map(|c| (c.section, c.row, c.name, c.formula)).collect::<Vec<_>>();
    assert_eq!(formulas(now), formulas(was), "the rows of shape {id}");
}

/// What the shapes of the page hold themselves, a line for each cell: its formula, or its value where it has none. The result of a formula is left out, the shape's own or its master's:
/// [`differences`] asks where things are drawn.
fn own_cells(d: &Document) -> BTreeSet<String> {
    fn walk(shape: &Shape, out: &mut BTreeSet<String>) {
        let said = |c: &Cell| c.formula.text().map_or_else(|| format!("{:?} {:?}", c.value, c.unit), |source| format!("={source}"));
        let own = |cells: &Cells| {
            cells.iter().filter(|(_, c)| !matches!(c.formula, FormulaSlot::Inherit)).map(|(n, c)| format!("{n:?} {}", said(c))).collect::<Vec<_>>()
        };
        out.extend(own(&shape.sheet.cells).into_iter().map(|cell| format!("Sheet.{} {cell}", shape.id)));
        for section in &shape.sheet.sections {
            let place = format!("Sheet.{} {:?} {:?}", shape.id, section.name, section.ix);
            out.extend(own(&section.cells).into_iter().map(|cell| format!("{place} {cell}")));
            for row in section.rows.iter() {
                out.extend(own(&row.cells).into_iter().map(|cell| format!("{place} {:?} {:?} {cell}", row.name, row.ix)));
            }
        }
        shape.children.iter().for_each(|child| walk(child, out));
    }
    let page = d.page(1).unwrap();
    let mut out: BTreeSet<String> = page.connects.iter().map(|row| format!("{row:?}")).collect();
    page.shapes.iter().for_each(|shape| walk(shape, &mut out));
    out
}

/// What differs on the page between `was` and `now`: the cells that the shapes hold, and the figure, the handles and the words of shape `id`.
fn differences(was: &Document, now: &Document, id: u32) -> Vec<String> {
    let (then, held) = (own_cells(was), own_cells(now));
    let mut out: Vec<String> = then.difference(&held).map(|cell| format!("gone: {cell}")).collect();
    out.extend(held.difference(&then).map(|cell| format!("new: {cell}")));
    let places = |d: &Document| {
        let mut all = points(d, id);
        all.extend(handles(d, id).handles.iter().map(|h| h.at));
        all.extend(text_block_place(d, 1, id).unwrap().corners);
        all
    };
    let (then, held) = (places(was), places(now));
    if then.len() != held.len() || !then.iter().zip(&held).all(|(a, b)| near(*a, *b)) {
        out.push(format!("drawn at {held:?}, and was at {then:?}"));
    }
    out
}

/// Reverses shape `id`, and asserts that the answer lists no path that was kept, that one undo brings the drawing back and that a second reversal does too. The drawing is left as it is
/// after one reversal.
fn reverse_and_back(s: &mut Session, id: u32) {
    let was = snapshot(s).document;
    let said = run(s, ID, json!({"id": id, "page": 1}));
    assert_eq!((&said["ids"], &said["geometry_kept"]), (&json!([id]), &json!(null)), "{said}");
    let once = snapshot(s).document;
    run(s, ID, json!({"id": id, "page": 1}));
    assert_eq!(differences(was.as_ref().unwrap(), doc(s), id), Vec::<String>::new(), "the second reversal gives the shape that was there");
    run(s, "edit.undo", json!({}));
    run(s, "edit.undo", json!({}));
    assert_eq!(snapshot(s).document, was, "one undo takes the reversal back");
    run(s, "edit.redo", json!({}));
    assert_eq!(snapshot(s).document, once, "and a redo makes it again");
    assert_eq!(check_session(s), Ok(()));
}

#[test]
fn a_tree_connector_goes_over_with_its_branches_and_each_handle_moves_its_branch() {
    let mut s = blank_session();
    let tree = drop_shape(&mut s, "connectors.multi-tree-square", 5.0, 5.0);
    put_ends(&mut s, tree, (2.0, 5.0), (6.0, 5.0));
    let was = doc(&s).clone();
    let (first, second) = (point(&was, tree, 1, 3), point(&was, tree, 2, 3));
    assert!(near(first, handle(&was, tree, "B1")), "the first branch ends at its handle");
    reverse_and_back(&mut s, tree);
    let d = doc(&s);
    assert_eq!(ends(d, tree), ((6.0, 5.0), (2.0, 5.0)));
    assert_same_rows(&was, d, tree);
    // The frame has turned half round about the middle of the ends, and the branches with it.
    let over = |p: P| (8.0 - p.0, 10.0 - p.1);
    assert!(near(point(d, tree, 1, 3), over(first)) && near(point(d, tree, 2, 3), over(second)), "{:?}", points(d, tree));
    assert!(near(handle(d, tree, "B1"), over(first)), "the handle is at the end of its branch: {:?}", handle(d, tree, "B1"));
    // The first handle moves the first branch, and no other.
    let before = points(d, tree);
    run(&mut s, "shape.move_control", json!({"id": tree, "page": 1, "row": "B1", "dx": 0.25, "dy": 0.5}));
    let d = doc(&s);
    assert!(near(point(d, tree, 1, 3), (over(first).0 + 0.25, over(first).1 + 0.5)), "{:?}", point(d, tree, 1, 3));
    let moved = before.iter().zip(points(d, tree)).filter(|(a, b)| !near(**a, *b)).count();
    assert_eq!(moved, 2, "the corner of the first branch and its end");
}

#[test]
fn an_arrow_with_a_word_has_its_head_at_the_other_end_and_the_word_upright_on_it() {
    let mut s = blank_session();
    let arrow = drop_shape(&mut s, "arrows.modern", 5.0, 5.0);
    put_ends(&mut s, arrow, (2.0, 3.0), (6.0, 3.0));
    run(&mut s, "shape.set_text", json!({"id": arrow, "page": 1, "text": "Go"}));
    let was = doc(&s).clone();
    assert!(near(point(&was, arrow, 0, 4), (6.0, 3.0)), "the tip is at the end");
    assert!(near(direction(&was, arrow), (1.0, 0.0)), "the word is upright");
    reverse_and_back(&mut s, arrow);
    let d = doc(&s);
    assert_same_rows(&was, d, arrow);
    assert!(near(point(d, arrow, 0, 4), (2.0, 3.0)), "the tip is where the arrow began: {:?}", point(d, arrow, 0, 4));
    assert!(near(direction(d, arrow), (1.0, 0.0)), "the word is upright still: {:?}", direction(d, arrow));
    let (now, then) = (block_in_frame(d, arrow), block_in_frame(&was, arrow));
    assert!(same_box(&now, &then, 1.0e-6), "the word is on its place of the arrow: {now:?} {then:?}");
    // The first handle sets how wide the head is: the two rows beside the tip are as far from the line as the handle.
    let width = |d: &Document| (point(d, arrow, 0, 3).1 - point(d, arrow, 0, 5).1).abs();
    let before = width(d);
    run(&mut s, "shape.move_control", json!({"id": arrow, "page": 1, "row": "Row_1", "dx": 0.0, "dy": -0.25}));
    assert!((width(doc(&s)) - before).abs() > 0.4, "the handle moves both sides of the head: {before} and {}", width(doc(&s)));
}

#[test]
fn a_dimension_line_says_the_same_measure_and_its_line_follows_its_handle() {
    // The measure of an aligned one goes to the other side with the frame, which turns half round. The frame of a level one is only mirrored, and its measure stays above.
    for (master, begin, end, over) in [
        ("dimensioning-engineering.aligned-even", (2.0, 3.0), (5.0, 7.0), true),
        ("dimensioning-engineering.horizontal", (2.0, 3.0), (6.0, 3.0), false),
    ] {
        let mut s = blank_session();
        let line = drop_shape(&mut s, master, 5.0, 5.0);
        put_ends(&mut s, line, begin, end);
        let was = doc(&s).clone();
        let words = shown_words(&s, line);
        reverse_and_back(&mut s, line);
        let d = doc(&s);
        assert_same_rows(&was, d, line);
        assert_eq!(shown_words(&s, line), words, "{master}: the measure");
        assert!(near(direction(d, line), direction(&was, line)), "{master}: the measure runs as it did: {:?}", direction(d, line));
        let side = |d: &Document| {
            let (at, place) = (handle(d, line, "Row_1"), text_block_place(d, 1, line).unwrap().corners);
            let middle = (place.iter().map(|p| p.0).sum::<f64>() / 4.0, place.iter().map(|p| p.1).sum::<f64>() / 4.0);
            let cross = |p: P| (end.0 - begin.0) * (p.1 - begin.1) - (end.1 - begin.1) * (p.0 - begin.0);
            (cross(at) > 0.0, cross(middle) > 0.0)
        };
        let (then, now) = (side(&was), side(d));
        assert_eq!(then.0, then.1, "{master}: the measure is on the side of its line");
        assert_eq!(now, if over { (!then.0, !then.1) } else { then }, "{master}: the side of the line and of its measure");
        let before = point(d, line, 2, 1);
        run(&mut s, "shape.move_control", json!({"id": line, "page": 1, "row": "Row_1", "dx": 0.0, "dy": 0.5}));
        assert!(!near(point(doc(&s), line, 2, 1), before), "{master}: the line follows its handle");
    }
}

#[test]
fn a_connector_glued_to_a_point_of_the_shape_ends_where_the_point_is_now() {
    let mut s = blank_session();
    let arrow = drop_shape(&mut s, "arrows.striped", 5.0, 5.0);
    put_ends(&mut s, arrow, (3.0, 5.0), (6.0, 5.0));
    let below = drop_shape(&mut s, "legacy.rectangle", 3.0, 2.0);
    let wire = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": below}, "to": {"id": arrow, "point": 0}})));
    let was = doc(&s).clone();
    assert!(near(ends(&was, wire).1, (3.0, 5.0)), "the connector ends at the tail of the arrow");
    reverse_and_back(&mut s, arrow);
    let d = doc(&s);
    assert_same_rows(&was, d, arrow);
    assert!(near(ends(d, wire).1, (6.0, 5.0)), "the connector ends at the tail still: {:?}", ends(d, wire));
    assert!(near(*points(d, wire).last().unwrap(), (6.0, 5.0)), "and is drawn to it: {:?}", points(d, wire));
}

#[test]
fn a_glued_tree_connector_swaps_its_glue_and_follows_the_boxes_afterwards() {
    let mut s = blank_session();
    let left = drop_shape(&mut s, "legacy.rectangle", 2.0, 5.0);
    let right = drop_shape(&mut s, "legacy.rectangle", 8.0, 5.0);
    let tree = drop_shape(&mut s, "connectors.multi-tree-square", 5.0, 5.0);
    run(&mut s, "connector.reconnect", json!({"id": tree, "end": "begin", "target": {"id": left, "point": 3}}));
    run(&mut s, "connector.reconnect", json!({"id": tree, "end": "end", "target": {"id": right, "point": 1}}));
    let was = doc(&s).clone();
    let (begin, end) = ends(&was, tree);
    reverse_and_back(&mut s, tree);
    let d = doc(&s);
    assert_same_rows(&was, d, tree);
    assert_eq!(ends(d, tree), (end, begin));
    assert!(near(point(d, tree, 1, 3), handle(d, tree, "B1")), "the first branch ends at its handle");
    run(&mut s, "shape.move", json!({"ids": [left], "page": 1, "dx": 0.0, "dy": -1.0}));
    let d = doc(&s);
    assert!(near(ends(d, tree).1, (begin.0, begin.1 - 1.0)), "the end is glued to the box on the left: {:?}", ends(d, tree));
    assert!(near(point(d, tree, 1, 3), handle(d, tree, "B1")), "the first branch follows");
}

#[test]
fn an_arrow_in_a_group_goes_over_in_its_place() {
    let mut s = blank_session();
    let arrow = drop_shape(&mut s, "arrows.modern", 5.0, 5.0);
    put_ends(&mut s, arrow, (2.0, 3.0), (6.0, 4.0));
    run(&mut s, "shape.set_text", json!({"id": arrow, "page": 1, "text": "Go"}));
    let other = drop_shape(&mut s, "legacy.rectangle", 8.0, 6.0);
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [arrow, other], "page": 1})));
    run(&mut s, "shape.rotate", json!({"ids": [group], "angle": 30, "page": 1}));
    let was = doc(&s).clone();
    let (tail, tip) = (point(&was, arrow, 0, 1), point(&was, arrow, 0, 4));
    reverse_and_back(&mut s, arrow);
    let d = doc(&s);
    assert_same_rows(&was, d, arrow);
    let middle = |a: P, b: P| (a.0 + b.0, a.1 + b.1);
    assert!(near(middle(tip, point(d, arrow, 0, 4)), middle(point(d, arrow, 0, 1), tail)), "the arrow is turned half round about its middle");
    assert!(!near(tip, point(d, arrow, 0, 4)), "the head is at the other end");
    assert!(near(direction(d, arrow), direction(&was, arrow)), "the word runs as it did");
}

#[test]
fn a_route_a_line_an_arc_and_a_connector_with_a_tunnel_keep_their_drawing() {
    let (mut s, _, _, route) = z_pair();
    let draw = |s: &mut Session, tool: &str, from: P, to: P| {
        id_of(&run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": [[from.0, from.1], [to.0, to.1]]})))
    };
    let line = draw(&mut s, "line", (1.0, 1.0), (4.0, 2.0));
    let arc = draw(&mut s, "arc", (5.0, 1.0), (8.0, 2.0));
    let tunnel = drop_shape(&mut s, "idef0.idef0-connector", 5.0, 7.0);
    run(&mut s, "shape.run_action", json!({"id": tunnel, "page": 1, "row": "Row_1"}));
    for id in [route, line, arc, tunnel] {
        let mut back = points(doc(&s), id);
        back.reverse();
        run(&mut s, ID, json!({"id": id, "page": 1}));
        let now = points(doc(&s), id);
        assert!(now.len() == back.len() && now.iter().zip(&back).all(|(a, b)| near(*a, *b)), "shape {id}: {now:?} {back:?}");
    }
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn the_figure_of_a_master_is_told_once_however_many_of_its_shapes_are_reversed() {
    let rows_of = |count: u32| {
        let mut s = blank_session();
        let ids: Vec<u32> =
            (0..count).map(|n| drop_shape(&mut s, "arrows.modern", 1.0 + f64::from(n % 10), 1.0 + f64::from(n / 10) * 0.25)).collect();
        diacraft_doc::work::reset();
        let said = run(&mut s, ID, json!({"ids": ids, "page": 1}));
        assert_eq!(said["reversed"], json!(count));
        diacraft_doc::work::rows_merged()
    };
    let (hundred, two_hundred) = (rows_of(100), rows_of(200));
    assert_eq!(hundred, two_hundred, "a hundred arrows more merge no row more");
}
