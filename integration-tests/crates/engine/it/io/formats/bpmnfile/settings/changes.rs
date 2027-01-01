//! What becomes of the settings when the drawing changes, one test for each row of its table but those of the clipboard and the files. Nothing but the shapes and their rows is
//! changed by any of these: the entries are as they were.

use super::*;
use crate::check_session;
use crate::support::simulation_drawing::join;

/// Runs `id` with `params` and expects the shapes that `expected` names to have the key `t` after it, no other shape one, and no entry more or less. One Undo and one Redo take it all back and
/// forth. → the answer.
#[track_caller]
fn leads_to(s: &mut Session, (id, params): (&str, Json), expected: impl FnOnce(&Json, &Document) -> Vec<(u32, u32)>) -> Json {
    let (before, entries) = (rows(doc(s)), text(doc(s)));
    let answer = run(s, id, params);
    let mut expected: Vec<(String, String)> = expected(&answer, doc(s)).iter().map(|(page, id)| (format!("p{page}.s{id}"), "t".to_owned())).collect();
    let mut found = rows(doc(s));
    expected.sort();
    found.sort();
    assert_eq!(found, expected, "{id}: {answer}");
    assert_eq!(text(doc(s)), entries, "{id} adds no entry");
    let after = rows(doc(s));
    run(s, "edit.undo", json!({}));
    assert_eq!((rows(doc(s)), text(doc(s))), (before, entries.clone()), "{id}, undone");
    run(s, "edit.redo", json!({}));
    assert_eq!((rows(doc(s)), text(doc(s))), (after, entries), "{id}, done again");
    check_session(s).unwrap();
    answer
}

#[test]
fn a_duplicate_and_every_copy_of_an_array_have_the_key_of_their_shape() {
    let (mut s, task) = with_a_task();
    leads_to(&mut s, ("shape.duplicate", json!({"page": 1, "ids": [task]})), |answer, _| vec![(1, task), (1, ids(answer)[0])]);
    run(&mut s, "edit.undo", json!({}));
    let grid = json!({"page": 1, "ids": [task], "rows": 2, "row_spacing": 1, "columns": 2, "column_spacing": 1.5, "between": "centers", "match_rotation": false});
    leads_to(&mut s, ("shape.array", grid), |answer, _| {
        let copies = ids(answer);
        assert_eq!(copies.len(), 3, "{answer}");
        std::iter::once(task).chain(copies).map(|id| (1, id)).collect()
    });
}

/// A copy that is dragged is the duplicate at the place where it is let go.
#[test]
fn a_copy_dragged_away_has_the_key() {
    let (mut s, task) = with_a_task();
    let away = json!({"page": 1, "ids": [task], "dx": 2, "dy": 1});
    leads_to(&mut s, ("shape.duplicate", away), |answer, _| vec![(1, task), (1, ids(answer)[0])]);
}

#[test]
fn a_copy_of_a_page_has_the_keys_of_the_page_and_of_its_shapes() {
    let (mut s, task) = with_a_task();
    hold(&mut s, &["t", "p"]);
    s.edit("test: a row", |doc| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        put(&mut page.sheet, ROW, "p");
        Ok(())
    })
    .unwrap();
    let entries = text(doc(&s));
    let copy = number(&run(&mut s, "page.duplicate", json!({"id": 1}))["id"]);
    let of = |page: u32| [(format!("p{page}"), "p".to_owned()), (format!("p{page}.s{task}"), "t".to_owned())];
    assert_eq!(rows(doc(&s)), [of(1), of(copy)].concat());
    assert_eq!(text(doc(&s)), entries);
    run(&mut s, "page.move", json!({"id": copy, "to": 0}));
    run(&mut s, "page.rename", json!({"id": copy, "name": "Again"}));
    assert_eq!(rows(doc(&s)), [of(copy), of(1)].concat(), "a page that is moved or renamed keeps what it has");
    run(&mut s, "page.delete", json!({"id": copy}));
    assert_eq!((rows(doc(&s)), text(doc(&s))), (of(1).to_vec(), entries));
}

#[test]
fn a_shape_keeps_its_key_in_a_group_and_out_of_it_and_a_copy_of_the_group_has_it_too() {
    let (mut s, task) = with_a_task();
    let other = drop_shape(&mut s, "bpmn.task", 6.0, 4.0);
    let made = leads_to(&mut s, ("shape.group", json!({"page": 1, "ids": [task, other]})), |_, _| vec![(1, task)]);
    let group = number(&made["id"]);
    let made = leads_to(&mut s, ("shape.duplicate", json!({"page": 1, "ids": [group]})), |answer, doc| {
        let copy = doc.page(1).unwrap().shapes.iter().find(|shape| shape.id == ids(answer)[0]).unwrap();
        vec![(1, task), (1, copy.children.get(0).unwrap().id)]
    });
    let inside = key_holders(doc(&s));
    for group in [group, ids(&made)[0]] {
        leads_to(&mut s, ("shape.ungroup", json!({"page": 1, "ids": [group]})), |_, _| inside.clone());
    }
}

/// The shapes that have the key `t`.
fn key_holders(doc: &Document) -> Vec<(u32, u32)> {
    let shapes = |page: u32| doc.page(page).unwrap().shapes.walk().map(|(shape, _)| shape.id).collect::<Vec<_>>();
    let all = doc.pages.iter().flat_map(|page| shapes(page.id).into_iter().map(|id| (page.id, id)));
    all.filter(|(page, id)| key(doc, *page, *id).as_deref() == Some("t")).collect()
}

#[test]
fn a_container_a_lane_a_layer_and_another_page_change_nothing() {
    let (mut s, task) = with_a_task();
    leads_to(&mut s, ("container.add", json!({"page": 1, "ids": [task]})), |_, _| vec![(1, task)]);
    run(&mut s, "layer.add", json!({"name": "Draft"}));
    leads_to(&mut s, ("layer.assign", json!({"ids": [task], "layers": ["Draft"]})), |_, _| vec![(1, task)]);
    drop_shape(&mut s, "bpmn.pool", 5.0, 2.0);
    leads_to(&mut s, ("shape.move", json!({"page": 1, "ids": [task], "dx": 2, "dy": -2})), |_, _| vec![(1, task)]);
    let to = number(&run(&mut s, "page.add", json!({}))["id"]);
    leads_to(&mut s, ("shape.transfer_page", json!({"page": 1, "ids": [task], "to": to})), |answer, _| vec![(to, ids(answer)[0])]);
}

#[test]
fn another_kind_and_another_shape_keep_the_row() {
    let (mut s, task) = with_a_task();
    leads_to(&mut s, ("shapedata.set", json!({"id": task, "row": "BpmnTaskType", "value": "User"})), |_, _| vec![(1, task)]);
    let only = |doc: &Document| {
        let shapes: Vec<(u32, u32)> = doc.page(1).unwrap().shapes.iter().map(|shape| (1, shape.id)).collect();
        assert_eq!(shapes.len(), 1);
        shapes
    };
    let made = leads_to(&mut s, ("shape.change", json!({"page": 1, "ids": [task], "master": "bpmn.sub-process"})), |_, doc| only(doc));
    leads_to(&mut s, ("shape.change", json!({"page": 1, "ids": [number(&made["changed"][0])], "master": "rectangle"})), |_, doc| only(doc));
}

#[test]
fn a_task_that_becomes_a_sub_process_with_a_page_of_its_own_keeps_the_row() {
    let (mut s, task) = with_a_task();
    leads_to(&mut s, ("process.create_subprocess", json!({"page": 1, "id": task})), |_, doc| {
        let shapes = doc.page(1).unwrap().shapes.iter();
        shapes.map(|shape| (1, shape.id)).collect()
    });
}

/// Both parts have what the flow had.
#[test]
fn both_parts_of_a_split_flow_have_the_key() {
    let mut s = crate::blank_session();
    // The page of a new drawing says so, and the bare page of this session does not.
    run(&mut s, "page.set_routing", json!({"split": true}));
    let (from, to) = (drop_shape(&mut s, "bpmn.task", 2.0, 5.0), drop_shape(&mut s, "bpmn.task", 9.0, 5.0));
    let flow = join(&mut s, from, to);
    hold(&mut s, &["t"]);
    name(&mut s, flow, "t");
    leads_to(&mut s, ("shape.drop", json!({"master": "bpmn.task", "page": 1, "x": 5.5, "y": 5.0})), |answer, _| {
        assert_eq!(answer["split"]["cut"], flow, "{answer}");
        vec![(1, flow), (1, number(&answer["split"]["added"]))]
    });
}

#[test]
fn a_shape_that_is_deleted_takes_its_row_along_and_undo_brings_all_of_it_back() {
    let (mut s, task) = with_a_task();
    leads_to(&mut s, ("shape.delete", json!({"page": 1, "ids": [task]})), |_, _| Vec::new());
    assert_eq!(keys(doc(&s)), ["t"], "the open drawing keeps the entry");
}

/// A resource that is deleted takes its row along, with no BPMN file needed.
#[test]
fn bpmnkeep_v15_a_resource_that_is_deleted_takes_its_row_along() {
    let mut s = drawing(&["Clerk", "Finance"]);
    hold(&mut s, &["one", "two"]);
    s.edit("test: rows", |doc| {
        put(&mut doc.sheet, "BpmnResource_1_Settings", "one");
        put(&mut doc.sheet, "BpmnResource_2_Settings", "two");
        Ok(())
    })
    .unwrap();
    let before = rows(doc(&s));
    assert_eq!(before.len(), 2);
    run(&mut s, "bpmn.resource_delete", json!({"resource": 1}));
    assert_eq!(rows(doc(&s)), before[1..]);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(rows(doc(&s)), before);
}

/// A row that a master gives is no key.
#[test]
fn a_shape_dropped_from_a_master_that_was_made_of_one_with_settings_has_no_row_of_its_own() {
    let (mut s, task) = with_a_task();
    run(&mut s, "master.from_shapes", json!({"stencil": "document", "page": 1, "shapes": [task], "name": "Kept"}));
    assert_eq!(rows(doc(&s)), [(format!("p1.s{task}"), "t".to_owned())]);
    let made = number(&run(&mut s, "shape.drop", json!({"stencil": "document", "master": "Kept", "page": 1, "x": 7, "y": 4}))["id"]);
    assert_eq!(key(doc(&s), 1, made), None);
    assert_eq!(keys(doc(&s)), ["t"]);
}

/// And the last row of the table.
#[test]
fn bpmnkeep_e4_a_person_deletes_the_row_or_types_the_key_of_another_entry() {
    let (mut s, task) = with_a_task();
    let other = drop_shape(&mut s, "bpmn.task", 6.0, 4.0);
    run(&mut s, "sheet.add_row", json!({"page": 1, "id": other, "section": "User", "name": ROW}));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": other, "cell": "User.bpmn_settings", "formula": "\"t\""}));
    assert_eq!(key(doc(&s), 1, other).as_deref(), Some("t"));
    run(&mut s, "sheet.delete_row", json!({"page": 1, "id": task, "section": "User", "row": ROW}));
    assert_eq!(rows(doc(&s)), [(format!("p1.s{other}"), "t".to_owned())]);
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({"path": dir.path("a.diacraft")}));
    let again = opened(&dir.path("a.diacraft"));
    assert_eq!(keys(doc(&again)), ["t"], "a key that was typed names the entry as well");
}

#[test]
fn a_drawing_without_settings_gets_no_data_by_any_of_these() {
    let mut s = crate::blank_session();
    let before = doc(&s).diacraft.clone();
    let task = drop_shape(&mut s, "bpmn.task", 3.0, 4.0);
    let copy = ids(&run(&mut s, "shape.duplicate", json!({"page": 1, "ids": [task]})))[0];
    let group = number(&run(&mut s, "shape.group", json!({"page": 1, "ids": [task, copy]}))["id"]);
    run(&mut s, "shape.ungroup", json!({"page": 1, "ids": [group]}));
    run(&mut s, "shape.change", json!({"page": 1, "ids": [task], "master": "bpmn.sub-process"}));
    let page = number(&run(&mut s, "page.duplicate", json!({"id": 1}))["id"]);
    run(&mut s, "page.delete", json!({"id": page}));
    run(&mut s, "shape.delete", json!({"page": 1, "ids": [copy]}));
    assert_eq!((rows(doc(&s)), &doc(&s).diacraft), (Vec::new(), &before));
}

/// The undo steps share the entries, so an edit of the drawing pays for none of them, and a change of the entries pays for them once.
#[test]
fn fifty_edits_beside_an_entry_of_five_mebibytes_cost_what_they_cost_without_it() {
    const LARGE: usize = 5 << 20;
    let (mut s, task) = with_a_task();
    let moved = |s: &mut Session| {
        let before = s.history().unwrap().undo_bytes();
        for _ in 0..50 {
            run(s, "shape.move", json!({"page": 1, "ids": [task], "dx": 0.01, "dy": 0}));
        }
        s.history().unwrap().undo_bytes() - before
    };
    let without = moved(&mut s);
    let held = s.history().unwrap().undo_bytes();
    let large = entry("t").replace(SECRET, &"x".repeat(LARGE));
    let children = raw_element(&parse(data(&large).as_bytes()).unwrap()).children;
    let Some(RawNode::Element(settings)) = children.into_iter().next() else { panic!("no element") };
    s.edit("test: a large entry", |doc| {
        assert!(doc.set_diacraft_child_as_given("bpmn_settings", Some(settings.children)));
        Ok(())
    })
    .unwrap();
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.redo", json!({}));
    let with = moved(&mut s);
    assert!(with < without + (LARGE as u64) / 2, "50 edits cost {with} bytes beside the entry and {without} without it");
    // The step that takes the entry out keeps it, and is charged for it.
    let before = s.history().unwrap().undo_bytes();
    hold(&mut s, &["t"]);
    let charged = s.history().unwrap().undo_bytes() - before;
    assert!(((LARGE as u64)..2 * (LARGE as u64)).contains(&charged), "the step was charged {charged} bytes, after {held}");
    for _ in 0..52 {
        run(&mut s, "edit.undo", json!({}));
    }
    assert_eq!(text(doc(&s)).len(), format!("<dc:bpmn_settings>{}</dc:bpmn_settings>", entry("t")).len());
    check_session(&s).unwrap();
}
