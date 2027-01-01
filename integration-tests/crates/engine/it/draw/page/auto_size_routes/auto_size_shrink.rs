//! A page with Auto Size on loses the whole sheets at its edges that hold nothing any more.
//!
//! A rectangle is 1.5 by 1. An upright Letter page has quarter-inch margins, so one sheet more is 8 by 10.5; a `sideways_borderless_session` holds its Letter sheet sideways, 11 by 8.5.

mod shrink_files;
mod shrink_followers;
mod shrink_held;

use diacraft_doc::Owner;
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::{auto_size, drop_at, joined_by_the_right_edge, near, size};
use crate::{blank_session, check_session, run, sideways_borderless_session, sideways_session, snapshot};

/// An upright Letter page with Auto Size on.
pub(super) fn upright() -> Session {
    let mut s = blank_session();
    run(&mut s, "page.orientation", json!({"orientation": "portrait"}));
    auto_size(&mut s, true);
    s
}

/// The number that a cell of shape `id` holds, in drawing units.
pub(super) fn cell(s: &Session, id: u32, name: &str) -> f64 {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    doc.shape(&at).unwrap().sheet.cell(name).unwrap().value.as_ref().unwrap().text().parse().unwrap()
}

pub(super) fn pin(s: &Session, id: u32) -> (f64, f64) {
    (cell(s, id, "PinX"), cell(s, id, "PinY"))
}

pub(super) fn move_by(s: &mut Session, id: u32, dx: f64, dy: f64) {
    run(s, "shape.move", json!({"ids": [id], "dx": dx, "dy": dy}));
}

pub(super) fn delete(s: &mut Session, ids: &[u32]) {
    run(s, "shape.delete", json!({"ids": ids}));
}

fn at_near(a: (f64, f64), b: (f64, f64)) -> bool {
    near(a.0, b.0) && near(a.1, b.1)
}

#[test]
fn a_shape_dragged_out_at_each_side_and_back_leaves_the_page_and_the_drawing_as_they_were() {
    // The way out, the page with the shape out there, and where the other shape is then.
    for ((dx, dy), big, carried) in [
        ((8.0, 0.0), (16.5, 11.0), (4.05, 5.0)),
        ((-4.05, 0.0), (16.5, 11.0), (12.05, 5.0)),
        ((0.0, 4.0), (8.5, 21.5), (4.05, 5.0)),
        ((0.0, -8.0), (8.5, 21.5), (4.05, 15.5)),
    ] {
        let mut s = upright();
        let stays = drop_at(&mut s, 4.05, 5.0);
        let goes = drop_at(&mut s, 4.05, 8.0);
        move_by(&mut s, goes, dx, dy);
        assert!(at_near(size(&mut s), big), "out by {dx}, {dy}: {:?}", size(&mut s));
        assert!(at_near(pin(&s, stays), carried), "out by {dx}, {dy}: {:?}", pin(&s, stays));
        let steps = s.history().unwrap().undo_len();
        move_by(&mut s, goes, -dx, -dy);
        assert!(at_near(size(&mut s), (8.5, 11.0)), "back from {dx}, {dy}: {:?}", size(&mut s));
        assert!(at_near(pin(&s, stays), (4.05, 5.0)), "the drawing is carried back: {:?}", pin(&s, stays));
        assert!(at_near(pin(&s, goes), (4.05, 8.0)), "{:?}", pin(&s, goes));
        assert_eq!(s.history().unwrap().undo_len(), steps + 1, "the page changes in the step of the move");
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn a_page_loses_sheets_at_two_sides_at_once() {
    // The far corner: a sheet at the right and one at the top. The near corner: one at the left and one at the bottom.
    for (x, y, carried) in [(12.0, 15.0, (4.0, 5.0)), (-2.0, -2.0, (12.0, 15.5))] {
        let mut s = upright();
        let stays = drop_at(&mut s, 4.0, 5.0);
        let corner = drop_at(&mut s, x, y);
        assert!(at_near(size(&mut s), (16.5, 21.5)), "{:?}", size(&mut s));
        assert!(at_near(pin(&s, stays), carried), "{:?}", pin(&s, stays));
        delete(&mut s, &[corner]);
        assert!(at_near(size(&mut s), (8.5, 11.0)), "{:?}", size(&mut s));
        assert!(at_near(pin(&s, stays), (4.0, 5.0)), "{:?}", pin(&s, stays));
    }
}

#[test]
fn only_the_sheets_past_the_last_shape_go() {
    let mut s = upright();
    let first = drop_at(&mut s, 4.0, 5.0);
    let second = drop_at(&mut s, 12.0, 5.0);
    let fourth = drop_at(&mut s, 28.0, 5.0);
    assert!(near(size(&mut s).0, 32.5), "four sheets: {:?}", size(&mut s));
    delete(&mut s, &[fourth]);
    assert!(near(size(&mut s).0, 16.5), "the empty third goes with the fourth: {:?}", size(&mut s));
    delete(&mut s, &[first]);
    assert!(near(size(&mut s).0, 8.5), "{:?}", size(&mut s));
    assert!(near(pin(&s, second).0, 4.0), "the second sheet is the first now: {:?}", pin(&s, second));
    delete(&mut s, &[second]);
    assert!(at_near(size(&mut s), (8.5, 11.0)), "a page keeps one sheet, with nothing on it");
}

#[test]
fn a_cut_and_the_paste_after_it_leave_one_sheet() {
    for (x, y, big) in [(12.0, 5.0, (16.5, 11.0)), (8.3, 5.0, (16.5, 11.0)), (4.0, 15.0, (8.5, 21.5)), (-2.0, 5.0, (16.5, 11.0))] {
        let mut s = upright();
        drop_at(&mut s, 4.0, 5.0);
        let goes = drop_at(&mut s, x, y);
        assert!(at_near(size(&mut s), big), "{:?}", size(&mut s));
        run(&mut s, "edit.cut", json!({"ids": [goes]}));
        assert!(at_near(size(&mut s), (8.5, 11.0)), "cut at {x}, {y}: {:?}", size(&mut s));
        for _ in 0..2 {
            let pasted = u32::try_from(run(&mut s, "edit.paste", json!({}))["ids"][0].as_u64().unwrap()).unwrap();
            assert!(at_near(size(&mut s), (8.5, 11.0)), "the paste stands on the sheet that is left: {:?}", size(&mut s));
            let (px, py) = pin(&s, pasted);
            assert!((0.75..=7.75).contains(&px) && (0.5..=10.5).contains(&py), "all of it: {px}, {py}");
        }
    }
    // A paste at a place goes there, and the page grows for it as ever.
    let mut s = upright();
    drop_at(&mut s, 4.0, 5.0);
    let goes = drop_at(&mut s, 12.0, 5.0);
    run(&mut s, "edit.cut", json!({"ids": [goes]}));
    run(&mut s, "edit.paste", json!({"x": 12.0, "y": 5.0}));
    assert!(near(size(&mut s).0, 16.5), "{:?}", size(&mut s));
}

#[test]
fn a_shape_made_narrower_or_turned_off_the_sheet_takes_it_away() {
    let mut s = upright();
    let wide = drop_at(&mut s, 4.0, 5.0);
    run(&mut s, "shape.resize", json!({"id": wide, "x": 1.0, "y": 4.0, "width": 12.0, "height": 1.0}));
    assert!(near(size(&mut s).0, 16.5), "{:?}", size(&mut s));
    run(&mut s, "shape.resize", json!({"id": wide, "x": 1.0, "y": 4.0, "width": 3.0, "height": 1.0}));
    assert!(near(size(&mut s).0, 8.5), "{:?}", size(&mut s));

    // 1.5 wide at 7.9 reaches 8.65; on its end it is 1 wide and reaches 8.4.
    let turned = drop_at(&mut s, 7.9, 8.0);
    assert!(near(size(&mut s).0, 16.5), "{:?}", size(&mut s));
    run(&mut s, "shape.rotate", json!({"ids": [turned], "by": 90}));
    assert!(near(size(&mut s).0, 8.5), "a turned shape counts by the box it takes: {:?}", size(&mut s));
    run(&mut s, "shape.rotate", json!({"ids": [turned], "by": 90}));
    assert!(near(size(&mut s).0, 16.5), "{:?}", size(&mut s));
}

#[test]
fn a_connector_alone_holds_a_sheet_until_its_route_leaves_it() {
    let (mut s, a, b) = joined_by_the_right_edge();
    let wire = super::join(&mut s, a, b, true);
    let far = drop_at(&mut s, 12.0, 3.0);
    assert!(near(size(&mut s).0, 16.5));
    delete(&mut s, &[far]);
    assert!(near(size(&mut s).0, 16.5), "the route is 0.0875 past the first sheet: {:?}", size(&mut s));
    // Both shapes go in from the edge, and the route with them.
    run(&mut s, "shape.move", json!({"ids": [a, b], "dx": -1.0, "dy": 0.0}));
    assert!(near(size(&mut s).0, 8.5), "{:?}", size(&mut s));
    run(&mut s, "shape.move", json!({"ids": [a, b], "dx": 1.0, "dy": 0.0}));
    assert!(near(size(&mut s).0, 16.5), "{:?}", size(&mut s));
    delete(&mut s, &[wire]);
    assert!(near(size(&mut s).0, 8.5), "{:?}", size(&mut s));
}

#[test]
fn a_sheet_held_sideways_goes_as_an_upright_one_does() {
    let mut s = sideways_borderless_session();
    auto_size(&mut s, true);
    drop_at(&mut s, 5.0, 4.0);
    let goes = drop_at(&mut s, 12.0, 9.0);
    assert!(at_near(size(&mut s), (22.0, 17.0)), "{:?}", size(&mut s));
    delete(&mut s, &[goes]);
    assert!(at_near(size(&mut s), (11.0, 8.5)), "{:?}", size(&mut s));
}

#[test]
fn the_sheets_of_a_print_scale_and_of_a_drawing_scale_go_whole() {
    // At 50 per cent a sheet of 8 by 10.5 holds 16 by 21 of the page. The page is less than one, and it grows by one.
    let mut s = upright();
    run(&mut s, "sheet.set_cell", json!({"page": 1, "cell": "ScaleX", "formula": "0.5"}));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "cell": "ScaleY", "formula": "0.5"}));
    drop_at(&mut s, 4.0, 5.0);
    assert!(at_near(size(&mut s), (17.0, 22.0)), "the first edit makes a whole sheet of it: {:?}", size(&mut s));
    let goes = drop_at(&mut s, 18.0, 5.0);
    assert!(near(size(&mut s).0, 33.0), "{:?}", size(&mut s));
    delete(&mut s, &[goes]);
    assert!(near(size(&mut s).0, 17.0), "one sheet at this print scale is 17 wide: {:?}", size(&mut s));

    // At a quarter of an inch to the foot an inch of paper is 48 drawing units.
    let mut s = sideways_session();
    run(&mut s, "page.orientation", json!({"orientation": "portrait"}));
    run(&mut s, "page.scale", json!({"preset": "arch_1_4"}));
    auto_size(&mut s, true);
    let stays = drop_at(&mut s, 4.0, 5.0);
    let was = pin(&s, stays);
    let goes = drop_at(&mut s, -2.0, 5.0);
    assert!(near(size(&mut s).0, 16.5), "{:?}", size(&mut s));
    assert!(near(pin(&s, stays).0, was.0 + 8.0 * 48.0), "{:?}", pin(&s, stays));
    delete(&mut s, &[goes]);
    assert!(at_near(size(&mut s), (8.5, 11.0)), "{:?}", size(&mut s));
    assert!(at_near(pin(&s, stays), was), "{:?}", pin(&s, stays));
}

#[test]
fn a_command_that_takes_a_shape_from_one_sheet_to_the_next_ends_with_the_right_page() {
    // The one shape of the drawing leaves the sheet it stood on for a new one: the page has one sheet, and the shape is where it was put on it.
    for (dx, dy) in [(8.0, 0.0), (-8.0, 0.0), (0.0, 10.5), (0.0, -10.5)] {
        let mut s = upright();
        let one = drop_at(&mut s, 4.0, 5.0);
        move_by(&mut s, one, dx, dy);
        assert!(at_near(size(&mut s), (8.5, 11.0)), "by {dx}, {dy}: {:?}", size(&mut s));
        assert!(at_near(pin(&s, one), (4.0, 5.0)), "by {dx}, {dy}: {:?}", pin(&s, one));
    }
    // With another shape on the middle one of three sheets, a move from the right one to a new left one, and back.
    let mut s = upright();
    let middle = drop_at(&mut s, 4.0, 5.0);
    let goes = drop_at(&mut s, 12.0, 5.0);
    move_by(&mut s, goes, -16.0, 0.0);
    assert!(near(size(&mut s).0, 16.5), "one sheet came and one went: {:?}", size(&mut s));
    assert!(near(pin(&s, middle).0, 12.0) && near(pin(&s, goes).0, 4.0), "{:?} {:?}", pin(&s, middle), pin(&s, goes));
    move_by(&mut s, goes, 16.0, 0.0);
    assert!(near(size(&mut s).0, 16.5), "{:?}", size(&mut s));
    assert!(near(pin(&s, middle).0, 4.0) && near(pin(&s, goes).0, 12.0), "{:?} {:?}", pin(&s, middle), pin(&s, goes));
}

#[test]
fn the_commands_of_a_batch_find_the_page_as_it_was_and_end_with_the_right_one_in_any_order() {
    let step = |command: &str, params: Json| json!({"command": command, "params": params});
    let mut ends = Vec::new();
    for turned in [false, true] {
        let mut s = upright();
        let stays = drop_at(&mut s, 4.0, 5.0);
        let left = drop_at(&mut s, -4.0, 5.0);
        assert!(near(pin(&s, stays).0, 12.0));
        // The left sheet is emptied, and a shape is put at a place of the second sheet as the page has it now.
        let mut steps =
            vec![step("shape.delete", json!({"ids": [left]})), step("shape.drop", json!({"master": "rectangle", "page": 1, "x": 12.0, "y": 8.0}))];
        if turned {
            steps.reverse();
        }
        let undo = s.history().unwrap().undo_len();
        let before = s.document().cloned();
        run(&mut s, "command.batch", json!({"commands": steps}));
        assert_eq!(s.history().unwrap().undo_len(), undo + 1);
        assert!(at_near(size(&mut s), (8.5, 11.0)), "{:?}", size(&mut s));
        let new = s.document().unwrap().page(1).unwrap().shapes.iter().map(|shape| shape.id).max().unwrap();
        assert!(near(pin(&s, new).0, pin(&s, stays).0), "the new shape is over the one that stood there: {:?}", pin(&s, new));
        ends.push((pin(&s, stays), pin(&s, new)));
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(s.document().cloned(), before);
    }
    assert_eq!(ends[0], ends[1]);
}

#[test]
fn undo_and_redo_take_the_sheets_with_the_step() {
    let mut s = upright();
    drop_at(&mut s, 4.0, 5.0);
    let goes = drop_at(&mut s, -2.0, 5.0);
    let before = snapshot(&s);
    delete(&mut s, &[goes]);
    let after = snapshot(&s);
    assert_eq!(after.undo_steps, before.undo_steps + 1, "one step");
    assert!(near(size(&mut s).0, 8.5));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.document().cloned(), before.document);
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(s.document().cloned(), after.document);
}

#[test]
fn turning_auto_size_on_takes_the_empty_sheets_away_in_that_step() {
    let mut s = blank_session();
    run(&mut s, "page.orientation", json!({"orientation": "portrait"}));
    run(&mut s, "page.size", json!({"width": 16.5, "height": 21.5}));
    let shape = drop_at(&mut s, 4.0, 15.5);
    let before = snapshot(&s);
    let setup = run(&mut s, "page.auto_size", json!({"on": true}));
    assert_eq!((setup["width"].as_f64(), setup["height"].as_f64()), (Some(8.5), Some(11.0)), "the answer says the size it has now: {setup}");
    assert_eq!((setup["sheets"]["across"].as_u64(), setup["sheets"]["down"].as_u64()), (Some(1), Some(1)), "{setup}");
    assert!(at_near(pin(&s, shape), (4.0, 5.0)), "{:?}", pin(&s, shape));
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.document().cloned(), before.document, "one undo gives the page and the setting back");
}

#[test]
fn a_page_whose_own_size_is_no_count_of_sheets_is_made_whole_when_auto_size_turns_on() {
    // 20 wide is two sheets of 8 and a part of a third.
    let mut s = sideways_session();
    run(&mut s, "page.orientation", json!({"orientation": "portrait"}));
    run(&mut s, "page.size", json!({"width": 20.0, "height": 11.0}));
    drop_at(&mut s, 4.0, 5.0);
    let far = drop_at(&mut s, 18.5, 5.0);
    auto_size(&mut s, true);
    assert!(near(size(&mut s).0, 24.5), "turning it on makes it three whole sheets at once: {:?}", size(&mut s));
    let goes = drop_at(&mut s, 21.0, 5.0);
    assert!(near(size(&mut s).0, 24.5), "the third whole sheet holds it: {:?}", size(&mut s));
    delete(&mut s, &[goes]);
    assert!(near(size(&mut s).0, 24.5), "and no old size comes back: {:?}", size(&mut s));
    delete(&mut s, &[far]);
    assert!(near(size(&mut s).0, 8.5), "{:?}", size(&mut s));
}
