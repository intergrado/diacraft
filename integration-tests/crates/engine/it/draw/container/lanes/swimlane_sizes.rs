//! The reference's sizes of a cross-functional flowchart: the band of the
//! phases, the frame that ends where its lanes end, the phases that begin where the lanes' titles end, the corner above those titles, and Rotate Lane Label.
//! Numbers are paper inches on a page of the default scale.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::container::container::{assert_box, boxed, near};
use crate::draw::container::lanes::swimlane::{ids, structure, user_text};
use crate::draw::container::lanes::swimlane_cells::{opened, sample};
use crate::draw::shapes::edit::{doc, num};
use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run, snapshot};

// ---- Rotate Lane Label: the words of a lane's title turn a quarter and back, and the title keeps its place and its depth -------------

/// The angle of words that run up: a quarter turn.
const QUARTER: f64 = std::f64::consts::FRAC_PI_2;

/// Lanes 10.5 in long from x = 0.25, two of them, the top one at y = 8, and `phases` phases: the reference's new flowchart.
fn flowchart(phases: usize, more: Json) -> (Session, Json) {
    let mut s = blank_session();
    let r = create(&mut s, phases, more);
    (s, r)
}

fn create(s: &mut Session, phases: usize, more: Json) -> Json {
    let mut params = json!({"x": 0.25, "y": 8.0, "length": 10.5, "lanes": 2, "phases": phases});
    if let (Some(into), Some(from)) = (params.as_object_mut(), more.as_object()) {
        into.extend(from.clone());
    }
    run(s, "swimlane.create", params)
}

fn one(r: &Json, key: &str) -> u32 {
    u32::try_from(r[key].as_u64().unwrap_or_else(|| panic!("no {key} in {r}"))).unwrap()
}

/// How many `Geometry` sections the shape `id` holds.
fn sections(d: &Document, id: u32) -> usize {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    d.shape(&at).unwrap().sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").count()
}

/// The number in the cell `cell` of row `row` of the `Geometry` section `ix` (from 0) of the shape `id`.
pub(crate) fn geometry(d: &Document, id: u32, ix: u32, row: u32, cell: &str) -> f64 {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let addr = CellAddr::in_row("Geometry", Some(ix), RowKey::Ix(row), cell);
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), &addr).unwrap_or_else(|| panic!("shape {id}: no Geometry{} {cell}{row}", ix + 1));
    found
        .value
        .cell
        .and_then(|c| c.value.as_ref())
        .and_then(|v| v.number())
        .unwrap_or_else(|| panic!("shape {id}: Geometry{} {cell}{row} holds no number", ix + 1))
}

/// The rectangle of the `Geometry` section `ix` of `id` (a `MoveTo` to its first corner, then round): left, bottom, right, top, in the shape's own inches.
fn rectangle_of(d: &Document, id: u32, ix: u32) -> (f64, f64, f64, f64) {
    (geometry(d, id, ix, 1, "X"), geometry(d, id, ix, 1, "Y"), geometry(d, id, ix, 3, "X"), geometry(d, id, ix, 3, "Y"))
}

/// The filled corner above the lanes' titles that the frame draws besides its title bar and its outline: `None` when it draws none.
fn corner(s: &Session, frame: u32) -> Option<(f64, f64, f64, f64)> {
    let d = doc(s);
    match sections(d, frame) {
        3 => Some(rectangle_of(d, frame, 1)),
        2 => None,
        n => panic!("the frame draws {n} sections"),
    }
}

fn assert_corner(s: &Session, frame: u32, want: (f64, f64, f64, f64)) {
    let got = corner(s, frame).unwrap_or_else(|| panic!("frame {frame} draws no corner"));
    assert_box("the corner", got, want);
    assert!((geometry(doc(s), frame, 1, 1, "X") - want.0).abs() < 1.0e-6);
}

#[test]
fn v15_the_frame_ends_where_its_lanes_end_and_the_first_phase_begins_after_the_titles() {
    let (s, r) = flowchart(1, json!({}));
    let (frame, lanes, phases) = (one(&r, "frame"), ids(&r["lanes"]), ids(&r["phases"]));
    let d = doc(&s);
    assert_box("the top lane", boxed(d, lanes[0]), (0.25, 6.75, 10.75, 8.0));
    assert_box("the phase", boxed(d, phases[0]), (0.75, 5.5, 10.75, 8.25));
    assert_box("the list of phases is the box of its phases", boxed(d, one(&r, "phase_list")), (0.75, 5.5, 10.75, 8.25));
    assert_box("the frame", boxed(d, frame), (0.25, 5.5, 10.75, 8.75));
    check_session(&s).unwrap();
}

#[test]
fn v15_standing_lanes_have_the_band_at_their_left_and_the_phase_begins_after_the_titles() {
    let mut s = blank_session();
    let r = run(
        &mut s,
        "swimlane.create",
        json!({"x": 1.0, "y": 8.0, "length": 7.5, "thickness": 1.25, "lanes": 2, "phases": 1, "orientation": "vertical"}),
    );
    let d = doc(&s);
    assert_box("the phase", boxed(d, ids(&r["phases"])[0]), (0.75, 0.5, 3.5, 7.5));
    assert_box("the frame", boxed(d, one(&r, "frame")), (0.75, 0.5, 3.5, 8.5));
}

#[test]
fn v15_a_metric_drawing_has_the_band_five_millimetres_deep_and_titles_of_ten() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    let mm = |v: f64| v / 25.4;
    let r = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.0, "length": mm(277.0), "thickness": mm(30.0), "lanes": 2, "phases": 1}));
    let (frame, phases) = (one(&r, "frame"), ids(&r["phases"]));
    let k = diacraft_engine::draw::units_per_inch(doc(&s), 1);
    let paper = |id: u32| {
        let (l, b, rr, t) = boxed(doc(&s), id);
        ((rr - l) / k * 25.4, (t - b) / k * 25.4)
    };
    assert!((paper(frame).0 - 277.0).abs() < 1.0e-6 && (paper(frame).1 - 75.0).abs() < 1.0e-6, "the frame: {:?}", paper(frame));
    assert!((paper(phases[0]).0 - 267.0).abs() < 1.0e-6 && (paper(phases[0]).1 - 65.0).abs() < 1.0e-6, "the phase: {:?}", paper(phases[0]));
    let corner = corner(&s, frame).expect("a corner");
    let to_mm = |v: f64| v / k * 25.4;
    assert!(near(to_mm(corner.0), 0.0) && near(to_mm(corner.2), 10.0) && near(to_mm(corner.1), 60.0) && near(to_mm(corner.3), 65.0), "{corner:?}");
}

#[test]
fn v15_a_side_title_is_the_title_bar_down_the_left_and_the_corner_stands_above_the_lanes_titles() {
    let (mut s, r) = flowchart(1, json!({}));
    let frame = one(&r, "frame");
    run(&mut s, "swimlane.style", json!({"style": "side-no-fill-1"}));
    assert_box("the frame", boxed(doc(&s), frame), (-0.25, 5.5, 10.75, 8.25));
    assert_corner(&s, frame, (0.5, 2.5, 1.0, 2.75));
}

#[test]
fn the_corner_is_what_lies_before_the_first_phase_beside_the_band() {
    let (s, r) = flowchart(1, json!({}));
    assert_corner(&s, one(&r, "frame"), (0.0, 2.5, 0.5, 2.75));
    let mut s = blank_session();
    let r = run(
        &mut s,
        "swimlane.create",
        json!({"x": 1.0, "y": 8.0, "length": 7.5, "thickness": 1.25, "lanes": 2, "phases": 1, "orientation": "vertical"}),
    );
    assert_corner(&s, one(&r, "frame"), (0.0, 7.0, 0.25, 7.5));
}

#[test]
fn the_corner_follows_the_titles_to_the_right_of_a_flowchart_that_runs_from_right_to_left() {
    let (mut s, r) = flowchart(1, json!({}));
    run(&mut s, "swimlane.direction", json!({"direction": "right_to_left"}));
    assert_corner(&s, one(&r, "frame"), (10.0, 2.5, 10.5, 2.75));
    run(&mut s, "swimlane.direction", json!({"direction": "left_to_right"}));
    assert_corner(&s, one(&r, "frame"), (0.0, 2.5, 0.5, 2.75));
}

#[test]
fn there_is_no_corner_in_no_fill_2_or_without_phases_and_one_phase_fills_it_as_three_do() {
    let (mut s, r) = flowchart(1, json!({}));
    run(&mut s, "swimlane.style", json!({"style": "no-fill-2"}));
    assert_eq!(corner(&s, one(&r, "frame")), None, "No Fill 2");
    let (s, r) = flowchart(0, json!({}));
    assert_eq!(corner(&s, one(&r, "frame")), None, "no phases");
    for phases in [1, 3] {
        let (s, r) = flowchart(phases, json!({}));
        assert_corner(&s, one(&r, "frame"), (0.0, 2.5, 0.5, 2.75));
    }
}

#[test]
fn style_with_fill_2_draws_the_list_of_phases_from_the_lanes_edge_and_keeps_its_box() {
    let (mut s, r) = flowchart(1, json!({}));
    let (frame, list) = (one(&r, "frame"), one(&r, "phase_list"));
    run(&mut s, "swimlane.style", json!({"style": "fill-2"}));
    assert_eq!(corner(&s, frame), None, "the frame draws none");
    assert_box("the list's box stays", boxed(doc(&s), list), (0.75, 5.5, 10.75, 8.25));
    assert_box("its rectangle starts at the lanes' edge", rectangle_of(doc(&s), list, 0), (-0.5, 0.0, 10.0, 2.75));
    run(&mut s, "swimlane.style", json!({"style": "fill-1"}));
    assert_box("in Fill 1 it is its box", rectangle_of(doc(&s), list, 0), (0.0, 0.0, 10.0, 2.75));
    assert_corner(&s, frame, (0.0, 2.5, 0.5, 2.75));
}

#[test]
fn style_with_fill_2_is_saved_in_place_as_an_odg() {
    let (mut s, _r) = flowchart(1, json!({}));
    run(&mut s, "swimlane.style", json!({"style": "fill-2"}));
    let dir = Dir::new();
    let path = dir.path("fill2.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    run(&mut back, "swimlane.insert", json!({}));
    run(&mut back, "file.save", json!({}));
}

#[test]
fn a_three_style_moves_the_first_phase_to_the_end_of_the_wider_titles_and_the_second_line_stays() {
    let (mut s, r) = flowchart(2, json!({}));
    let phases = ids(&r["phases"]);
    assert_box("the first phase", boxed(doc(&s), phases[0]), (0.75, 5.5, 5.5, 8.25));
    run(&mut s, "swimlane.style", json!({"style": "no-fill-3"}));
    assert_box("after 0.6 in", boxed(doc(&s), phases[0]), (0.85, 5.5, 5.5, 8.25));
    assert_box("the second stays", boxed(doc(&s), phases[1]), (5.5, 5.5, 10.75, 8.25));
    run(&mut s, "swimlane.style", json!({"style": "no-fill-1"}));
    assert_box("back", boxed(doc(&s), phases[0]), (0.75, 5.5, 5.5, 8.25));
}

#[test]
fn a_fill_style_changes_no_pin_and_no_size() {
    let (mut s, r) = flowchart(2, json!({}));
    let shapes: Vec<u32> =
        [one(&r, "frame"), one(&r, "lane_list"), one(&r, "phase_list")].into_iter().chain(ids(&r["lanes"])).chain(ids(&r["phases"])).collect();
    let was: Vec<_> = shapes.iter().map(|id| boxed(doc(&s), *id)).collect();
    run(&mut s, "swimlane.style", json!({"style": "fill-1"}));
    for (id, was) in shapes.iter().zip(was) {
        assert_box("as before", boxed(doc(&s), *id), was);
    }
}

/// The frame is as wide as its lanes: the box of the list of lanes.
fn assert_frame_as_wide_as_its_lanes(s: &mut Session, what: &str) {
    let st = structure(s);
    let (frame, list) = (one(&st, "frame"), one(&st, "lane_list"));
    let (f, l) = (boxed(doc(s), frame), boxed(doc(s), list));
    assert!(near(f.0, l.0) && near(f.2, l.2), "{what}: the frame {f:?}, the lanes {l:?}");
}

#[test]
fn v16_the_frame_stays_as_wide_as_its_lanes_through_separators_a_delete_a_resize_and_right_to_left() {
    let (mut s, r) = flowchart(1, json!({}));
    let lanes = ids(&r["lanes"]);
    run(&mut s, "swimlane.insert_phase", json!({}));
    assert_frame_as_wide_as_its_lanes(&mut s, "a separator");
    run(&mut s, "swimlane.insert_phase", json!({}));
    assert_frame_as_wide_as_its_lanes(&mut s, "another");
    let phase = one(&structure(&mut s)["phases"][1], "id");
    run(&mut s, "shape.delete", json!({"ids": [phase]}));
    assert_frame_as_wide_as_its_lanes(&mut s, "a delete");
    run(&mut s, "swimlane.resize", json!({"id": lanes[0], "size": 1.75}));
    assert_frame_as_wide_as_its_lanes(&mut s, "a thicker lane");
    run(&mut s, "swimlane.direction", json!({"direction": "right_to_left"}));
    assert_frame_as_wide_as_its_lanes(&mut s, "right to left");
    check_session(&s).unwrap();
}

#[test]
fn v16_a_band_of_its_own_is_kept_through_the_edits_and_a_save() {
    let (mut s, r) = flowchart(1, json!({"phase_band": 0.5}));
    let lanes = ids(&r["lanes"]);
    let band = |s: &mut Session, what: &str| {
        let st = structure(s);
        let (phase, lane_list) = (one(&st["phases"][0], "id"), one(&st, "lane_list"));
        let (p, l) = (boxed(doc(s), phase), boxed(doc(s), lane_list));
        assert!(near(p.3 - l.3, 0.5), "{what}: the band is {}", p.3 - l.3);
    };
    band(&mut s, "made");
    for (what, cmd, params) in [
        ("a separator", "swimlane.insert_phase", json!({})),
        ("a lane resized", "swimlane.resize", json!({"id": lanes[0], "size": 1.75})),
        ("right to left", "swimlane.direction", json!({"direction": "right_to_left"})),
        ("a lane", "swimlane.insert", json!({})),
    ] {
        run(&mut s, cmd, params);
        band(&mut s, what);
    }
    let dir = Dir::new();
    let path = dir.path("band.diacraft");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    band(&mut back, "opened");
    run(&mut back, "swimlane.insert", json!({}));
    band(&mut back, "after a lane");
}

#[test]
fn v16_a_files_band_stays_as_deep_as_it_was() {
    let (mut s, _dir, _path) = opened(&sample(true));
    run(&mut s, "swimlane.insert", json!({}));
    let st = structure(&mut s);
    let (phase, list) = (one(&st["phases"][0], "id"), one(&st, "lane_list"));
    let (p, l) = (boxed(doc(&s), phase), boxed(doc(&s), list));
    assert!(near(p.3 - l.3, 0.5), "the file's band: {}", p.3 - l.3);
    assert_eq!(user_text(doc(&s), phase, "DiaCraftPhaseBand"), "");
    assert!(num(doc(&s), phase, "Width") > 0.0);
}

/// The flowchart of V15: two lanes of 10.5 by 1.25 in, one phase.
fn titled() -> (Session, Json) {
    let mut s = blank_session();
    let r = run(&mut s, "swimlane.create", json!({"x": 0.25, "y": 8.0, "length": 10.5, "lanes": 2, "phases": 1}));
    (s, r)
}

/// The boxes of the frame, the lists, the lanes and the phases.
fn boxes(s: &mut Session, r: &Json) -> Vec<(f64, f64, f64, f64)> {
    let one = |key: &str| u32::try_from(r[key].as_u64().unwrap()).unwrap();
    let shapes: Vec<u32> = [one("frame"), one("lane_list"), one("phase_list")].into_iter().chain(ids(&r["lanes"])).chain(ids(&r["phases"])).collect();
    shapes.iter().map(|id| boxed(doc(s), *id)).collect()
}

/// The angle, the width and the height of the text block of the lane `id`'s title.
fn words(s: &Session, id: u32) -> (f64, f64, f64) {
    let d = doc(s);
    (num(d, id, "TxtAngle"), num(d, id, "TxtWidth"), num(d, id, "TxtHeight"))
}

fn assert_words(what: &str, got: (f64, f64, f64), want: (f64, f64, f64)) {
    assert!(near(got.0, want.0) && near(got.1, want.1) && near(got.2, want.2), "{what}: got {got:?}, want {want:?}");
}

fn rotate(s: &mut Session, ids: &[u32]) {
    run(s, "swimlane.rotate_label", json!({"ids": ids}));
}

#[test]
fn rotate_lane_label_turns_the_words_and_leaves_the_title_where_it_is() {
    let (mut s, r) = titled();
    let lanes = ids(&r["lanes"]);
    let was = boxes(&mut s, &r);
    assert_words("made", words(&s, lanes[0]), (QUARTER, 1.25, 0.5));
    let steps = snapshot(&s).undo_steps;
    rotate(&mut s, &[lanes[0]]);
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Rotate Lane Labels"));
    assert_words("turned", words(&s, lanes[0]), (0.0, 0.5, 1.25));
    assert_words("the other lane", words(&s, lanes[1]), (QUARTER, 1.25, 0.5));
    assert_eq!(structure(&mut s)["lanes"][0]["heading"], "left", "the title keeps its side");
    for (got, was) in boxes(&mut s, &r).into_iter().zip(&was) {
        assert_box("as before", got, *was);
    }
    rotate(&mut s, &[lanes[0]]);
    assert_words("back", words(&s, lanes[0]), (QUARTER, 1.25, 0.5));
    let frame = u32::try_from(r["frame"].as_u64().unwrap()).unwrap();
    rotate(&mut s, &[frame]);
    assert_words("both", words(&s, lanes[0]), (0.0, 0.5, 1.25));
    assert_words("both", words(&s, lanes[1]), (0.0, 0.5, 1.25));
    assert_box("the phase begins where it began", boxed(doc(&s), ids(&r["phases"])[0]), (0.75, 5.5, 10.75, 8.25));
}

#[test]
fn turned_words_stay_turned_through_right_to_left_a_wider_style_and_a_turn_of_the_lanes() {
    let (mut s, r) = titled();
    let lanes = ids(&r["lanes"]);
    rotate(&mut s, &lanes);
    run(&mut s, "swimlane.direction", json!({"direction": "right_to_left"}));
    assert_eq!(structure(&mut s)["lanes"][0]["heading"], "right");
    assert_words("from the right", words(&s, lanes[0]), (0.0, 0.5, 1.25));
    run(&mut s, "swimlane.direction", json!({"direction": "left_to_right"}));
    run(&mut s, "swimlane.style", json!({"style": "no-fill-3"}));
    assert_words("in a wider strip", words(&s, lanes[0]), (0.0, 0.6, 1.25));
    run(&mut s, "swimlane.orientation", json!({"orientation": "vertical"}));
    assert_eq!(structure(&mut s)["lanes"][0]["heading"], "top");
    let (angle, _, _) = words(&s, lanes[0]);
    assert!(near(angle, QUARTER), "words of standing lanes turned run up: {angle}");
    rotate(&mut s, &[lanes[0]]);
    let (angle, _, _) = words(&s, lanes[0]);
    assert!(near(angle, 0.0), "and back across: {angle}");
}

#[test]
fn a_lane_that_an_older_version_turned_gets_its_title_back_at_the_start() {
    let (mut s, r) = titled();
    let lanes = ids(&r["lanes"]);
    // What 0.3.0's Rotate Lane Label did: the strip across the top of the lane, as `container.heading` puts it.
    run(&mut s, "container.heading", json!({"ids": lanes, "side": "top"}));
    run(&mut s, "swimlane.resize", json!({"id": lanes[0], "size": 1.25}));
    let phase = ids(&r["phases"])[0];
    assert_box("no title at the lanes' start, so the phase begins at their edge", boxed(doc(&s), phase), (0.25, 5.5, 10.75, 8.25));
    rotate(&mut s, &lanes);
    assert_eq!(structure(&mut s)["lanes"][0]["heading"], "left");
    assert_words("along the lane", words(&s, lanes[0]), (QUARTER, 1.25, 0.5));
    assert_box("after the titles again", boxed(doc(&s), phase), (0.75, 5.5, 10.75, 8.25));
}
