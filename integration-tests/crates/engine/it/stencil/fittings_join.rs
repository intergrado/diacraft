//! **Drain, waste and vent parts that join** (`drain-waste-and-vent-fittings.md`), by the commands a person's drop, move and menu
//! send: the vectors with their numbers, and what a join, a move by itself and a pipe do.
//!
//! Places are in drawing inches on a page at 1 inch to 1 foot. [`letting_go`] holds the edits that end a join or write it again, [`files`] what the files keep, [`sources`] the drops
//! from the Document Stencil and from a stencil file.

mod files;
mod letting_go;
mod sources;

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, connector_info, shape_frame};
use serde_json::{Value, json};

use crate::run;

/// The tolerance of the vectors: half a thousandth of an inch, or of a degree.
pub(crate) const NEAR: f64 = 0.0005;

/// How many drawing inches one inch on paper is.
pub(crate) const SCALE: f64 = 12.0;

/// A US drawing at 1 inch to 1 foot. Its page keeps its size, so that a part moved to the right leaves the places on the page as they are: a page with Auto Size on would lose the sheet at
/// its left, and every shape would stand a sheet further left.
pub(crate) fn us() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "drawing": SCALE}));
    run(&mut s, "page.auto_size", json!({"page": 1, "on": false}));
    s
}

/// The answer of a drop of the part `kind` with the pointer at (`x`, `y`).
pub(crate) fn drop(s: &mut Session, kind: &str, x: f64, y: f64) -> Value {
    run(s, "shape.drop", json!({"master": format!("dwv-fittings.{kind}"), "page": 1, "x": x / SCALE, "y": y / SCALE}))
}

pub(crate) fn id(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("{answer}"))).unwrap()
}

/// Drops a part and gives its `ID`.
pub(crate) fn put(s: &mut Session, kind: &str, x: f64, y: f64) -> u32 {
    id(&drop(s, kind, x, y))
}

/// The answer of a drop with the pointer on the end `number` of the part `on`, counted from 0.
pub(crate) fn drop_on(s: &mut Session, kind: &str, on: u32, number: usize) -> Value {
    let (place, _) = end(s, on, number);
    drop(s, kind, place.0, place.1)
}

pub(crate) fn move_by(s: &mut Session, ids: &[u32], dx: f64, dy: f64) -> Value {
    run(s, "shape.move", json!({"ids": ids, "page": 1, "dx": dx / SCALE, "dy": dy / SCALE}))
}

pub(crate) fn act(s: &mut Session, id: u32, row: &str) -> Value {
    run(s, "shape.run_action", json!({"id": id, "page": 1, "row": row}))
}

/// Chooses an item of a Shape Data row.
pub(crate) fn choose(s: &mut Session, id: u32, row: &str, value: &str) -> Value {
    run(s, "shapedata.set", json!({"id": id, "page": 1, "row": row, "value": value}))
}

/// Writes a cell as a person writes it in the ShapeSheet.
pub(crate) fn write(s: &mut Session, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": cell, "formula": formula}));
}

pub(crate) fn steps(s: &Session) -> usize {
    s.history().unwrap().undo_len()
}

pub(crate) fn pin(s: &Session, id: u32) -> (f64, f64) {
    let frame = shape_frame(s.document().unwrap(), 1, id).unwrap();
    (frame.pin_x, frame.pin_y)
}

/// The turn of a shape, in degrees.
pub(crate) fn angle(s: &Session, id: u32) -> f64 {
    shape_frame(s.document().unwrap(), 1, id).unwrap().angle.to_degrees()
}

/// The text of the value cell of the row `row` of a section.
pub(crate) fn held(s: &Session, id: u32, section: &str, row: &str) -> String {
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap());
    let res = Resolver::new(doc);
    let addr = CellAddr::in_row(section, None, RowKey::name(row), "Value");
    let found = res.resolve(&sheet, &addr).unwrap_or_else(|| panic!("{section}.{row} of {id}"));
    found.value.cell.and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned()).unwrap_or_default()
}

pub(crate) fn data(s: &Session, id: u32, row: &str) -> String {
    held(s, id, "Property", row)
}

/// The number of a `User` row.
pub(crate) fn user(s: &Session, id: u32, row: &str) -> f64 {
    held(s, id, "User", row).parse().unwrap()
}

/// The formula of the shape's own cell, when it has one.
pub(crate) fn formula(s: &Session, id: u32, cell: &str) -> Option<String> {
    let doc = s.document().unwrap();
    let shape = doc.shape(&doc.find_shape(Owner::Page(1), id).unwrap()).unwrap();
    shape.sheet.cell(cell).and_then(|cell| cell.formula.text().map(str::to_owned))
}

/// The place and the direction, of length 1 or none, of the end `end` of a part, counted from 0.
pub(crate) fn end(s: &Session, id: u32, end: usize) -> ((f64, f64), (f64, f64)) {
    let point = connection_points(s.document().unwrap(), 1, id)[end];
    let length = point.dir_x.hypot(point.dir_y);
    ((point.x, point.y), if length > 0.0 { (point.dir_x / length, point.dir_y / length) } else { (0.0, 0.0) })
}

pub(crate) fn near(got: (f64, f64), want: (f64, f64), what: &str) {
    assert!((got.0 - want.0).abs() < NEAR && (got.1 - want.1).abs() < NEAR, "{what}: {got:?} is not {want:?}");
}

/// Whether two ends are at one place and look at each other.
pub(crate) fn meet(s: &Session, one: (u32, usize), other: (u32, usize)) -> bool {
    let ((a, way_a), (b, way_b)) = (end(s, one.0, one.1), end(s, other.0, other.1));
    let apart = [a.0 - b.0, a.1 - b.1, way_a.0 + way_b.0, way_a.1 + way_b.1];
    way_a != (0.0, 0.0) && apart.iter().all(|far| far.abs() < NEAR)
}

/// The place and the turn of a part are formulas of the cells of `by`, and it says by which of its ends, counted from 0, it is held.
pub(crate) fn assert_held(s: &Session, part: u32, own: usize, by: u32) {
    for cell in ["PinX", "PinY", "Angle"] {
        let text = formula(s, part, cell).unwrap_or_default();
        assert!(text.contains(&format!("Sheet.{by}!")), "{cell} of {part} reads {by}: {text}");
    }
    assert_eq!(user(s, part, "JoinEnd"), own as f64 + 1.0, "{part}");
}

/// The place and the turn of a part are numbers, and it says that no end holds it.
pub(crate) fn assert_free(s: &Session, part: u32) {
    for cell in ["PinX", "PinY", "Angle"] {
        assert!(!formula(s, part, cell).unwrap_or_default().contains("Sheet."), "{cell} of {part}: {:?}", formula(s, part, cell));
    }
    assert_eq!(user(s, part, "JoinEnd"), 0.0, "{part}");
}

/// The tee, at (96, 60).
pub(crate) fn tee(s: &mut Session) -> u32 {
    put(s, "sanitary-tee", 96.0, 60.0)
}

/// A tee and the bend dropped on its branch.
fn tee_and_bend(s: &mut Session) -> (u32, u32) {
    (tee(s), put(s, "quarter-bend", 99.6, 60.6))
}

/// No cell of the parts holds an error, such as one that reads itself.
pub(crate) fn assert_sound(s: &mut Session, ids: &[u32]) {
    for id in ids {
        for cell in ["PinX", "PinY", "Angle", "Width", "Height"] {
            let read = run(s, "sheet.cell", json!({"id": id, "page": 1, "cell": cell}));
            assert!(read["error"].is_null(), "{cell} of {id}: {read}");
        }
    }
}

// ---- a drop on an end ----------------------------------------------------------------------------------------------------------------------

/// Which end, which side is up, where it goes, and one undo step.
#[test]
fn a_bend_dropped_on_the_branch_of_a_tee_joins_it_by_its_outlet_with_its_inlet_up() {
    let mut s = us();
    let tee = tee(&mut s);
    for (number, want) in [(0, (94.7018, 56.0625)), (1, (94.7018, 63.9375)), (2, (99.2643, 60.625))] {
        near(end(&s, tee, number).0, want, "an end of the tee");
    }
    let before = steps(&s);
    let answer = drop(&mut s, "quarter-bend", 99.6, 60.6);
    let bend = id(&answer);
    assert_eq!(answer["fitted"], json!({"end": 0, "to": tee, "to_end": 2, "size": "3 in", "swapped": true}), "{answer}");
    assert!(answer["notes"].is_null() && answer["split"].is_null(), "{answer}");
    assert_eq!(steps(&s), before + 1, "the drop and the join are one step");
    near(pin(&s, bend), (102.5285, 61.9233), "the pin");
    assert!(angle(&s, bend).abs() < NEAR, "{}", angle(&s, bend));
    let (place, way) = end(&s, bend, 1);
    near(place, (103.8268, 65.1875), "the inlet");
    near(way, (0.0, 1.0), "the inlet looks up");
    assert!(meet(&s, (bend, 0), (tee, 2)));
    assert_held(&s, bend, 0, tee);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.document().unwrap().page(1).unwrap().shapes.len(), 1, "one undo takes the bend away");
}

/// A trap takes the size of a smaller branch, and its answer says the size it has then.
#[test]
fn a_trap_dropped_on_a_smaller_branch_takes_its_size() {
    let mut s = us();
    let tee = tee(&mut s);
    choose(&mut s, tee, "Branch", "2 in");
    near(end(&s, tee, 2).0, (98.7994, 60.4688), "the branch");
    let answer = drop(&mut s, "p-trap", 98.9, 60.4);
    let trap = id(&answer);
    assert_eq!(answer["fitted"], json!({"end": 0, "to": tee, "to_end": 2, "size": "2 in", "swapped": true}), "{answer}");
    assert_eq!((data(&s, trap, "Size").as_str(), user(&s, trap, "Swap"), angle(&s, trap).abs() < NEAR), ("2 in", 1.0, true));
    near(pin(&s, trap), (103.1459, 58.1708), "the pin");
    let (place, way) = end(&s, trap, 1);
    near(place, (106.151, 58.9766), "the inlet");
    near(way, (0.0, 1.0), "the inlet looks up");
    let frame = shape_frame(s.document().unwrap(), 1, trap).unwrap();
    let told = (answer["width"].as_f64().unwrap() * SCALE, answer["height"].as_f64().unwrap() * SCALE);
    near(told, (frame.width, frame.height), "the size of the answer");
}

/// A part that lacks the size joins, keeps its own and says so.
#[test]
fn a_part_without_the_size_joins_at_its_own_and_says_so() {
    let mut s = us();
    let tee = tee(&mut s);
    choose(&mut s, tee, "Size", "6 in");
    let answer = drop_on(&mut s, "vent-tee", tee, 1);
    let vent = id(&answer);
    assert_eq!(answer["notes"], json!(["Vent Tee has no 6 in size. It joined at 2 in: put a Reducer between the two."]), "{answer}");
    assert_eq!((answer["fitted"]["size"].as_str(), data(&s, vent, "Size").as_str()), (Some("2 in"), "2 in"));
    assert!(meet(&s, (vent, 0), (tee, 1)));
}

/// A side is changed only where the other stands better.
#[test]
fn a_part_whose_sides_stand_alike_keeps_its_side() {
    let mut s = us();
    let tee = tee(&mut s);
    let wye = drop(&mut s, "wye", 94.7, 64.0);
    assert_eq!(wye["fitted"], json!({"end": 0, "to": tee, "to_end": 1, "size": "3 in", "swapped": false}), "{wye}");
    let combination = drop(&mut s, "combination-wye-eighth-bend", 94.7, 56.0);
    assert_eq!(combination["fitted"], json!({"end": 1, "to": tee, "to_end": 0, "size": "3 in", "swapped": false}), "{combination}");
    assert!(meet(&s, (id(&wye), 0), (tee, 1)) && meet(&s, (id(&combination), 1), (tee, 0)));
}

/// A drop takes the material and the service, and a master for vents stays one.
#[test]
fn a_dropped_part_takes_the_material_and_the_service_but_a_vent_stays_a_vent() {
    let mut s = us();
    let tee = tee(&mut s);
    choose(&mut s, tee, "Material", "Cast iron");
    choose(&mut s, tee, "Service", "Waste");
    let bend = put(&mut s, "quarter-bend", 99.2643, 60.625);
    let vent = put(&mut s, "vent-tee", 94.7018, 63.9375);
    let told = |id: u32| (data(&s, id, "Material"), data(&s, id, "Service"));
    assert_eq!((told(bend), told(vent)), (("Cast iron".into(), "Waste".into()), ("Cast iron".into(), "Vent".into())));
    assert_eq!(data(&s, bend, "Part"), "3 in 1/4 Bend, Cast iron");
}

/// A branch joined to a larger end raises the run, and the small end of a reducer stays the smaller.
#[test]
fn the_other_sizes_of_a_part_follow_the_one_it_takes() {
    let mut s = us();
    let coupling = put(&mut s, "coupling", 60.0, 60.0);
    choose(&mut s, coupling, "Size", "6 in");
    let wye = put(&mut s, "wye", 20.0, 100.0);
    let (branch, inlet) = (end(&s, wye, 2).0, end(&s, coupling, 1).0);
    let answer = move_by(&mut s, &[wye], inlet.0 - branch.0, inlet.1 - branch.1);
    assert_eq!(answer["fitted"], json!([{"id": wye, "end": 2, "to": coupling, "to_end": 1, "size": "6 in", "swapped": false}]), "{answer}");
    assert_eq!((data(&s, wye, "Size").as_str(), data(&s, wye, "Branch").as_str()), ("6 in", "6 in"));
    // The reducer takes 1-1/2 in at its large end, below the 2 in its small one has.
    let small = put(&mut s, "coupling", 20.0, 30.0);
    choose(&mut s, small, "Size", "1-1/2 in");
    let outlet = end(&s, small, 0).0;
    let reducer = put(&mut s, "reducer", 80.0, 30.0);
    let large = end(&s, reducer, 0).0;
    move_by(&mut s, &[reducer], outlet.0 - large.0, outlet.1 - large.1);
    assert_eq!((data(&s, reducer, "Size").as_str(), data(&s, reducer, "Small").as_str()), ("1-1/2 in", "1-1/4 in"));
    assert!(meet(&s, (reducer, 0), (small, 0)));
}

/// Past 0.15 in on paper from an end, and with no end of its own beside one, a part stays where it fell.
#[test]
fn a_part_dropped_away_from_every_end_stays_there() {
    let mut s = us();
    let tee = tee(&mut s);
    let (branch, _) = end(&s, tee, 2);
    let inside = drop(&mut s, "cap", branch.0 + 0.149 * SCALE, branch.1);
    assert_eq!(inside["fitted"]["to_end"], 2, "{inside}");
    run(&mut s, "edit.undo", json!({}));
    let outside = drop(&mut s, "cap", branch.0 + 0.151 * SCALE, branch.1);
    assert!(outside["fitted"].is_null(), "{outside}");
    near(pin(&s, id(&outside)), (branch.0 + 0.151 * SCALE, branch.1), "where it fell");
    assert_free(&s, id(&outside));
}

/// An end that is joined takes no second part, so the pointer finds the next one or none.
#[test]
fn a_joined_end_takes_no_second_part() {
    let mut s = us();
    let (_, bend) = tee_and_bend(&mut s);
    let second = drop(&mut s, "quarter-bend", 99.3, 60.6);
    assert!(second["fitted"].is_null(), "{second}");
    let third = drop_on(&mut s, "pipe", bend, 1);
    assert_eq!((third["fitted"]["to"].as_u64(), third["fitted"]["to_end"].as_u64()), (Some(u64::from(bend)), Some(1)), "{third}");
}

/// A US part and a metric one join by the places of their sizes.
#[test]
fn a_metric_part_joins_a_us_one_at_the_same_place_of_the_list() {
    let mut s = us();
    let tee = tee(&mut s);
    choose(&mut s, tee, "Size", "4 in");
    run(&mut s, "page.units", json!({"page": 1, "units": "MM"}));
    let answer = drop_on(&mut s, "quarter-bend", tee, 1);
    assert_eq!((&answer["fitted"]["to"], &answer["fitted"]["size"]), (&json!(tee), &json!("DN 100")), "{answer}");
    // A size that a part lacks is named as the other part names it.
    choose(&mut s, tee, "Branch", "1-1/4 in");
    let answer = drop_on(&mut s, "wye", tee, 2);
    assert_eq!(answer["fitted"]["size"], "DN 32", "{answer}");
    let trap = drop_on(&mut s, "p-trap", id(&answer), 1);
    assert_eq!(trap["notes"], json!(["P-Trap has no DN 32 size. It joined at DN 40: put a Reducer between the two."]), "{trap}");
}

// ---- a drop and a move beside an end -------------------------------------------------------------------------------------------------------

/// A part moved so that an end of its own comes within 0.08 in on paper of a free end joins by that end and keeps its side. The nearest pair is taken.
#[test]
fn a_part_moved_beside_an_end_joins_by_that_end_and_keeps_its_side() {
    let mut s = us();
    let tee = tee(&mut s);
    let bend = put(&mut s, "quarter-bend", 40.0, 100.0);
    let (outlet, branch) = (end(&s, bend, 0).0, end(&s, tee, 2).0);
    let before = steps(&s);
    let far = move_by(&mut s, &[bend], branch.0 - outlet.0 + 0.081 * SCALE, branch.1 - outlet.1);
    assert!(far["fitted"].is_null(), "{far}");
    assert_free(&s, bend);
    let beside = move_by(&mut s, &[bend], -0.01 * SCALE, 0.0);
    assert_eq!(beside["fitted"], json!([{"id": bend, "end": 0, "to": tee, "to_end": 2, "size": "3 in", "swapped": false}]), "{beside}");
    assert_eq!(steps(&s), before + 2, "a move with its join is one step");
    assert!(meet(&s, (bend, 0), (tee, 2)));
    near(end(&s, bend, 1).1, (0.0, -1.0), "its side is kept, so the inlet looks down");
    run(&mut s, "edit.undo", json!({}));
    assert_free(&s, bend);
}

/// Dropped with an end beside one, the pointer being on none, a part joins by that end, and takes the material too.
#[test]
fn a_part_dropped_with_an_end_beside_one_joins_by_that_end() {
    let mut s = us();
    let tee = tee(&mut s);
    choose(&mut s, tee, "Material", "ABS");
    let branch = end(&s, tee, 2).0;
    // The outlet of the sweep is 3.7643 in to the right of its pin and 1.7983 in below, so the pointer is farther from the branch than it may be.
    let answer = drop(&mut s, "long-sweep-quarter-bend", branch.0 - 3.7644 + 0.3, branch.1 + 1.7986);
    let sweep = id(&answer);
    assert_eq!((answer["fitted"]["end"].as_u64(), answer["fitted"]["swapped"].as_bool()), (Some(0), Some(false)), "{answer}");
    assert!(meet(&s, (sweep, 0), (tee, 2)));
    assert_eq!(data(&s, sweep, "Material"), "ABS");
}

/// A part whose followers come round to it joins none of them.
#[test]
fn a_part_is_not_joined_to_one_that_hangs_on_it() {
    let mut s = us();
    let mut ring = vec![put(&mut s, "quarter-bend", 60.0, 60.0)];
    for at in [20.0, 40.0, 60.0] {
        let bend = put(&mut s, "quarter-bend", at, 110.0);
        let last = *ring.last().unwrap();
        let (inlet, outlet) = (end(&s, bend, 1).0, end(&s, last, 0).0);
        let answer = move_by(&mut s, &[bend], outlet.0 - inlet.0, outlet.1 - inlet.1);
        assert_eq!((answer["fitted"][0]["end"].as_u64(), answer["fitted"][0]["to"].as_u64()), (Some(1), Some(u64::from(last))), "{answer}");
        ring.push(bend);
    }
    near(end(&s, ring[3], 0).0, end(&s, ring[0], 1).0, "the ring is closed");
    let was: Vec<(f64, f64)> = ring.iter().map(|id| pin(&s, *id)).collect();
    let answer = move_by(&mut s, &[ring[0]], 6.0, 0.0);
    assert!(answer["fitted"].is_null(), "{answer}");
    for (id, was) in ring.iter().zip(was) {
        near(pin(&s, *id), (was.0 + 6.0, was.1), "each goes along");
    }
    assert_free(&s, ring[0]);
    assert_sound(&mut s, &ring);
}

/// A move of more than 64 parts joins none, and the move still happens.
#[test]
fn a_move_of_more_than_64_parts_joins_none() {
    for (caps, joins) in [(64_u32, true), (65, false)] {
        let mut s = us();
        let tee = tee(&mut s);
        let mut ids: Vec<u32> = (0..caps).map(|k| put(&mut s, "cap", 8.0 + 8.0 * f64::from(k % 8), 6.0 + 5.0 * f64::from(k / 8))).collect();
        let (own, branch) = (end(&s, ids[0], 0).0, end(&s, tee, 2).0);
        ids.reverse();
        let answer = move_by(&mut s, &ids, branch.0 - own.0, branch.1 - own.1);
        assert_eq!(answer["moved"], caps, "{answer}");
        assert_eq!(answer["fitted"].is_array(), joins, "{caps}: {answer}");
    }
}

/// A part with a lock on its place or its turn, or on a locked layer, is not joined, and others join it.
#[test]
fn a_locked_part_is_not_joined_and_others_join_it() {
    for lock in ["LockMoveX", "LockMoveY", "LockRotate"] {
        let mut s = us();
        let tee = tee(&mut s);
        let (branch, bend) = (end(&s, tee, 2).0, put(&mut s, "quarter-bend", 40.0, 100.0));
        let outlet = end(&s, bend, 0).0;
        // A lock on the way of the move would keep it from arriving at all, so the last step goes along the other axis.
        let first = if lock == "LockMoveX" { (branch.0 - outlet.0, 0.0) } else { (0.0, branch.1 - outlet.1) };
        move_by(&mut s, &[bend], first.0, first.1);
        write(&mut s, bend, lock, "1");
        let answer = move_by(&mut s, &[bend], branch.0 - outlet.0 - first.0, branch.1 - outlet.1 - first.1);
        assert!(answer["fitted"].is_null(), "{lock}: {answer}");
        near(end(&s, bend, 0).0, branch, "it stays where it was put");
        assert_free(&s, bend);
        write(&mut s, tee, lock, "1");
        let joined = drop_on(&mut s, "wye", tee, 1);
        assert_eq!(joined["fitted"]["to"], tee, "{lock}: others may join a locked part: {joined}");
    }
}

// ---- pipes -----------------------------------------------------------------------------------------------------------------------------------

/// A pipe is glued by the end that the water asks for, runs straight away from it and stretches.
#[test]
fn a_pipe_dropped_on_a_branch_is_glued_there_and_stretches() {
    let mut s = us();
    let tee = tee(&mut s);
    let answer = drop(&mut s, "pipe", 99.3, 60.6);
    let pipe = id(&answer);
    assert_eq!(answer["fitted"], json!({"end": 0, "to": tee, "to_end": 2, "size": "3 in", "swapped": false}), "{answer}");
    near(end(&s, pipe, 0).0, (99.2643, 60.625), "its end");
    near(end(&s, pipe, 1).0, (123.2643, 60.625), "its begin");
    assert_eq!(data(&s, pipe, "Size"), "3 in");
    assert!((data(&s, pipe, "Length").parse::<f64>().unwrap() - 24.0).abs() < NEAR, "{}", data(&s, pipe, "Length"));
    let glue = connector_info(s.document().unwrap(), 1, pipe);
    assert!(glue.end.is_some() && glue.begin.is_none(), "{glue:?}");
    move_by(&mut s, &[tee], 6.0, 0.0);
    assert!((data(&s, pipe, "Length").parse::<f64>().unwrap() - 18.0).abs() < NEAR, "{}", data(&s, pipe, "Length"));
    assert_eq!(user(&s, pipe, "JoinEnd"), 0.0, "glue holds it and no formula of its pin");
}

/// A fitting dropped on the free end of a pipe that runs down from an outlet joins by its inlet, stands there with plain numbers, and the pipe follows it.
#[test]
fn a_fitting_dropped_on_a_pipes_free_end_stands_by_itself_and_the_pipe_is_glued_to_it() {
    let mut s = us();
    let tee = tee(&mut s);
    choose(&mut s, tee, "Size", "4 in");
    let outlet = end(&s, tee, 0).0;
    let pipe = put(&mut s, "pipe", outlet.0, outlet.1);
    let foot = end(&s, pipe, 0).0;
    near(foot, (outlet.0, outlet.1 - 24.0), "the pipe runs down");
    let answer = drop(&mut s, "quarter-bend", foot.0 + 0.4, foot.1);
    let bend = id(&answer);
    // It takes the size of the pipe, and the side on which its outlet looks down where the two differ.
    let fitted = &answer["fitted"];
    assert_eq!((&fitted["end"], &fitted["to"], &fitted["to_end"], &fitted["size"]), (&json!(1), &json!(pipe), &json!(0), &json!("4 in")), "{answer}");
    assert!(meet(&s, (bend, 1), (pipe, 0)));
    assert_free(&s, bend);
    // The bend moves by itself and the pipe stretches after it.
    let was = pin(&s, bend);
    let moved = move_by(&mut s, &[bend], 0.0, -6.0);
    assert!(moved["fitted"].is_null(), "{moved}");
    near(pin(&s, bend), (was.0, was.1 - 6.0), "the bend");
    assert!(meet(&s, (bend, 1), (pipe, 0)));
    assert!((data(&s, pipe, "Length").parse::<f64>().unwrap() - 30.0).abs() < NEAR);
}

/// A pipe moved with an end beside a free one glues that end, its other end stays, and it takes the size.
#[test]
fn a_pipe_moved_beside_an_end_glues_that_end_and_takes_its_size() {
    let mut s = us();
    let tee = tee(&mut s);
    choose(&mut s, tee, "Branch", "2 in");
    let pipe = put(&mut s, "pipe", 60.0, 100.0);
    let (begin, branch) = (end(&s, pipe, 1).0, end(&s, tee, 2).0);
    let answer = move_by(&mut s, &[pipe], branch.0 - begin.0 + 0.5, branch.1 - begin.1);
    assert_eq!(answer["fitted"], json!([{"id": pipe, "end": 1, "to": tee, "to_end": 2, "size": "2 in", "swapped": false}]), "{answer}");
    near(end(&s, pipe, 1).0, branch, "the glued end");
    near(end(&s, pipe, 0).0, (branch.0 + 24.5, branch.1), "the other end");
    assert_eq!(data(&s, pipe, "Size"), "2 in");
}

/// A pipe that is joined at its other end to another size keeps its own, and a note says so.
#[test]
fn a_pipe_between_two_sizes_keeps_its_own_and_says_so() {
    let mut s = us();
    let tee = tee(&mut s);
    let branch = end(&s, tee, 2).0;
    let pipe = put(&mut s, "pipe", branch.0, branch.1);
    let far = end(&s, pipe, 1).0;
    let coupling = put(&mut s, "coupling", 60.0, 100.0);
    choose(&mut s, coupling, "Size", "4 in");
    // The free end of the pipe is put on the coupling, as a drag of its handle does.
    let answer = run(&mut s, "connector.reconnect", json!({"id": pipe, "end": "begin", "page": 1, "target": {"id": coupling, "point": 1}}));
    assert_eq!(answer["notes"], json!(["This 3 in end is joined to a 4 in end."]), "{answer}");
    assert_eq!(data(&s, pipe, "Size"), "3 in");
    // With its other end free it takes the size.
    run(&mut s, "connector.reconnect", json!({"id": pipe, "end": "end", "page": 1, "target": {"x": far.0 / SCALE, "y": 5.0}}));
    let answer = run(&mut s, "connector.reconnect", json!({"id": pipe, "end": "begin", "page": 1, "target": {"id": coupling, "point": 0}}));
    assert!(answer["notes"].is_null(), "{answer}");
    assert_eq!(data(&s, pipe, "Size"), "4 in");
}

// ---- sizes that no longer match -------------------------------------------------------------------------------------------------------------

/// A change of a size says which joined ends it leaves unlike, by the window's rows and by the menu, and changes no other part.
#[test]
fn a_change_of_size_says_which_joined_ends_are_unlike() {
    let mut s = us();
    let (tee, bend) = tee_and_bend(&mut s);
    let answer = choose(&mut s, bend, "Size", "4 in");
    assert_eq!(answer["notes"], json!(["This 4 in end is joined to a 3 in end."]), "{answer}");
    assert_eq!(data(&s, tee, "Branch"), "3 in");
    assert!(meet(&s, (bend, 0), (tee, 2)), "the part still meets the other");
    let same = choose(&mut s, bend, "Material", "ABS");
    assert_eq!(same["notes"], json!([]), "another row says nothing: {same}");
    let back = act(&mut s, bend, "Size3");
    assert!(back["notes"].as_array().is_none_or(Vec::is_empty), "{back}");
    let menu = act(&mut s, tee, "Branch2");
    assert_eq!(menu["notes"], json!(["This 2 in end is joined to a 3 in end."]), "{menu}");
    let run_only = act(&mut s, tee, "Size4");
    assert_eq!(run_only["notes"], json!(["This 2 in end is joined to a 3 in end."]), "the branch is unlike still: {run_only}");
}
