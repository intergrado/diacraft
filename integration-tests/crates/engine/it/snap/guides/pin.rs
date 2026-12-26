//! A line guide's place in the Size & Position window: `guide.move` with a `pin` or an `orientation`, and the pin `guide.list` gives
//! (`docs/commands/page.md`, "Guides").

use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::draw::shapes::edit_foreign::Dir;
use crate::{Snapshot, blank_session, check_session, run, snapshot};

const QUARTER_TURN: f64 = std::f64::consts::FRAC_PI_2;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-9
}

fn guide(s: &mut Session, orientation: &str, at: f64) -> u32 {
    id_of(&run(s, "guide.add", json!({"page": 1, "orientation": orientation, "at": at})))
}

/// The entry of guide `id` in `guide.list`.
fn listed(s: &mut Session, id: u32) -> Value {
    let answer = run(s, "guide.list", json!({}));
    answer["guides"].as_array().unwrap().iter().find(|g| g["id"] == id).unwrap_or_else(|| panic!("no guide {id} in {answer}")).clone()
}

/// (`PinX`, `PinY`, `Angle`) of guide `id`, in drawing units and radians.
fn cells(s: &Session, id: u32) -> (f64, f64, f64) {
    (num(doc(s), id, "PinX"), num(doc(s), id, "PinY"), num(doc(s), id, "Angle"))
}

fn last(s: &Session) -> &str {
    s.history().and_then(|h| h.next_undo_label()).expect("an undo step")
}

fn steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

/// The session but for its journal: a refused or empty command is journaled all the same.
fn state(s: &Session) -> Snapshot {
    Snapshot { journal: Vec::new(), ..snapshot(s) }
}

fn refused(s: &mut Session, params: &Value, words: &str) {
    let before = state(s);
    let error = s.execute("guide.move", params).expect_err("the command is refused");
    assert!(error.to_string().contains(words), "{params}: {error}");
    assert_eq!(state(s), before, "{params}: nothing changes");
}

/// A rectangle 2 by 1 held to an upright guide at x 3 by its left edge. → (session, guide, rectangle).
fn held() -> (Session, u32, u32) {
    let mut s = blank_session();
    run(&mut s, "snap.set", json!({"grid": false, "ruler": false, "dynamic_grid": false}));
    let g = guide(&mut s, "vertical", 3.0);
    let a = drop_shape(&mut s, "rectangle", 6.0, 1.5);
    run(&mut s, "shape.size", json!({"ids": [a], "width": 2.0, "height": 1.0}));
    let moved = run(&mut s, "shape.move", json!({"ids": [a], "dx": -1.96, "dy": 0.0, "snap": true}));
    assert_eq!(moved["snap"]["held"], json!([a]), "{moved}");
    (s, g, a)
}

#[test]
fn a_typed_y_moves_a_level_guide_and_a_typed_x_an_upright_one() {
    let mut s = blank_session();
    let level = guide(&mut s, "horizontal", 5.171_875);
    let upright = guide(&mut s, "vertical", 4.0);
    let (before, was) = (steps(&s), doc(&s).clone());
    let answer = run(&mut s, "guide.move", json!({"id": level, "pin": {"y": 6.0}}));
    assert_eq!(answer["moved"], json!(true), "{answer}");
    assert!(near(cells(&s, level).1, 6.0), "{:?}", cells(&s, level));
    assert_eq!(listed(&mut s, level), json!({"id": level, "orientation": "horizontal", "at": 6.0, "pin": {"x": 0.0, "y": 6.0}}));
    assert_eq!((steps(&s), last(&s)), (before + 1, "Size & Position"), "one step");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &was, "one Undo");
    run(&mut s, "guide.move", json!({"id": upright, "pin": {"x": 3.0}}));
    assert!(near(cells(&s, upright).0, 3.0));
    assert_eq!(listed(&mut s, upright)["at"], json!(3.0));
    // The place it has already is no step.
    let kept = state(&s);
    assert_eq!(run(&mut s, "guide.move", json!({"id": upright, "pin": {"x": 3.0}}))["moved"], json!(false));
    assert_eq!(state(&s), kept);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn the_other_axis_writes_the_pin_and_moves_nothing_on_the_page() {
    let mut s = blank_session();
    let level = guide(&mut s, "horizontal", 5.171_875);
    let answer = run(&mut s, "guide.move", json!({"id": level, "pin": {"x": 4.078_125}}));
    assert_eq!(answer["moved"], json!(true), "{answer}");
    assert_eq!(listed(&mut s, level)["at"], json!(5.171_875), "the line stays");
    assert_eq!(listed(&mut s, level)["pin"], json!({"x": 4.078_125, "y": 5.171_875}));
    assert_eq!(last(&s), "Size & Position");
}

#[test]
fn horizontal_and_vertical_turn_the_guide_about_its_pin_and_rotated_writes_nothing() {
    let mut s = blank_session();
    let level = guide(&mut s, "horizontal", 5.171_875);
    run(&mut s, "guide.move", json!({"id": level, "pin": {"x": 4.078_125}}));
    let (was, before) = (doc(&s).clone(), steps(&s));
    let answer = run(&mut s, "guide.move", json!({"id": level, "orientation": "vertical"}));
    assert_eq!((answer["turned"].clone(), answer["released"].clone()), (json!(true), json!(0)), "{answer}");
    let (x, y, angle) = cells(&s, level);
    assert!(near(x, 4.078_125) && near(y, 5.171_875) && (angle - QUARTER_TURN).abs() < 1.0e-12, "{x} {y} {angle}");
    assert_eq!((listed(&mut s, level)["orientation"].clone(), steps(&s), last(&s)), (json!("vertical"), before + 1, "Size & Position"));
    // The orientation it has already is no step.
    let kept = state(&s);
    assert_eq!(run(&mut s, "guide.move", json!({"id": level, "orientation": "vertical"}))["turned"], json!(false));
    assert_eq!(state(&s), kept);
    run(&mut s, "guide.move", json!({"id": level, "orientation": "horizontal"}));
    assert!(near(cells(&s, level).2, 0.0));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &was);
    // Rotated, chosen while the list shows Horizontal, changes nothing and is a step all the same.
    let before = steps(&s);
    let answer = run(&mut s, "guide.move", json!({"id": level, "orientation": "rotated"}));
    assert_eq!(answer["turned"], json!(false), "{answer}");
    assert_eq!((doc(&s), steps(&s), last(&s)), (&was, before + 1, "Size & Position"));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_shape_held_to_a_guide_goes_with_it_and_is_let_go_by_a_turn() {
    let (mut s, g, a) = held();
    let corners = |s: &Session| shape_corners(doc(s), 1, a).unwrap();
    let same = |now: [(f64, f64); 4], was: [(f64, f64); 4]| now.iter().zip(&was).all(|(n, w)| near(n.0, w.0) && near(n.1, w.1));
    run(&mut s, "guide.move", json!({"id": g, "pin": {"x": 5.0}}));
    assert!(near(corners(&s)[0].0, 5.0), "the rectangle goes with its guide: {:?}", corners(&s));
    let stood = corners(&s);
    let answer = run(&mut s, "guide.move", json!({"id": g, "orientation": "horizontal"}));
    assert_eq!((answer["turned"].clone(), answer["released"].clone()), (json!(true), json!(1)), "{answer}");
    assert_eq!(answer["notes"], json!(["1 shape held to the guide was let go where it stands"]));
    assert!(same(corners(&s), stood), "let go where it stands: {:?}", corners(&s));
    assert!(doc(&s).page(1).unwrap().connects.iter().all(|c| c.to_sheet != g), "no row names the guide");
    run(&mut s, "guide.move", json!({"id": g, "pin": {"y": 7.0}}));
    assert!(same(corners(&s), stood), "and stays when the guide moves: {:?}", corners(&s));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_locked_guide_does_not_move_along_its_locked_axis() {
    let mut s = blank_session();
    let level = guide(&mut s, "horizontal", 2.0);
    run(&mut s, "sheet.set_cell", json!({"id": level, "cell": "LockMoveY", "formula": "1"}));
    refused(&mut s, &json!({"id": level, "pin": {"y": 3.0}}), "locked against moving up and down");
    assert_eq!(run(&mut s, "guide.move", json!({"id": level, "pin": {"x": 1.0}}))["moved"], json!(true), "x is free");
    let answer = run(&mut s, "guide.move", json!({"id": level, "pin": {"x": 2.0, "y": 3.0}}));
    assert_eq!((answer["moved"].clone(), answer["locked"].clone()), (json!(true), json!([level])), "{answer}");
    assert!(answer["says"].as_str().is_some_and(|says| says.contains("up and down")), "{answer}");
    assert_eq!(listed(&mut s, level)["pin"], json!({"x": 2.0, "y": 2.0}));
}

#[test]
fn a_typed_place_is_not_written_over_a_guide_that_follows_others() {
    let mut s = blank_session();
    let (a, b, c) = (guide(&mut s, "vertical", 1.5), guide(&mut s, "vertical", 3.5), guide(&mut s, "vertical", 6.5));
    let formula = format!("Sheet.{a}!PinX+0.4*(Sheet.{c}!PinX-Sheet.{a}!PinX)");
    run(&mut s, "sheet.set_cell", json!({"id": b, "cell": "PinX", "formula": formula}));
    refused(&mut s, &json!({"id": b, "pin": {"x": 4.0}}), "follows other guides by a formula");
    // Its free axis is written, and the outer guides move it as before.
    assert_eq!(run(&mut s, "guide.move", json!({"id": b, "pin": {"y": 1.0}}))["moved"], json!(true));
    run(&mut s, "guide.move", json!({"id": c, "pin": {"x": 7.5}}));
    assert!(near(cells(&s, b).0, 3.9), "{:?}", cells(&s, b));
}

#[test]
fn a_typed_place_is_in_paper_inches_on_a_page_with_a_drawing_scale() {
    let mut s = blank_session();
    run(&mut s, "page.scale", json!({"preset": "metric_1_100"}));
    let upright = guide(&mut s, "vertical", 2.0);
    run(&mut s, "guide.move", json!({"id": upright, "pin": {"x": 3.0}}));
    assert_eq!(listed(&mut s, upright)["pin"]["x"], json!(3.0));
    assert!(near(cells(&s, upright).0, 300.0), "{:?}", cells(&s, upright));
}

#[test]
fn guides_read_from_a_file_take_a_typed_place() {
    for extension in ["vsdx", "odg"] {
        let dir = Dir::new();
        let path = dir.path(&format!("guides.{extension}"));
        let mut s = blank_session();
        guide(&mut s, "horizontal", 5.0);
        guide(&mut s, "vertical", 4.0);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({"path": path}));
        let page = t.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id;
        let read = run(&mut t, "guide.list", json!({"page": page}))["guides"].clone();
        let find = |orientation: &str| {
            u32::try_from(read.as_array().unwrap().iter().find(|g| g["orientation"] == orientation).unwrap()["id"].as_u64().unwrap()).unwrap()
        };
        let (level, upright) = (find("horizontal"), find("vertical"));
        for (id, pin) in [(level, json!({"y": 6.0})), (upright, json!({"x": 3.0}))] {
            assert_eq!(run(&mut t, "guide.move", json!({"page": page, "id": id, "pin": pin}))["moved"], json!(true), "{extension}");
        }
        run(&mut t, "file.save", json!({}));
        let mut u = Session::isolated();
        run(&mut u, "file.open", json!({"path": path}));
        let page = u.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id;
        let again = run(&mut u, "guide.list", json!({"page": page}));
        let mut places: Vec<(String, f64)> =
            again["guides"].as_array().unwrap().iter().map(|g| (g["orientation"].as_str().unwrap().to_owned(), g["at"].as_f64().unwrap())).collect();
        places.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(places.len(), 2, "{extension}: {again}");
        assert!(places[0].0 == "horizontal" && (places[0].1 - 6.0).abs() < 1.0e-6, "{extension}: {again}");
        assert!(places[1].0 == "vertical" && (places[1].1 - 3.0).abs() < 1.0e-6, "{extension}: {again}");
    }
}

#[test]
fn a_bad_pin_or_orientation_is_refused_in_words_and_changes_nothing() {
    let mut s = blank_session();
    let level = guide(&mut s, "horizontal", 2.0);
    let point = id_of(&run(&mut s, "guide.add", json!({"page": 1, "x": 1.0, "y": 1.0})));
    for (params, words) in [
        (json!({"id": point, "pin": {"x": 2.0}}), "is a guide point"),
        (json!({"id": point, "orientation": "vertical"}), "is a guide point"),
        (json!({"id": level, "pin": {}}), "needs `x`, `y` or both"),
        (json!({"id": level, "pin": 3}), "must be an object"),
        (json!({"id": level, "pin": {"z": 1}}), "unknown key"),
        (json!({"id": level, "pin": {"x": 1e300}}), "within"),
        (json!({"id": level, "pin": {"y": 1}, "at": 1}), "give `pin` or `orientation`"),
        (json!({"id": level, "pin": {"y": 1}, "orientation": "vertical"}), "give `pin` or `orientation`"),
        (json!({"id": level, "orientation": "diagonal"}), "`orientation` must be"),
        (json!({"ids": [level], "dx": 1, "pin": {"y": 1}}), "none of"),
        (json!({"id": 999, "pin": {"y": 1}}), "no guide"),
    ] {
        refused(&mut s, &params, words);
    }
}
