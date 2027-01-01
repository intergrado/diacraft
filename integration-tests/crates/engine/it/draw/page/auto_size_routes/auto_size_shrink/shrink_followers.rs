//! A shape whose place follows another shape keeps the formula that places it when the page grows or loses a sheet at the left and at the bottom,
//! one test for each kind of such a shape. Each drawing is saved after that and opened again, carried once more, and its shape still goes where the other goes.

use std::collections::BTreeMap;

use diacraft_doc::{Document, FormulaSlot};
use diacraft_engine::Session;
use diacraft_engine::draw::attached::Side;
use serde_json::json;

use super::super::{auto_size, drop_at, id_of, near, size};
use super::{cell, delete, move_by, pin, upright};
use crate::draw::connect::attached_events::Held;
use crate::stencil::fittings_join::{SCALE, assert_held, drop_on, id, meet, put, tee, us};
use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run};

/// The cells that place a shape, a member of a group among them.
const PLACES: [&str; 7] = ["PinX", "PinY", "Angle", "BeginX", "BeginY", "EndX", "EndY"];

/// The formulas of the cells that place the shapes at the top of page 1, by the shape's `ID` and the cell.
fn formulas(doc: &Document) -> BTreeMap<(u32, &'static str), String> {
    let mut found = BTreeMap::new();
    for shape in doc.page(1).unwrap().shapes.iter() {
        for name in PLACES {
            if let Some(FormulaSlot::Local(formula)) = shape.sheet.cell(name).map(|cell| &cell.formula) {
                found.insert((shape.id, name), formula.source.to_string());
            }
        }
    }
    found
}

/// Where the shapes `ids` stand.
fn places(s: &Session, ids: &[u32]) -> Vec<(f64, f64)> {
    ids.iter().map(|id| pin(s, *id)).collect()
}

fn assert_at(s: &Session, ids: &[u32], was: &[(f64, f64)], by: (f64, f64), what: &str) {
    for (id, (was, now)) in ids.iter().zip(was.iter().zip(places(s, ids))) {
        assert!(near(now.0, was.0 + by.0) && near(now.1, was.1 + by.1), "{what}: shape {id} went from {was:?} to {now:?}, not by {by:?}");
    }
}

/// Puts a shape past the lower left corner of the page and takes it away again. The shapes `ids` go with the page both times, and no formula that places a shape changes. `scale` is how
/// many drawing units an inch on paper is.
fn grown_and_smaller_again(s: &mut Session, ids: &[u32], scale: f64, what: &str) {
    let (small, was, held) = (size(s), places(s, ids), formulas(s.document().unwrap()));
    let corner = drop_at(s, -2.0, -2.0);
    let large = size(s);
    let by = ((large.0 - small.0) * scale, (large.1 - small.1) * scale);
    assert!(by.0 > 1.0 && by.1 > 1.0, "{what}: the page grows at the left and the bottom, {small:?} to {large:?}");
    assert_at(s, ids, &was, by, &format!("{what}, grown"));
    assert_eq!(formulas(s.document().unwrap()), held, "{what}, grown");
    delete(s, &[corner]);
    let again = size(s);
    assert!(near(again.0, small.0) && near(again.1, small.1), "{what}: {again:?}, not {small:?}");
    assert_at(s, ids, &was, (0.0, 0.0), &format!("{what}, smaller again"));
    assert_eq!(formulas(s.document().unwrap()), held, "{what}, smaller again");
    assert_eq!(check_session(s), Ok(()), "{what}");
}

/// [`grown_and_smaller_again`] with the drawing `s`, and with what `.diacraft` and `.vsdx` files keep of it. → the drawings that were opened, by the type of the file.
fn through_the_files(s: &mut Session, ids: &[u32], scale: f64) -> Vec<(&'static str, Session)> {
    grown_and_smaller_again(s, ids, scale, "before a save");
    let mut opened = Vec::new();
    for extension in ["diacraft", "vsdx"] {
        let dir = Dir::new();
        let path = dir.path(&format!("follows.{extension}"));
        run(s, "file.save_as", json!({ "path": path }));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": path }));
        assert_eq!(formulas(again.document().unwrap()), formulas(s.document().unwrap()), "{extension}");
        grown_and_smaller_again(&mut again, ids, scale, extension);
        opened.push((extension, again));
    }
    opened
}

fn set_cell(s: &mut Session, id: u32, name: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": name, "formula": formula}));
}

/// Moves `holder` and holds that `ids` go along.
fn assert_follow(s: &mut Session, holder: u32, ids: &[u32], scale: f64, what: &str) {
    let was = places(s, ids);
    move_by(s, holder, 0.25, 0.5);
    assert_at(s, ids, &was, (0.25 * scale, 0.5 * scale), &format!("{what}: moved with {holder}"));
}

#[test]
fn a_joined_part_stays_joined() {
    let mut s = us();
    auto_size(&mut s, true);
    let tee = tee(&mut s);
    let bend = put(&mut s, "quarter-bend", 99.6, 60.6);
    let trap = id(&drop_on(&mut s, "p-trap", bend, 1));
    let joined = |s: &Session| {
        assert_held(s, bend, 0, tee);
        assert_held(s, trap, 0, bend);
        assert!(meet(s, (bend, 0), (tee, 2)) && meet(s, (trap, 0), (bend, 1)));
    };
    joined(&s);
    for (what, mut s) in through_the_files(&mut s, &[tee, bend, trap], SCALE) {
        joined(&s);
        assert_follow(&mut s, tee, &[tee, bend, trap], SCALE, what);
        joined(&s);
    }
}

#[test]
fn an_event_stays_on_its_activity() {
    let mut held = Held::new("bpmn.task", "right", 0.3);
    // The page says the way it lies, so that its sheets are the landscape ones.
    held.run("sheet.set_cell", json!({"page": 1, "cell": "PrintPageOrientation", "formula": "2"}));
    auto_size(&mut held.s, true);
    let (activity, event) = (held.activity, held.event);
    held.is_at(Side::Right, 0.3, "dropped");
    for (what, s) in through_the_files(&mut held.s, &[activity, event], 1.0) {
        let mut held = Held { s, activity, event };
        held.is_at(Side::Right, 0.3, what);
        assert_follow(&mut held.s, activity, &[activity, event], 1.0, what);
        held.is_at(Side::Right, 0.3, what);
    }
}

#[test]
fn a_shape_tied_to_another_by_a_formula_stays_tied() {
    let mut s = upright();
    let holder = drop_at(&mut s, 3.0, 4.0);
    let beside = drop_at(&mut s, 5.0, 4.0);
    set_cell(&mut s, beside, "PinX", &format!("Sheet.{holder}!PinX+2 in"));
    set_cell(&mut s, beside, "PinY", &format!("GUARD(Sheet.{holder}!PinY)"));
    // One that follows the follower, over a cell of its own.
    let last = drop_at(&mut s, 5.0, 6.0);
    run(&mut s, "sheet.add_section", json!({"id": last, "page": 1, "section": "User"}));
    run(&mut s, "sheet.add_row", json!({"id": last, "page": 1, "section": "User", "name": "Up"}));
    set_cell(&mut s, last, "User.Up", &format!("Sheet.{beside}!PinY+2 in"));
    set_cell(&mut s, last, "PinX", &format!("Sheet.{beside}!PinX"));
    set_cell(&mut s, last, "PinY", "User.Up");
    // Members of a group, one of them placed by the size of the group.
    let pair = [drop_at(&mut s, 3.0, 8.0), drop_at(&mut s, 5.0, 8.0)];
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": pair, "page": 1})));
    set_cell(&mut s, pair[1], "PinX", &format!("Sheet.{group}!Width*0.75"));
    let ids = [holder, beside, last, group];
    let was = places(&s, &pair);
    for (what, mut s) in through_the_files(&mut s, &ids, 1.0) {
        assert_eq!(places(&s, &pair), was, "{what}: a member stays where it is in its group");
        assert_follow(&mut s, holder, &[holder, beside, last], 1.0, what);
    }
}

#[test]
fn a_line_whose_begin_a_formula_places_stays_tied() {
    let mut s = upright();
    let holder = drop_at(&mut s, 3.0, 4.0);
    let line = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[2.0, 5.0], [5.0, 6.0]]})));
    set_cell(&mut s, line, "BeginX", &format!("Sheet.{holder}!PinX"));
    set_cell(&mut s, line, "BeginY", &format!("Sheet.{holder}!PinY"));
    for (what, mut s) in through_the_files(&mut s, &[holder, line], 1.0) {
        move_by(&mut s, holder, 0.25, 0.5);
        let begin = (cell(&s, line, "BeginX"), cell(&s, line, "BeginY"));
        assert!(near(begin.0, 3.25) && near(begin.1, 4.5), "{what}: {begin:?}");
    }
}

#[test]
fn a_callout_stays_with_its_shape() {
    let mut s = upright();
    let target = drop_at(&mut s, 3.0, 4.0);
    let callout = id_of(&run(&mut s, "callout.insert", json!({"ids": [target]})));
    let told = |s: &mut Session| {
        let list = run(s, "callout.list", json!({"id": callout}));
        assert_eq!(list["target"], json!(target), "{list}");
        (list["tip"][0].as_f64().unwrap(), list["tip"][1].as_f64().unwrap())
    };
    let tip = told(&mut s);
    for (what, mut s) in through_the_files(&mut s, &[target, callout], 1.0) {
        let now = told(&mut s);
        assert!(near(now.0, tip.0) && near(now.1, tip.1), "{what}: the end of the leader is at {now:?}, not {tip:?}");
        assert_follow(&mut s, target, &[target, callout], 1.0, what);
        let now = told(&mut s);
        assert!(near(now.0, tip.0 + 0.25) && near(now.1, tip.1 + 0.5), "{what}: {now:?}");
    }
}

#[test]
fn a_shape_held_to_guides_stays_held() {
    let mut s = blank_session();
    run(&mut s, "snap.set", json!({"grid": false, "ruler": false, "dynamic_grid": false}));
    auto_size(&mut s, true);
    let guide = |s: &mut Session, orientation: &str, at: f64| id_of(&run(s, "guide.add", json!({"page": 1, "orientation": orientation, "at": at})));
    let (upright, level) = (guide(&mut s, "vertical", 3.0), guide(&mut s, "horizontal", 4.0));
    // Near one guide each, and near both.
    let held = [(3.04, 6.0), (6.0, 4.04), (3.04, 4.04)].map(|(x, y)| {
        let shape = drop_at(&mut s, x, y);
        run(&mut s, "shape.move", json!({"ids": [shape], "dx": 0.0, "dy": 0.0, "snap": true}));
        shape
    });
    let holds = |s: &Session| -> Vec<usize> {
        let connects = &s.document().unwrap().page(1).unwrap().connects;
        held.iter().map(|id| connects.iter().filter(|connect| connect.from_sheet == *id).count()).collect()
    };
    assert_eq!(holds(&s), [1, 1, 2]);
    for (what, mut s) in through_the_files(&mut s, &held, 1.0) {
        assert_eq!(holds(&s), [1, 1, 2], "{what}");
        run(&mut s, "guide.move", json!({"id": upright, "at": 3.5}));
        run(&mut s, "guide.move", json!({"id": level, "at": 4.5}));
        let now = places(&s, &held);
        assert!(near(now[0].0, 3.5) && near(now[1].1, 4.5) && near(now[2].0, 3.5) && near(now[2].1, 4.5), "{what}: {now:?}");
    }
}

#[test]
fn a_place_taken_from_the_page_stays_the_pages_and_what_follows_it_goes_with_it() {
    let mut s = upright();
    let stays = drop_at(&mut s, 3.0, 4.0);
    let frame = drop_at(&mut s, 4.0, 5.0);
    for (name, formula) in [("Width", "PageWidth"), ("Height", "PageHeight"), ("PinX", "PageWidth*0.5"), ("PinY", "PageHeight*0.5")] {
        set_cell(&mut s, frame, name, &format!("GUARD(ThePage!{formula})"));
    }
    let title = drop_at(&mut s, 7.0, 10.0);
    set_cell(&mut s, title, "PinX", "ThePage!PageWidth-1.25 in");
    set_cell(&mut s, title, "PinY", "GUARD(ThePage!PageHeight-1 in)");
    let under = drop_at(&mut s, 7.0, 9.0);
    set_cell(&mut s, under, "PinX", &format!("Sheet.{title}!PinX"));
    set_cell(&mut s, under, "PinY", &format!("Sheet.{title}!PinY-1.25 in"));
    let held = formulas(s.document().unwrap());
    let corner = drop_at(&mut s, -2.0, -2.0);
    let check = |s: &mut Session, stands: (f64, f64), what: &str| {
        let (width, height) = size(s);
        let (frame, title, under, stays) = (pin(s, frame), pin(s, title), pin(s, under), pin(s, stays));
        assert!(near(frame.0, width * 0.5) && near(frame.1, height * 0.5), "{what}: {frame:?} on {width} by {height}");
        assert!(near(title.0, width - 1.25) && near(title.1, height - 1.0), "{what}: {title:?} on {width} by {height}");
        assert!(near(under.0, title.0) && near(under.1, title.1 - 1.25), "{what}: {under:?} under {title:?}");
        assert!(near(stays.0, stands.0) && near(stays.1, stands.1), "{what}: {stays:?}");
        assert_eq!(formulas(s.document().unwrap()), held, "{what}");
    };
    assert!(near(size(&mut s).0, 16.5) && near(size(&mut s).1, 21.5), "{:?}", size(&mut s));
    check(&mut s, (11.0, 14.5), "grown");
    delete(&mut s, &[corner]);
    check(&mut s, (3.0, 4.0), "smaller again");
    assert!(near(size(&mut s).0, 8.5) && near(size(&mut s).1, 11.0), "{:?}", size(&mut s));
}

#[test]
fn a_place_whose_formula_does_not_follow_becomes_a_number_and_what_follows_it_stays_tied() {
    let mut s = upright();
    let holder = drop_at(&mut s, 3.0, 4.0);
    // Three times its own width, and the middle between a shape and a place of the page: neither goes as far as the page is carried.
    let own = drop_at(&mut s, 4.5, 6.0);
    set_cell(&mut s, own, "PinX", "Width*3");
    let half = drop_at(&mut s, 4.0, 8.0);
    set_cell(&mut s, half, "PinX", &format!("(Sheet.{holder}!PinX+5 in)/2"));
    let after = drop_at(&mut s, 5.5, 7.0);
    let tie = format!("Sheet.{own}!PinX+1 in");
    set_cell(&mut s, after, "PinX", &tie);
    let ids = [holder, own, half, after];
    let was = places(&s, &ids);
    let corner = drop_at(&mut s, -2.0, 5.0);
    assert_at(&s, &ids, &was, (8.0, 0.0), "grown");
    let held = formulas(s.document().unwrap());
    let of = |id: u32| held.get(&(id, "PinX")).map(String::as_str);
    assert_eq!((of(own), of(half), of(after)), (None, None, Some(tie.as_str())));
    delete(&mut s, &[corner]);
    assert_at(&s, &ids, &was, (0.0, 0.0), "smaller again");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_long_row_of_places_that_do_not_follow_leaves_the_tied_ones_tied() {
    let mut s = upright();
    let holder = drop_at(&mut s, 4.0, 4.0);
    let tied = drop_at(&mut s, 6.0, 4.0);
    let tie = format!("Sheet.{holder}!PinX+2 in");
    set_cell(&mut s, tied, "PinX", &tie);
    // Each stands in the middle between the one before it and a place of the page.
    let mut ids = vec![holder, tied];
    let mut last = holder;
    for _ in 0..8 {
        let shape = drop_at(&mut s, 4.0, 8.0);
        set_cell(&mut s, shape, "PinX", &format!("(Sheet.{last}!PinX+4 in)/2"));
        ids.push(shape);
        last = shape;
    }
    let was = places(&s, &ids);
    let corner = drop_at(&mut s, -2.0, 5.0);
    assert_at(&s, &ids, &was, (8.0, 0.0), "grown");
    assert_eq!(formulas(s.document().unwrap()).into_iter().collect::<Vec<_>>(), [((tied, "PinX"), tie)]);
    delete(&mut s, &[corner]);
    assert_at(&s, &ids, &was, (0.0, 0.0), "smaller again");
}
