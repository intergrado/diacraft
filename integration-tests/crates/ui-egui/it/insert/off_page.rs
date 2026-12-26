//! The Off-Page Reference dialog that a person's drop opens (M12) and the double click that goes to the other page. The pointer and the keyboard are given to egui
//! as a person's would be, and what is checked is the drawing they changed through commands.

use diacraft_engine::doc::Owner;
use diacraft_engine::draw::links::{self, Target};
use egui::{Event, Key, Modifiers, PointerButton, Pos2};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value as Json, json};

use crate::edit::text::editing::{at, drag_tile_to, edit_window, key, type_text};
use crate::support::{Rest, Window, click, move_to, press, run_command};

/// The tip of the second box.
const SAME_TEXT_TIP: &str = "Turn this on when both references should always show the same text.";

/// The tip of the greyed choice of a page that is there.
const NO_OTHER_PAGE: &str = "This drawing has no other page.";

/// A window on a new drawing that shows the Basic Flowchart stencil.
fn flowchart_window() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    w.state_mut().execute("stencil.open", &json!({"id": "flowchart"})).unwrap();
    assert!(w.state_mut().show_stencil("flowchart"));
    w.rest();
    w
}

/// The `ID`s of the shapes of page `page`.
fn shapes(w: &Window, page: u32) -> Vec<u32> {
    let doc = w.state().session().document().unwrap();
    doc.page(page).map(|p| p.shapes.iter().map(|s| s.id).collect()).unwrap_or_default()
}

fn page_names(w: &Window) -> Vec<String> {
    w.state().session().document().unwrap().pages.iter().map(|p| p.name.to_string()).collect()
}

fn current_page(w: &Window) -> u32 {
    u32::try_from(w.state().window_state()["page"].as_u64().unwrap()).unwrap()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn dialog(w: &Window) -> Json {
    w.state().window_state()["offPageDialog"].clone()
}

fn editing_text(w: &Window) -> bool {
    w.state().window_state()["editingText"].as_bool().unwrap_or(false)
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

/// Drags the Off-Page Reference tile onto the point (x, y) of the page on view and gives the new shape's `ID`.
fn drop_reference(w: &mut Window, x: f64, y: f64) -> u32 {
    let page = current_page(w);
    let before = shapes(w, page);
    drag_tile_to(w, "Off-Page Reference", x, y);
    let after = shapes(w, page);
    *after.iter().find(|id| !before.contains(id)).unwrap_or_else(|| panic!("the tile dropped nothing"))
}

/// Where the links of the shape go.
fn targets(w: &Window, page: u32, id: u32) -> Vec<Target> {
    let doc = w.state().session().document().unwrap();
    let listed = links::read_links(doc, page, id).unwrap();
    listed.iter().map(|l| links::resolve(doc, l).unwrap()).collect()
}

/// Whether the shape holds the row that keeps its text the same as another's.
fn keeps_text(w: &Window, page: u32, id: u32) -> bool {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    let shape = doc.shape(&at).unwrap();
    shape
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "User")
        .flat_map(|s| s.rows.iter())
        .any(|r| r.name.as_deref() == Some("DiaCraftTwin") && !r.del)
}

/// Two clicks at `pos` in one frame: a double click. The window counts clicks close in time as one run, wherever they land (a third is a triple click), so more than half a second passes first after
/// the press on a button of the dialog.
fn double_click_at(w: &mut Window, pos: Pos2) {
    for _ in 0..40 {
        move_to(w, pos);
    }
    for pressed in [true, false, true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
    }
    w.step();
    w.rest();
}

/// A double click at the point (x, y) of the page on view.
fn double_click(w: &mut Window, x: f64, y: f64) {
    let pos = at(w, x, y);
    double_click_at(w, pos);
}

/// Adds the page `name` by the command and returns to page 1.
fn add_page(w: &mut Window, name: &str, background: bool) {
    run_command(w, "page.add", json!({"name": name, "background": background}));
    run_command(w, "page.select", json!({"id": 1}));
}

/// Types `text` into the box named `name`, over what it held.
fn type_over(w: &mut Window, name: &str, text: &str) {
    let pos = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, pos);
    w.rest();
    key(w, Key::A, Modifiers::COMMAND);
    type_text(w, text);
}

#[test]
fn a_persons_drop_opens_the_dialog_and_ok_makes_the_pair_in_the_drops_one_undo_step() {
    let mut w = flowchart_window();
    let steps = undo_steps(&w);
    let empty = w.state().session().document().unwrap().clone();
    let id = drop_reference(&mut w, 5.5, 4.5);
    let d = dialog(&w);
    assert_eq!((&d["connect"], &d["name"]), (&json!("new"), &json!("Page-2")), "{d}");
    assert_eq!((&d["partner"], &d["sameText"], &d["links"]), (&json!(true), &json!(false), &json!(true)), "{d}");
    assert!(enabled(&w, "offpage.sameText"), "the second box can be ticked while the first is");
    press(&mut w, "offpage.ok");
    w.rest();
    assert!(dialog(&w).is_null(), "{}", dialog(&w));
    assert_eq!(page_names(&w), ["Page-1", "Page-2"]);
    assert_eq!(current_page(&w), 1, "the view stays on the page of the drop");
    assert_eq!(w.state().selection(), [id], "the dropped shape stays selected");
    let partner = shapes(&w, 2)[0];
    assert_eq!(targets(&w, 1, id), [Target::Shape { page: 2, shape: partner }]);
    assert_eq!(targets(&w, 2, partner), [Target::Shape { page: 1, shape: id }]);
    assert!(!keeps_text(&w, 1, id), "the box for the text was not ticked");
    assert_eq!(undo_steps(&w), steps + 1, "the drop and the link are one step");
    let made = w.state().session().document().unwrap().clone();
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(w.state().session().document().unwrap(), &empty, "one Undo gives the page as before the drop");
    run_command(&mut w, "edit.redo", json!({}));
    assert_eq!(w.state().session().document().unwrap(), &made, "Redo brings all of it back");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_box_for_the_text_keeps_the_two_texts_the_same() {
    let mut w = flowchart_window();
    let id = drop_reference(&mut w, 5.5, 4.5);
    press(&mut w, "offpage.sameText");
    assert_eq!(dialog(&w)["sameText"], true);
    press(&mut w, "offpage.ok");
    w.rest();
    let partner = shapes(&w, 2)[0];
    assert!(keeps_text(&w, 1, id) && keeps_text(&w, 2, partner));
}

#[test]
fn existing_page_lists_the_other_foreground_pages_and_ok_links_the_chosen_one() {
    let mut w = flowchart_window();
    add_page(&mut w, "Two", false);
    add_page(&mut w, "Back", true);
    add_page(&mut w, "Three", false);
    let id = drop_reference(&mut w, 5.5, 4.5);
    let d = dialog(&w);
    assert_eq!(d["pages"], json!(["Two", "Three"]), "no background page and not this one: {d}");
    assert_eq!(d["chosen"], "Two", "the next page is chosen");
    assert!(!enabled(&w, "offpage.page"), "the list is greyed while New page is chosen");
    press(&mut w, "offpage.existing");
    assert!(enabled(&w, "offpage.page"));
    assert!(!enabled(&w, "offpage.name"), "the name box is greyed while Existing page is chosen");
    press(&mut w, "offpage.page");
    press(&mut w, "offpage.page.item.1");
    assert_eq!(dialog(&w)["chosen"], "Three");
    press(&mut w, "offpage.ok");
    w.rest();
    assert_eq!(page_names(&w), ["Back", "Page-1", "Two", "Three"], "no page is made, and a drawing holds its background pages first");
    let three = w.state().session().document().unwrap().pages.iter().find(|p| p.name.as_ref() == "Three").unwrap().id;
    let partner = shapes(&w, three)[0];
    assert_eq!(targets(&w, 1, id), [Target::Shape { page: three, shape: partner }]);
}

/// The texts the last frame painted.
fn painted(w: &Window) -> Vec<String> {
    fn walk(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(t) => out.push(t.galley.text().to_owned()),
            egui::Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &w.output().shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

/// Rests the pointer on the control `name` for two seconds of the window's time, which is what a tip waits in.
fn rest_on(w: &mut Window, name: &str) {
    let pos = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    move_to(w, pos);
    for _ in 0..120 {
        w.step();
    }
}

#[test]
fn with_no_other_page_existing_page_is_greyed_and_says_why() {
    let mut w = flowchart_window();
    drop_reference(&mut w, 5.5, 4.5);
    assert!(!enabled(&w, "offpage.existing"));
    rest_on(&mut w, "offpage.existing");
    assert!(painted(&w).iter().any(|t| t == NO_OTHER_PAGE), "{:?}", painted(&w));
}

#[test]
fn the_second_box_says_what_it_is_for() {
    let mut w = flowchart_window();
    drop_reference(&mut w, 5.5, 4.5);
    rest_on(&mut w, "offpage.sameText");
    assert!(painted(&w).iter().any(|t| t == SAME_TEXT_TIP), "{:?}", painted(&w));
}

#[test]
fn a_name_another_page_has_keeps_the_dialog_open_in_the_engines_words() {
    let mut w = flowchart_window();
    let steps = undo_steps(&w);
    drop_reference(&mut w, 5.5, 4.5);
    type_over(&mut w, "offpage.name", "Page-1");
    press(&mut w, "offpage.ok");
    w.rest();
    let d = dialog(&w);
    assert!(d["error"].as_str().is_some_and(|e| e.contains("Another page has this name")), "{d}");
    assert_eq!(page_names(&w), ["Page-1"]);
    assert_eq!(undo_steps(&w), steps + 1, "only the drop is in the history");
    // A name that is too long is refused the same way, and a good one is taken.
    type_over(&mut w, "offpage.name", &"x".repeat(32));
    press(&mut w, "offpage.ok");
    w.rest();
    assert!(dialog(&w)["error"].as_str().is_some_and(|e| e.contains("31")), "{}", dialog(&w));
    type_over(&mut w, "offpage.name", "Details");
    press(&mut w, "offpage.ok");
    w.rest();
    assert!(dialog(&w).is_null(), "{}", dialog(&w));
    assert_eq!(page_names(&w), ["Page-1", "Details"]);
}

#[test]
fn with_the_first_box_cleared_the_second_is_off_and_greyed_and_the_third_links_the_page() {
    let mut w = flowchart_window();
    let id = drop_reference(&mut w, 5.5, 4.5);
    press(&mut w, "offpage.sameText");
    assert!(w.query_by_label("Link the two shapes").is_some());
    press(&mut w, "offpage.partner");
    let d = dialog(&w);
    assert_eq!((&d["partner"], &d["sameText"]), (&json!(false), &json!(false)), "{d}");
    assert!(!enabled(&w, "offpage.sameText"));
    assert!(w.query_by_label("Link this shape to the page").is_some(), "the third box says what it does alone");
    // Ticked again: all as before.
    press(&mut w, "offpage.partner");
    let d = dialog(&w);
    assert_eq!((&d["partner"], &d["sameText"], &d["links"]), (&json!(true), &json!(true), &json!(true)), "{d}");
    assert!(w.query_by_label("Link the two shapes").is_some());
    press(&mut w, "offpage.partner");
    press(&mut w, "offpage.ok");
    w.rest();
    assert_eq!(page_names(&w), ["Page-1", "Page-2"]);
    assert!(shapes(&w, 2).is_empty(), "no second reference is made");
    assert_eq!(targets(&w, 1, id), [Target::Page { page: 2 }]);
}

#[test]
fn a_double_click_on_a_reference_goes_to_the_other_page_and_one_there_comes_back() {
    let mut w = flowchart_window();
    let id = drop_reference(&mut w, 5.5, 4.5);
    press(&mut w, "offpage.ok");
    w.rest();
    let partner = shapes(&w, 2)[0];
    double_click(&mut w, 5.5, 4.5);
    assert_eq!((current_page(&w), w.state().selection().to_vec()), (2, vec![partner]));
    assert!(!editing_text(&w));
    double_click(&mut w, 5.5, 4.5);
    assert_eq!((current_page(&w), w.state().selection().to_vec()), (1, vec![id]));
    // F2 opens the text, and so does a double click once the link or the page it goes to is gone.
    key(&mut w, Key::F2, Modifiers::NONE);
    assert!(editing_text(&w), "F2 opens the text of a linked reference");
    key(&mut w, Key::Escape, Modifiers::NONE);
    run_command(&mut w, "hyperlink.set", json!({"id": id, "page": 1, "links": []}));
    double_click(&mut w, 5.5, 4.5);
    assert!(editing_text(&w), "a reference with no link opens its text");
    assert_eq!(current_page(&w), 1);
}

#[test]
fn a_double_click_on_a_reference_whose_page_is_gone_opens_its_text() {
    let mut w = flowchart_window();
    drop_reference(&mut w, 5.5, 4.5);
    press(&mut w, "offpage.ok");
    w.rest();
    run_command(&mut w, "page.delete", json!({"id": 2}));
    run_command(&mut w, "page.select", json!({"id": 1}));
    double_click(&mut w, 5.5, 4.5);
    assert!(editing_text(&w));
    assert_eq!(current_page(&w), 1);
}

#[test]
fn a_double_click_on_a_reference_in_a_selected_group_goes_to_the_other_page() {
    let mut w = flowchart_window();
    let answer = w.state_mut().execute("shape.drop", &json!({"master": "off_page_reference", "page": 1, "x": 5.5, "y": 4.5})).unwrap();
    let id = answer["id"].as_u64().unwrap();
    let other = w.state_mut().execute("shape.drop", &json!({"master": "process", "page": 1, "x": 2.5, "y": 4.5})).unwrap()["id"].as_u64().unwrap();
    run_command(&mut w, "shape.link_off_page", json!({"id": id, "new_page": "Page-2"}));
    run_command(&mut w, "shape.group", json!({"ids": [id, other]}));
    let group = shapes(&w, 1)[0];
    run_command(&mut w, "edit.select", json!({"ids": [group]}));
    double_click(&mut w, 5.5, 4.5);
    assert_eq!(current_page(&w), 2, "the member under the pointer is followed");
    assert_eq!(w.state().selection(), shapes(&w, 2), "with the other reference selected");
}

#[test]
fn cancel_and_escape_keep_the_shape_as_it_fell_with_no_link_and_one_step() {
    for escape in [false, true] {
        let mut w = flowchart_window();
        let steps = undo_steps(&w);
        let id = drop_reference(&mut w, 5.5, 4.5);
        let dropped = w.state().session().document().unwrap().clone();
        if escape {
            key(&mut w, Key::Escape, Modifiers::NONE);
        } else {
            press(&mut w, "offpage.cancel");
            w.rest();
        }
        assert!(dialog(&w).is_null(), "escape={escape}");
        assert_eq!(w.state().session().document().unwrap(), &dropped);
        assert_eq!(targets(&w, 1, id), []);
        assert_eq!((page_names(&w).len(), undo_steps(&w)), (1, steps + 1));
    }
}

#[test]
fn enter_is_ok() {
    let mut w = flowchart_window();
    drop_reference(&mut w, 5.5, 4.5);
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(dialog(&w).is_null(), "{}", dialog(&w));
    assert_eq!(page_names(&w), ["Page-1", "Page-2"]);
}

#[test]
fn a_paste_a_duplicate_and_a_programs_drop_open_nothing() {
    let mut w = flowchart_window();
    let answer = w.state_mut().execute("shape.drop", &json!({"master": "off_page_reference", "page": 1, "x": 5.5, "y": 4.5})).unwrap();
    w.rest();
    assert!(dialog(&w).is_null(), "a command opens no dialog");
    let id = answer["id"].clone();
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    key(&mut w, Key::D, Modifiers::COMMAND);
    assert!(dialog(&w).is_null(), "a duplicate opens none");
    // With no `ids` it copies every shape of the page.
    run_command(&mut w, "edit.copy", json!({"ids": [id]}));
    run_command(&mut w, "edit.paste", json!({}));
    assert!(dialog(&w).is_null(), "a paste opens none");
    assert_eq!(shapes(&w, 1).len(), 3, "both made a shape");
}

#[test]
fn a_program_that_edits_while_it_is_open_leaves_the_two_steps_apart() {
    let mut w = flowchart_window();
    let steps = undo_steps(&w);
    let id = drop_reference(&mut w, 5.5, 4.5);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0}));
    press(&mut w, "offpage.ok");
    w.rest();
    assert!(dialog(&w).is_null(), "{}", dialog(&w));
    assert_eq!(page_names(&w), ["Page-1", "Page-2"]);
    assert_eq!(undo_steps(&w), steps + 3, "the drop, the program's edit and the link stay apart");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(page_names(&w), ["Page-1"]);
    assert!(shapes(&w, 1).contains(&id), "the drop stays");
}

#[test]
fn the_dialog_goes_away_with_its_shape_and_with_its_page() {
    let mut w = flowchart_window();
    let id = drop_reference(&mut w, 5.5, 4.5);
    run_command(&mut w, "shape.delete", json!({"ids": [id]}));
    assert!(dialog(&w).is_null(), "{}", dialog(&w));
    add_page(&mut w, "Two", false);
    run_command(&mut w, "page.select", json!({"id": 2}));
    drop_reference(&mut w, 5.5, 4.5);
    assert!(!dialog(&w).is_null());
    run_command(&mut w, "page.delete", json!({"id": 2}));
    assert!(dialog(&w).is_null(), "{}", dialog(&w));
    assert_eq!(w.state().ui_panics(), 0);
}

/// The label of the control with the keyboard focus, as the accessibility tree says it.
fn focused(w: &Window) -> Option<String> {
    w.query_all(By::new().predicate(|node| node.is_focused())).next().and_then(|node| node.accesskit_node().label())
}

#[test]
fn every_control_has_a_name_tab_reaches_each_and_the_arrows_change_the_radio_pair() {
    let mut w = flowchart_window();
    add_page(&mut w, "Two", false);
    drop_reference(&mut w, 5.5, 4.5);
    let mut reached = Vec::new();
    for _ in 0..12 {
        key(&mut w, Key::Tab, Modifiers::NONE);
        reached.push(focused(&w).unwrap_or_default());
    }
    assert_eq!(reached[0], "New page", "the first Tab stop is the radio pair: {reached:?}");
    let wanted = [
        "Name",
        "Existing page",
        "Put an off-page reference on that page",
        "Keep the text of both shapes the same",
        "Link the two shapes",
        "Help",
        "OK",
        "Cancel",
    ];
    for label in wanted {
        assert!(reached.iter().any(|l| l == label), "Tab never reaches {label}: {reached:?}");
    }
    for _ in 0..12 {
        key(&mut w, Key::Tab, Modifiers::NONE);
        if focused(&w).as_deref() == Some("New page") {
            break;
        }
    }
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(dialog(&w)["connect"], "existing");
    assert_eq!(focused(&w).as_deref(), Some("Existing page"));
    key(&mut w, Key::ArrowUp, Modifiers::NONE);
    assert_eq!(dialog(&w)["connect"], "new");
}
