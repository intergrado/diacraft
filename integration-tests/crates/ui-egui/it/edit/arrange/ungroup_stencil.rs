//! Ungroup, Remove from Group, Group and Convert to Group on a grouped shape of a stencil, through the window: a person is asked before a link to a master goes. Group and
//! Convert to Group on a part ask nothing and leave the shape its master, so Ungroup asks afterwards as before; a shape that a lock keeps whole is refused with no question.

use egui::{Key, Modifiers};
use serde_json::{Value, json};

use crate::edit::text::editing::{edit_window, key};
use crate::panes::panes::click_on;
use crate::support::{Rest, Window, call, controlled, run_command};

/// A window with one Cube on the page: its `ID` and those of its two parts.
fn with_a_cube() -> (Window, u32, [u32; 2]) {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "shape.drop", json!({"master": "cube", "page": 1, "x": 4.0, "y": 5.0}));
    w.rest();
    let cube = page_shapes(&w)[0];
    let parts: Vec<u32> = shape_of(&w, cube).children.iter().map(|part| part.id).collect();
    w.state_mut().select(&[cube]);
    w.rest();
    (w, cube, [parts[0], parts[1]])
}

fn page_shapes(w: &Window) -> Vec<u32> {
    w.state().session().document().unwrap().page(1).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

fn shape_of(w: &Window, id: u32) -> diacraft_engine::doc::Shape {
    let d = w.state().session().document().unwrap();
    let at = d.find_shape(diacraft_engine::doc::Owner::Page(1), id).unwrap();
    d.shape(&at).map(|shape| (**shape).clone()).unwrap()
}

fn members(w: &Window, id: u32) -> Vec<u32> {
    shape_of(w, id).children.iter().map(|part| part.id).collect()
}

/// The members of shape `id` that are shapes and no markers of deleted ones.
fn live(w: &Window, id: u32) -> Vec<u32> {
    shape_of(w, id).children.iter().filter(|part| !part.del).map(|part| part.id).collect()
}

/// Ungroup of the shape `id` asks its question, and with OK no shape of the page names a master.
fn ungroup_asks(w: &mut Window, id: u32) {
    w.state_mut().select(&[id]);
    w.rest();
    choose(w, "menu.ObjectsUngroup");
    assert!(asked(w), "the question comes as before");
    click_on(w, "breakmaster.ok");
    w.rest();
    let mut shapes: Vec<u32> = page_shapes(w);
    while let Some(shape) = shapes.pop() {
        assert!(!linked(w, shape), "shape {shape} names a master");
        shapes.extend(live(w, shape));
    }
}

fn linked(w: &Window, id: u32) -> bool {
    let shape = shape_of(w, id);
    shape.master.is_some() || shape.master_shape.is_some()
}

fn choose(w: &mut Window, item: &str) {
    click_on(w, "ribbon.Home.ObjectsGroupMenu");
    click_on(w, item);
    w.rest();
}

fn asked(w: &Window) -> bool {
    w.state().element("breakmaster.ok").is_some()
}

fn selected(w: &Window) -> Vec<u32> {
    let mut ids = w.state().selection().to_vec();
    ids.sort_unstable();
    ids
}

fn next_undo(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|history| history.next_undo_label()).map(str::to_owned)
}

#[test]
fn ungroup_of_a_cube_asks_and_selects_its_three_faces() {
    let (mut w, cube, [top, side]) = with_a_cube();
    let before = w.state().session().revision();
    choose(&mut w, "menu.ObjectsUngroup");
    assert!(asked(&w), "the question");
    assert_eq!(w.state().session().revision(), before, "nothing is done yet");
    click_on(&mut w, "breakmaster.cancel");
    w.rest();
    assert_eq!((page_shapes(&w), w.state().session().revision(), linked(&w, cube)), (vec![cube], before, true), "Cancel changes nothing");
    choose(&mut w, "menu.ObjectsUngroup");
    click_on(&mut w, "breakmaster.ok");
    w.rest();
    assert_eq!(page_shapes(&w), [top, side, cube]);
    assert_eq!(selected(&w), [cube, top, side], "all three are selected");
    assert!([cube, top, side].iter().all(|id| !linked(&w, *id)));
    assert_eq!(next_undo(&w).as_deref(), Some("Ungroup"));
    run_command(&mut w, "edit.undo", json!({}));
    w.rest();
    assert_eq!((page_shapes(&w), linked(&w, cube)), (vec![cube], true), "one Undo brings back the cube");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn enter_breaks_the_link_and_escape_does_not() {
    let (mut w, cube, [top, side]) = with_a_cube();
    choose(&mut w, "menu.ObjectsUngroup");
    assert!(asked(&w), "the question");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!asked(&w), "Escape is Cancel");
    assert_eq!((page_shapes(&w), linked(&w, cube)), (vec![cube], true), "Escape leaves the link");
    choose(&mut w, "menu.ObjectsUngroup");
    assert!(asked(&w), "the question again");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(!asked(&w), "Enter answers the card");
    assert_eq!(page_shapes(&w), [top, side, cube], "Enter breaks the link");
    assert!([cube, top, side].iter().all(|id| !linked(&w, *id)));
    assert_eq!(next_undo(&w).as_deref(), Some("Ungroup"));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn one_part_selected_can_be_grouped_removed_and_converted_and_not_ungrouped() {
    let (mut w, _, [top, _]) = with_a_cube();
    w.state_mut().select(&[top]);
    w.rest();
    for live in ["arrange.group", "arrange.remove_from_group", "arrange.convert_to_group"] {
        assert_eq!(w.state().command_enabled(live), Ok(()), "{live}");
    }
    for gray in ["arrange.ungroup", "arrange.add_to_group"] {
        assert!(w.state().command_enabled(gray).is_err(), "{gray}");
    }
}

#[test]
fn a_part_leaves_its_shape_after_the_question() {
    let (mut w, cube, [top, side]) = with_a_cube();
    w.state_mut().select(&[top]);
    w.rest();
    let before = w.state().session().revision();
    choose(&mut w, "menu.ObjectsRemoveFromGroup");
    assert!(asked(&w), "the question");
    assert_eq!(w.state().session().revision(), before);
    click_on(&mut w, "breakmaster.ok");
    w.rest();
    assert_eq!(members(&w, cube), [side], "the rest stays a group");
    assert!(!linked(&w, cube) && !linked(&w, side) && !linked(&w, top));
    assert_eq!(next_undo(&w).as_deref(), Some("Remove from Group"));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_part_and_a_shape_in_no_group_both_leave_their_places_after_the_question() {
    let (mut w, cube, [top, side]) = with_a_cube();
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 8.0, "y": 2.0}));
    w.rest();
    let beside = *page_shapes(&w).iter().find(|id| **id != cube).unwrap();
    w.state_mut().select(&[top, beside]);
    w.rest();
    choose(&mut w, "menu.ObjectsRemoveFromGroup");
    assert!(asked(&w), "the question");
    click_on(&mut w, "breakmaster.ok");
    w.rest();
    assert_eq!(members(&w, cube), [side], "the part is out of the cube");
    assert!(page_shapes(&w).contains(&beside), "the shape in no group stays");
    assert!(!linked(&w, cube) && !linked(&w, side) && !linked(&w, top));
    assert_eq!(next_undo(&w).as_deref(), Some("Remove from Group"));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_part_is_grouped_alone_with_no_question_and_the_shape_keeps_its_master() {
    let (mut w, cube, [top, side]) = with_a_cube();
    w.state_mut().select(&[top]);
    w.rest();
    choose(&mut w, "menu.ObjectsGroup");
    assert!(!asked(&w), "nothing is asked of a part");
    let front = *page_shapes(&w).last().unwrap();
    assert_eq!(members(&w, front), [top], "the face stands in a group of its own, in front");
    assert_eq!(live(&w, cube), [side]);
    assert_eq!((linked(&w, cube), linked(&w, side), linked(&w, front), linked(&w, top)), (true, true, false, false));
    assert_eq!(next_undo(&w).as_deref(), Some("Group"));
    ungroup_asks(&mut w, cube);
    run_command(&mut w, "edit.undo", json!({}));
    run_command(&mut w, "edit.undo", json!({}));
    w.rest();
    assert_eq!((page_shapes(&w), members(&w, cube), linked(&w, cube)), (vec![cube], vec![top, side], true), "one Undo gives it all back");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_locked_shape_is_refused_with_no_question() {
    let (mut w, cube, [top, _]) = with_a_cube();
    run_command(&mut w, "sheet.set_cell", json!({"id": cube, "page": 1, "cell": "LockGroup", "formula": "1"}));
    let before = w.state().session().revision();
    for (selection, item) in [(cube, "menu.ObjectsUngroup"), (top, "menu.ObjectsRemoveFromGroup")] {
        w.state_mut().select(&[selection]);
        w.rest();
        choose(&mut w, item);
        assert!(!asked(&w), "{item}: a lock is not asked about");
        assert_eq!(w.state().session().revision(), before, "{item}");
    }
}

/// A program is one that asks over the control channel; a command that the window runs by itself is the person's.
#[test]
fn a_program_is_never_asked() {
    let (mut w, tx) = controlled();
    let run = |w: &mut Window, command: &str, params: Value| call(w, &tx, "engine.execute", json!({"command": command, "params": params}));
    run(&mut w, "file.new", json!({})).unwrap();
    run(&mut w, "shape.drop", json!({"master": "cube", "page": 1, "x": 4.0, "y": 5.0})).unwrap();
    let cube = page_shapes(&w)[0];
    let parts: Vec<u32> = shape_of(&w, cube).children.iter().map(|part| part.id).collect();
    run(&mut w, "edit.select", json!({"ids": [cube]})).unwrap();
    let refused = run(&mut w, "arrange.ungroup", json!({})).unwrap_err();
    assert!(refused.contains("Cube was made from a master, and Ungroup breaks its link") && refused.contains("break_master"), "{refused}");
    w.rest();
    assert!(!asked(&w) && linked(&w, cube), "no question, and nothing is done");
    run(&mut w, "arrange.ungroup", json!({"break_master": true})).unwrap();
    w.rest();
    assert_eq!(page_shapes(&w), [parts[0], parts[1], cube]);
}

#[test]
fn a_part_becomes_a_group_at_its_place_with_no_question() {
    let (mut w, cube, [top, side]) = with_a_cube();
    w.state_mut().select(&[top]);
    w.rest();
    choose(&mut w, "menu.ObjectsConvertToGroup");
    assert!(!asked(&w), "nothing is asked of a part");
    assert_eq!(members(&w, cube), [top, side]);
    assert_eq!(shape_of(&w, top).kind, diacraft_engine::doc::ShapeType::Group);
    assert_eq!((linked(&w, cube), linked(&w, side), linked(&w, top)), (true, true, true), "both keep their link");
    assert_eq!(selected(&w), [top], "still selected inside the cube");
    assert_eq!(next_undo(&w).as_deref(), Some("Convert to Group"));
    ungroup_asks(&mut w, cube);
    run_command(&mut w, "edit.undo", json!({}));
    run_command(&mut w, "edit.undo", json!({}));
    w.rest();
    assert_eq!((members(&w, cube), shape_of(&w, top).kind, linked(&w, top)), (vec![top, side], diacraft_engine::doc::ShapeType::Shape, true));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn convert_to_group_asks_once_for_a_whole_shape_and_a_part_beside_it() {
    let (mut w, cube, [top, _]) = with_a_cube();
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 8.0, "y": 2.0}));
    w.rest();
    let rect = page_shapes(&w).into_iter().find(|id| *id != cube).unwrap();
    for selection in [vec![rect], vec![top, rect]] {
        w.state_mut().select(&selection);
        w.rest();
        choose(&mut w, "menu.ObjectsConvertToGroup");
        assert!(asked(&w), "{selection:?}: the question, for the whole shape");
        click_on(&mut w, "breakmaster.cancel");
        w.rest();
        assert!(linked(&w, rect) && linked(&w, cube), "{selection:?}: Cancel changes nothing");
    }
    w.state_mut().select(&[top, rect]);
    w.rest();
    choose(&mut w, "menu.ObjectsConvertToGroup");
    click_on(&mut w, "breakmaster.ok");
    w.rest();
    assert!(!asked(&w), "once");
    for id in [top, rect] {
        assert_eq!(shape_of(&w, id).kind, diacraft_engine::doc::ShapeType::Group);
    }
    assert_eq!((linked(&w, rect), linked(&w, top), linked(&w, cube)), (false, true, true), "the whole shape alone loses its link");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_program_needs_no_break_master_for_a_part() {
    let (mut w, tx) = controlled();
    let run = |w: &mut Window, command: &str, params: Value| call(w, &tx, "engine.execute", json!({"command": command, "params": params}));
    run(&mut w, "file.new", json!({})).unwrap();
    run(&mut w, "shape.drop", json!({"master": "cube", "page": 1, "x": 4.0, "y": 5.0})).unwrap();
    let cube = page_shapes(&w)[0];
    let top = members(&w, cube)[0];
    for (command, params) in [
        ("arrange.group", json!({})),
        ("arrange.convert_to_group", json!({})),
        ("shape.group", json!({"ids": [top]})),
        ("shape.convert_to_group", json!({"ids": [top]})),
    ] {
        run(&mut w, "edit.select", json!({"ids": [top]})).unwrap();
        run(&mut w, command, params).unwrap_or_else(|refused| panic!("{command}: {refused}"));
        w.rest();
        assert!(!asked(&w) && linked(&w, cube), "{command}: no question, and the shape keeps its master");
        run(&mut w, "edit.undo", json!({})).unwrap();
        w.rest();
    }
}

/// A callout of the Insert tab that a design draws with several shapes: the row is gray for it alone, and live for a group selected with it.
#[test]
fn ungroup_is_gray_for_a_callout_of_the_insert_tab() {
    let mut w = edit_window([1280.0, 900.0]);
    let made = w.state_mut().execute("callout.insert", &json!({"style": "reed_leader"})).unwrap();
    let callout = u32::try_from(made["ids"][0].as_u64().unwrap()).unwrap();
    w.rest();
    assert!(!shape_of(&w, callout).children.is_empty(), "the callout is a group");
    w.state_mut().select(&[callout]);
    w.rest();
    assert!(w.state().command_enabled("arrange.ungroup").is_err());
    run_command(&mut w, "shape.drop", json!({"master": "cube", "page": 1, "x": 4.0, "y": 5.0}));
    w.rest();
    let cube = page_shapes(&w).into_iter().find(|id| *id != callout).unwrap();
    w.state_mut().select(&[callout, cube]);
    w.rest();
    assert_eq!(w.state().command_enabled("arrange.ungroup"), Ok(()));
}

/// A container that a design of DiaCraft's own draws has no master, so nothing is asked; one of a stencil is asked about. Both are taken apart in one step, and the shapes that drew them are selected.
#[test]
fn ungroup_takes_a_container_apart_and_asks_only_about_one_of_a_stencil() {
    for (command, params, asks) in [
        ("container.add", json!({"style": "elm-ledger", "heading": "Stage", "x": 4.0, "y": 5.0}), false),
        ("shape.drop", json!({"master": "uml-sequence.fragment", "page": 1, "x": 4.0, "y": 5.0}), true),
    ] {
        let mut w = edit_window([1280.0, 900.0]);
        run_command(&mut w, command, params);
        w.rest();
        let container = page_shapes(&w)[0];
        let mut parts: Vec<u32> = shape_of(&w, container).children.iter().map(|part| part.id).collect();
        parts.sort_unstable();
        w.state_mut().select(&[container]);
        w.rest();
        choose(&mut w, "menu.ObjectsUngroup");
        assert_eq!(asked(&w), asks, "{command}");
        if asks {
            click_on(&mut w, "breakmaster.ok");
            w.rest();
        }
        assert_eq!(selected(&w), parts, "{command}: the shapes that drew it");
        assert_eq!(next_undo(&w).as_deref(), Some("Ungroup"), "{command}");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// A container that is one shape has nothing to take apart: the row is gray.
#[test]
fn ungroup_is_gray_for_a_container_that_is_one_shape() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "container.add", json!({"heading": "Stage", "x": 4.0, "y": 5.0}));
    w.rest();
    let container = page_shapes(&w)[0];
    assert!(shape_of(&w, container).children.is_empty(), "the default style is one shape");
    w.state_mut().select(&[container]);
    w.rest();
    assert!(w.state().command_enabled("arrange.ungroup").is_err());
}
