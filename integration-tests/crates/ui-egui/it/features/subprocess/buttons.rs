//! The buttons Create New, Link to Existing and Create from Selection: when each is live, what it does, and what the person is told.

use serde_json::json;

use super::drawing::{
    connect, drawn, execute, ids_on, live, marker, notice, on_view, page_named, pages, press, process_window, rect, select, shape, tip_says,
    undo_label,
};
use crate::support::{Rest, click};

const NEW: &str = "ribbon.Process.SubprocessCreateNew";
const LINK: &str = "ribbon.Process.SubprocessLinkToExisting";
const FROM: &str = "ribbon.Process.SubprocessCreateFromSelection";

#[test]
fn create_new_twice_makes_two_pages_and_the_marker_opens_the_second() {
    let mut w = process_window();
    let id = shape(&mut w, "rectangle", (4.0, 5.0), "Pick");
    select(&mut w, &[id]);
    press(&mut w, NEW);
    assert_eq!(pages(&w), ["Page-1", "Pick"]);
    assert_eq!(on_view(&mut w), 1, "the overview stays on view");
    assert_eq!(w.state().selection(), [id], "with the shape selected");
    assert_eq!(notice(&w), "Page \"Pick\" added for this shape.");
    assert_eq!(undo_label(&w), "New Sub-Process");
    press(&mut w, NEW);
    assert_eq!(pages(&w), ["Page-1", "Pick", "Pick-2"]);
    assert_eq!(on_view(&mut w), 1);
    assert_eq!(notice(&w), "Page \"Pick-2\" added for this shape instead of \"Pick\".");
    press(&mut w, &marker(id));
    assert_eq!(on_view(&mut w), page_named(&w, "Pick-2"), "the shape leads to the second page");
}

#[test]
fn the_three_buttons_are_grey_with_the_reason_when_nothing_is_selected() {
    let mut w = process_window();
    for control in ["SubprocessCreateNew", "SubprocessLinkToExisting", "SubprocessCreateFromSelection"] {
        assert!(!live(&w, control), "{control}");
        assert!(tip_says(&mut w, &format!("ribbon.Process.{control}"), "Select a shape first."), "{control}");
    }
}

#[test]
fn the_three_buttons_are_grey_for_a_connector() {
    let mut w = process_window();
    let a = shape(&mut w, "rectangle", (2.0, 6.0), "A");
    let b = shape(&mut w, "rectangle", (6.0, 6.0), "B");
    let line = connect(&mut w, a, b);
    select(&mut w, &[line]);
    for control in ["SubprocessCreateNew", "SubprocessLinkToExisting", "SubprocessCreateFromSelection"] {
        assert!(!live(&w, control), "{control}");
        let words = "A connector or a line has no sub-process page. Select a shape.";
        assert!(tip_says(&mut w, &format!("ribbon.Process.{control}"), words), "{control}");
    }
}

#[test]
fn create_new_is_grey_for_several_shapes_and_create_from_selection_for_one() {
    let mut w = process_window();
    let a = shape(&mut w, "rectangle", (2.0, 6.0), "A");
    let b = shape(&mut w, "rectangle", (6.0, 6.0), "B");
    select(&mut w, &[a, b]);
    assert!(!live(&w, "SubprocessCreateNew"));
    assert!(live(&w, "SubprocessLinkToExisting") && live(&w, "SubprocessCreateFromSelection"));
    assert!(tip_says(&mut w, NEW, "Create New works on one shape. Select one."));
    select(&mut w, &[a]);
    assert!(live(&w, "SubprocessCreateNew") && live(&w, "SubprocessLinkToExisting"));
    assert!(!live(&w, "SubprocessCreateFromSelection"));
    assert!(tip_says(&mut w, FROM, "Select two or more shapes, or a container."));
}

#[test]
fn create_from_selection_is_live_for_a_lane_and_the_refusal_is_shown() {
    let mut w = process_window();
    let made = execute(&mut w, "swimlane.create", json!({"page": 1, "x": 1.0, "y": 7.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "phases": 2}));
    let lane = u32::try_from(made["lanes"][0].as_u64().unwrap()).unwrap();
    select(&mut w, &[lane]);
    assert!(live(&w, "SubprocessCreateFromSelection"), "the command tells why it refuses");
    press(&mut w, FROM);
    assert_eq!(notice(&w), "A swimlane moves only with its whole flowchart. Select the shapes in it.");
    assert_eq!(pages(&w), ["Page-1"], "no page was made");
}

#[test]
fn create_from_selection_leaves_the_stand_in_selected_and_the_overview_on_view() {
    let mut w = process_window();
    let a = shape(&mut w, "rectangle", (2.0, 6.0), "A");
    let b = shape(&mut w, "rectangle", (5.0, 6.0), "B");
    let c = shape(&mut w, "rectangle", (8.0, 6.0), "C");
    connect(&mut w, a, b);
    connect(&mut w, b, c);
    select(&mut w, &[b, c]);
    press(&mut w, FROM);
    assert_eq!(pages(&w), ["Page-1", "Page-2"]);
    assert_eq!(on_view(&mut w), 1);
    let selected = w.state().selection().to_vec();
    assert_eq!(selected.len(), 1, "{selected:?}");
    assert!(ids_on(&w, 1).contains(&selected[0]) && ![a, b, c].contains(&selected[0]), "the stand-in is what is selected");
    assert_eq!(notice(&w), "2 shapes moved to page \"Page-2\".");
    assert_eq!(undo_label(&w), "Move to Sub-Process");
}

#[test]
fn one_shape_and_its_connector_move_and_are_one_shape_in_the_notice() {
    let mut w = process_window();
    let a = shape(&mut w, "rectangle", (2.0, 6.0), "A");
    let b = shape(&mut w, "rectangle", (5.0, 6.0), "B");
    let line = connect(&mut w, a, b);
    select(&mut w, &[b, line]);
    press(&mut w, FROM);
    assert_eq!(notice(&w), "1 shape moved to page \"Page-2\".");
}

#[test]
fn create_new_on_a_task_says_that_it_is_a_collapsed_sub_process_now() {
    let mut w = process_window();
    let task = shape(&mut w, "bpmn.task", (4.0, 5.0), "Pay");
    select(&mut w, &[task]);
    press(&mut w, NEW);
    assert_eq!(notice(&w), "Page \"Pay\" added. The task is now a collapsed sub-process.");
}

#[test]
fn create_new_on_a_task_that_led_to_a_page_names_both_pages_and_the_task() {
    let mut w = process_window();
    let task = shape(&mut w, "bpmn.task", (4.0, 5.0), "Pay");
    execute(&mut w, "page.add", json!({"name": "Two"}));
    execute(&mut w, "page.select", json!({"id": 1}));
    execute(&mut w, "hyperlink.add", json!({"ids": [task], "page": 1, "links": [{"sub_address": "Two"}]}));
    select(&mut w, &[task]);
    press(&mut w, NEW);
    assert_eq!(notice(&w), "Page \"Pay\" added for this shape instead of \"Two\". The task is now a collapsed sub-process.");
}

#[test]
fn a_page_linked_again_names_both_pages_and_the_same_one_says_so() {
    let mut w = process_window();
    let id = shape(&mut w, "rectangle", (4.0, 5.0), "Pick");
    execute(&mut w, "page.add", json!({"name": "Two"}));
    execute(&mut w, "page.add", json!({"name": "Three"}));
    execute(&mut w, "page.select", json!({"id": 1}));
    select(&mut w, &[id]);
    let link_to = |w: &mut crate::support::Window, name: &str| {
        press(w, LINK);
        let page = page_named(w, name);
        press(w, &format!("menu.SubprocessPage.{page}"));
    };
    link_to(&mut w, "Two");
    assert_eq!(notice(&w), "Linked to page \"Two\".");
    assert_eq!(undo_label(&w), "Link to Sub-Process");
    link_to(&mut w, "Three");
    assert_eq!(notice(&w), "Linked to page \"Three\" instead of \"Two\".");
    link_to(&mut w, "Three");
    assert_eq!(notice(&w), "This shape is linked to page \"Three\" already.");
}

#[test]
fn several_shapes_linked_say_how_many_and_the_tasks_that_turned() {
    let mut w = process_window();
    let first = shape(&mut w, "bpmn.task", (3.0, 5.0), "Pay");
    let second = shape(&mut w, "bpmn.task", (6.0, 5.0), "Ship");
    execute(&mut w, "page.add", json!({"name": "Two"}));
    execute(&mut w, "page.select", json!({"id": 1}));
    select(&mut w, &[first, second]);
    press(&mut w, LINK);
    let two = page_named(&w, "Two");
    press(&mut w, &format!("menu.SubprocessPage.{two}"));
    assert_eq!(notice(&w), "2 shapes linked to page \"Two\". 2 tasks are now collapsed sub-processes.");
}

#[test]
fn deleting_a_page_says_how_many_shapes_still_link_to_it() {
    let mut w = process_window();
    let id = shape(&mut w, "rectangle", (4.0, 5.0), "B");
    select(&mut w, &[id]);
    press(&mut w, NEW);
    let page = page_named(&w, "B");
    let tab = rect(&w, &format!("page-tab.{page}")).center();
    crate::support::move_to(&mut w, tab);
    crate::support::input(
        &mut w,
        egui::Event::PointerButton { pos: tab, button: egui::PointerButton::Secondary, pressed: true, modifiers: egui::Modifiers::NONE },
    );
    crate::support::input(
        &mut w,
        egui::Event::PointerButton { pos: tab, button: egui::PointerButton::Secondary, pressed: false, modifiers: egui::Modifiers::NONE },
    );
    w.rest();
    assert!(drawn(&w, "page-menu.Delete"), "the tab's menu is open");
    let delete = rect(&w, "page-menu.Delete").center();
    click(&mut w, delete);
    w.rest();
    assert_eq!(pages(&w), ["Page-1"]);
    assert_eq!(notice(&w), "Page \"B\" deleted. 1 shape still links to it.");
    let listed = execute(&mut w, "process.subprocesses", json!({"page": 1}));
    assert_eq!(listed["shapes"][0]["state"], "missing");
    execute(&mut w, "edit.undo", json!({}));
    let listed = execute(&mut w, "process.subprocesses", json!({"page": 1}));
    assert_eq!(listed["shapes"][0]["state"], "page");
}
