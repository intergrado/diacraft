//! Process Properties: the card with a page's name, version, author and description, the three ways to it, and the field that shows one of
//! its values.

use diacraft_engine::draw::{shown_text_view, typing_target};
use egui::{Key, Modifiers, Rect};
use serde_json::{Value, json};

use crate::edit::text::editing::{at, click_at, edit_window, key, shape_ids, type_text};
use crate::features::org::org_families::right_click;
use crate::files::saving::ctrl;
use crate::panes::panes::{click_on, undo};
use crate::support::{Rest, Window, elements_named, press, run_command};

/// A window on a drawing whose first page is a BPMN page: one task stands on it.
fn bpmn_window() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "shape.drop", json!({"master": "bpmn.task", "page": 1, "x": 3.0, "y": 6.0}));
    w
}

fn element(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

/// What the open card holds, `null` with none open.
fn card(w: &Window) -> Value {
    w.state().window_state()["processProperties"].clone()
}

/// What `bpmn.process` says of the page.
fn process(w: &mut Window, page: u32) -> Value {
    w.state_mut().execute("bpmn.process", &json!({"page": page})).unwrap()
}

fn steps(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

/// Puts `text` in the box `name` in place of what it holds.
fn fill(w: &mut Window, name: &str, text: &str) {
    click_on(w, name);
    key(w, Key::A, ctrl());
    type_text(w, text);
}

/// Process, BPMN, Process Properties opens one card with the name, the version, the author and the description, in that order.
#[test]
fn the_tile_opens_the_card_with_the_pages_name() {
    let mut w = bpmn_window();
    run_command(&mut w, "window.tab", json!({"tab": "Process"}));
    press(&mut w, "ribbon.Process.ProcessProperties");
    w.rest();
    assert_eq!(card(&w)["page"], 1);
    let name = w.state().session().document().unwrap().pages.get(0).unwrap().name.to_string();
    assert_eq!(card(&w)["name"], name.as_str());
    let tops: Vec<f32> = ["name", "version", "author", "description", "ok"].iter().map(|f| element(&w, &format!("processprops.{f}")).min.y).collect();
    assert!(tops.windows(2).all(|pair| pair[0] < pair[1]), "{tops:?}");
    assert!(element(&w, "processprops.description").height() > element(&w, "processprops.author").height() * 2.0, "several lines");
}

/// OK writes the new name and the three rows as one step, with the line feeds of the description, and Undo takes all of it back.
#[test]
fn ok_writes_name_version_author_and_description_as_one_step() {
    let mut w = bpmn_window();
    let (before, held) = (steps(&w), process(&mut w, 1));
    run_command(&mut w, "window.processProperties", json!({}));
    fill(&mut w, "processprops.name", "Order intake");
    fill(&mut w, "processprops.version", "2.1");
    fill(&mut w, "processprops.author", "Ana");
    fill(&mut w, "processprops.description", "Takes the order.");
    key(&mut w, Key::Enter, Modifiers::NONE);
    type_text(&mut w, "Checks stock.");
    key(&mut w, Key::Enter, Modifiers::NONE);
    type_text(&mut w, "Sends the goods.");
    click_on(&mut w, "processprops.ok");
    assert!(card(&w).is_null(), "the card has closed");
    assert_eq!(steps(&w), before + 1);
    assert_eq!(w.state().session().history().unwrap().next_undo_label(), Some("Process Properties"));
    let after = process(&mut w, 1);
    assert_eq!(after["name"], "Order intake");
    assert_eq!(after["version"], "2.1");
    assert_eq!(after["author"], "Ana");
    assert_eq!(after["description"], "Takes the order.\nChecks stock.\nSends the goods.");
    undo(&mut w);
    assert_eq!(process(&mut w, 1), held);
}

/// OK on a card that holds what the page holds makes no step, for a page without the rows and for one with them.
#[test]
fn ok_with_nothing_changed_makes_no_step() {
    let mut w = bpmn_window();
    for rows in [false, true] {
        if rows {
            run_command(&mut w, "bpmn.process_set", json!({"description": "Takes the order.\nChecks stock.", "version": "1", "author": "Ana"}));
        }
        let before = steps(&w);
        run_command(&mut w, "window.processProperties", json!({}));
        click_on(&mut w, "processprops.ok");
        assert!(card(&w).is_null());
        assert_eq!(steps(&w), before, "with rows: {rows}");
    }
}

/// Enter in a box of one line presses OK. In the description it starts a new line.
#[test]
fn enter_is_ok_in_a_one_line_box_and_a_new_line_in_the_description() {
    let mut w = bpmn_window();
    run_command(&mut w, "window.processProperties", json!({}));
    fill(&mut w, "processprops.description", "One");
    key(&mut w, Key::Enter, Modifiers::NONE);
    type_text(&mut w, "Two");
    assert_eq!(card(&w)["description"], "One\nTwo", "the card is still open");
    fill(&mut w, "processprops.version", "3");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(card(&w).is_null());
    assert_eq!(process(&mut w, 1)["version"], "3");
    assert_eq!(process(&mut w, 1)["description"], "One\nTwo");
}

/// A name that another page has, without regard to case, is refused under its box: the card stays open and nothing is written.
#[test]
fn a_name_that_another_page_has_keeps_the_card_and_says_so() {
    let mut w = bpmn_window();
    run_command(&mut w, "page.add", json!({"name": "Other"}));
    run_command(&mut w, "window.processProperties", json!({"page": 1}));
    let before = steps(&w);
    fill(&mut w, "processprops.name", "OTHER");
    fill(&mut w, "processprops.version", "2");
    click_on(&mut w, "processprops.ok");
    assert_eq!(card(&w)["page"], 1, "the card is still open");
    let why = card(&w)["nameError"].as_str().unwrap_or_default().to_owned();
    assert!(why.contains("another page has this name"), "{why:?}");
    let words = element(&w, "processprops.nameError");
    assert!(words.min.y >= element(&w, "processprops.name").max.y - 0.5, "under the name");
    assert!(words.max.y <= element(&w, "processprops.version").min.y + 0.5, "above the version");
    assert_eq!(steps(&w), before);
    assert_eq!(process(&mut w, 1)["version"], "");
    fill(&mut w, "processprops.name", "Order intake");
    click_on(&mut w, "processprops.ok");
    assert!(card(&w).is_null());
    assert_eq!(steps(&w), before + 1);
    assert_eq!(process(&mut w, 1)["name"], "Order intake");
    assert_eq!(process(&mut w, 1)["version"], "2");
}

/// Escape and Cancel change nothing.
#[test]
fn escape_and_cancel_change_nothing() {
    let mut w = bpmn_window();
    let before = (steps(&w), process(&mut w, 1));
    for leave in ["Escape", "Cancel"] {
        run_command(&mut w, "window.processProperties", json!({}));
        fill(&mut w, "processprops.author", "Ana");
        if leave == "Escape" {
            key(&mut w, Key::Escape, Modifiers::NONE);
        } else {
            click_on(&mut w, "processprops.cancel");
        }
        assert!(card(&w).is_null(), "{leave}");
        assert_eq!((steps(&w), process(&mut w, 1)), before, "{leave}");
    }
}

/// `window.processProperties` opens the card for the page that is named and writes there, closes it, and refuses a page that is not there.
#[test]
fn the_command_opens_the_card_for_another_page_and_closes_it() {
    let mut w = bpmn_window();
    run_command(&mut w, "page.add", json!({"name": "Second"}));
    run_command(&mut w, "page.select", json!({"id": 2}));
    run_command(&mut w, "window.processProperties", json!({}));
    assert_eq!(card(&w)["page"], 2, "the page on view");
    run_command(&mut w, "window.processProperties", json!({"page": 1}));
    assert_eq!(card(&w)["page"], 1);
    fill(&mut w, "processprops.author", "Ana");
    click_on(&mut w, "processprops.ok");
    assert_eq!(process(&mut w, 1)["author"], "Ana");
    assert_eq!(process(&mut w, 2)["author"], "");
    run_command(&mut w, "window.processProperties", json!({}));
    run_command(&mut w, "window.processProperties", json!({"close": true}));
    assert!(card(&w).is_null());
    assert!(w.state_mut().execute("window.processProperties", &json!({"page": 99})).is_err());
    w.rest();
    assert!(card(&w).is_null());
}

/// The menu of a page tab has the row below Page Setup..., for a BPMN page only, and it opens the card for that page.
#[test]
fn the_page_tab_menu_has_the_row_on_a_bpmn_page_only() {
    let mut w = bpmn_window();
    run_command(&mut w, "page.add", json!({"name": "Flow"}));
    let flow = element(&w, "page-tab.2").center();
    right_click(&mut w, flow);
    assert!(w.state().element("page-menu.Page Setup...").is_some(), "the menu is open");
    assert!(w.state().element("page-menu.Process Properties...").is_none(), "a page with no BPMN on it");
    key(&mut w, Key::Escape, Modifiers::NONE);
    let first = element(&w, "page-tab.1").center();
    right_click(&mut w, first);
    let row = element(&w, "page-menu.Process Properties...");
    assert!(row.min.y >= element(&w, "page-menu.Page Setup...").max.y - 0.5, "below Page Setup");
    assert!(row.max.y <= element(&w, "page-menu.Reorder Pages...").min.y + 0.5, "above Reorder Pages");
    click_on(&mut w, "page-menu.Process Properties...");
    assert_eq!(card(&w)["page"], 1);
}

/// The menu of an empty place has the row last, on a BPMN page only.
#[test]
fn the_empty_places_menu_has_the_row_last_on_a_bpmn_page_only() {
    let mut w = bpmn_window();
    run_command(&mut w, "page.add", json!({"name": "Flow"}));
    run_command(&mut w, "page.select", json!({"id": 2}));
    let empty = at(&w, 9.5, 1.5);
    right_click(&mut w, empty);
    assert!(w.state().element("menu.CanvasPaste").is_some(), "the menu is open");
    assert!(w.state().element("menu.CanvasProcessProperties").is_none());
    key(&mut w, Key::Escape, Modifiers::NONE);
    run_command(&mut w, "page.select", json!({"id": 1}));
    let empty = at(&w, 9.5, 1.5);
    right_click(&mut w, empty);
    let mut rows = elements_named(&w, "menu.Canvas");
    rows.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y));
    assert_eq!(rows.last().map(|row| row.0.as_str()), Some("menu.CanvasProcessProperties"));
    click_on(&mut w, "menu.CanvasProcessProperties");
    assert_eq!(card(&w)["page"], 1);
}

/// Insert, Field, Page Info lists the three values of a BPMN page, and the field of the version follows the card.
#[test]
fn the_field_dialog_lists_the_three_rows_and_the_version_field_follows_the_card() {
    let mut w = bpmn_window();
    let task = shape_ids(&w)[0];
    click_at(&mut w, 3.0, 6.0);
    run_command(&mut w, "window.field", json!({}));
    click_on(&mut w, "field.category.page");
    for row in ["BpmnDocumentation", "BpmnVersion", "BpmnAuthor"] {
        assert!(w.state().element(&format!("field.field.prop.{row}")).is_some(), "{row} is listed");
    }
    click_on(&mut w, "field.field.prop.BpmnVersion");
    click_on(&mut w, "field.ok");
    run_command(&mut w, "window.processProperties", json!({}));
    fill(&mut w, "processprops.version", "4.2");
    click_on(&mut w, "processprops.ok");
    // The field stands where typing on the task goes.
    let doc = w.state().session().document().unwrap();
    let shown = shown_text_view(doc, 1, typing_target(doc, 1, task)).unwrap();
    assert_eq!(shown.fields.first().map(|field| field.text.as_str()), Some("4.2"));
}
