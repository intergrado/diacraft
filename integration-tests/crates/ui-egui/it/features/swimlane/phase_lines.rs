//! In the window: the line behind a phase is dragged by the part of it that lies in the band beside the lanes. A press there selects the phase and resizes it by its far edge; a
//! press inside a lane takes the lane, and a shape that lies over the band keeps its own press. The pointer and the finger are given to egui as a person's would be; what is checked is
//! the drawing the commands changed, the selection and the cursor the window showed.
//!
//! The places the tests press are worked out from `swimlane.info`'s boxes, so they hold for whatever depth the band has.

use std::sync::Arc;
use std::time::Duration;

use diacraft_doc::{Cell, CellAddr, CellName, Document, Links, Master, Row, RowKey, Section, Shape, ShapeType, SharedVec, Sheet, Value};
use diacraft_engine::Session;
use diacraft_engine::memory::Budget;
use diacraft_ui_egui::test_support::edit::{phase_reads, reset_phase_reads};
use egui::{CursorIcon, Key, Modifiers, Pos2, Vec2, vec2};
use serde_json::{Value as Json, json};

use crate::canvas::touch::{Hand, later, settle};
use crate::edit::text::editing::{at, click_at, drag_with, edit_window, edit_window_on, key};
use crate::support::{Rest, Window, button, click, move_to, run_command};

/// How near two lengths must be, in inches, to be the same one.
const NEAR: f64 = 0.01;

/// Where the first flowchart's lanes begin, in paper inches: their left edge and their top.
const CORNER: (f64, f64) = (2.0, 6.5);

/// A window on a flowchart of `lanes` lanes and two phases, `orientation` and `direction` as `swimlane.create` and `swimlane.direction` take them, with Snap off so that a drag is what the
/// pointer did. → the window and what `swimlane.info` says of the structure.
fn flowchart(orientation: &str, direction: &str, lanes: u32) -> (Window, Json) {
    let mut w = edit_window([1400.0, 900.0]);
    let made = json!({"x": CORNER.0, "y": CORNER.1, "length": 5.0, "thickness": 1.25, "lanes": lanes, "phases": 2, "orientation": orientation});
    w.state_mut().execute("swimlane.create", &made).unwrap();
    if direction == "right_to_left" {
        w.state_mut().execute("swimlane.direction", &json!({"direction": direction})).unwrap();
    }
    run_command(&mut w, "snap.set", json!({"snap": false}));
    settled(&mut w);
    let st = info(&mut w);
    (w, st)
}

/// Gives the flowchart a style that fills the lists behind the lanes, so that a lane is taken anywhere inside it: a lane fills its title alone.
fn fill_lanes(w: &mut Window) {
    w.state_mut().execute("swimlane.style", &json!({"style": "fill-1"})).unwrap();
    settled(w);
}

/// Makes the window draw a frame after the session was changed behind its back, so that it reads the page again.
fn settled(w: &mut Window) {
    run_command(w, "edit.select", json!({"ids": []}));
    w.rest();
}

fn info(w: &mut Window) -> Json {
    w.state_mut().execute("swimlane.info", &json!({})).unwrap()["structures"][0].clone()
}

fn rect(part: &Json) -> [f64; 4] {
    std::array::from_fn(|i| part["rect"][i].as_f64().unwrap())
}

fn phase_id(st: &Json, n: usize) -> u64 {
    st["phases"][n]["id"].as_u64().unwrap()
}

fn lane_ids(st: &Json) -> Vec<u64> {
    st["lanes"].as_array().unwrap().iter().map(|l| l["id"].as_u64().unwrap()).collect()
}

fn width(st: &Json, n: usize) -> f64 {
    st["phases"][n]["width"].as_f64().unwrap()
}

/// The box that holds every lane.
fn lanes_box(st: &Json) -> [f64; 4] {
    let lanes = st["lanes"].as_array().unwrap().iter().map(rect);
    lanes.reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]).unwrap()
}

fn standing(st: &Json) -> bool {
    st["orientation"] == "vertical"
}

/// The middle of the line at the far end of phase `n`, in the band.
fn line_of(st: &Json, n: usize) -> (f64, f64) {
    let [x0, y0, x1, y1] = rect(&st["phases"][n]);
    let [lx0, _, lx1, ly1] = lanes_box(st);
    if standing(st) {
        let x = if lx0 - x0 > x1 - lx1 { (x0 + lx0) / 2.0 } else { (lx1 + x1) / 2.0 };
        (x, y0)
    } else {
        let x = if st["direction"] == "right_to_left" { x0 } else { x1 };
        (x, (ly1 + y1) / 2.0)
    }
}

/// The way a drag of a line goes that makes the phase before it wider, one inch.
fn wider(st: &Json) -> (f64, f64) {
    if standing(st) {
        (0.0, -1.0)
    } else if st["direction"] == "right_to_left" {
        (-1.0, 0.0)
    } else {
        (1.0, 0.0)
    }
}

fn plus((x, y): (f64, f64), (dx, dy): (f64, f64)) -> (f64, f64) {
    (x + dx, y + dy)
}

fn selection(w: &Window) -> Vec<u64> {
    w.state().window_state()["selection"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// The cursor with the pointer at `at`.
fn cursor_at(w: &mut Window, at: Pos2) -> CursorIcon {
    move_to(w, at);
    move_to(w, at);
    w.output().platform_output.cursor_icon
}

/// Presses at `from` and drags to `to`, without letting go.
fn hold_drag(w: &mut Window, from: Pos2, to: Pos2) {
    for _ in 0..3 {
        move_to(w, from);
    }
    button(w, from, true);
    for step in 1..=5 {
        move_to(w, from + (to - from) * (step as f32 / 5.0));
    }
}

/// What must stay where it is when a line is dragged along the lanes: where each lane stands across them.
fn across(st: &Json) -> Vec<(u64, f64, f64)> {
    let lanes = st["lanes"].as_array().unwrap();
    lanes
        .iter()
        .map(|lane| {
            let [x0, y0, x1, y1] = rect(lane);
            let (a, b) = if standing(st) { (x0, x1) } else { (y0, y1) };
            (lane["id"].as_u64().unwrap(), a, b)
        })
        .collect()
}

/// Drags the line behind the first phase an inch along the lanes, at `percent` of the view, and checks that the phase is an inch wider, is selected, and that no lane moved across, in one
/// undo step.
fn drags_the_first_line(orientation: &str, direction: &str, percent: u32) {
    let (mut w, before) = flowchart(orientation, direction, 2);
    let what = format!("{orientation}, {direction}, {percent} %");
    let line = line_of(&before, 0);
    let held = at(&w, line.0, line.1);
    run_command(&mut w, "view.zoom", json!({"percent": percent, "x": held.x, "y": held.y}));
    w.rest();
    let steps = undo_steps(&w);
    drag_with(&mut w, line, plus(line, wider(&before)), Modifiers::NONE);
    let after = info(&mut w);
    assert!((width(&after, 0) - width(&before, 0) - 1.0).abs() < NEAR, "{what}: {} to {}", width(&before, 0), width(&after, 0));
    assert_eq!(selection(&w), [phase_id(&before, 0)], "{what}: the phase before the line");
    assert_eq!(undo_steps(&w), steps + 1, "{what}: one step");
    for ((id, a, b), (now_id, now_a, now_b)) in across(&before).into_iter().zip(across(&after)) {
        assert_eq!(id, now_id, "{what}: the lanes keep their order");
        assert!((a - now_a).abs() < NEAR && (b - now_b).abs() < NEAR, "{what}: lane {id} moved across");
    }
}

#[test]
fn a_press_on_the_line_in_the_band_drags_it() {
    for orientation in ["horizontal", "vertical"] {
        for direction in ["left_to_right", "right_to_left"] {
            for percent in [50, 200] {
                drags_the_first_line(orientation, direction, percent);
            }
        }
    }
}

#[test]
fn escape_in_the_middle_of_a_drag_of_a_line_leaves_no_step() {
    let (mut w, st) = flowchart("horizontal", "left_to_right", 2);
    let line = line_of(&st, 0);
    let steps = undo_steps(&w);
    let (from, to) = (at(&w, line.0, line.1), plus(line, wider(&st)));
    let to = at(&w, to.0, to.1);
    hold_drag(&mut w, from, to);
    assert!(w.state().drag_preview().is_some_and(|p| p.sized.is_some()), "a resize is on");
    key(&mut w, Key::Escape, Modifiers::NONE);
    button(&mut w, to, false);
    w.rest();
    assert_eq!(undo_steps(&w), steps);
    assert!((width(&info(&mut w), 0) - width(&st, 0)).abs() < NEAR);
}

#[test]
fn a_click_on_a_line_leaves_its_phase_selected_and_changes_nothing() {
    let (mut w, st) = flowchart("horizontal", "left_to_right", 2);
    let line = line_of(&st, 0);
    let steps = undo_steps(&w);
    click_at(&mut w, line.0, line.1);
    assert_eq!(selection(&w), [phase_id(&st, 0)]);
    assert_eq!(undo_steps(&w), steps);
}

#[test]
fn the_end_of_the_last_phase_is_a_line() {
    for orientation in ["horizontal", "vertical"] {
        for direction in ["left_to_right", "right_to_left"] {
            let (mut w, st) = flowchart(orientation, direction, 2);
            let what = format!("{orientation}, {direction}");
            let line = line_of(&st, 1);
            let to = plus(line, wider(&st));
            let (from, to) = (at(&w, line.0, line.1), at(&w, to.0, to.1));
            hold_drag(&mut w, from, to);
            assert_eq!(selection(&w), [phase_id(&st, 1)], "{what}: the last phase");
            let sized = w.state().drag_preview().and_then(|p| p.sized).unwrap_or_else(|| panic!("{what}: a resize is on"));
            let [x0, y0, x1, y1] = rect(&st["phases"][1]);
            let (now, was) = if standing(&st) { (sized.3, y1 - y0) } else { (sized.2, x1 - x0) };
            assert!((now - was - 1.0).abs() < NEAR, "{what}: the far edge is the one dragged: {was} to {now}");
            key(&mut w, Key::Escape, Modifiers::NONE);
            button(&mut w, to, false);
            w.rest();
        }
    }
}

#[test]
fn inside_a_lane_the_lane_is_taken() {
    let (mut w, st) = flowchart("horizontal", "left_to_right", 3);
    fill_lanes(&mut w);
    let lanes = lane_ids(&st);
    let line = line_of(&st, 0).0;
    for (i, lane) in st["lanes"].as_array().unwrap().iter().enumerate() {
        let [_, y0, _, y1] = rect(lane);
        let middle = (y0 + y1) / 2.0;
        let on = at(&w, line, middle);
        for aside in [0.0, -10.0, 10.0] {
            let place = on + vec2(aside, 0.0);
            run_command(&mut w, "edit.select", json!({"ids": []}));
            click(&mut w, place);
            later(&mut w, Duration::from_secs(1));
            w.rest();
            assert_eq!(selection(&w), [lanes[i]], "lane {i}, {aside} points from the line");
            assert_eq!(cursor_at(&mut w, place), CursorIcon::Move, "lane {i}: the cursor of a lane");
        }
    }
    // A drag from there moves the lane: the first goes past the second.
    let [_, y0, _, y1] = rect(&st["lanes"][0]);
    let from = (line, (y0 + y1) / 2.0);
    drag_with(&mut w, from, (line, from.1 - 1.6), Modifiers::NONE);
    assert_eq!(lane_ids(&info(&mut w)), [lanes[1], lanes[0], lanes[2]]);
}

#[test]
fn the_label_of_a_phase_is_a_press_on_the_phase() {
    let (mut w, st) = flowchart("horizontal", "left_to_right", 2);
    let [x0, _, x1, y1] = rect(&st["phases"][0]);
    let [_, _, _, ly1] = lanes_box(&st);
    let label = ((x0 + x1) / 2.0, (y1 + ly1) / 2.0);
    let held = at(&w, label.0, label.1);
    assert_eq!(cursor_at(&mut w, held), CursorIcon::Move);
    click_at(&mut w, label.0, label.1);
    assert_eq!(selection(&w), [phase_id(&st, 0)]);
}

#[test]
fn a_shape_over_the_band_wins() {
    let (mut w, st) = flowchart("horizontal", "left_to_right", 2);
    let (x, y) = line_of(&st, 0);
    let drawn = json!({"page": 1, "tool": "rectangle", "points": [[x - 0.3, y - 0.04], [x + 0.3, y + 0.4]]});
    let rectangle = w.state_mut().execute("shape.draw", &drawn).unwrap()["id"].as_u64().unwrap();
    settled(&mut w);
    let held = at(&w, x, y);
    assert_eq!(cursor_at(&mut w, held), CursorIcon::Move, "the cursor of the shape");
    click_at(&mut w, x, y);
    assert_eq!(selection(&w), [rectangle]);
    later(&mut w, Duration::from_secs(1));
    w.state_mut().execute("shape.delete", &json!({"ids": [rectangle]})).unwrap();
    let ends = json!({"from": {"x": x - 0.6, "y": y}, "to": {"x": x + 0.6, "y": y}});
    let connector = w.state_mut().execute("connector.add", &ends).unwrap()["id"].as_u64().unwrap();
    settled(&mut w);
    click_at(&mut w, x, y);
    assert_eq!(selection(&w), [connector]);
}

#[test]
fn the_first_phase_has_no_line_before_it() {
    for orientation in ["horizontal", "vertical"] {
        let (mut w, st) = flowchart(orientation, "left_to_right", 2);
        let [x0, _, _, y1] = rect(&st["phases"][0]);
        let [lx0, _, _, ly1] = lanes_box(&st);
        // Where it begins: the left end of its band for lanes that lie, the top of it for standing ones.
        let begin = if standing(&st) { ((x0 + lx0) / 2.0, y1) } else { (x0, (y1 + ly1) / 2.0) };
        let held = at(&w, begin.0, begin.1);
        assert_eq!(cursor_at(&mut w, held), CursorIcon::Move, "{orientation}");
        click_at(&mut w, begin.0, begin.1);
        assert_eq!(selection(&w), [phase_id(&st, 0)], "{orientation}: a press on its label");
    }
}

#[test]
fn the_cursor_tells_the_way() {
    for (orientation, over_line) in [("horizontal", CursorIcon::ResizeHorizontal), ("vertical", CursorIcon::ResizeVertical)] {
        let (mut w, st) = flowchart(orientation, "left_to_right", 2);
        fill_lanes(&mut w);
        for n in [0, 1] {
            let line = line_of(&st, n);
            let held = at(&w, line.0, line.1);
            assert_eq!(cursor_at(&mut w, held), over_line, "{orientation}, line {n}");
        }
        let [x0, y0, x1, y1] = rect(&st["lanes"][0]);
        let inside = at(&w, x0 + (x1 - x0) * 0.3, y0 + (y1 - y0) * 0.3);
        assert_eq!(cursor_at(&mut w, inside), CursorIcon::Move, "{orientation}: a lane");
        // The cursor holds its way while the line is dragged.
        let line = line_of(&st, 0);
        let to = plus(line, wider(&st));
        let (from, to) = (at(&w, line.0, line.1), at(&w, to.0, to.1));
        hold_drag(&mut w, from, to);
        assert_eq!(w.output().platform_output.cursor_icon, over_line, "{orientation}: while it is dragged");
    }
}

/// One finger from `from` to `from + by` in steps, lifted there.
fn drag_finger(w: &mut Window, from: Pos2, by: Vec2) {
    let mut hand = Hand::new();
    hand.down(w, 1, from);
    for step in 1..=5 {
        hand.to(w, 1, from + by * (step as f32 / 5.0));
        w.step();
    }
    hand.up(w, 1, from + by);
    settle(w);
}

#[test]
fn a_finger_drags_a_line_from_beside_it() {
    let (mut w, st) = flowchart("horizontal", "left_to_right", 2);
    let line = line_of(&st, 0);
    let to = plus(line, wider(&st));
    let by = at(&w, to.0, to.1) - at(&w, line.0, line.1);
    let steps = undo_steps(&w);
    let beside = at(&w, line.0, line.1) + vec2(12.0, 0.0);
    drag_finger(&mut w, beside, by);
    let after = info(&mut w);
    assert!((width(&after, 0) - width(&st, 0) - 1.0).abs() < NEAR, "{} to {}", width(&st, 0), width(&after, 0));
    assert_eq!(undo_steps(&w), steps + 1);
}

#[test]
fn a_moving_pointer_reads_the_page_once() {
    // Two hundred places over the page, the flowchart and beside it.
    fn wander(w: &mut Window) {
        for i in 0..200 {
            let place = at(w, 1.0 + f64::from(i % 20) * 0.35, 1.5 + f64::from(i / 20) * 0.55);
            move_to(w, place);
        }
    }
    let mut with = edit_window([1400.0, 900.0]);
    reset_phase_reads();
    let made = json!({"x": CORNER.0, "y": CORNER.1, "length": 5.0, "thickness": 1.25, "lanes": 2, "phases": 2});
    with.state_mut().execute("swimlane.create", &made).unwrap();
    wander(&mut with);
    assert_eq!(phase_reads(), 1, "a page with a flowchart is read once");
    let mut without = edit_window([1400.0, 900.0]);
    run_command(&mut without, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0}));
    reset_phase_reads();
    wander(&mut without);
    assert_eq!(phase_reads(), 0, "a page with none is not read");
}

// Another program's flowchart, built as `integration-tests/crates/engine/it/draw/container/lanes/swimlane_cells.rs` builds its sample: the lists, lanes and phases told by their masters'
// names, none of DiaCraft's rows. Frame 1 holds the lane list 2 and the phase list 3; lanes 4, 5 and 6 are 6 inches long and 1 inch thick from y = 6.5 down; phases 7 and 8 stand half
// an inch above the lanes and reach down across them.

fn length(n: f64) -> Cell {
    Cell::constant(Value::from_text(&format!("{n}"))).with_unit("IN")
}

fn of_size(formula: &str, n: f64) -> Cell {
    Cell::with_formula(formula, Some(Value::from_text(&format!("{n}")))).with_unit("IN")
}

/// A shape whose box is `(x0, y0, x1, y1)` in inches, drawn as a rectangle from its own size.
fn shape_at(id: u32, (x0, y0, x1, y1): (f64, f64, f64, f64)) -> Shape {
    let (w, h) = (x1 - x0, y1 - y0);
    let mut shape = Shape::new(id);
    shape.kind = ShapeType::Shape;
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    for (name, cell) in [
        ("PinX", length(x0 + w / 2.0)),
        ("PinY", length(y0 + h / 2.0)),
        ("Width", length(w)),
        ("Height", length(h)),
        ("LocPinX", of_size("Width*0.5", w / 2.0)),
        ("LocPinY", of_size("Height*0.5", h / 2.0)),
        ("Angle", Cell::constant(Value::from_text("0"))),
    ] {
        sheet.cells.insert(CellName::new(name), cell);
    }
    let mut section = Section::new("Geometry", Some(0));
    for (i, (fx, fy)) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)].into_iter().enumerate() {
        let mut row =
            Row { ix: Some(u32::try_from(i + 1).unwrap()), row_type: Some(Arc::from(if i == 0 { "MoveTo" } else { "LineTo" })), ..Row::default() };
        row.cells.insert(CellName::new("X"), of_size(&format!("Width*{fx}"), w * fx));
        row.cells.insert(CellName::new("Y"), of_size(&format!("Height*{fy}"), h * fy));
        section.rows.push(Arc::new(row));
    }
    sheet.sections.push(Arc::new(section));
    shape.sheet = Arc::new(sheet);
    shape
}

/// Gives the shape its `Relationships` cell, as files write it: a `SUM` of `DEPENDSON` calls, each its code and the shapes it names.
fn tied(mut shape: Shape, calls: &[(u32, &[u32])]) -> Shape {
    let parts: Vec<String> = calls
        .iter()
        .map(|(code, ids)| {
            let named: String = ids.iter().map(|id| format!(",Sheet.{id}!SheetRef()")).collect();
            format!("DEPENDSON({code}{named})")
        })
        .collect();
    let cell = Cell::with_formula(&format!("SUM({})", parts.join(",")), Some(Value::from_text("0")));
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("Relationships"), cell);
    shape
}

/// A master of one shape that is typed `kind`, under the name `name`.
fn master(id: u32, name: &str, kind: &str) -> Master {
    let mut shape = shape_at(1, (0.0, 0.0, 1.0, 1.0));
    let row = CellAddr::in_row("User", None, RowKey::name("msvStructureType"), "Value");
    Arc::make_mut(&mut shape.sheet).set_cell(&row, Cell::with_formula(&format!("\"{kind}\""), Some(Value::from_text(kind)))).unwrap();
    Master {
        id,
        name: Some(Arc::from(name)),
        name_u: Some(Arc::from(name)),
        sheet: Arc::new(Sheet::default()),
        shapes: SharedVec::from_vec(vec![Arc::new(shape)]),
        ..Master::default()
    }
}

fn of_master(mut shape: Shape, id: u32) -> Shape {
    shape.master = Some(id);
    shape
}

fn sample() -> Document {
    let mut doc = diacraft_engine::snap::blank_drawing();
    for (id, name, kind) in [
        (1, "CFF Container", "Container"),
        (2, "Swimlane List", "List"),
        (3, "Phase List", "List"),
        (4, "Swimlane", "Container"),
        (5, "Separator", "Container"),
    ] {
        doc.masters.push(Arc::new(master(id, name, kind)));
    }
    let shapes = vec![
        tied(of_master(shape_at(1, (0.5, 3.5, 7.0, 7.5)), 1), &[(1, &[2, 3])]),
        tied(of_master(shape_at(3, (1.0, 3.5, 7.0, 7.0)), 3), &[(4, &[1]), (2, &[7, 8])]),
        tied(of_master(shape_at(7, (1.0, 3.5, 4.0, 7.0)), 5), &[(5, &[3])]),
        tied(of_master(shape_at(8, (4.0, 3.5, 7.0, 7.0)), 5), &[(5, &[3])]),
        tied(of_master(shape_at(2, (1.0, 3.5, 7.0, 6.5)), 2), &[(4, &[1]), (2, &[4, 5, 6])]),
        tied(of_master(shape_at(4, (1.0, 5.5, 7.0, 6.5)), 4), &[(5, &[2])]),
        tied(of_master(shape_at(5, (1.0, 4.5, 7.0, 5.5)), 4), &[(5, &[2])]),
        tied(of_master(shape_at(6, (1.0, 3.5, 7.0, 4.5)), 4), &[(5, &[2])]),
    ];
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    for shape in shapes {
        page.shapes.push(Arc::new(shape));
    }
    doc
}

#[test]
fn a_flowchart_of_another_program_is_dragged_alike() {
    let session = Session::with_test_document_on(Budget::process(), sample()).expect("the sample is a drawing");
    let mut w = edit_window_on(session, [1400.0, 900.0]);
    run_command(&mut w, "snap.set", json!({"snap": false}));
    settled(&mut w);
    let st = info(&mut w);
    assert_eq!((phase_id(&st, 0), phase_id(&st, 1)), (7, 8), "{st}");
    let line = line_of(&st, 0);
    let held = at(&w, line.0, line.1);
    assert_eq!(cursor_at(&mut w, held), CursorIcon::ResizeHorizontal);
    let steps = undo_steps(&w);
    drag_with(&mut w, line, plus(line, wider(&st)), Modifiers::NONE);
    let after = info(&mut w);
    assert!((width(&after, 0) - width(&st, 0) - 1.0).abs() < NEAR, "{} to {}", width(&st, 0), width(&after, 0));
    assert_eq!(selection(&w), [7]);
    assert_eq!(undo_steps(&w), steps + 1);
}

/// Opens the Cross-Functional Flowchart Shapes stencil, so that its tiles are drawn.
fn with_tiles(w: &mut Window) {
    run_command(w, "stencil.open", json!({"id": "cross-functional"}));
    run_command(w, "window.stencil", json!({"stencil": "cross-functional"}));
    w.rest();
}

/// Takes the tile `name` and holds it over the page point, without letting go.
fn hold_tile(w: &mut Window, name: &str, (x, y): (f64, f64)) {
    let tile = w.state().element(&format!("shapes.tile.{name}")).expect("the tile is drawn").rect.center();
    let to = at(w, x, y);
    move_to(w, tile);
    button(w, tile, true);
    for step in 1..=5 {
        move_to(w, tile + (to - tile) * (step as f32 / 5.0));
    }
    move_to(w, to);
}

/// The line or the figure of the tile held over the page point, moved there.
fn ghost_at(w: &mut Window, (x, y): (f64, f64)) -> Option<egui::Rect> {
    let to = at(w, x, y);
    move_to(w, to);
    move_to(w, to);
    w.state().tile_ghost_rect()
}

/// Points of the screen for `inches` at 100%.
fn points(inches: f64) -> f32 {
    inches as f32 * 96.0
}

#[test]
fn the_ghost_of_a_separator_is_as_deep_as_the_lanes() {
    for orientation in ["horizontal", "vertical"] {
        let (mut w, st) = flowchart(orientation, "left_to_right", 2);
        run_command(&mut w, "snap.set", json!({"snap": true}));
        with_tiles(&mut w);
        let [x0, y0, x1, y1] = rect(&st["phases"][0]);
        // A place off the grid, in the first phase, and its line.
        let place = if standing(&st) { (3.0, (y0 + y1) / 2.0 + 0.02) } else { ((x0 + x1) / 2.0 + 0.02, 5.0) };
        hold_tile(&mut w, "Separator", place);
        let ghost = ghost_at(&mut w, place).expect("a line");
        let held = at(&w, place.0, place.1);
        if standing(&st) {
            assert!((ghost.width() - points(x1 - x0)).abs() < 1.0 && ghost.height() < 1.0, "{orientation}: {ghost:?}");
            assert!((ghost.center().y - held.y).abs() < 0.5, "{orientation}: at the pointer, not where the grid would put it: {ghost:?} {held:?}");
        } else {
            assert!((ghost.height() - points(y1 - y0)).abs() < 1.0 && ghost.width() < 1.0, "{orientation}: {ghost:?}");
            assert!((ghost.center().x - held.x).abs() < 0.5, "{orientation}: at the pointer, not where the grid would put it: {ghost:?} {held:?}");
        }
        // Nearer than 0.4 inch to a line the drop is refused, and no line shows.
        let near = if standing(&st) { (3.0, y0 + 0.2) } else { (x1 - 0.2, 5.0) };
        assert_eq!(ghost_at(&mut w, near), None, "{orientation}");
        // Beside the flowchart it is the master's own figure.
        let beside = if standing(&st) { (7.0, 3.0) } else { (8.0, 5.0) };
        let figure = ghost_at(&mut w, beside).expect("the figure");
        let line = if standing(&st) { points(x1 - x0) } else { points(y1 - y0) };
        let side = if standing(&st) { figure.width() } else { figure.height() };
        assert!((side - line).abs() > 10.0, "{orientation}: {figure:?}");
        // The drop puts the line where the ghost showed it.
        ghost_at(&mut w, place);
        let pointer = at(&w, place.0, place.1);
        button(&mut w, pointer, false);
        w.rest();
        let after = info(&mut w);
        assert_eq!(after["phases"].as_array().unwrap().len(), 3, "{orientation}: {after}");
        let found = after["phases"].as_array().unwrap().iter().map(rect).any(|[px0, py0, px1, _]| {
            if standing(&st) { (py0 - place.1).abs() < NEAR } else { (px1 - place.0).abs() < NEAR || (px0 - place.0).abs() < NEAR }
        });
        assert!(found, "{orientation}: the line is at {place:?}: {after}");
    }
}

#[test]
fn a_swimlane_held_over_a_flowchart_stands_at_the_pointer() {
    let (mut w, _) = flowchart("horizontal", "left_to_right", 2);
    run_command(&mut w, "snap.set", json!({"snap": true}));
    with_tiles(&mut w);
    let place = (3.27, 5.02);
    hold_tile(&mut w, "Swimlane", place);
    let ghost = ghost_at(&mut w, place).expect("the figure");
    let held = at(&w, place.0, place.1);
    assert!((ghost.center() - held).length() < 0.5, "not where the grid would put it: {ghost:?} {held:?}");
    button(&mut w, held, false);
    w.rest();
}
