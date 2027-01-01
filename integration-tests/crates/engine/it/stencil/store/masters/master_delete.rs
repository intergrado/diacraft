//! Delete Master on a master that shapes use (-6): every instance and every member of one becomes a plain shape, each where it was and as big, and the master goes, in one
//! step; a master that something else names is refused. `master.uses` answers what the window asks before a delete.
//!
//! Each test names the wrong result it catches.

use std::sync::Arc;

use diacraft_doc::{Cell, Owner, Shape, Value as CellValue};
use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use diacraft_engine::test_support::{add_side_stencil, set_master_update_caps, side_document};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, id_of};
use crate::stencil::store::document_stencil::drawing;
use crate::stencil::store::stencil_open::refusal;
use crate::support::native_common::Dir;
use crate::{check_session, run, snapshot};

/// An instance of the drawing's master `master` dropped on page `page` -> its id.
fn instance(s: &mut Session, master: &str, page: u32, x: f64, y: f64) -> u32 {
    id_of(&run(s, "shape.drop", json!({"stencil": "document", "master": master, "page": page, "x": x, "y": y})))
}

/// The shape `id` of page `page`, at any depth.
fn shape_of(s: &Session, page: u32, id: u32) -> Shape {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}"));
    Shape::clone(d.shape(&at).unwrap())
}

/// Whether the shape names a master or a shape of one.
fn is_linked(s: &Session, page: u32, id: u32) -> bool {
    let shape = shape_of(s, page, id);
    shape.master.is_some() || shape.master_shape.is_some()
}

/// Where the corners of each of `shapes` (page, id) are on their pages.
fn corners_of(s: &Session, shapes: &[(u32, u32)]) -> Vec<[(f64, f64); 4]> {
    shapes.iter().map(|&(page, id)| shape_corners(doc(s), page, id).unwrap()).collect()
}

fn assert_same_places(was: &[[(f64, f64); 4]], now: &[[(f64, f64); 4]]) {
    assert_eq!(was.len(), now.len());
    for (a, b) in was.iter().zip(now) {
        for (p, q) in a.iter().zip(b) {
            assert!((p.0 - q.0).abs() < 1.0e-9 && (p.1 - q.1).abs() < 1.0e-9, "a corner moved: {a:?} -> {b:?}");
        }
    }
}

/// The SVG picture of each of `pages`.
fn pictures(s: &mut Session, pages: &[u32]) -> Vec<String> {
    let dir = Dir::new();
    pages
        .iter()
        .map(|page| {
            let path = dir.path(&format!("page{page}.svg"));
            run(s, "file.export", json!({"path": path, "page": page}));
            std::fs::read_to_string(&path).unwrap()
        })
        .collect()
}

/// The masters the drawing holds, by name.
fn master_names(s: &Session) -> Vec<String> {
    doc(s).masters.iter().map(|m| m.name.as_deref().unwrap_or("").to_owned()).collect()
}

/// Twelve instances of Box on two pages, six on each, three of them members of one group, one with a fill of its own, and a connector glued between two of them.
/// -> (the session, the second page, the instances as (page, id), the id of the connector).
fn twelve() -> (Session, u32, Vec<(u32, u32)>, u32) {
    let mut s = drawing();
    let second = id_of(&run(&mut s, "page.add", json!({"name": "Second"})));
    let mut shapes = Vec::new();
    for k in 0..6 {
        let x = 1.0 + 1.2 * f64::from(k);
        shapes.push((1, instance(&mut s, "Box", 1, x, 2.0)));
        shapes.push((second, instance(&mut s, "Box", second, x, 5.0)));
    }
    let grouped: Vec<u32> = shapes.iter().filter(|(page, _)| *page == 1).map(|&(_, id)| id).take(3).collect();
    run(&mut s, "shape.group", json!({"ids": grouped, "page": 1}));
    run(&mut s, "sheet.set_cell", json!({"id": shapes[1].1, "page": second, "cell": "FillForegnd", "formula": "RGB(255,0,0)"}));
    let connector = id_of(&run(&mut s, "connector.add", json!({"from": {"id": shapes[6].1}, "to": {"id": shapes[8].1}})));
    (s, second, shapes, connector)
}

/// Delete Master on a master 12 shapes use makes all 12 plain, each where it was and as big, with the glue of the connector kept and the pages drawn as before, in one step that
/// undo takes back and redo does again. Catches a delete that is refused, one that leaves a shape naming a master that is gone, one that moves or resizes a shape, one that breaks
/// the glue or changes the picture, and one of more than one step.
#[test]
fn delete_master_makes_its_instances_plain_shapes_where_they_were_in_one_step() {
    let (mut s, second, shapes, connector) = twelve();
    let before = doc(&s).clone();
    let (masters, steps) = (master_names(&s), snapshot(&s).undo_steps);
    let corners = corners_of(&s, &shapes);
    let drawn = pictures(&mut s, &[1, second]);
    let glue = doc(&s).page(1).unwrap().connects.clone();

    let done = run(&mut s, "master.delete", json!({"masters": ["Box"]}));
    assert_eq!(done["unlinked"], 12, "{done}");
    assert_eq!(done["deleted"].as_array().unwrap().len(), 1, "{done}");
    assert_eq!(master_names(&s), ["Ring", "Star"], "the master is gone, the others stay: {masters:?}");
    for &(page, id) in &shapes {
        assert!(!is_linked(&s, page, id), "shape {id} on page {page} still names a master");
    }
    assert_same_places(&corners, &corners_of(&s, &shapes));
    assert_eq!(doc(&s).page(1).unwrap().connects, glue, "the glue of the connector stays");
    assert!(shape_of(&s, 1, connector).master.is_none());
    assert_eq!(pictures(&mut s, &[1, second]), drawn, "the pages are drawn as before");
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Delete Master"));
    assert_eq!(check_session(&s), Ok(()));

    run(&mut s, "edit.undo", json!({}));
    assert_eq!(*doc(&s), before, "one undo gives the master and its instances back");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(master_names(&s), ["Ring", "Star"]);
    assert!(shapes.iter().all(|&(page, id)| !is_linked(&s, page, id)));
    assert_eq!(check_session(&s), Ok(()));
}

/// The instances of a master with members are plain with all their members, and a shape of another master put inside one of them keeps its link to that master. Catches a member left
/// naming a shape of a master that is gone, and a delete that unlinks another master's shapes.
#[test]
fn the_members_of_an_instance_are_made_plain_and_another_masters_shape_inside_keeps_its_link() {
    let mut s = drawing();
    let a = instance(&mut s, "Box", 1, 2.0, 2.0);
    let b = instance(&mut s, "Star", 1, 4.0, 2.0);
    run(&mut s, "master.from_shapes", json!({"page": 1, "shapes": [a, b], "name": "Pair"}));
    run(&mut s, "shape.delete", json!({"ids": [a, b]}));
    let pair = instance(&mut s, "Pair", 1, 5.0, 5.0);
    let members: Vec<u32> = shape_of(&s, 1, pair).children.iter().map(|m| m.id).collect();
    assert_eq!(members.len(), 2, "the drop of a master of two shapes is a group of two");
    let kept = instance(&mut s, "Box", 1, 6.0, 5.0);
    run(&mut s, "shape.add_to_group", json!({"group": pair, "ids": [kept]}));
    let box_id = shape_of(&s, 1, kept).master.expect("the added shape is still an instance of Box");

    let all: Vec<(u32, u32)> = std::iter::once(pair).chain(members.iter().copied()).chain([kept]).map(|id| (1, id)).collect();
    let corners = corners_of(&s, &all);
    let drawn = pictures(&mut s, &[1]);
    let done = run(&mut s, "master.delete", json!({"masters": ["Pair"]}));
    assert_eq!(done["unlinked"], 1, "one instance: {done}");
    for &id in std::iter::once(&pair).chain(&members) {
        assert!(!is_linked(&s, 1, id), "shape {id} still names the master that is gone");
    }
    assert_eq!(shape_of(&s, 1, kept).master, Some(box_id), "the Box inside keeps its master");
    assert_same_places(&corners, &corners_of(&s, &all));
    assert_eq!(pictures(&mut s, &[1]), drawn);
    assert_eq!(check_session(&s), Ok(()));

    // And Delete Master on Box unlinks the Box inside the now plain group.
    let done = run(&mut s, "master.delete", json!({"masters": ["Box"]}));
    assert_eq!(done["unlinked"], 1, "{done}");
    assert!(!is_linked(&s, 1, kept));
    assert_eq!(check_session(&s), Ok(()));
}

/// A member of an instance is made plain with it when a shape of another master stands before it and holds one more instance of the master that goes. Catches a member that is read after its
/// instance has lost the link: it loses the text, the fill and the place that the master gave it.
#[test]
fn a_member_in_front_of_a_nested_instance_keeps_what_its_master_gave_it() {
    let mut s = drawing();
    let a = instance(&mut s, "Box", 1, 2.0, 2.0);
    let b = instance(&mut s, "Star", 1, 4.0, 2.0);
    run(&mut s, "shape.set_text", json!({"id": a, "text": "kept"}));
    run(&mut s, "shape.format", json!({"ids": [a], "fill": "#ff0000"}));
    for name in ["Pair", "Other"] {
        run(&mut s, "master.from_shapes", json!({"page": 1, "shapes": [a, b], "name": name}));
    }
    run(&mut s, "shape.delete", json!({"ids": [a, b]}));
    let outer = instance(&mut s, "Pair", 1, 5.0, 5.0);
    let member = shape_of(&s, 1, outer).children.iter().next().unwrap().id;
    let drop_in = |s: &mut Session, group: u32, master: &str| {
        let params = json!({"stencil": "document", "master": master, "x": 5.0, "y": 5.0});
        id_of(&run(s, "shape.in_group", json!({"group": group, "command": "shape.drop", "params": params})))
    };
    let between = drop_in(&mut s, outer, "Other");
    let inner = drop_in(&mut s, between, "Pair");
    run(&mut s, "shape.in_group", json!({"group": outer, "command": "shape.order", "params": {"ids": [member], "to": "front"}}));
    let drawn = pictures(&mut s, &[1]);

    let done = run(&mut s, "master.delete", json!({"masters": ["Pair"]}));
    assert_eq!(done["unlinked"], 2, "{done}");
    for id in [outer, member, inner] {
        assert!(!is_linked(&s, 1, id), "shape {id} still names the master that is gone");
    }
    assert!(is_linked(&s, 1, between), "the shape of the other master keeps its link");
    assert!(shape_of(&s, 1, member).text.is_some(), "the member holds the text its master gave it");
    assert_eq!(pictures(&mut s, &[1]), drawn, "the page is drawn as before");
    assert_eq!(check_session(&s), Ok(()));
}

/// A master a style names is refused in words and nothing changes, instances or no instances. Catches a delete that leaves a pattern of a style dangling, and one that unlinks
/// shapes before it refuses.
#[test]
fn a_master_a_style_names_is_refused_and_its_instances_are_left_as_they_are() {
    let mut s = drawing();
    let id = instance(&mut s, "Box", 1, 3.0, 3.0);
    s.edit("test: a style names Box", |d| {
        let style = Arc::make_mut(d.styles.get_mut(0).unwrap());
        let cell = Cell::with_formula("USE(\"Box\")", CellValue::from_number(2.0));
        Arc::make_mut(&mut style.sheet).cells.insert("LinePattern".into(), cell);
        Ok(())
    })
    .unwrap();
    let said = refusal(&mut s, "master.delete", json!({"masters": ["Box"]}));
    assert!(said.contains("Box is used by") && said.contains("1 style") && said.contains("change them first"), "{said}");
    assert!(is_linked(&s, 1, id));
    let answer = run(&mut s, "master.uses", json!({"masters": ["Box"]}));
    assert_eq!(answer["shapes"], 1, "{answer}");
    assert!(answer["others"].as_str().unwrap().contains("1 style"), "{answer}");
}

/// A shape that names a master by USE and is no instance of it (a line pattern) keeps the master (Q-B1). Catches a delete that leaves the shape's line naming nothing.
#[test]
fn a_shape_that_names_a_master_by_use_and_is_no_instance_of_it_refuses_the_delete() {
    let mut s = drawing();
    let first = instance(&mut s, "Box", 1, 2.0, 2.0);
    let other = instance(&mut s, "Star", 1, 5.0, 2.0);
    run(&mut s, "sheet.set_cell", json!({"id": other, "cell": "LinePattern", "formula": "USE(\"Box\")"}));
    let said = refusal(&mut s, "master.delete", json!({"masters": ["Box"]}));
    assert!(said.contains("Box is used by"), "{said}");
    assert!(is_linked(&s, 1, first) && is_linked(&s, 1, other));
}

/// `master.delete` of several masters refuses all of them when one is refused, and unlinks the instances of all of them in one step when none is.
#[test]
fn several_masters_are_deleted_in_one_step_and_the_answer_counts_all_their_instances() {
    let mut s = drawing();
    let a = instance(&mut s, "Box", 1, 2.0, 2.0);
    let b = instance(&mut s, "Star", 1, 4.0, 2.0);
    let steps = snapshot(&s).undo_steps;
    let done = run(&mut s, "master.delete", json!({"masters": ["Box", "Star", "box"]}));
    assert_eq!(done["unlinked"], 2, "a master named twice counts once: {done}");
    assert_eq!(master_names(&s), ["Ring"]);
    assert!(!is_linked(&s, 1, a) && !is_linked(&s, 1, b));
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
}

/// The Delete key's step is called Delete (Q-B2): `by_key` says it came from the key. Catches the menu's name for the key.
#[test]
fn a_delete_by_the_key_is_a_step_called_delete() {
    let mut s = drawing();
    run(&mut s, "master.delete", json!({"masters": ["Star"], "by_key": true}));
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Delete"));
    assert_eq!(master_names(&s), ["Box", "Ring"]);
}

/// Past the cap the delete is refused in words and nothing changes. Catches a delete that unlinks part of the instances, and one that says nothing of the count.
#[test]
fn past_the_cap_of_instances_the_delete_is_refused_and_nothing_changes() {
    let mut s = drawing();
    for x in [2.0, 4.0, 6.0] {
        instance(&mut s, "Box", 1, x, 2.0);
    }
    set_master_update_caps(&mut s, 2, 1_000);
    let said = refusal(&mut s, "master.delete", json!({"masters": ["Box"]}));
    assert!(said.contains("Deleting Box would change too many shapes at once: nothing was changed."), "{said}");
    let answer = run(&mut s, "master.uses", json!({"masters": ["Box"]}));
    assert_eq!(answer["shapes"], 3, "{answer}");
    assert!(answer["others"].as_str().unwrap().contains("too many shapes"), "{answer}");
    set_master_update_caps(&mut s, 3, 1_000);
    assert_eq!(run(&mut s, "master.delete", json!({"masters": ["Box"]}))["unlinked"], 3);
}

/// A plain shape holds what its master gave it, so a delete that would write more into its shapes than it may is refused, however few they are.
/// Catches a limit that counts the shapes alone, which lets a few shapes of a large master fill the memory.
#[test]
fn a_delete_that_would_write_too_much_into_the_shapes_is_refused_and_nothing_changes() {
    let mut s = drawing();
    let id = instance(&mut s, "Box", 1, 2.0, 2.0);
    set_master_update_caps(&mut s, 1_000, 1);
    let said = refusal(&mut s, "master.delete", json!({"masters": ["Box"]}));
    assert!(said.contains("Deleting Box would change too many shapes at once: nothing was changed."), "{said}");
    assert!(is_linked(&s, 1, id));
    let answer = run(&mut s, "master.uses", json!({"masters": ["Box"]}));
    assert!(answer["others"].as_str().unwrap().contains("too many shapes"), "{answer}");
}

/// A formula may be written anew for each shape that is made plain, so the limit counts its length too. Catches a limit that counts cells alone, which
/// a master of few cells with very long formulas passes.
#[test]
fn the_length_of_the_masters_formulas_counts_against_the_delete_limit() {
    let mut s = drawing();
    instance(&mut s, "Box", 1, 2.0, 2.0);
    s.edit("test: a long formula in Box", |d| {
        let master = Arc::make_mut(d.masters.get_mut(0).unwrap());
        master.edit_shapes(|list| {
            let shape = Arc::make_mut(list.get_mut(0).unwrap());
            let formula = format!("IF(0,\"{}\",0)", "a".repeat(64_000));
            Arc::make_mut(&mut shape.sheet).cells.insert("Angle".into(), Cell::with_formula(&formula, CellValue::from_number(0.0)));
        });
        Ok(())
    })
    .unwrap();
    set_master_update_caps(&mut s, 1_000, 100);
    let said = refusal(&mut s, "master.delete", json!({"masters": ["Box"]}));
    assert!(said.contains("too many shapes"), "{said}");
    set_master_update_caps(&mut s, 1_000, 1_000);
    assert_eq!(run(&mut s, "master.delete", json!({"masters": ["Box"]}))["unlinked"], 1);
}

/// `master.uses` says how many shapes are instances and, only where the delete would be refused, the words of the refusal. It changes nothing. Catches a count of zero for a
/// master shapes use, words where the delete would go through, and a query that writes a step.
#[test]
fn master_uses_counts_the_instances_and_gives_the_words_that_would_refuse() {
    let mut s = drawing();
    for x in [2.0, 4.0] {
        instance(&mut s, "Box", 1, x, 2.0);
    }
    let before = snapshot(&s);
    let answer = run(&mut s, "master.uses", json!({"masters": ["Box", "Ring"]}));
    assert_eq!(answer["shapes"], 2, "{answer}");
    assert_eq!(answer["others"], Value::Null, "{answer}");
    let none = run(&mut s, "master.uses", json!({"stencil": "document", "masters": ["Star"]}));
    assert_eq!(none["shapes"], 0, "{none}");
    assert_eq!(snapshot(&s), before, "a query changes nothing");
    let e = s.execute("master.uses", &json!({"masters": ["Nothing"]})).unwrap_err().to_string();
    assert!(e.contains("no master `Nothing`"), "{e}");
}

/// The same in a stencil open for editing, for the shapes of that stencil: they become plain, and the drawing is left as it is. Catches a delete that looks for instances in the drawing
/// when the master is a stencil's.
#[test]
fn in_a_stencil_the_shapes_of_that_stencil_are_made_plain() {
    let mut made = drawing();
    let id = instance(&mut made, "Box", 1, 3.0, 3.0);
    let mut s = drawing();
    let held = instance(&mut s, "Box", 1, 3.0, 3.0);
    let document_id = add_side_stencil(&mut s, "file-9", "Test", doc(&made).clone()).unwrap();
    let done = run(&mut s, "master.delete", json!({"stencil": "file-9", "masters": ["Box"]}));
    assert_eq!(done["unlinked"], 1, "{done}");
    let stencil = side_document(&s, &document_id).unwrap();
    let at = stencil.find_shape(Owner::Page(1), id).unwrap();
    assert!(stencil.shape(&at).unwrap().master.is_none());
    assert!(!stencil.masters.iter().any(|m| m.name.as_deref() == Some("Box")));
    assert!(is_linked(&s, 1, held), "the drawing's own shape is untouched");
    assert!(master_names(&s).contains(&"Box".to_owned()));
}

/// A master another master's shape names is refused, in a stencil too. Catches a delete that leaves a master with a member naming a shape of a master that is gone.
#[test]
fn a_master_another_master_holds_an_instance_of_is_refused_in_a_stencil() {
    let mut made = drawing();
    let id = instance(&mut made, "Box", 1, 3.0, 3.0);
    run(&mut made, "shape.delete", json!({"ids": [id]}));
    made.edit("test: a shape of Star is an instance of Box", |d| {
        let box_id = d.masters.get(0).unwrap().id;
        let star = Arc::make_mut(d.masters.get_mut(2).unwrap());
        star.edit_shapes(|list| {
            let shape = Arc::make_mut(list.get_mut(0).unwrap());
            shape.master = Some(box_id);
        });
        Ok(())
    })
    .unwrap();
    let mut s = drawing();
    let document_id = add_side_stencil(&mut s, "file-9", "Test", doc(&made).clone()).unwrap();
    let said = refusal(&mut s, "master.delete", json!({"stencil": "file-9", "masters": ["Box"]}));
    assert!(said.contains("Box is used by") && said.contains("this stencil"), "{said}");
    assert!(side_document(&s, &document_id).unwrap().masters.iter().any(|m| m.name.as_deref() == Some("Box")));
}

/// Cut deletes by the same rule: the instances become plain and the masters are on the clipboard. Catches a Cut that refuses a master in use.
#[test]
fn cut_of_a_master_shapes_use_makes_them_plain_too() {
    let mut s = drawing();
    let id = instance(&mut s, "Box", 1, 3.0, 3.0);
    run(&mut s, "master.cut", json!({"masters": ["Box"]}));
    assert_eq!(master_names(&s), ["Ring", "Star"]);
    assert!(!is_linked(&s, 1, id));
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Cut"));
    assert!(s.clipboard().is_some());
}
