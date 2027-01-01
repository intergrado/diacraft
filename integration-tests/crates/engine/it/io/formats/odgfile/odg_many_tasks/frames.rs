//! **The frame of each member of a Task has the formulas of its master in an `.odg`**: the file has each formula once, on the master, and a Task opened from it follows its master as one
//! that was never saved does.

use diacraft_doc::{Document, FormulaSlot, Shape};
use diacraft_engine::Session;
use serde_json::json;

use super::{attributes, check, content, drop_tasks, save_as, shapes};
use crate::draw::group::group_geometry::{assert_same_picture, render};
use crate::draw::shapes::edit::{doc, num};
use crate::run;
use crate::support::native_common::{Dir, opened, pinned};

/// The cells of the frame of a two-dimensional shape.
const FRAME: [&str; 9] = ["PinX", "PinY", "LocPinX", "LocPinY", "Width", "Height", "Angle", "FlipX", "FlipY"];

/// The members of the Tasks' master.
fn of_the_master(d: &Document) -> Vec<&Shape> {
    d.masters.get(0).unwrap().shapes.get(0).unwrap().children.iter().map(|member| &**member).collect()
}

/// The formula of a cell that is more than a number.
fn formula<'a>(shape: &'a Shape, cell: &str) -> Option<&'a str> {
    shape.sheet.cells.get(cell)?.formula.text().filter(|text| text.trim().parse::<f64>().is_err())
}

/// Every cell of a frame that the master of a member of a Task has a formula for, with the member.
fn masters_cells(d: &Document) -> Vec<(&Shape, &'static str, &str)> {
    let masters = of_the_master(d);
    let all = shapes(d);
    let members = all.into_iter().filter_map(|shape| {
        let of = masters.iter().find(|master| Some(master.id) == shape.master_shape)?;
        Some(FRAME.into_iter().filter_map(move |cell| Some((shape, cell, formula(of, cell)?))))
    });
    members.flatten().collect()
}

/// The number of the first member of the master with a width by a formula.
fn wide_member(d: &Document) -> u32 {
    of_the_master(d).iter().find(|member| formula(member, "Width").is_some()).unwrap().id
}

/// The members of the Tasks that stand for the shape `of` of the master.
fn standing_for(d: &Document, of: u32) -> Vec<u32> {
    shapes(d).iter().filter(|shape| shape.master_shape == Some(of)).map(|shape| shape.id).collect()
}

fn set_the_masters_width(s: &mut Session, of: u32, formula: &str) {
    let master = doc(s).masters.get(0).unwrap().id;
    run(s, "sheet.set_cell", json!({ "master": master, "id": of, "cell": "Width", "formula": formula, "force": true }));
}

/// `count` Tasks saved as `tasks.odg` and opened, with the `ID` of each.
fn opened_tasks(dir: &Dir, count: u32) -> (Session, Vec<u32>) {
    let mut s = pinned();
    let ids = drop_tasks(&mut s, count);
    save_as(&mut s, dir, "tasks.odg");
    (opened(&dir.path("tasks.odg")), ids)
}

/// The drawing read is the one saved. The words of the markup that a session keeps of a shape are those of the file as it was opened: a shape that was resized has others in the file since.
#[track_caller]
fn assert_same_cells(made: &Document, read: &Document) {
    let found: Vec<String> = check::explain(made, read).into_iter().filter(|line| !line.contains("kept-data")).collect();
    assert_eq!(found, Vec::<String>::new());
}

/// Saves the drawing into its file, which its check read and found nothing in.
#[track_caller]
fn save(s: &mut Session) {
    let said = run(s, "file.save", json!({}));
    assert_eq!((&said["edited"], &said["checked"]["classes"]), (&json!(true), &json!([])), "{said}");
}

/// No formula of a frame is in the content of the file, and none is on a shape of the page: each is in the master.
#[test]
fn a_task_of_an_opened_odg_holds_no_formula_that_its_master_has() {
    let dir = Dir::new();
    let (s, _) = opened_tasks(&dir, 2);
    let held = masters_cells(doc(&s));
    assert!(held.len() >= 40, "{} cells", held.len());
    for (shape, name, master) in held {
        let Some(cell) = shape.sheet.cells.get(name) else { continue };
        // (The middle, which the reader gives every shape as this formula, is no formula that the file says.)
        let middle = format!("{}*0.5", name.trim_start_matches("LocPin").replace('X', "Width").replace('Y', "Height"));
        assert!(
            cell.formula == FormulaSlot::Inherit || (master, cell.formula.text()) == (&middle, Some(&middle)),
            "{name} of {}: {:?}",
            shape.id,
            cell.formula
        );
    }
    let content = content(&dir, "tasks.odg");
    assert!(attributes(&content, "frame-as-master").len() >= 10);
    for cells in attributes(&content, "cells") {
        assert!(FRAME.iter().all(|name| !cells.contains(&format!("N=&quot;{name}&quot;"))), "{cells}");
    }
}

/// A Task opened from the file follows its master's width as one that was never saved does.
#[test]
fn an_edit_of_the_masters_width_reaches_the_tasks_of_an_opened_odg() {
    let dir = Dir::new();
    let mut s = pinned();
    drop_tasks(&mut s, 2);
    save_as(&mut s, &dir, "tasks.odg");
    let mut again = opened(&dir.path("tasks.odg"));
    let of = wide_member(doc(&s));
    let members = standing_for(doc(&s), of);
    assert_eq!(members.len(), 2);
    for session in [&mut s, &mut again] {
        set_the_masters_width(session, of, "GUARD(0.375)");
        assert!(members.iter().all(|member| (num(doc(session), *member, "Width") - 0.375).abs() < 1e-9));
    }
    assert_same_picture(&again, &render(&s), "after the edit");
    // And the file that it is saved into gives the same.
    save(&mut again);
    let read = opened(&dir.path("tasks.odg"));
    assert_same_cells(doc(&again), doc(&read));
    assert!(members.iter().all(|member| (num(doc(&read), *member, "Width") - 0.375).abs() < 1e-9));
    assert_same_picture(&read, &render(&s), "the drawing opened");
}

/// A formula of the master that comes to the size it had is in the file for every Task all the same: a Task whose words held the stamp of the master as it was would open with plain numbers.
#[test]
fn an_edit_of_the_masters_width_is_said_of_every_task() {
    let dir = Dir::new();
    let (mut s, _) = opened_tasks(&dir, 3);
    let was = content(&dir, "tasks.odg");
    let of = wide_member(doc(&s));
    let held = of_the_master(doc(&s)).iter().find(|member| member.id == of).and_then(|member| formula(member, "Width")).unwrap().to_owned();
    set_the_masters_width(&mut s, of, &format!("({held})*1"));
    save(&mut s);
    let now = content(&dir, "tasks.odg");
    let (was, now) = (attributes(&was, "frame-as-master"), attributes(&now, "frame-as-master"));
    assert_eq!((now.len(), was.iter().zip(&now).filter(|(was, now)| was != now).count()), (was.len(), 3));
    let read = opened(&dir.path("tasks.odg"));
    for (shape, name, _) in masters_cells(doc(&read)).into_iter().filter(|(shape, name, _)| shape.master_shape == Some(of) && *name == "Width") {
        assert_eq!(shape.sheet.cells.get(name).map(|cell| &cell.formula), Some(&FormulaSlot::Inherit), "{name} of {}", shape.id);
    }
    assert_eq!(run(&mut s, "file.save", json!({}))["edited"], json!(false));
}

/// A Task that is resized after the file was opened: its members have the words that a first save of the same drawing gives them, and those of every other Task are as they were. An undo and a save bring the old
/// words back.
#[test]
fn the_members_of_a_resized_task_are_said_as_a_first_save_says_them() {
    let dir = Dir::new();
    let resize = |s: &mut Session, id: u32| {
        run(s, "shape.resize", json!({ "page": 1, "id": id, "x": 2.0, "y": 0.5, "width": 1.75, "height": 1.25 }));
    };
    let (mut s, ids) = opened_tasks(&dir, 3);
    let before = content(&dir, "tasks.odg");
    resize(&mut s, ids[1]);
    save(&mut s);
    let after = content(&dir, "tasks.odg");
    let mut new = pinned();
    assert_eq!(drop_tasks(&mut new, 3), ids);
    resize(&mut new, ids[1]);
    save_as(&mut new, &dir, "new.odg");
    let (was, now) = (attributes(&before, "frame-as-master"), attributes(&after, "frame-as-master"));
    assert_eq!(now, attributes(&content(&dir, "new.odg"), "frame-as-master"));
    let anew = was.iter().zip(&now).filter(|(was, now)| was != now).count();
    assert!(anew > 0 && anew * 3 <= was.len(), "{anew} of {} are said anew", was.len());
    assert_same_cells(doc(&s), doc(&opened(&dir.path("tasks.odg"))));
    run(&mut s, "edit.undo", json!({}));
    save(&mut s);
    assert_eq!(attributes(&content(&dir, "tasks.odg"), "frame-as-master"), was);
}

/// A size that a person gives a member is the member's, and is in the file beside the words for the rest of its frame.
#[test]
fn a_size_of_a_members_own_is_kept_beside_its_masters_formulas() {
    let dir = Dir::new();
    let (mut s, _) = opened_tasks(&dir, 2);
    let of = wide_member(doc(&s));
    let member = standing_for(doc(&s), of)[0];
    run(&mut s, "sheet.set_cell", json!({ "page": 1, "id": member, "cell": "Width", "formula": "0.25", "force": true }));
    save(&mut s);
    let mut read = opened(&dir.path("tasks.odg"));
    assert_same_cells(doc(&s), doc(&read));
    set_the_masters_width(&mut read, of, "GUARD(0.375)");
    let widths: Vec<f64> = standing_for(doc(&read), of).iter().map(|id| num(doc(&read), *id, "Width")).collect();
    assert_eq!(widths.iter().map(|width| (width * 1e6).round() / 1e6).collect::<Vec<_>>(), [0.25, 0.375]);
}

/// Two saves of one drawing give the same words.
#[test]
fn a_drawing_saved_twice_gives_the_same_content() {
    let dir = Dir::new();
    let mut s = pinned();
    drop_tasks(&mut s, 2);
    save_as(&mut s, &dir, "a.odg");
    save_as(&mut s, &dir, "b.odg");
    assert!(content(&dir, "a.odg") == content(&dir, "b.odg"));
}
