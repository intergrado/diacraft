//! A move or a copy to another page by its tab (`shape.transfer_page`) on a page of another drawing scale: it follows the range of
//! eight as a paste does. Up to a ratio of eight the shapes keep their drawing units; beyond it they keep their size and arrangement on paper, with `DropOnPageScale`. A paste of
//! the same shapes on the same page gives the same cells.
//!
//! Lengths are inches as the cells hold them (drawing units). The page the shapes leave is page 1, 11 by 8.5 inches at 1:1, unless a test says another.

use diacraft_doc::{CellAddr, Document, Owner, Shape, ShapeType, Sheet};
use diacraft_engine::Session;
use diacraft_engine::draw::{shape_corners, units_per_inch};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value as Json, json};

use crate::draw::copy::paste_scale::{
    ARCHITECTURAL, architectural, assert_corners, assert_frame, formula, frame, ids_of, near, number, own, page_at, rectangle, run_text_size,
    set_page_cell, with_members,
};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::draw::shapes::edit_foreign::Dir;
use crate::io::across::across::png;
use crate::{blank_session, check_session, run, snapshot};

/// The ratio of page 1's scale to 1/4 in = 1 ft.
const RATIO: f64 = 48.0;

/// The cells that say where a shape stands, which a move and a paste may put apart within the range of eight.
const PLACES: [&str; 6] = ["PinX", "PinY", "BeginX", "BeginY", "EndX", "EndY"];

/// Each case by name, and whether every shape of it looks on paper as it did: a guarded or a locked size keeps its drawing units.
const CASES: [(&str, Build, bool); 16] = [
    ("a rectangle with text", plain_with_text, true),
    ("two rectangles and their connector", pair_with_connector, true),
    ("connectors with a bend", bent_connectors, true),
    ("a group whose members follow by formulas", group_by_formulas, true),
    ("groups of drawn shapes", drawn_groups, true),
    ("turned and flipped shapes", turned_and_flipped, true),
    ("a line and an arc", line_and_arc, true),
    ("instances of masters", instances, true),
    ("a guarded size", guarded_width, false),
    ("locked sizes", locked_sizes, false),
    ("a container", container, true),
    ("a structure of lanes", lanes, true),
    ("a callout", callout, true),
    ("a wall with a door", wall_with_door, true),
    ("a wall with its dimension", wall_with_dimension, true),
    ("classifiers and a sub-process", classifiers, true),
];

/// What builds the shapes of page 1 and says which of them go.
type Build = fn(&mut Session) -> Vec<u32>;

/// Moves shapes `ids` from the first page of `pages` to the second, or copies them there → the shapes made.
fn transfer(s: &mut Session, (from, to): (u32, u32), ids: &[u32], copy: bool) -> Vec<u32> {
    let made = ids_of(&run(s, "shape.transfer_page", json!({"page": from, "to": to, "ids": ids, "copy": copy})));
    check_session(s).unwrap();
    made
}

fn top(d: &Document, page: u32) -> Vec<u32> {
    d.page(page).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

fn shape_of(d: &Document, page: u32, id: u32) -> &Shape {
    d.shape(&d.find_shape(Owner::Page(page), id).unwrap()).unwrap()
}

fn sheet_of(shape: &Shape, places: bool) -> Sheet {
    let mut sheet = (*shape.sheet).clone();
    if !places {
        for name in PLACES {
            sheet.remove_cell(&CellAddr::direct(name));
        }
    }
    sheet
}

/// The first way in which the shapes `a` of `left` and `b` of `right`, all on `page`, differ in the cells, the text or the members.
fn difference((left, a): (&Document, &[u32]), (right, b): (&Document, &[u32]), page: u32, places: bool) -> Option<String> {
    if a.len() != b.len() {
        return Some(format!("{} shapes against {}", a.len(), b.len()));
    }
    for (one, other) in a.iter().zip(b) {
        let (inside, beside) = (with_members(left, page, *one), with_members(right, page, *other));
        if inside.len() != beside.len() {
            return Some(format!("shape {one} has {} shapes inside, shape {other} {}", inside.len(), beside.len()));
        }
        for (x, y) in inside.into_iter().zip(beside) {
            let (m, n) = (shape_of(left, page, x), shape_of(right, page, y));
            if sheet_of(m, places) != sheet_of(n, places) || m.text != n.text {
                return Some(format!("shape {x} against {y}: {:?}\nand {:?}", m.sheet, n.sheet));
            }
        }
    }
    None
}

/// Builds the shapes, pastes a copy of them on a new page of `scale`, and on a second drawing built alike moves or copies them there → the two drawings, the page and the shapes made.
fn pasted_and_moved(build: Build, scale: &Json, copy: bool) -> (Session, Session, u32, (Vec<u32>, Vec<u32>)) {
    let mut pasted = blank_session();
    let ids = build(&mut pasted);
    let page = page_at(&mut pasted, scale);
    run(&mut pasted, "edit.copy", json!({"ids": ids, "page": 1}));
    let by_paste = ids_of(&run(&mut pasted, "edit.paste", json!({ "page": page })));
    check_session(&pasted).unwrap();
    let mut moved = blank_session();
    let ids = build(&mut moved);
    let there = page_at(&mut moved, scale);
    assert_eq!(there, page);
    let by_move = transfer(&mut moved, (1, page), &ids, copy);
    (pasted, moved, page, (by_paste, by_move))
}

/// The first shape of `originals` on page 1 of `before` whose copy on `page` of `after` does not stand on paper where it did.
fn off_the_paper(before: &Document, originals: &[u32], after: &Document, page: u32, copies: &[u32]) -> Option<String> {
    originals.iter().zip(copies).find_map(|(original, copy)| {
        let (was, now) = (shape_corners(before, 1, *original).unwrap(), shape_corners(after, page, *copy).unwrap());
        let same = was.iter().zip(&now).all(|(w, n)| (w.0 * RATIO - n.0).abs() < 1.0e-4 && (w.1 * RATIO - n.1).abs() < 1.0e-4);
        (!same).then(|| format!("shape {original}: on paper {:?}, was {was:?}", now.map(|p| (p.0 / RATIO, p.1 / RATIO))))
    })
}

fn plain_with_text(s: &mut Session) -> Vec<u32> {
    let id = rectangle(s, (3.0, 4.0), (2.0, 1.0));
    run(s, "shape.set_text", json!({"id": id, "text": "abc"}));
    vec![id]
}

fn pair_with_connector(s: &mut Session) -> Vec<u32> {
    let (a, b) = (rectangle(s, (2.0, 4.0), (2.0, 1.0)), rectangle(s, (5.0, 4.0), (2.0, 1.0)));
    run(s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}));
    drop_shape(s, "ellipse", 8.5, 6.5);
    top(doc(s), 1)
}

fn bent_connectors(s: &mut Session) -> Vec<u32> {
    let (a, b) = (rectangle(s, (1.0, 1.0), (2.0, 1.0)), rectangle(s, (6.0, 5.0), (2.0, 1.0)));
    run(s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}}));
    run(s, "connector.add", json!({"from": {"x": 1.0, "y": 7.0}, "to": {"x": 4.0, "y": 8.0}}));
    top(doc(s), 1)
}

fn group_by_formulas(s: &mut Session) -> Vec<u32> {
    let (a, b) = (rectangle(s, (2.0, 4.0), (2.0, 1.0)), rectangle(s, (5.0, 4.0), (2.0, 1.0)));
    for id in [a, b] {
        run(s, "shape.set_text", json!({"id": id, "text": "abc"}));
    }
    vec![id_of(&run(s, "shape.group", json!({"ids": [a, b]})))]
}

fn drawn_groups(s: &mut Session) -> Vec<u32> {
    let draw = |s: &mut Session, tool: &str, from: [f64; 2], to: [f64; 2]| {
        id_of(&run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": [from, to]})))
    };
    let (a, b) = (draw(s, "rectangle", [2.0, 4.0], [4.0, 5.0]), draw(s, "rectangle", [5.0, 4.0], [7.0, 5.0]));
    let line = draw(s, "line", [2.0, 6.0], [6.0, 7.0]);
    let pair = id_of(&run(s, "shape.group", json!({"ids": [a, b]})));
    vec![id_of(&run(s, "shape.group", json!({"ids": [pair, line]})))]
}

fn turned_and_flipped(s: &mut Session) -> Vec<u32> {
    let (a, b, c) = (rectangle(s, (2.0, 4.0), (2.0, 1.0)), drop_shape(s, "right_triangle", 6.0, 4.5), rectangle(s, (1.0, 1.0), (2.0, 1.0)));
    run(s, "shape.rotate", json!({"ids": [a], "by": 30.0}));
    run(s, "shape.flip", json!({"ids": [b], "axis": "horizontal"}));
    let group = id_of(&run(s, "shape.group", json!({"ids": [a, b]})));
    run(s, "shape.rotate", json!({"ids": [group], "by": 20.0}));
    run(s, "shape.rotate", json!({"ids": [c], "by": -35.0}));
    vec![group, c]
}

fn line_and_arc(s: &mut Session) -> Vec<u32> {
    run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.0, 2.0], [4.0, 6.0]]}));
    run(s, "shape.draw", json!({"page": 1, "tool": "arc", "points": [[5.0, 2.0], [8.0, 4.0]]}));
    top(doc(s), 1)
}

fn instances(s: &mut Session) -> Vec<u32> {
    for (master, x, y) in [("uml-class.note", 2.0, 7.0), ("uml-class.package", 8.0, 7.0), ("bpmn.task", 2.0, 3.0), ("c4.boundary", 8.0, 3.0)] {
        run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y, "snap": false}));
    }
    top(doc(s), 1)
}

fn guarded_width(s: &mut Session) -> Vec<u32> {
    let id = rectangle(s, (3.0, 4.0), (2.0, 1.0));
    run(s, "sheet.set_cell", json!({"id": id, "cell": "Width", "formula": "GUARD(2 in)", "force": true}));
    vec![id]
}

/// A rectangle whose locked sizes are numbers, and one whose locked sizes are formulas.
fn locked_sizes(s: &mut Session) -> Vec<u32> {
    let (plain, tied) = (rectangle(s, (1.0, 4.0), (2.0, 1.0)), rectangle(s, (5.0, 4.0), (2.0, 1.0)));
    for id in [plain, tied] {
        for cell in ["LockWidth", "LockHeight", "LockAspect"] {
            run(s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": "1"}));
        }
    }
    run(s, "sheet.set_cell", json!({"id": tied, "cell": "Height", "formula": "Width*0.5"}));
    run(s, "sheet.set_cell", json!({"id": tied, "cell": "Width", "formula": "1 in+1 in"}));
    vec![plain, tied]
}

fn container(s: &mut Session) -> Vec<u32> {
    let ids = [drop_shape(s, "rectangle", 3.0, 4.0), drop_shape(s, "ellipse", 6.0, 5.0)];
    run(s, "container.add", json!({"ids": ids, "page": 1}));
    top(doc(s), 1)
}

fn lanes(s: &mut Session) -> Vec<u32> {
    run(s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "lanes": 2, "phases": 2}));
    top(doc(s), 1)
}

fn callout(s: &mut Session) -> Vec<u32> {
    let target = drop_shape(s, "rectangle", 3.0, 4.0);
    run(s, "callout.insert", json!({"ids": [target], "style": "speech_round_box", "text": "Look here"}));
    top(doc(s), 1)
}

fn wall_with_door(s: &mut Session) -> Vec<u32> {
    drop_shape(s, "walls-doors-windows.wall", 5.0, 4.0);
    drop_shape(s, "walls-doors-windows.door", 5.2, 4.0);
    top(doc(s), 1)
}

fn wall_with_dimension(s: &mut Session) -> Vec<u32> {
    let wall = drop_shape(s, "walls-doors-windows.wall", 5.0, 4.0);
    run(s, "shape.run_action", json!({"id": wall, "page": 1, "row": "AddaDimension"}));
    top(doc(s), 1)
}

fn classifiers(s: &mut Session) -> Vec<u32> {
    for (master, x) in [("uml-class.class", 2.0), ("uml-class.data-type", 5.0), ("bpmn.expanded-sub-process", 9.0)] {
        drop_shape(s, master, x, 4.0);
    }
    top(doc(s), 1)
}

#[test]
fn a_copy_to_a_scaled_page_and_a_paste_there_give_the_same_cells_and_the_same_look_on_the_paper() {
    let mut wrong = Vec::new();
    for (what, build, on_paper) in CASES {
        let (pasted, copied, page, (by_paste, by_copy)) = pasted_and_moved(build, &json!({ "preset": ARCHITECTURAL }), true);
        if let Some(found) = difference((doc(&pasted), &by_paste), (doc(&copied), &by_copy), page, true) {
            wrong.push(format!("{what}: {found}"));
        }
        let originals = top(doc(&copied), 1);
        if on_paper && let Some(found) = off_the_paper(doc(&copied), &originals, doc(&copied), page, &by_copy) {
            wrong.push(format!("{what}: {found}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A move keeps the names and numbers that a paste gives anew, so its shapes are held to their sizes, places and factor.
#[test]
fn a_move_to_a_scaled_page_has_the_look_on_the_paper_that_a_paste_has() {
    let mut wrong = Vec::new();
    for (what, build, on_paper) in CASES {
        let (pasted, moved, page, (by_paste, by_move)) = pasted_and_moved(build, &json!({ "preset": ARCHITECTURAL }), false);
        assert!(top(doc(&moved), 1).is_empty(), "{what}: the shapes left page 1");
        for (one, other) in by_paste.iter().zip(&by_move) {
            for (x, y) in with_members(doc(&pasted), page, *one).into_iter().zip(with_members(doc(&moved), page, *other)) {
                for cell in ["Width", "Height", "PinX", "PinY"] {
                    let (a, b) = (number(doc(&pasted), page, x, cell), number(doc(&moved), page, y, cell));
                    if (a - b).abs() > 1.0e-6 * (1.0 + a.abs()) {
                        wrong.push(format!("{what}: shape {x}/{y} {cell}: pasted {a}, moved {b}"));
                    }
                }
            }
        }
        if on_paper {
            let mut before = blank_session();
            build(&mut before);
            let originals = top(doc(&before), 1);
            wrong.extend(off_the_paper(doc(&before), &originals, doc(&moved), page, &by_move).map(|found| format!("{what}: {found}")));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_rectangle_moved_or_copied_to_an_architectural_page_keeps_its_size_on_the_paper() {
    for copy in [false, true] {
        let mut s = blank_session();
        let id = plain_with_text(&mut s)[0];
        let (was, weight) = (frame(doc(&s), 1, id), number(doc(&s), 1, id, "LineWeight"));
        let text = run_text_size(&s, 1, id);
        let page = architectural(&mut s);
        let new = transfer(&mut s, (1, page), &[id], copy)[0];
        let d = doc(&s);
        assert_frame("on the paper", d, page, new, was, RATIO);
        near("Width", number(d, page, new, "Width"), 96.0);
        near("Height", number(d, page, new, "Height"), 48.0);
        near("DropOnPageScale", number(d, page, new, "DropOnPageScale"), RATIO);
        near("the line weight stays", number(d, page, new, "LineWeight"), weight);
        assert_eq!(run_text_size(&s, page, new), text, "the text size stays");
        assert_eq!(top(doc(&s), 1).len(), usize::from(copy), "a copy leaves the original");
    }
}

/// The same scales as the paste's: up to a ratio of eight the shape keeps its drawing units and its middle keeps its place on paper, and beyond it the size on paper is kept.
#[test]
fn up_to_a_ratio_of_eight_a_move_keeps_drawing_units_and_beyond_it_the_size_on_the_paper() {
    let custom = |drawing: f64| json!({"paper": 1.0, "drawing": drawing});
    let cases = [
        (custom(2.0), None),
        (json!({"preset": "mech_1_8"}), None),
        (custom(1.0 / 8.0), None),
        (custom(9.0), Some(9.0)),
        (custom(10.0), Some(10.0)),
        (json!({ "preset": ARCHITECTURAL }), Some(RATIO)),
        (json!({"preset": "metric_20_1"}), Some(0.05)),
    ];
    for (scale, ratio) in cases {
        let mut s = blank_session();
        let id = rectangle(&mut s, (3.0, 4.0), (2.0, 1.0));
        let was = frame(doc(&s), 1, id);
        let page = page_at(&mut s, &scale);
        let k = units_per_inch(doc(&s), page);
        let new = transfer(&mut s, (1, page), &[id], false)[0];
        let d = doc(&s);
        let size = frame(d, page, new).0;
        let by = ratio.unwrap_or(1.0);
        near(&format!("{scale}: Width"), size.0, was.0.0 * by);
        near(&format!("{scale}: Height"), size.1, was.0.1 * by);
        let middle = frame(d, page, new).1;
        near(&format!("{scale}: middle x"), middle.0, was.1.0 * ratio.unwrap_or(k));
        near(&format!("{scale}: middle y"), middle.1, was.1.1 * ratio.unwrap_or(k));
        near(&format!("{scale}: DropOnPageScale"), number(d, page, new, "DropOnPageScale"), by);
        assert_eq!(own(d, page, new, "DropOnPageScale").is_some(), ratio.is_some(), "{scale}: written beyond the range alone");
    }
}

#[test]
fn within_the_range_a_move_holds_the_cells_that_a_paste_there_holds_but_for_the_places() {
    for scale in [json!({"preset": "mech_1_8"}), json!({"paper": 1.0, "drawing": 2.0})] {
        let (pasted, copied, page, (by_paste, by_copy)) = pasted_and_moved(group_by_formulas, &scale, true);
        assert_eq!(difference((doc(&pasted), &by_paste), (doc(&copied), &by_copy), page, false), None, "{scale}");
    }
}

/// The numbers that say where shape `id` of `page` and each shape inside it stand and how big they are.
fn places_and_sizes(d: &Document, page: u32, id: u32) -> Vec<[f64; 4]> {
    with_members(d, page, id).into_iter().map(|id| ["Width", "Height", "PinX", "PinY"].map(|cell| number(d, page, id, cell))).collect()
}

/// Pages of one scale: the shapes go as they are. A single shape keeps every cell, and a group and its members keep their sizes and places.
#[test]
fn a_move_between_pages_of_one_scale_changes_no_cell() {
    for scale in [json!({"preset": "none"}), json!({ "preset": ARCHITECTURAL })] {
        for copy in [false, true] {
            let mut s = blank_session();
            let mut on_first = scale.clone();
            on_first["page"] = json!(1);
            run(&mut s, "page.scale", on_first);
            let (a, b) = (drop_shape(&mut s, "rectangle", 3.0, 4.0), drop_shape(&mut s, "ellipse", 7.0, 4.0));
            let group = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
            let single = drop_shape(&mut s, "process", 5.0, 6.0);
            let held = (sheet_of(shape_of(doc(&s), 1, single), true), places_and_sizes(doc(&s), 1, group));
            let page = page_at(&mut s, &scale);
            let made = transfer(&mut s, (1, page), &[group, single], copy);
            assert_eq!(sheet_of(shape_of(doc(&s), page, made[1]), true), held.0, "{scale} copy {copy}");
            assert_eq!(places_and_sizes(doc(&s), page, made[0]), held.1, "{scale} copy {copy}");
        }
    }
}

#[test]
fn two_rectangles_and_their_connector_move_with_their_arrangement_on_the_paper_and_the_glue() {
    let mut s = blank_session();
    let ids = pair_with_connector(&mut s);
    let was: Vec<[(f64, f64); 4]> = [ids[0], ids[1], ids[3]].iter().map(|id| shape_corners(doc(&s), 1, *id).unwrap()).collect();
    let page = architectural(&mut s);
    let made = transfer(&mut s, (1, page), &ids, false);
    let d = doc(&s);
    let (first, second, wire, ellipse) = (made[0], made[1], made[2], made[3]);
    for id in [first, second] {
        assert_eq!(frame(d, page, id).0, (96.0, 48.0), "8 by 4 ft");
        near("DropOnPageScale", number(d, page, id, "DropOnPageScale"), RATIO);
    }
    near("the pins are 144 in apart", number(d, page, second, "PinX") - number(d, page, first, "PinX"), 144.0);
    for (id, was) in [first, second, ellipse].into_iter().zip(was) {
        assert_corners("the arrangement", d, page, id, was, RATIO);
    }
    let glued: Vec<u32> = d.page(page).unwrap().connects.iter().filter(|c| c.from_sheet == wire).map(|c| c.to_sheet).collect();
    assert!(glued.contains(&first) && glued.contains(&second), "glued to both: {glued:?}");
    let c = shape_corners(d, page, wire).unwrap();
    let across = c.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max) - c.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
    near("the connector is as long as the gap", across, RATIO);
}

#[test]
fn a_member_held_as_plain_numbers_is_carried_with_its_group_by_a_move() {
    let member =
        ShapeBuilder::new(2).cell("PinX", "1").cell("PinY", "0.5").cell("Width", "2").cell("Height", "1").cell("LocPinX", "1").cell("LocPinY", "0.5");
    let group = ShapeBuilder::new(1)
        .kind(ShapeType::Group)
        .cell("PinX", "4")
        .cell("PinY", "3")
        .cell("Width", "5")
        .cell("Height", "1")
        .formula("LocPinX", "Width*0.5", "2.5")
        .formula("LocPinY", "Height*0.5", "0.5")
        .child(member);
    let mut s = blank_session();
    let made = DocBuilder::new().page(1, PageBuilder::new().cell("PageWidth", "11").cell("PageHeight", "8.5").shape(group)).build();
    s.edit("Open", |d| {
        *d = made;
        Ok(())
    })
    .unwrap();
    let page = architectural(&mut s);
    let new = transfer(&mut s, (1, page), &[1], false)[0];
    let d = doc(&s);
    assert_eq!(frame(d, page, new), ((240.0, 48.0), (192.0, 144.0)));
    let member = shape_of(d, page, new).children.get(0).unwrap().id;
    for (cell, want) in [("Width", 96.0), ("Height", 48.0), ("PinX", 48.0), ("PinY", 24.0)] {
        near(cell, number(d, page, member, cell), want);
    }
}

#[test]
fn a_guarded_size_stays_and_a_locked_formula_stays_on_a_move() {
    let mut s = blank_session();
    let guarded = guarded_width(&mut s)[0];
    let locked = locked_sizes(&mut s);
    let was = frame(doc(&s), 1, guarded);
    let page = architectural(&mut s);
    let made = transfer(&mut s, (1, page), &[guarded, locked[0], locked[1]], false);
    let d = doc(&s);
    assert_eq!(formula(d, page, made[0], "Width").as_deref(), Some("GUARD(2 in)"));
    let now = frame(d, page, made[0]);
    near("the guarded width", now.0.0, 2.0);
    near("the height", now.0.1, 48.0);
    near("the middle, x", now.1.0, was.1.0 * RATIO);
    near("the middle, y", now.1.1, was.1.1 * RATIO);
    assert_eq!(frame(d, page, made[1]).0, (96.0, 48.0), "a drop scales a locked number");
    assert_eq!(frame(d, page, made[2]).0, (2.0, 1.0), "and keeps a locked formula");
}

#[test]
fn the_way_there_and_back_gives_the_sizes_and_the_factor_back() {
    let mut s = blank_session();
    let ids = [rectangle(&mut s, (3.0, 4.0), (2.0, 1.0)), rectangle(&mut s, (6.0, 2.0), (2.0, 1.0))];
    let was: Vec<_> = ids.iter().map(|id| frame(doc(&s), 1, *id)).collect();
    let page = architectural(&mut s);
    let there = transfer(&mut s, (1, page), &ids, false);
    for id in &there {
        near("Width there", number(doc(&s), page, *id, "Width"), 96.0);
        near("the factor there", number(doc(&s), page, *id, "DropOnPageScale"), RATIO);
    }
    let back = transfer(&mut s, (page, 1), &there, false);
    for (id, was) in back.iter().zip(was) {
        assert_frame("back", doc(&s), 1, *id, was, 1.0);
        near("the factor back", number(doc(&s), 1, *id, "DropOnPageScale"), 1.0);
    }
}

/// A page of type 0 has no scale whatever its two scale cells say. The shapes keep their drawing units, and land where they would on paper as the page is drawn.
#[test]
fn a_move_to_or_from_a_page_whose_scale_type_is_none_goes_by_no_scale_for_the_sizes() {
    let mut s = blank_session();
    let id = rectangle(&mut s, (3.0, 4.0), (2.0, 1.0));
    let was = frame(doc(&s), 1, id);
    let page = architectural(&mut s);
    set_page_cell(&mut s, page, "DrawingScaleType", "0");
    near("the page is drawn at its scale", units_per_inch(doc(&s), page), RATIO);
    let new = transfer(&mut s, (1, page), &[id], false)[0];
    assert_eq!(frame(doc(&s), page, new).0, was.0, "the drawing units are kept");
    near("the middle, x", frame(doc(&s), page, new).1.0, was.1.0 * RATIO);
    assert!(own(doc(&s), page, new, "DropOnPageScale").is_none(), "nothing is written");

    // From a page at 1:48 to a page of type 0 with the same scale cells, two rectangles 144 in apart: a ratio of 48, so sizes and distances are a forty-eighth, about the middle they had.
    let from = architectural(&mut s);
    let pair: Vec<u32> = [(3.0, 4.0), (6.0, 4.0)]
        .into_iter()
        .map(|at| id_of(&run(&mut s, "shape.draw", json!({"page": from, "tool": "rectangle", "points": [[at.0, at.1], [at.0 + 2.0, at.1 + 1.0]]}))))
        .collect();
    let gap = |d: &Document, page: u32, ids: &[u32]| number(d, page, ids[1], "PinX") - number(d, page, ids[0], "PinX");
    let middle = |d: &Document, page: u32, ids: &[u32]| (number(d, page, ids[0], "PinX") + number(d, page, ids[1], "PinX")) / 2.0;
    let (was_gap, was_middle, was_width) = (gap(doc(&s), from, &pair), middle(doc(&s), from, &pair), number(doc(&s), from, pair[0], "Width"));
    let made = transfer(&mut s, (from, page), &pair, false);
    let d = doc(&s);
    near("the width is a forty-eighth", number(d, page, made[0], "Width"), was_width / RATIO);
    near("the distance is a forty-eighth", gap(d, page, &made), was_gap / RATIO);
    near("the middle stays where the drop put it", middle(d, page, &made), was_middle);
}

#[test]
fn a_size_past_the_limit_is_moved_unscaled_and_said() {
    let mut s = blank_session();
    let id = rectangle(&mut s, (0.5, 1.0), (40.0, 1.0));
    // An inch of paper is half a mile: 40 inches of paper would be 1.3 million drawing inches, past the limit, and the middle of the shape is within it.
    let page = page_at(&mut s, &json!({"paper": 1, "paper_unit": "in", "drawing": 0.5, "drawing_unit": "mi"}));
    let answer = run(&mut s, "shape.transfer_page", json!({"page": 1, "to": page, "ids": [id]}));
    let new = ids_of(&answer)[0];
    near("the width stays", number(doc(&s), page, new, "Width"), 40.0);
    assert!(own(doc(&s), page, new, "DropOnPageScale").is_none(), "nothing is written");
    let notes = answer["notes"].to_string();
    assert!(notes.contains("at their own size") && notes.contains("not scaled"), "{answer}");
    assert!(!notes.contains("master"), "the words are a move's: {notes}");
}

#[test]
fn a_scaled_move_or_copy_is_one_step_that_undo_takes_back() {
    for (copy, label) in [(false, "Move Shapes to Page"), (true, "Copy Shapes to Page")] {
        let mut s = blank_session();
        let ids = pair_with_connector(&mut s);
        let page = architectural(&mut s);
        let before = snapshot(&s);
        let made = transfer(&mut s, (1, page), &ids, copy);
        let after = snapshot(&s);
        assert_eq!(after.undo_steps, before.undo_steps + 1);
        assert_eq!(s.history().unwrap().next_undo_label(), Some(label));
        near("scaled", number(doc(&s), page, made[0], "Width"), 96.0);
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(snapshot(&s).document, before.document);
        run(&mut s, "edit.redo", json!({}));
        assert_eq!(snapshot(&s).document, after.document);
    }
}

/// A picture moves to another page, which a paste of this drawing refuses: it keeps its size on the paper as the rest does.
#[test]
fn a_picture_moved_to_a_scaled_page_keeps_its_size_on_the_paper() {
    let mut s = blank_session();
    let dir = Dir::new();
    let path = dir.path("shown.png");
    std::fs::write(&path, png(90)).unwrap();
    let shown = id_of(&run(&mut s, "insert.picture", json!({"path": path, "x": 4.0, "y": 3.0})));
    let (was, image) = (frame(doc(&s), 1, shown), number(doc(&s), 1, shown, "ImgWidth"));
    let page = architectural(&mut s);
    let new = transfer(&mut s, (1, page), &[shown], false)[0];
    let d = doc(&s);
    assert_frame("the picture", d, page, new, was, RATIO);
    near("the image fills its frame", number(d, page, new, "ImgWidth"), image * RATIO);
}
