//! Turned and flipped shapes on a guide (vectors): a level or an upright guide holds one by the box that the snap aligns
//! it by, and the pins of a turned one follow their alignment cells by fixed lengths, worked out once. Lengths are paper inches, which are the drawing units of these pages.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run};

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// The drawing as it is, to compare with what an Undo brings back.
fn drawing(s: &Session) -> Document {
    s.document().unwrap().clone()
}

fn first_page(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id
}

fn value(s: &Session, id: u32, name: &str) -> f64 {
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(first_page(s)), id).unwrap());
    Resolver::new(doc).resolve(&sheet, &CellAddr::direct(name)).and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
}

fn formula(s: &Session, id: u32, name: &str) -> Option<String> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(first_page(s)), id).unwrap();
    doc.shape(&at).unwrap().sheet.cell(name).and_then(|c| c.formula.text()).map(str::to_owned)
}

fn pin(s: &Session, id: u32) -> (f64, f64) {
    (value(s, id, "PinX"), value(s, id, "PinY"))
}

fn near_p(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
}

/// The alignment cells that hold shape `id` by a row, each with its part.
fn glued(s: &Session, id: u32) -> Vec<(String, u32)> {
    let page = s.document().unwrap().page(first_page(s)).unwrap();
    page.connects.iter().filter(|c| c.from_sheet == id).map(|c| (c.from_cell.as_deref().unwrap_or("").to_owned(), c.from_part.unwrap_or(0))).collect()
}

/// The fixed length of the pin `name`, which is `cell` and that length in drawing units.
fn length_after(s: &Session, id: u32, name: &str, cell: &str) -> f64 {
    let text = formula(s, id, name).unwrap_or_default();
    let length = text.strip_prefix(cell).and_then(|rest| rest.strip_suffix(" DL")).unwrap_or_else(|| panic!("{name} is {text:?}"));
    length.parse().unwrap()
}

/// A page where only guides pull, with an upright guide at x 3.
fn upright_guide() -> (Session, u32) {
    let mut s = blank_session();
    run(&mut s, "snap.set", json!({"grid": false, "ruler": false, "dynamic_grid": false, "alignment_box": false}));
    let g = id_of(&run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 3.0})));
    (s, g)
}

/// A shape of `master`, `size` big and turned by `angle` degrees, with its pin at (9, 2).
fn turned(s: &mut Session, master: &str, size: (f64, f64), angle: f64) -> u32 {
    let id = id_of(&run(s, "shape.drop", json!({"master": master, "page": 1, "x": 9.0, "y": 2.0})));
    run(s, "shape.size", json!({"ids": [id], "width": size.0, "height": size.1}));
    run(s, "shape.rotate", json!({"ids": [id], "angle": angle}));
    run(s, "shape.place", json!({"ids": [id], "x": 9.0, "y": 2.0}));
    id
}

/// Lets shape `id` go with its pin 0.03 right of (`x`, 2), where the guide pulls it to `x`.
fn let_go(s: &mut Session, id: u32, x: f64) {
    let from = pin(s, id);
    let answer = run(s, "shape.move", json!({"ids": [id], "dx": x + 0.03 - from.0, "dy": 0.0, "snap": true}));
    assert_eq!(answer["snap"]["held"], json!([id]), "{answer}");
    assert!((pin(s, id).0 - x).abs() < 1.0e-6, "{:?} for {x}: {answer}", pin(s, id));
}

/// A rectangle of 2 by 1, turned by 90 degrees and held by its right side with its pin at (2.5, 2). → (session, guide, rectangle).
fn held_on_its_side() -> (Session, u32, u32) {
    let (mut s, g) = upright_guide();
    let id = turned(&mut s, "legacy.rectangle", (2.0, 1.0), 90.0);
    let_go(&mut s, id, 2.5);
    (s, g, id)
}

/// The rectangle of [`held_on_its_side`] with no turn, held with its pin at (`x`, 2). → (session, guide, rectangle).
fn held_level(x: f64) -> (Session, u32, u32) {
    let (mut s, g) = upright_guide();
    let id = turned(&mut s, "legacy.rectangle", (2.0, 1.0), 0.0);
    let_go(&mut s, id, x);
    (s, g, id)
}

/// Where the right side of shape `id` stands, as the snap takes its box.
fn right_side(s: &Session, id: u32) -> f64 {
    diacraft_engine::snap::box_of(s.document().unwrap(), first_page(s), &[id]).unwrap().x1
}

/// A square 1 by 1, turned by 30 degrees and held by its left corner. → (session, guide, square).
fn square_on_its_corner() -> (Session, u32, u32) {
    let (mut s, g) = upright_guide();
    let id = turned(&mut s, "legacy.rectangle", (1.0, 1.0), 30.0);
    let_go(&mut s, id, 3.683_012_7);
    (s, g, id)
}

#[test]
fn a_quarter_turned_shape_is_held_by_its_side_and_follows_the_guide() {
    let (mut s, g) = upright_guide();
    let id = turned(&mut s, "legacy.rectangle", (2.0, 1.0), 90.0);
    let_go(&mut s, id, 3.5);
    let through = |f: &str| Some(format!("{f}(Sheet.{g}!PinX,Sheet.{g}!PinY,Sheet.{g}!Angle,3.5 DL,2 DL,Sheet.{g}!Angle+90 deg)"));
    assert_eq!((formula(&s, id, "AlignLeft"), formula(&s, id, "AlignMiddle")), (through("INTERSECTX"), through("INTERSECTY")));
    assert_eq!((formula(&s, id, "PinX").as_deref(), formula(&s, id, "PinY").as_deref()), (Some("AlignLeft+0.5 DL"), Some("AlignMiddle+0 DL")));
    for name in ["AlignCenter", "AlignRight", "AlignTop", "AlignBottom"] {
        assert_eq!(formula(&s, id, name).as_deref(), Some("_MARKER(1)"), "{name}");
    }
    assert_eq!(glued(&s, id), vec![("AlignLeft".to_owned(), 1)]);
    run(&mut s, "guide.move", json!({"id": g, "at": 5.0}));
    assert!(near_p(pin(&s, id), (5.5, 2.0)), "{:?}", pin(&s, id));
    // By its right side, the pin lies on the other side of the cell.
    let other = turned(&mut s, "legacy.rectangle", (2.0, 1.0), 90.0);
    let_go(&mut s, other, 4.5);
    assert_eq!((glued(&s, other), formula(&s, other, "PinX").as_deref()), (vec![("AlignRight".to_owned(), 3)], Some("AlignRight-0.5 DL")));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_shape_on_its_corner_is_held_by_the_box_it_aligns_by() {
    let (mut s, g, id) = square_on_its_corner();
    assert!((length_after(&s, id, "PinX", "AlignLeft") - 0.683_012_7).abs() < 1.0e-6);
    run(&mut s, "guide.move", json!({"id": g, "at": 5.0}));
    assert!(near_p(pin(&s, id), (5.683_012_7, 2.0)), "{:?}", pin(&s, id));
    // An ellipse is held by the box round its path, not round its corners.
    let (mut s, _) = upright_guide();
    let round = turned(&mut s, "legacy.ellipse", (2.0, 1.0), 30.0);
    let_go(&mut s, round, 3.901_387_8);
    assert!((length_after(&s, round, "PinX", "AlignLeft") - 0.901_387_8).abs() < 1.0e-6);
}

#[test]
fn a_half_turn_and_any_other_take_the_length_wherever_the_local_pin_is() {
    // (b) and (c): the pin stands left of the held side by the length, and on it with the local pin at the left end of a half turned shape.
    for (angle, loc, x, length) in [(30.0, 1.0, 1.883_974_6, -1.116_025_4), (180.0, 1.0, 2.0, -1.0), (180.0, 0.0, 3.0, 0.0)] {
        let (mut s, g) = upright_guide();
        let id = turned(&mut s, "legacy.rectangle", (2.0, 1.0), angle);
        run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "LocPinX", "formula": loc.to_string()}));
        let_go(&mut s, id, x);
        assert_eq!(glued(&s, id), vec![("AlignRight".to_owned(), 3)], "{angle} {loc}");
        assert!((length_after(&s, id, "PinX", "AlignRight") - length).abs() < 1.0e-6, "{angle} {loc}: {:?}", formula(&s, id, "PinX"));
        run(&mut s, "guide.move", json!({"id": g, "at": 4.0}));
        assert!(near_p(pin(&s, id), (x + 1.0, 2.0)), "{angle} {loc}: {:?}", pin(&s, id));
    }
}

/// A rectangle 2 by 1 with its local pin at `loc`, flipped along `axis`, with its pin at (9, 2).
fn flipped(s: &mut Session, loc: (f64, f64), axis: &str) -> u32 {
    let id = turned(s, "legacy.rectangle", (2.0, 1.0), 0.0);
    for (cell, at) in [("LocPinX", loc.0), ("LocPinY", loc.1)] {
        run(s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": at.to_string()}));
    }
    run(s, "shape.flip", json!({"ids": [id], "axis": axis}));
    run(s, "shape.place", json!({"ids": [id], "x": 9.0, "y": 2.0}));
    id
}

#[test]
fn a_flipped_shape_with_no_turn_keeps_its_size_in_the_pins_with_the_signs_turned_round() {
    // E: the local pin and the side held, where the pin comes to, and its formula.
    let cases = [
        (1.0, "AlignRight", 2.0, "AlignRight-LocPinX"),
        (0.0, "AlignRight", 3.0, "AlignRight-LocPinX"),
        (1.0, "AlignLeft", 4.0, "AlignLeft-LocPinX+Width"),
        (0.0, "AlignLeft", 5.0, "AlignLeft-LocPinX+Width"),
        (0.0, "AlignCenter", 4.0, "AlignCenter-LocPinX+Width/2"),
    ];
    for (loc, held, x, wanted) in cases {
        let (mut s, g) = upright_guide();
        let id = flipped(&mut s, (loc, 0.5), "horizontal");
        let_go(&mut s, id, x);
        assert_eq!((glued(&s, id)[0].0.as_str(), glued(&s, id).len()), (held, 1), "{held} {loc}");
        assert_eq!(formula(&s, id, "PinX").as_deref(), Some(wanted), "{held} {loc}");
        assert_eq!(formula(&s, id, "PinY").as_deref(), Some("LocPinY+AlignMiddle-Height/2"), "{held} {loc}: no flip on this axis");
        run(&mut s, "guide.move", json!({"id": g, "at": 4.0}));
        assert!(near_p(pin(&s, id), (x + 1.0, 2.0)), "{held} {loc}: {:?}", pin(&s, id));
        // A turn takes the row, as of any shape that was not turned when it was held.
        run(&mut s, "shape.rotate", json!({"ids": [id], "angle": 90.0}));
        assert_eq!((glued(&s, id).len(), formula(&s, id, "PinX").as_deref()), (0, Some(wanted)), "{held} {loc}");
        assert_eq!(check_session(&s), Ok(()), "{held} {loc}");
    }
}

#[test]
fn a_shape_flipped_top_to_bottom_on_a_level_guide_has_the_same_forms_up_and_down() {
    // (f), with a level guide at y 4 and the local pin a quarter inch up.
    for (held, y, wanted) in [("AlignTop", 3.75, "AlignTop-LocPinY"), ("AlignBottom", 4.75, "AlignBottom-LocPinY+Height")] {
        let (mut s, _) = upright_guide();
        let level = id_of(&run(&mut s, "guide.add", json!({"page": 1, "orientation": "horizontal", "at": 4.0})));
        let id = flipped(&mut s, (1.0, 0.25), "vertical");
        run(&mut s, "shape.move", json!({"ids": [id], "dx": 0.0, "dy": y + 0.03 - 2.0, "snap": true}));
        assert_eq!((glued(&s, id)[0].0.as_str(), glued(&s, id).len()), (held, 1));
        assert_eq!((formula(&s, id, "PinY").as_deref(), formula(&s, id, "PinX").as_deref()), (Some(wanted), Some("LocPinX+AlignCenter-Width/2")));
        assert!(near_p(pin(&s, id), (9.0, y)), "{held}: {:?}", pin(&s, id));
        run(&mut s, "guide.move", json!({"id": level, "at": 5.0}));
        assert!(near_p(pin(&s, id), (9.0, y + 1.0)), "{held}: {:?}", pin(&s, id));
    }
    // Flipped both ways, both pins have the forms turned round.
    let (mut s, _) = upright_guide();
    let id = flipped(&mut s, (0.0, 0.25), "horizontal");
    run(&mut s, "shape.flip", json!({"ids": [id], "axis": "vertical"}));
    let_go(&mut s, id, 5.0);
    let pins = ["PinX", "PinY"].map(|name| formula(&s, id, name));
    assert_eq!(pins, ["AlignLeft-LocPinX+Width", "AlignMiddle-LocPinY+Height/2"].map(|text| Some(text.to_owned())));
}

#[test]
fn a_flip_of_a_held_shape_writes_the_hold_again_while_its_side_is_on_the_guide() {
    let (mut s, g, id) = held_level(4.0);
    let before = drawing(&s);
    run(&mut s, "shape.flip", json!({"ids": [id], "axis": "horizontal"}));
    assert_eq!((glued(&s, id).len(), formula(&s, id, "PinX").as_deref()), (1, Some("AlignLeft-LocPinX+Width")));
    assert!(near_p(pin(&s, id), (4.0, 2.0)), "{:?}", pin(&s, id));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(drawing(&s), before);
    // With the local pin at its left end the flip carries the pin to the other side, from x 3 to x 5.
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "LocPinX", "formula": "0"}));
    assert!(near_p(pin(&s, id), (3.0, 2.0)) && glued(&s, id).len() == 1, "{:?}", pin(&s, id));
    let pinned = drawing(&s);
    run(&mut s, "shape.flip", json!({"ids": [id], "axis": "horizontal"}));
    assert_eq!((glued(&s, id).len(), formula(&s, id, "PinX").as_deref()), (1, Some("AlignLeft-LocPinX+Width")));
    assert!(near_p(pin(&s, id), (5.0, 2.0)), "{:?}", pin(&s, id));
    run(&mut s, "guide.move", json!({"id": g, "at": 4.0}));
    assert!(near_p(pin(&s, id), (6.0, 2.0)), "{:?}", pin(&s, id));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(drawing(&s), pinned);
    // A flip written as a cell leaves the pin, so the shape comes to lie from x 1 to x 3: its left side is off the guide.
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "FlipX", "formula": "1"}));
    assert!(glued(&s, id).is_empty() && formula(&s, id, "AlignLeft").is_none(), "{:?}", formula(&s, id, "AlignLeft"));
    assert!(near_p(pin(&s, id), (3.0, 2.0)) && (right_side(&s, id) - 3.0).abs() < 1.0e-6, "{:?}", pin(&s, id));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_new_size_leaves_the_pin_the_lengths_and_the_row_as_they_are() {
    let (mut s, g, id) = held_on_its_side();
    let pins = |s: &Session| (formula(s, id, "PinX"), formula(s, id, "PinY"));
    let (held, row) = (pins(&s), glued(&s, id));
    assert_eq!((held.0.as_deref(), row.clone()), (Some("AlignRight-0.5 DL"), vec![("AlignRight".to_owned(), 3)]));
    // The width lies along the guide, and the height across it: the right side comes to stand past the guide.
    for (size, side) in [(json!({"ids": [id], "width": 3.0}), 3.0), (json!({"ids": [id], "height": 1.5}), 3.25)] {
        let before = drawing(&s);
        run(&mut s, "shape.size", size.clone());
        assert_eq!((pins(&s), glued(&s, id)), (held.clone(), row.clone()), "{size}");
        assert!(near_p(pin(&s, id), (2.5, 2.0)) && (right_side(&s, id) - side).abs() < 1.0e-6, "{size}: {:?} to {}", pin(&s, id), right_side(&s, id));
        let sized = drawing(&s);
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(drawing(&s), before, "{size}: one Undo");
        run(&mut s, "edit.redo", json!({}));
        assert_eq!(drawing(&s), sized, "{size}");
    }
    run(&mut s, "guide.move", json!({"id": g, "at": 4.0}));
    assert!(near_p(pin(&s, id), (3.5, 2.0)), "it goes along: {:?}", pin(&s, id));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_nudge_along_the_guide_keeps_a_hold_whose_side_is_on_it_and_ends_one_whose_side_is_not() {
    for (size, held) in [(json!({"width": 3.0}), true), (json!({"height": 1.5}), false)] {
        let (mut s, g, id) = held_on_its_side();
        let mut sized = size.clone();
        sized["ids"] = json!([id]);
        run(&mut s, "shape.size", sized);
        run(&mut s, "shape.move", json!({"ids": [id], "dx": 0.0, "dy": 0.5}));
        assert!(near_p(pin(&s, id), (2.5, 2.5)), "{size}: it stands where the nudge puts it: {:?}", pin(&s, id));
        assert_eq!((glued(&s, id).len(), formula(&s, id, "AlignRight").is_some()), (usize::from(held), held), "{size}");
        run(&mut s, "guide.move", json!({"id": g, "at": 4.0}));
        assert!(near_p(pin(&s, id), (if held { 3.5 } else { 2.5 }, 2.5)), "{size}: {:?}", pin(&s, id));
        assert_eq!(check_session(&s), Ok(()), "{size}");
    }
}

#[test]
fn a_further_turn_leaves_the_pin_the_lengths_and_the_row_as_they_are() {
    // Sized to 3 by 1.5 first, then turned to 105 degrees, and at last back to none.
    let (mut s, g, id) = held_on_its_side();
    run(&mut s, "shape.size", json!({"ids": [id], "width": 3.0, "height": 1.5}));
    for (angle, side) in [(105.0, 3.612_672_9), (0.0, 4.0)] {
        run(&mut s, "shape.rotate", json!({"ids": [id], "angle": angle}));
        assert_eq!((formula(&s, id, "PinX").as_deref(), glued(&s, id).len()), (Some("AlignRight-0.5 DL"), 1), "{angle}");
        assert!(
            near_p(pin(&s, id), (2.5, 2.0)) && (right_side(&s, id) - side).abs() < 1.0e-6,
            "{angle}: {:?} to {}",
            pin(&s, id),
            right_side(&s, id)
        );
    }
    run(&mut s, "guide.move", json!({"id": g, "at": 4.0}));
    assert!(near_p(pin(&s, id), (3.5, 2.0)), "it goes along: {:?}", pin(&s, id));
    // A move along the guide judges the side, which is not on the guide.
    run(&mut s, "shape.move", json!({"ids": [id], "dx": 0.0, "dy": 0.5}));
    assert!(glued(&s, id).is_empty() && near_p(pin(&s, id), (3.5, 2.5)), "{:?}", pin(&s, id));
    // Held by its middle, the hold is as good after any turn.
    let (mut s, g) = upright_guide();
    let id = turned(&mut s, "legacy.rectangle", (1.0, 1.0), 30.0);
    let_go(&mut s, id, 3.0);
    run(&mut s, "shape.rotate", json!({"ids": [id], "angle": 45.0}));
    assert_eq!((glued(&s, id), formula(&s, id, "PinX").as_deref()), (vec![("AlignCenter".to_owned(), 2)], Some("AlignCenter+0 DL")));
    run(&mut s, "guide.move", json!({"id": g, "at": 4.0}));
    assert!(near_p(pin(&s, id), (4.0, 2.0)));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_shape_turned_after_it_was_held_loses_its_row_and_still_follows_the_guide() {
    // Held by its left side and by its middle, which still lies on the guide after the turn: the row goes all the same.
    for (at, held, pin_x) in [(4.0, "AlignLeft", "LocPinX+AlignLeft"), (3.0, "AlignCenter", "LocPinX+AlignCenter-Width/2")] {
        for angle in [90.0, 30.0, 180.0] {
            let what = format!("{held} turned by {angle}");
            let (mut s, g, id) = held_level(at);
            assert_eq!((glued(&s, id)[0].0.as_str(), glued(&s, id).len()), (held, 1), "{what}");
            let before = drawing(&s);
            let formulas = |s: &Session| ["PinX", "PinY", held, "AlignMiddle"].map(|name| formula(s, id, name));
            let cells = formulas(&s);
            assert_eq!(cells[0].as_deref(), Some(pin_x), "{what}");
            // A turn back does not bring the row back.
            for turn in [angle, 0.0] {
                run(&mut s, "shape.rotate", json!({"ids": [id], "angle": turn}));
                assert!(glued(&s, id).is_empty(), "{what}: {turn}");
                assert_eq!(formulas(&s), cells, "{what}: {turn}");
                assert!(near_p(pin(&s, id), (at, 2.0)), "{what}: {:?}", pin(&s, id));
            }
            run(&mut s, "edit.undo", json!({}));
            run(&mut s, "guide.move", json!({"id": g, "at": 5.0}));
            assert!(near_p(pin(&s, id), (at + 2.0, 2.0)), "{what}: {:?}", pin(&s, id));
            // The guide goes: the shape stays, and no cell names the guide.
            run(&mut s, "guide.delete", json!({"id": g}));
            assert!(near_p(pin(&s, id), (at + 2.0, 2.0)), "{what}: {:?}", pin(&s, id));
            assert!([held, "AlignMiddle", "PinX", "PinY"].iter().all(|name| !formula(&s, id, name).is_some_and(|f| f.contains("Sheet."))), "{what}");
            assert_eq!(check_session(&s), Ok(()), "{what}");
            for _ in 0..3 {
                run(&mut s, "edit.undo", json!({}));
            }
            assert_eq!(drawing(&s), before, "{what}: each is one step");
        }
    }
}

#[test]
fn a_move_ends_the_following_with_no_row_and_a_drag_back_holds_the_shape_as_a_turned_one() {
    let (mut s, g, id) = held_level(4.0);
    run(&mut s, "shape.rotate", json!({"ids": [id], "angle": 90.0}));
    run(&mut s, "shape.move", json!({"ids": [id], "dx": 0.0, "dy": 0.5}));
    assert!(near_p(pin(&s, id), (4.0, 2.5)), "{:?}", pin(&s, id));
    run(&mut s, "guide.move", json!({"id": g, "at": 5.0}));
    assert!(near_p(pin(&s, id), (4.0, 2.5)), "it follows no more: {:?}", pin(&s, id));
    let_go(&mut s, id, 4.5);
    assert_eq!((glued(&s, id), formula(&s, id, "PinX").as_deref()), (vec![("AlignRight".to_owned(), 3)], Some("AlignRight-0.5 DL")));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_turn_takes_both_rows_of_a_crossing_and_of_a_guide_point_and_the_shape_follows_on() {
    let (mut s, g) = upright_guide();
    let level = id_of(&run(&mut s, "guide.add", json!({"page": 1, "orientation": "horizontal", "at": 5.0})));
    let id = turned(&mut s, "legacy.rectangle", (2.0, 1.0), 0.0);
    run(&mut s, "shape.move", json!({"ids": [id], "dx": -5.0, "dy": 3.52, "snap": true}));
    assert!(near_p(pin(&s, id), (4.0, 5.5)) && glued(&s, id).len() == 2, "{:?}", pin(&s, id));
    run(&mut s, "shape.rotate", json!({"ids": [id], "angle": 90.0}));
    assert!(glued(&s, id).is_empty());
    run(&mut s, "guide.move", json!({"id": level, "at": 6.0}));
    run(&mut s, "guide.move", json!({"id": g, "at": 2.0}));
    assert!(near_p(pin(&s, id), (3.0, 6.5)), "{:?}", pin(&s, id));
    // It has no row that says what holds it, so a guide of the two that goes lets it go whole.
    run(&mut s, "guide.delete", json!({"id": level}));
    run(&mut s, "guide.move", json!({"id": g, "at": 1.0}));
    assert!(near_p(pin(&s, id), (3.0, 6.5)), "it stays: {:?}", pin(&s, id));
    let point = id_of(&run(&mut s, "guide.add", json!({"page": 1, "x": 6.0, "y": 8.0})));
    let other = turned(&mut s, "legacy.rectangle", (2.0, 1.0), 0.0);
    run(&mut s, "shape.move", json!({"ids": [other], "dx": -2.98, "dy": 6.02, "snap": true}));
    assert!(near_p(pin(&s, other), (6.0, 8.0)) && glued(&s, other).len() == 2, "{:?}", pin(&s, other));
    run(&mut s, "shape.rotate", json!({"ids": [other], "angle": 30.0}));
    assert!(glued(&s, other).is_empty());
    run(&mut s, "guide.move", json!({"id": point, "x": 5.0, "y": 7.0}));
    assert!(near_p(pin(&s, other), (5.0, 7.0)), "{:?}", pin(&s, other));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_turned_shape_on_a_crossing_is_held_by_the_upright_guide_alone() {
    // G: the upper right corner on the crossing of the upright guide with a level one at y 3.
    let on_the_crossing = |id_of_shape: &dyn Fn(&mut Session) -> u32| {
        let (mut s, g) = upright_guide();
        let level = id_of(&run(&mut s, "guide.add", json!({"page": 1, "orientation": "horizontal", "at": 3.0})));
        let id = id_of_shape(&mut s);
        (s, g, level, id)
    };
    let (mut s, g, level, id) = on_the_crossing(&|s| turned(s, "legacy.rectangle", (2.0, 1.0), 90.0));
    let answer = run(&mut s, "shape.move", json!({"ids": [id], "dx": 2.53 - 9.0, "dy": 0.03, "snap": true}));
    assert_eq!(answer["snap"]["held"], json!([id]), "{answer}");
    assert!(near_p(pin(&s, id), (2.5, 2.0)), "both pull it: {:?}", pin(&s, id));
    assert_eq!(glued(&s, id), vec![("AlignRight".to_owned(), 3)]);
    let through = |f: &str| Some(format!("{f}(Sheet.{g}!PinX,Sheet.{g}!PinY,Sheet.{g}!Angle,2.5 DL,2 DL,Sheet.{g}!Angle+90 deg)"));
    assert_eq!((formula(&s, id, "AlignRight"), formula(&s, id, "AlignMiddle")), (through("INTERSECTX"), through("INTERSECTY")));
    assert_eq!((formula(&s, id, "PinX").as_deref(), formula(&s, id, "PinY").as_deref()), (Some("AlignRight-0.5 DL"), Some("AlignMiddle+0 DL")));
    run(&mut s, "guide.move", json!({"id": level, "at": 4.0}));
    assert!(near_p(pin(&s, id), (2.5, 2.0)), "the level guide does not hold it: {:?}", pin(&s, id));
    run(&mut s, "guide.move", json!({"id": g, "at": 4.0}));
    assert!(near_p(pin(&s, id), (3.5, 2.0)), "{:?}", pin(&s, id));
    assert_eq!(check_session(&s), Ok(()));
    // One that is flipped and not turned is held by both, as one that is not flipped is.
    let (mut s, g, level, id) = on_the_crossing(&|s| flipped(s, (1.0, 0.5), "horizontal"));
    run(&mut s, "shape.move", json!({"ids": [id], "dx": 2.03 - 9.0, "dy": 0.53, "snap": true}));
    assert_eq!(glued(&s, id).len(), 2, "{:?}", pin(&s, id));
    run(&mut s, "guide.move", json!({"id": level, "at": 4.0}));
    run(&mut s, "guide.move", json!({"id": g, "at": 4.0}));
    assert!(near_p(pin(&s, id), (3.0, 3.5)), "{:?}", pin(&s, id));
}

#[test]
fn a_guide_point_holds_a_turned_shape_on_both_axes() {
    let (mut s, _) = upright_guide();
    let point = id_of(&run(&mut s, "guide.add", json!({"page": 1, "x": 6.0, "y": 8.0})));
    let id = turned(&mut s, "legacy.rectangle", (2.0, 1.0), 90.0);
    run(&mut s, "shape.move", json!({"ids": [id], "dx": -2.48, "dy": 5.02, "snap": true}));
    // Its upper left corner is on the point.
    assert!(near_p(pin(&s, id), (6.5, 7.0)), "{:?}", pin(&s, id));
    let mut rows = glued(&s, id);
    rows.sort_unstable();
    assert_eq!(rows, vec![("AlignLeft".to_owned(), 1), ("AlignTop".to_owned(), 6)]);
    assert_eq!((formula(&s, id, "PinX").as_deref(), formula(&s, id, "PinY").as_deref()), (Some("AlignLeft+0.5 DL"), Some("AlignTop-1 DL")));
    run(&mut s, "guide.move", json!({"id": point, "x": 5.0, "y": 9.0}));
    assert!(near_p(pin(&s, id), (5.5, 8.0)), "{:?}", pin(&s, id));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn every_format_keeps_the_hold_of_a_turned_shape_and_the_following_of_one_turned_later() {
    for extension in ["vsdx", "diacraft", "odg"] {
        let turned_later = || {
            let (mut s, g, id) = held_level(4.0);
            run(&mut s, "shape.rotate", json!({"ids": [id], "angle": 30.0}));
            (s, g, id)
        };
        for (n, ((mut s, g, id), rows, to)) in [(square_on_its_corner(), 1, 5.683_012_7), (turned_later(), 0, 6.0)].into_iter().enumerate() {
            let dir = Dir::new();
            let path = dir.path(&format!("turned{n}.{extension}"));
            run(&mut s, "file.save_as", json!({"path": path}));
            let mut t = Session::isolated();
            run(&mut t, "file.open", json!({"path": path}));
            assert_eq!(glued(&t, id).len(), rows, "{extension} {n}");
            let page = first_page(&t);
            run(&mut t, "guide.move", json!({"page": page, "id": g, "at": 5.0}));
            let at = pin(&t, id);
            assert!((at.0 - to).abs() < 1.0e-3 && (at.1 - 2.0).abs() < 1.0e-3, "{extension} {n}: {at:?}");
            assert_eq!(check_session(&t), Ok(()), "{extension} {n}");
        }
    }
}

#[test]
fn a_page_that_grows_carries_a_turned_held_shape_with_its_guide() {
    let (mut s, g, id) = square_on_its_corner();
    let free = turned(&mut s, "legacy.rectangle", (1.0, 1.0), 0.0);
    run(&mut s, "page.auto_size", json!({"on": true}));
    run(&mut s, "shape.move", json!({"ids": [free], "dx": -10.0, "dy": 0.0}));
    let shift = value(&s, g, "PinX") - 3.0;
    assert!(shift > 1.0, "the page grew on the left: {shift}");
    assert!(near_p(pin(&s, id), (3.683_012_7 + shift, 2.0)) && glued(&s, id).len() == 1, "{:?}", pin(&s, id));
    run(&mut s, "guide.move", json!({"id": g, "at": 4.0 + shift}));
    assert!(near_p(pin(&s, id), (4.683_012_7 + shift, 2.0)));
}

#[test]
fn a_page_that_grows_carries_a_shape_that_follows_with_no_row_and_it_follows_on() {
    let (mut s, g, id) = held_level(4.0);
    run(&mut s, "shape.rotate", json!({"ids": [id], "angle": 90.0}));
    let cells = ["PinX", "PinY"].map(|name| formula(&s, id, name));
    let free = turned(&mut s, "legacy.rectangle", (1.0, 1.0), 0.0);
    let was = pin(&s, g);
    run(&mut s, "page.auto_size", json!({"on": true}));
    run(&mut s, "shape.move", json!({"ids": [free], "dx": -10.0, "dy": -10.0}));
    let now = pin(&s, g);
    let by = (now.0 - was.0, now.1 - was.1);
    assert!(by.0 > 1.0 && by.1 > 1.0, "the page grew on the left and at the bottom: {by:?}");
    assert!(near_p(pin(&s, id), (4.0 + by.0, 2.0 + by.1)), "{:?}", pin(&s, id));
    assert_eq!(["PinX", "PinY"].map(|name| formula(&s, id, name)), cells);
    run(&mut s, "guide.move", json!({"id": g, "at": 4.0 + by.0}));
    assert!(near_p(pin(&s, id), (5.0 + by.0, 2.0 + by.1)), "{:?}", pin(&s, id));
    assert_eq!(check_session(&s), Ok(()));
}
