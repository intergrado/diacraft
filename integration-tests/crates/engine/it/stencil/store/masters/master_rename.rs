//! Rename Master (-3), through `master.rename` and `master.properties`: a name that is taken gets a number, the universal name stays, and the instances' own names follow.
//!
//! Each test names the wrong result it catches.

use std::sync::Arc;

use diacraft_doc::Owner;
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::data::hyperlinks::edit_shape;
use crate::draw::shapes::edit::{doc, id_of, num};
use crate::stencil::store::document_stencil::drawing;
use crate::support::native_common::Dir;
use crate::{check_session, run, snapshot};

fn instance(s: &mut Session, master: &str, page: u32, x: f64, y: f64) -> u32 {
    id_of(&run(s, "shape.drop", json!({"stencil": "document", "master": master, "page": page, "x": x, "y": y})))
}

/// The `(Name, NameU)` of the master at `at` in the drawing's order.
fn master_names(s: &Session, at: usize) -> (Option<String>, Option<String>) {
    let master = doc(s).masters.get(at).expect("the master");
    (master.name.as_deref().map(str::to_owned), master.name_u.as_deref().map(str::to_owned))
}

/// The `(Name, NameU)` of the shape `id` of page `page`, at any depth.
fn shape_names(s: &Session, page: u32, id: u32) -> (Option<String>, Option<String>) {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}"));
    let shape = d.shape(&at).unwrap();
    (shape.name.as_deref().map(str::to_owned), shape.name_u.as_deref().map(str::to_owned))
}

fn pair(name: Option<&str>, name_u: Option<&str>) -> (Option<String>, Option<String>) {
    (name.map(str::to_owned), name_u.map(str::to_owned))
}

/// Gives the top-level shape `id` of page 1 exactly these names.
fn give_names(s: &mut Session, id: u32, name: Option<&str>, name_u: Option<&str>) {
    edit_shape(s, id, |shape| {
        shape.name = name.map(Arc::from);
        shape.name_u = name_u.map(Arc::from);
    });
}

/// Box renamed to the name of another master gets the name and a number, the answer gives that name and says the one asked was taken. The universal name stays. Catches a
/// refusal, a number that is held, an answer that gives the asked name, and a `NameU` that follows.
#[test]
fn a_taken_name_gets_a_number_and_the_answer_says_it_was_taken() {
    let mut s = drawing();
    let answer = run(&mut s, "master.rename", json!({"master": "Box", "name": "star"}));
    assert_eq!(answer["name"], "star.1", "{answer}");
    assert_eq!(answer["taken"], true, "{answer}");
    assert_eq!(answer["was"], "Box", "{answer}");
    assert_eq!(master_names(&s, 0), pair(Some("star.1"), Some("Box")));
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Master Properties"));
    // A hidden master holds its name too, and a number that is held is passed over.
    let answer = run(&mut s, "master.rename", json!({"master": "Star", "name": "RING"}));
    assert_eq!((answer["name"].as_str(), answer["taken"].as_bool()), (Some(format!("{}.1", "RING").as_str()), Some(true)), "{answer}");
    let answer = run(&mut s, "master.rename", json!({"master": "Star.1", "name": "Ring.1"}));
    assert_eq!(answer["name"], "Ring.1.1", "a number that is held is passed over: {answer}");
    // A free name is kept as asked, and a master's own name is not taken.
    let answer = run(&mut s, "master.rename", json!({"master": "Ring.1.1", "name": "Crate"}));
    assert_eq!((answer["name"].as_str(), answer["taken"].as_bool()), (Some("Crate"), Some(false)), "{answer}");
    let answer = run(&mut s, "master.rename", json!({"master": "Crate", "name": "CRATE"}));
    assert_eq!((answer["name"].as_str(), answer["taken"].as_bool()), (Some("CRATE"), Some(false)), "{answer}");
    let answer = run(&mut s, "master.rename", json!({"master": "CRATE", "name": "Box"}));
    assert_eq!((answer["name"].as_str(), answer["taken"].as_bool()), (Some("Box"), Some(false)), "the universal name is its own: {answer}");
    assert_eq!(check_session(&s), Ok(()));
}

/// The universal name stays where the two names were equal, and a master that has none gets its old name as one, whatever names it. Catches a `NameU` that follows
/// the name, and a master left with none.
#[test]
fn the_universal_name_stays_and_a_master_with_none_gets_its_old_name() {
    let mut s = drawing();
    run(&mut s, "master.rename", json!({"master": "Box", "name": "Crate"}));
    assert_eq!(master_names(&s, 0), pair(Some("Crate"), Some("Box")));
    s.edit("test: Star has no universal name", |d| {
        Arc::make_mut(d.masters.get_mut(2).unwrap()).name_u = None;
        Ok(())
    })
    .unwrap();
    run(&mut s, "master.rename", json!({"master": "Star", "name": "Planet"}));
    assert_eq!(master_names(&s, 2), pair(Some("Planet"), Some("Star")));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(master_names(&s, 2), pair(Some("Star"), None), "one undo takes both back");
    assert_eq!(check_session(&s), Ok(()));
}

/// An instance's own `Name` follows the rename where it is the old name, or the old name with a point and digits (the digits stay), and its `NameU` stays.
/// Catches a name that stays behind, one that loses its digits, one that follows where it was never the master's, and one that takes another shape's name.
#[test]
fn an_instances_own_name_follows_the_masters_name() {
    let mut s = drawing();
    let second = id_of(&run(&mut s, "page.add", json!({"name": "Second"})));
    let ids: Vec<u32> = (0..9).map(|k| instance(&mut s, "Box", 1, 1.0 + 0.8 * f64::from(k), 2.0)).collect();
    let other = instance(&mut s, "Box", second, 2.0, 2.0);
    let star = instance(&mut s, "Star", 1, 4.0, 6.0);
    give_names(&mut s, ids[0], Some("Box"), Some("Box"));
    give_names(&mut s, ids[1], Some("Box.7"), Some("Box.7"));
    give_names(&mut s, ids[2], Some("Lid"), Some("Lid"));
    give_names(&mut s, ids[3], Some("Box.x"), Some("Box.x"));
    // Another shape holds the name this one would follow to.
    give_names(&mut s, ids[4], Some("Box.9"), Some("Box.9"));
    give_names(&mut s, ids[5], Some("star.1.9"), Some("Nine"));
    // A name of its own as its universal name, and none at all for another.
    give_names(&mut s, ids[6], Some("Box.4"), Some("Keep.me"));
    give_names(&mut s, ids[7], Some("Box.3"), None);
    give_names(&mut s, ids[8], None, Some("Box.2"));
    give_names(&mut s, star, Some("Box.5"), Some("Box.5"));
    run(&mut s, "shape.rename", json!({"id": other, "page": second, "name": "Box"}));

    let answer = run(&mut s, "master.rename", json!({"master": "Box", "name": "star"}));
    assert_eq!(answer["name"], "star.1", "{answer}");

    assert_eq!(shape_names(&s, 1, ids[0]), pair(Some("star.1"), Some("Box")), "the name follows, the universal name stays");
    assert_eq!(shape_names(&s, 1, ids[1]), pair(Some("star.1.7"), Some("Box.7")), "the digits stay");
    assert_eq!(shape_names(&s, 1, ids[2]), pair(Some("Lid"), Some("Lid")), "a name of its own stays");
    assert_eq!(shape_names(&s, 1, ids[3]), pair(Some("Box.x"), Some("Box.x")), "only digits follow the point");
    assert_eq!(shape_names(&s, 1, ids[4]), pair(Some("Box.9"), Some("Box.9")), "another shape of the page holds star.1.9");
    assert_eq!(shape_names(&s, 1, ids[5]), pair(Some("star.1.9"), Some("Nine")));
    assert_eq!(shape_names(&s, 1, ids[6]), pair(Some("star.1.4"), Some("Keep.me")), "its own universal name stays");
    assert_eq!(shape_names(&s, 1, ids[7]), pair(Some("star.1.3"), Some("Box.3")), "a shape with no universal name gets its old name as one");
    assert_eq!(shape_names(&s, 1, ids[8]), pair(None, Some("Box.2")), "a shape with no name of its own has nothing to follow");
    assert_eq!(shape_names(&s, 1, star), pair(Some("Box.5"), Some("Box.5")), "a shape of another master is not an instance");
    assert_eq!(shape_names(&s, second, other), pair(Some("star.1"), Some("Box")), "the other page follows too");
    assert_eq!(check_session(&s), Ok(()));

    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shape_names(&s, 1, ids[0]), pair(Some("Box"), Some("Box")));
    assert_eq!(shape_names(&s, 1, ids[7]), pair(Some("Box.3"), None), "one undo takes the given universal name back");
}

/// A formula that reads an instance by its name works out the same after the rename, also after a save as a `.vsdx` and a reopening, and it follows the shape's size still.
/// Catches a rename that breaks a formula.
#[test]
fn a_formula_that_reads_an_instance_by_name_works_after_the_rename_and_a_reopening() {
    let mut s = drawing();
    let target = instance(&mut s, "Box", 1, 2.0, 2.0);
    let bare = instance(&mut s, "Box", 1, 4.0, 2.0);
    let probe = instance(&mut s, "Star", 1, 6.0, 4.0);
    give_names(&mut s, target, Some("Box"), Some("Box"));
    give_names(&mut s, bare, Some("Box.3"), None);
    run(&mut s, "sheet.set_cell", json!({"id": probe, "cell": "LineWeight", "formula": "Box!Width*0.01"}));
    run(&mut s, "sheet.set_cell", json!({"id": probe, "cell": "FillForegndTrans", "formula": "Box.3!Height*0.01"}));
    let (weight, trans) = (num(doc(&s), probe, "LineWeight"), num(doc(&s), probe, "FillForegndTrans"));

    run(&mut s, "master.rename", json!({"master": "Box", "name": "Crate"}));
    assert_eq!(shape_names(&s, 1, target).0.as_deref(), Some("Crate"));
    assert_eq!(num(doc(&s), probe, "LineWeight"), weight);
    assert_eq!(num(doc(&s), probe, "FillForegndTrans"), trans);
    run(&mut s, "sheet.set_cell", json!({"id": target, "cell": "Width", "formula": "3 in"}));
    run(&mut s, "sheet.set_cell", json!({"id": bare, "cell": "Height", "formula": "4 in"}));
    assert!((num(doc(&s), probe, "LineWeight") - 0.03).abs() < 1.0e-9, "the formula still reads the shape called Box");
    assert!((num(doc(&s), probe, "FillForegndTrans") - 0.04).abs() < 1.0e-9, "and the one that had no universal name");

    let dir = Dir::new();
    let path = dir.path("renamed.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": path}));
    assert_eq!(shape_names(&again, 1, target), pair(Some("Crate"), Some("Box")));
    assert_eq!(shape_names(&again, 1, bare), pair(Some("Crate.3"), Some("Box.3")));
    assert_eq!(master_names(&again, 0), pair(Some("Crate"), Some("Box")));
    run(&mut again, "sheet.set_cell", json!({"id": target, "cell": "Width", "formula": "5 in"}));
    assert!((num(doc(&again), probe, "LineWeight") - 0.05).abs() < 1.0e-9, "the reopened formula reads it too");
    assert_eq!(check_session(&again), Ok(()));
}

/// `master.properties` writes a name the same way: the number where it is taken, the universal name kept and the instances' names followed, in one step called Master Properties.
/// Catches a name written there by another rule.
#[test]
fn master_properties_writes_a_name_as_rename_master_does() {
    let mut s = drawing();
    let id = instance(&mut s, "Box", 1, 2.0, 2.0);
    give_names(&mut s, id, Some("Box"), Some("Box"));
    let answer: Value = run(&mut s, "master.properties", json!({"master": "Box", "name": "star"}));
    assert_eq!(answer["name"], "star.1", "{answer}");
    assert_eq!(answer["taken"], true, "{answer}");
    assert_eq!(master_names(&s, 0), pair(Some("star.1"), Some("Box")));
    assert_eq!(shape_names(&s, 1, id), pair(Some("star.1"), Some("Box")));
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Master Properties"));
    // The same name again changes nothing and is no step.
    let before = snapshot(&s);
    run(&mut s, "master.properties", json!({"master": "star.1", "name": "star.1"}));
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps);
    assert_eq!(check_session(&s), Ok(()));
}

/// A stencil open for editing takes the same rule, and its shapes follow. Catches a rename that looks for names and instances in the drawing.
#[test]
fn a_rename_in_a_stencil_follows_the_shapes_of_that_stencil() {
    let mut made = drawing();
    let id = instance(&mut made, "Box", 1, 3.0, 3.0);
    give_names(&mut made, id, Some("Box"), Some("Box"));
    let mut s = drawing();
    let held = instance(&mut s, "Box", 1, 3.0, 3.0);
    give_names(&mut s, held, Some("Box"), Some("Box"));
    let document_id = diacraft_engine::test_support::add_side_stencil(&mut s, "file-9", "Test", doc(&made).clone()).unwrap();
    run(&mut s, "master.rename", json!({"stencil": "file-9", "master": "Box", "name": "Crate"}));
    let stencil = diacraft_engine::test_support::side_document(&s, &document_id).unwrap();
    let at = stencil.find_shape(Owner::Page(1), id).unwrap();
    assert_eq!(stencil.shape(&at).unwrap().name.as_deref(), Some("Crate"));
    assert_eq!(shape_names(&s, 1, held), pair(Some("Box"), Some("Box")), "the drawing's shape is left");
}
