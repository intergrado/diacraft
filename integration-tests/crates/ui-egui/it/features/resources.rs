//! Who does what in a BPMN drawing: the card with the list of roles and entities, the card with the tick lists of activities, the menu row
//! and the four rows of the Shape Data window.

use egui::accesskit::Role;
use egui::{Key, Modifiers, Rect};
use egui_kittest::kittest::{NodeT, Queryable as _};
use serde_json::{Value, json};

use crate::edit::text::editing::{at, click_at, edit_window, key, shape_ids, type_text};
use crate::features::org::org_families::right_click;
use crate::files::saving::ctrl;
use crate::panes::panes::{click_on, undo};
use crate::support::{Rest, Window, press, run_command};

/// A window on a drawing whose first page is a BPMN page with a task at the middle left.
pub(crate) fn bpmn_window(size: [f32; 2]) -> (Window, u32) {
    let mut w = edit_window(size);
    let task = drop(&mut w, "bpmn.task", 3.0, 6.0);
    (w, task)
}

/// Drops `master` at a point of page 1. → its `ID`.
fn drop(w: &mut Window, master: &str, x: f64, y: f64) -> u32 {
    run_command(w, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y}));
    *shape_ids(w).last().unwrap()
}

fn element(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

/// What the open card holds, `null` with none open.
fn card(w: &Window) -> Value {
    w.state().window_state()["resources"].clone()
}

fn steps(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

/// The list as `bpmn.resources` gives it.
fn list(w: &mut Window) -> Value {
    w.state_mut().execute("bpmn.resources", &json!({})).unwrap()
}

/// The number of the resource called `name`.
pub(crate) fn number(w: &mut Window, name: &str) -> u64 {
    let told = list(w);
    let found = told["resources"].as_array().unwrap().iter().find(|one| one["name"] == name);
    found.unwrap_or_else(|| panic!("no resource {name}: {told}"))["resource"].as_u64().unwrap()
}

pub(crate) fn add(w: &mut Window, name: &str) {
    run_command(w, "bpmn.resource_add", json!({"name": name}));
}

/// The names of one role of the activity `id`.
pub(crate) fn role(w: &mut Window, id: u32, role: &str) -> Value {
    w.state_mut().execute("bpmn.raci", &json!({"ids": [id]})).unwrap()["activities"][0][role].clone()
}

pub(crate) fn set_role(w: &mut Window, id: u32, role: &str, names: &[&str]) {
    run_command(w, "bpmn.raci_set", json!({"ids": [id], role: names}));
}

/// Puts `text` in the box `name` in place of what it holds.
fn fill(w: &mut Window, name: &str, text: &str) {
    click_on(w, name);
    key(w, Key::A, ctrl());
    type_text(w, text);
}

/// Opens the rename box of row `row` and puts `text` in it, without Enter.
fn type_name(w: &mut Window, row: u64, text: &str) {
    click_on(w, &format!("resources.row.{row}"));
    click_on(w, "resources.rename");
    fill(w, "resources.renameBox", text);
}

/// Opens the card of the list by its tile on the Process tab.
fn open_the_list(w: &mut Window) {
    run_command(w, "window.tab", json!({"tab": "Process"}));
    press(w, "ribbon.Process.Resources");
    w.rest();
    assert_eq!(card(w)["card"], "list");
}

/// Picks the kind `word` for the next new resource.
fn pick_new_kind(w: &mut Window, word: &str) {
    click_on(w, "resources.newKind");
    click_on(w, &format!("resources.newKind.{word}"));
}

/// The name, kind and number of activities of each row of the open card.
fn rows(w: &Window) -> Vec<(String, String, u64)> {
    let told = card(w);
    let rows = told["rows"].as_array().unwrap_or_else(|| panic!("no rows: {told}"));
    rows.iter()
        .map(|row| (row["name"].as_str().unwrap().to_owned(), row["kind"].as_str().unwrap().to_owned(), row["used"].as_u64().unwrap()))
        .collect()
}

/// What the combo of the row `label` of the Shape Data window shows.
fn shape_data_value(w: &Window, label: &str) -> String {
    w.get_by_role_and_label(Role::ComboBox, label).value().unwrap_or_default()
}

/// The tile opens the card; a name and a kind make a resource each, one step each.
#[test]
fn the_tile_opens_the_list_and_add_makes_a_role_and_an_entity() {
    let (mut w, _) = bpmn_window([1280.0, 900.0]);
    open_the_list(&mut w);
    assert!(rows(&w).is_empty());
    let before = steps(&w);
    fill(&mut w, "resources.name", "Clerk");
    click_on(&mut w, "resources.add");
    pick_new_kind(&mut w, "entity");
    fill(&mut w, "resources.name", "Finance");
    click_on(&mut w, "resources.add");
    assert_eq!(steps(&w), before + 2);
    assert_eq!(rows(&w), [("Clerk".to_owned(), "role".to_owned(), 0), ("Finance".to_owned(), "entity".to_owned(), 0)]);
    click_on(&mut w, "resources.close");
    assert!(card(&w).is_null());
    assert_eq!(list(&mut w)["resources"][1]["kind"], "entity");
}

/// A resource that an activity names gets another name everywhere in one step, and one undo brings the old name back.
#[test]
fn rename_reaches_the_activity_its_shape_data_and_one_undo_takes_it_back() {
    let (mut w, task) = bpmn_window([1280.0, 900.0]);
    add(&mut w, "Clerk");
    set_role(&mut w, task, "responsible", &["Clerk"]);
    open_the_list(&mut w);
    assert_eq!(rows(&w), [("Clerk".to_owned(), "role".to_owned(), 1)], "one activity names it");
    let before = steps(&w);
    let clerk = number(&mut w, "Clerk");
    click_on(&mut w, &format!("resources.row.{clerk}"));
    click_on(&mut w, "resources.rename");
    fill(&mut w, "resources.renameBox", "Case Clerk");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(steps(&w), before + 1);
    assert_eq!(card(&w)["card"], "list", "the Enter that ends the name leaves the card open");
    assert_eq!(rows(&w), [("Case Clerk".to_owned(), "role".to_owned(), 1)]);
    assert_eq!(role(&mut w, task, "responsible"), json!(["Case Clerk"]));
    click_on(&mut w, "resources.close");
    click_at(&mut w, 3.0, 6.0);
    run_command(&mut w, "window.pane", json!({"pane": "shape_data", "shown": true}));
    assert_eq!(shape_data_value(&w, "Responsible"), "Case Clerk");
    undo(&mut w);
    assert_eq!(role(&mut w, task, "responsible"), json!(["Clerk"]));
    assert_eq!(list(&mut w)["resources"][0]["name"], "Clerk");
}

/// Delete of one in use asks with the number of activities; Cancel changes nothing and Remove takes it out of them too.
#[test]
fn delete_of_one_in_use_asks_with_the_number_and_remove_takes_it_out() {
    let (mut w, task) = bpmn_window([1280.0, 900.0]);
    add(&mut w, "Reviewer");
    add(&mut w, "Clerk");
    set_role(&mut w, task, "responsible", &["Reviewer", "Clerk"]);
    open_the_list(&mut w);
    let reviewer = number(&mut w, "Reviewer");
    let before = steps(&w);
    click_on(&mut w, &format!("resources.row.{reviewer}"));
    click_on(&mut w, "resources.delete");
    let question = card(&w)["question"].as_str().unwrap_or_default().to_owned();
    assert_eq!(question, "Reviewer is named by 1 activity. Remove it from that activity too?");
    click_on(&mut w, "resources.cancel");
    assert!(card(&w)["question"].is_null());
    assert_eq!((steps(&w), rows(&w).len()), (before, 2));
    click_on(&mut w, "resources.delete");
    click_on(&mut w, "resources.remove");
    assert_eq!(steps(&w), before + 1);
    assert_eq!(rows(&w), [("Clerk".to_owned(), "role".to_owned(), 1)]);
    assert_eq!(role(&mut w, task, "responsible"), json!(["Clerk"]));
}

/// A resource that nothing names goes at once, without a question.
#[test]
fn delete_of_one_not_in_use_asks_nothing() {
    let (mut w, _) = bpmn_window([1280.0, 900.0]);
    add(&mut w, "Clerk");
    open_the_list(&mut w);
    let before = steps(&w);
    let clerk = number(&mut w, "Clerk");
    click_on(&mut w, &format!("resources.row.{clerk}"));
    click_on(&mut w, "resources.delete");
    assert!(card(&w)["question"].is_null());
    assert_eq!(steps(&w), before + 1);
    assert!(rows(&w).is_empty());
}

/// The Kind list of the chosen row writes the other kind, one step.
#[test]
fn kind_of_the_chosen_row_is_changed_in_one_step() {
    let (mut w, _) = bpmn_window([1280.0, 900.0]);
    add(&mut w, "Finance");
    open_the_list(&mut w);
    let finance = number(&mut w, "Finance");
    let before = steps(&w);
    click_on(&mut w, &format!("resources.row.{finance}"));
    click_on(&mut w, "resources.setKind");
    click_on(&mut w, "resources.setKind.entity");
    assert_eq!(steps(&w), before + 1);
    assert_eq!(rows(&w), [("Finance".to_owned(), "entity".to_owned(), 0)]);
}

/// A name that another resource has is refused under the box and the text stays.
#[test]
fn a_second_clerk_is_refused_under_the_box_and_the_text_stays() {
    let (mut w, _) = bpmn_window([1280.0, 900.0]);
    add(&mut w, "Clerk");
    open_the_list(&mut w);
    let before = steps(&w);
    fill(&mut w, "resources.name", "clerk");
    click_on(&mut w, "resources.add");
    assert_eq!(steps(&w), before);
    let why = card(&w)["addError"].as_str().unwrap_or_default().to_owned();
    assert_eq!(why, "The drawing already has a resource named Clerk.");
    assert_eq!(card(&w)["name"], "clerk");
    let words = element(&w, "resources.addError");
    assert!(words.min.y >= element(&w, "resources.name").max.y - 0.5, "under the box");
}

/// Two ticks in Informed and OK are one step, and `bpmn.raci` answers both.
#[test]
fn two_ticks_in_informed_are_one_step() {
    let (mut w, task) = bpmn_window([1280.0, 900.0]);
    add(&mut w, "Clerk");
    add(&mut w, "Finance");
    run_command(&mut w, "window.resources", json!({"ids": [task]}));
    assert_eq!(card(&w)["card"], "activities");
    let before = steps(&w);
    let (clerk, finance) = (number(&mut w, "Clerk"), number(&mut w, "Finance"));
    click_on(&mut w, &format!("raci.informed.{clerk}"));
    click_on(&mut w, &format!("raci.informed.{finance}"));
    click_on(&mut w, "raci.ok");
    assert!(card(&w).is_null(), "the card has closed");
    assert_eq!(steps(&w), before + 1);
    assert_eq!(role(&mut w, task, "informed"), json!(["Clerk", "Finance"]));
}

/// The heading of the card names its activity, and counts one that has no name to show.
#[test]
fn the_heading_counts_an_activity_with_no_name() {
    let (mut w, task) = bpmn_window([1280.0, 900.0]);
    for (text, heading) in [("", "Resources of 1 activity"), ("  ", "Resources of 1 activity"), ("Check", "Resources of Check")] {
        run_command(&mut w, "shape.set_text", json!({"id": task, "text": text}));
        run_command(&mut w, "window.resources", json!({"ids": [task]}));
        assert_eq!(card(&w)["title"], heading, "a task that reads {text:?}");
        click_on(&mut w, "raci.cancel");
    }
}

/// A tick that two activities do not share is mixed; OK leaves both as they were, and ticking it writes both.
#[test]
fn a_mixed_tick_is_left_alone_unless_it_is_changed() {
    let (mut w, first) = bpmn_window([1280.0, 900.0]);
    let second = drop(&mut w, "bpmn.task", 6.0, 6.0);
    add(&mut w, "Clerk");
    add(&mut w, "Finance");
    set_role(&mut w, first, "responsible", &["Clerk"]);
    set_role(&mut w, second, "responsible", &["Finance"]);
    run_command(&mut w, "window.resources", json!({"ids": [first, second]}));
    assert!(card(&w)["title"].as_str().unwrap().contains('2'), "it says how many: {}", card(&w)["title"]);
    assert_eq!(card(&w)["ticks"]["responsible"], json!({"Clerk": "mixed", "Finance": "mixed"}));
    assert_eq!(card(&w)["ticks"]["informed"], json!({"Clerk": false, "Finance": false}));
    let before = steps(&w);
    click_on(&mut w, "raci.ok");
    assert_eq!(steps(&w), before, "nothing changed makes no step");
    assert_eq!(role(&mut w, first, "responsible"), json!(["Clerk"]));
    assert_eq!(role(&mut w, second, "responsible"), json!(["Finance"]));
    run_command(&mut w, "window.resources", json!({"ids": [first, second]}));
    let clerk = number(&mut w, "Clerk");
    click_on(&mut w, &format!("raci.responsible.{clerk}"));
    assert_eq!(card(&w)["ticks"]["responsible"]["Clerk"], true);
    click_on(&mut w, "raci.ok");
    assert_eq!(steps(&w), before + 1);
    assert_eq!(role(&mut w, first, "responsible"), json!(["Clerk"]), "Finance, left mixed, stays on the other");
    assert_eq!(role(&mut w, second, "responsible"), json!(["Finance", "Clerk"]));
}

/// One list with a name unticked and another ticked is still one step.
#[test]
fn a_name_swapped_for_another_in_one_list_is_one_step() {
    let (mut w, task) = bpmn_window([1280.0, 900.0]);
    add(&mut w, "Clerk");
    add(&mut w, "Finance");
    set_role(&mut w, task, "responsible", &["Clerk"]);
    run_command(&mut w, "window.resources", json!({"ids": [task]}));
    let clerk = number(&mut w, "Clerk");
    let finance = number(&mut w, "Finance");
    click_on(&mut w, &format!("raci.responsible.{clerk}"));
    click_on(&mut w, &format!("raci.responsible.{finance}"));
    let before = steps(&w);
    click_on(&mut w, "raci.ok");
    assert_eq!(steps(&w), before + 1);
    assert_eq!(role(&mut w, task, "responsible"), json!(["Finance"]));
}

/// A new name in the box of the card joins the drawing's list and is ticked nowhere.
#[test]
fn the_box_of_the_activities_card_adds_a_name_ticked_nowhere() {
    let (mut w, task) = bpmn_window([1280.0, 900.0]);
    run_command(&mut w, "window.resources", json!({"ids": [task]}));
    fill(&mut w, "raci.name", "Auditor");
    click_on(&mut w, "raci.add");
    assert_eq!(list(&mut w)["resources"][0]["name"], "Auditor");
    for role in ["responsible", "accountable", "consulted", "informed"] {
        assert_eq!(card(&w)["ticks"][role]["Auditor"], false, "{role}");
    }
    assert_eq!(card(&w)["name"], "", "the box is empty again");
}

/// Escape and Cancel of the activities card change nothing.
#[test]
fn escape_and_cancel_of_the_activities_card_change_nothing() {
    let (mut w, task) = bpmn_window([1280.0, 900.0]);
    add(&mut w, "Clerk");
    let clerk = number(&mut w, "Clerk");
    let before = steps(&w);
    for leave in ["Escape", "Cancel"] {
        run_command(&mut w, "window.resources", json!({"ids": [task]}));
        click_on(&mut w, &format!("raci.informed.{clerk}"));
        if leave == "Escape" {
            key(&mut w, Key::Escape, Modifiers::NONE);
        } else {
            click_on(&mut w, "raci.cancel");
        }
        assert!(card(&w).is_null(), "{leave}");
        assert_eq!(steps(&w), before, "{leave}");
    }
}

/// Arrows move in a list, Space ticks, Tab goes to the next list and Enter is OK.
#[test]
fn the_tick_lists_are_worked_by_the_keyboard() {
    let (mut w, task) = bpmn_window([1280.0, 900.0]);
    add(&mut w, "Clerk");
    add(&mut w, "Finance");
    let other = drop(&mut w, "bpmn.task", 6.0, 6.0);
    set_role(&mut w, other, "consulted", &["Clerk"]);
    run_command(&mut w, "window.resources", json!({"ids": [task, other]}));
    let before = steps(&w);
    // The first list has the keyboard as the card opens, on its first tick.
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    key(&mut w, Key::Space, Modifiers::NONE);
    assert_eq!(card(&w)["ticks"]["responsible"]["Finance"], true);
    assert_eq!(card(&w)["ticks"]["responsible"]["Clerk"], false);
    // Tab twice: Accountable, then Consulted, whose Clerk the two do not share.
    key(&mut w, Key::Tab, Modifiers::NONE);
    key(&mut w, Key::Tab, Modifiers::NONE);
    assert!(
        w.query_all_by_label("Clerk, mixed").any(|node| node.accesskit_node().role() == Role::CheckBox),
        "a mixed tick says so to a screen reader"
    );
    key(&mut w, Key::Space, Modifiers::NONE);
    assert_eq!(card(&w)["ticks"]["consulted"]["Clerk"], true);
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(card(&w).is_null(), "Enter is OK");
    assert_eq!(steps(&w), before + 1);
    assert_eq!(role(&mut w, task, "responsible"), json!(["Finance"]));
    assert_eq!(role(&mut w, other, "consulted"), json!(["Clerk"]));
    assert_eq!(role(&mut w, task, "consulted"), json!(["Clerk"]));
}

/// An activity pasted from another drawing names a resource the list lacks: it stands apart, and Add to list moves it up.
#[test]
fn a_name_the_list_lacks_stands_apart_and_add_to_list_moves_it_up() {
    let (mut w, task) = bpmn_window([1280.0, 900.0]);
    add(&mut w, "Case Clerk");
    set_role(&mut w, task, "responsible", &["Case Clerk"]);
    run_command(&mut w, "edit.copy", json!({"ids": [task]}));
    // A new drawing beside the first, as a person's New opens it: the copy comes along.
    w.state_mut().open_beside(diacraft_testkit::fixtures::landscape_session()).expect("a second drawing fits");
    w.rest();
    run_command(&mut w, "edit.paste", json!({}));
    let pasted = *shape_ids(&w).last().unwrap();
    open_the_list(&mut w);
    assert_eq!(card(&w)["unlisted"], json!(["Case Clerk"]));
    assert!(rows(&w).is_empty());
    element(&w, "resources.unlisted.0.add");
    click_on(&mut w, "resources.close");
    run_command(&mut w, "window.resources", json!({"ids": [pasted]}));
    assert_eq!(card(&w)["unlisted"], json!(["Case Clerk"]));
    click_on(&mut w, "raci.unlisted.0.add");
    assert_eq!(card(&w)["unlisted"], json!([]));
    assert_eq!(card(&w)["ticks"]["responsible"]["Case Clerk"], true);
    assert_eq!(list(&mut w)["resources"][0]["name"], "Case Clerk");
}

/// The row Resources... is on the menu of a task, not of a gateway and not of a task and a gateway together.
#[test]
fn the_menu_row_is_there_for_activities_only() {
    let (mut w, task) = bpmn_window([1280.0, 900.0]);
    let gateway = drop(&mut w, "bpmn.gateway", 6.0, 6.0);
    run_command(&mut w, "edit.select", json!({"ids": [task]}));
    let on_task = at(&w, 3.0, 6.0);
    right_click(&mut w, on_task);
    element(&w, "menu.CanvasResources");
    key(&mut w, Key::Escape, Modifiers::NONE);
    run_command(&mut w, "edit.select", json!({"ids": [gateway]}));
    let on_gateway = at(&w, 6.0, 6.0);
    right_click(&mut w, on_gateway);
    assert!(w.state().element("menu.CanvasCopy").is_some(), "the menu is open");
    assert!(w.state().element("menu.CanvasResources").is_none());
    key(&mut w, Key::Escape, Modifiers::NONE);
    run_command(&mut w, "edit.select", json!({"ids": [task, gateway]}));
    let on_task = at(&w, 3.0, 6.0);
    right_click(&mut w, on_task);
    assert!(w.state().element("menu.CanvasCopy").is_some(), "the menu is open");
    assert!(w.state().element("menu.CanvasResources").is_none());
}

/// The menu row opens the card of every selected activity.
#[test]
fn the_menu_row_opens_the_card_of_the_selected_activities() {
    let (mut w, task) = bpmn_window([1280.0, 900.0]);
    let other = drop(&mut w, "bpmn.task", 6.0, 6.0);
    run_command(&mut w, "edit.select", json!({"ids": [task, other]}));
    let on_task = at(&w, 3.0, 6.0);
    right_click(&mut w, on_task);
    click_on(&mut w, "menu.CanvasResources");
    assert_eq!(card(&w)["card"], "activities");
    assert_eq!(card(&w)["ids"], json!([task, other]));
}

/// One shape that is no activity refuses `window.resources`, and nothing opens.
#[test]
fn the_command_with_a_gateway_is_refused_and_opens_no_card() {
    let (mut w, task) = bpmn_window([1280.0, 900.0]);
    let gateway = drop(&mut w, "bpmn.gateway", 6.0, 6.0);
    assert!(w.state_mut().execute("window.resources", &json!({"ids": [task, gateway]})).is_err());
    w.rest();
    assert!(card(&w).is_null());
    run_command(&mut w, "window.resources", json!({}));
    assert_eq!(card(&w)["card"], "list");
    run_command(&mut w, "window.resources", json!({"close": true}));
    assert!(card(&w).is_null());
}

/// A row of the Shape Data window opens the tick list; Escape closes it without a step, and Enter writes one.
#[test]
fn the_shape_data_row_opens_the_tick_list_and_escape_makes_no_step() {
    let (mut w, task) = bpmn_window([1280.0, 900.0]);
    add(&mut w, "Clerk");
    add(&mut w, "Finance");
    set_role(&mut w, task, "informed", &["Finance"]);
    click_at(&mut w, 3.0, 6.0);
    run_command(&mut w, "window.pane", json!({"pane": "shape_data", "shown": true}));
    assert_eq!(shape_data_value(&w, "Informed"), "Finance");
    let (clerk, before) = (number(&mut w, "Clerk"), steps(&w));
    click_on(&mut w, "pane.data.BpmnInformed");
    element(&w, "pane.data.BpmnInformed.editList");
    assert!(w.state().element("pane.data.BpmnInformed.new").is_none(), "New value... is not offered");
    click_on(&mut w, &format!("pane.data.BpmnInformed.item.{clerk}"));
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(w.state().element("pane.data.BpmnInformed.editList").is_none(), "closed");
    assert_eq!(steps(&w), before);
    assert_eq!(role(&mut w, task, "informed"), json!(["Finance"]));
    click_on(&mut w, "pane.data.BpmnInformed");
    click_on(&mut w, &format!("pane.data.BpmnInformed.item.{clerk}"));
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(steps(&w), before + 1);
    assert_eq!(shape_data_value(&w, "Informed"), "Finance; Clerk");
}

/// Edit list... opens the card of the list.
#[test]
fn edit_list_in_the_tick_list_opens_the_card_of_the_list() {
    let (mut w, task) = bpmn_window([1280.0, 900.0]);
    add(&mut w, "Clerk");
    set_role(&mut w, task, "informed", &["Clerk"]);
    click_at(&mut w, 3.0, 6.0);
    run_command(&mut w, "window.pane", json!({"pane": "shape_data", "shown": true}));
    click_on(&mut w, "pane.data.BpmnInformed");
    click_on(&mut w, "pane.data.BpmnInformed.editList");
    assert_eq!(card(&w)["card"], "list");
}

/// With 256 resources and a small window the list scrolls, and the arrow keys keep the chosen row in view.
#[test]
fn the_arrow_keys_keep_the_chosen_row_in_view_with_256_resources() {
    let (mut w, _) = bpmn_window([640.0, 420.0]);
    for at in 0..256 {
        add(&mut w, &format!("Resource {at:03}"));
    }
    run_command(&mut w, "window.resources", json!({}));
    let first = number(&mut w, "Resource 000");
    click_on(&mut w, &format!("resources.row.{first}"));
    for _ in 0..40 {
        key(&mut w, Key::ArrowDown, Modifiers::NONE);
    }
    assert_eq!(card(&w)["chosen"], number(&mut w, "Resource 040"));
    let view = element(&w, "resources.list");
    let last = number(&mut w, "Resource 040");
    let row = element(&w, &format!("resources.row.{last}"));
    assert!(row.min.y >= view.min.y - 0.5 && row.max.y <= view.max.y + 0.5, "{row:?} inside {view:?}");
    assert!(view.max.y <= 420.0, "the card is inside the window");
    assert!(element(&w, "resources.close").max.y <= 420.0, "Close stays in the window");
}

/// A name typed in one row, then a click on another row, writes the name.
#[test]
fn a_click_on_another_row_writes_the_name_that_was_typed() {
    for (renamed, clicked) in [("Clerk", "Finance"), ("Finance", "Clerk")] {
        let (mut w, _) = bpmn_window([1280.0, 900.0]);
        add(&mut w, "Clerk");
        add(&mut w, "Finance");
        open_the_list(&mut w);
        let (row, other) = (number(&mut w, renamed), number(&mut w, clicked));
        let before = steps(&w);
        type_name(&mut w, row, "Typed");
        click_on(&mut w, &format!("resources.row.{other}"));
        let names: Vec<String> = rows(&w).into_iter().map(|(name, _, _)| name).collect();
        assert!(names.contains(&"Typed".to_owned()), "renamed {renamed}, clicked {clicked}: {names:?}");
        assert!(names.contains(&clicked.to_owned()), "renamed {renamed}, clicked {clicked}: {names:?}");
        assert_eq!(steps(&w), before + 1, "one rename step");
        assert_eq!(card(&w)["chosen"], json!(other), "the clicked row is chosen");
    }
}

/// A name typed in a row is written before Close closes the card.
#[test]
fn close_writes_the_name_typed_in_a_row_and_shuts_the_card() {
    let (mut w, _) = bpmn_window([1280.0, 900.0]);
    add(&mut w, "Clerk");
    open_the_list(&mut w);
    let clerk = number(&mut w, "Clerk");
    type_name(&mut w, clerk, "Typed");
    click_on(&mut w, "resources.close");
    assert!(card(&w).is_null(), "the card is shut");
    assert_eq!(list(&mut w)["resources"][0]["name"], "Typed");
}

/// A name typed in a row and a new name are both written before Add adds the new one.
#[test]
fn add_writes_the_name_typed_in_a_row_before_adding_the_new_one() {
    let (mut w, _) = bpmn_window([1280.0, 900.0]);
    add(&mut w, "Clerk");
    open_the_list(&mut w);
    let clerk = number(&mut w, "Clerk");
    fill(&mut w, "resources.name", "New");
    type_name(&mut w, clerk, "Typed");
    click_on(&mut w, "resources.add");
    let names: Vec<String> = list(&mut w)["resources"].as_array().unwrap().iter().map(|one| one["name"].as_str().unwrap().to_owned()).collect();
    assert!(names.contains(&"Typed".to_owned()), "{names:?}");
    assert!(names.contains(&"New".to_owned()), "{names:?}");
}

/// A name typed in a row is written before Delete deletes that row.
#[test]
fn delete_writes_the_name_typed_in_a_row_before_deleting_it() {
    let (mut w, _) = bpmn_window([1280.0, 900.0]);
    add(&mut w, "Clerk");
    open_the_list(&mut w);
    let clerk = number(&mut w, "Clerk");
    let before = steps(&w);
    type_name(&mut w, clerk, "Typed");
    click_on(&mut w, "resources.delete");
    assert!(rows(&w).is_empty(), "the row is gone");
    assert_eq!(steps(&w), before + 2, "the rename and the delete are two steps");
    undo(&mut w);
    let names: Vec<String> = rows(&w).into_iter().map(|(name, _, _)| name).collect();
    assert_eq!(names, ["Typed"], "undo brings the row back with the name it was given");
}

/// A name typed in a row is written before Add to list adds the unlisted name.
#[test]
fn add_to_list_writes_the_name_typed_in_a_row() {
    let (mut w, task) = bpmn_window([1280.0, 900.0]);
    add(&mut w, "Case Clerk");
    set_role(&mut w, task, "responsible", &["Case Clerk"]);
    run_command(&mut w, "edit.copy", json!({"ids": [task]}));
    w.state_mut().open_beside(diacraft_testkit::fixtures::landscape_session()).expect("a second drawing fits");
    w.rest();
    run_command(&mut w, "edit.paste", json!({}));
    add(&mut w, "Clerk");
    open_the_list(&mut w);
    let clerk = number(&mut w, "Clerk");
    assert_eq!(card(&w)["unlisted"], json!(["Case Clerk"]));
    type_name(&mut w, clerk, "Typed");
    click_on(&mut w, "resources.unlisted.0.add");
    let names: Vec<String> = list(&mut w)["resources"].as_array().unwrap().iter().map(|one| one["name"].as_str().unwrap().to_owned()).collect();
    assert!(names.contains(&"Typed".to_owned()), "{names:?}");
    assert!(names.contains(&"Case Clerk".to_owned()), "{names:?}");
    assert!(card(&w)["unlisted"].as_array().unwrap().is_empty(), "{:?}", card(&w)["unlisted"]);
}

/// A name another resource has is refused when Close is clicked, and the card stays open.
#[test]
fn close_shows_a_refused_name_and_keeps_the_card_open() {
    let (mut w, _) = bpmn_window([1280.0, 900.0]);
    add(&mut w, "Clerk");
    add(&mut w, "Finance");
    open_the_list(&mut w);
    let clerk = number(&mut w, "Clerk");
    let before_steps = steps(&w);
    let before = list(&mut w);
    type_name(&mut w, clerk, "Finance");
    click_on(&mut w, "resources.close");
    let shown = card(&w);
    assert_eq!(shown["card"], "list", "the card stays open");
    let why = shown["renameError"].as_str().unwrap_or_else(|| panic!("no refusal: {shown}"));
    assert_eq!(why, "The drawing already has a resource named Finance.");
    element(&w, "resources.renameError");
    assert_eq!(steps(&w), before_steps, "a refused name writes no step");
    assert_eq!(list(&mut w), before, "the drawing is as before");
}

/// Escape takes back a name typed in the list and writes nothing.
#[test]
fn escape_takes_back_a_typed_name_in_the_list_and_writes_nothing() {
    let (mut w, _) = bpmn_window([1280.0, 900.0]);
    add(&mut w, "Clerk");
    open_the_list(&mut w);
    let clerk = number(&mut w, "Clerk");
    let before_steps = steps(&w);
    let before = list(&mut w);
    type_name(&mut w, clerk, "Typed");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(steps(&w), before_steps, "Escape writes nothing");
    assert_eq!(list(&mut w), before, "the drawing is as before");
    assert_eq!(rows(&w), [("Clerk".to_owned(), "role".to_owned(), 0)], "the card still shows the old name");
    assert!(w.state().element("resources.renameBox").is_none(), "the box is closed");
}

/// A refused name typed in one row comes back to that row's open box when another row is clicked.
#[test]
fn a_refused_name_stays_with_its_row_when_another_row_is_clicked() {
    let (mut w, _) = bpmn_window([1280.0, 900.0]);
    add(&mut w, "Clerk");
    add(&mut w, "Finance");
    open_the_list(&mut w);
    let (clerk, finance) = (number(&mut w, "Clerk"), number(&mut w, "Finance"));
    let before = steps(&w);
    type_name(&mut w, finance, "Clerk");
    click_on(&mut w, &format!("resources.row.{clerk}"));
    let shown = card(&w);
    assert_eq!(shown["chosen"], json!(finance), "the refused row is chosen again: {shown}");
    let why = shown["renameError"].as_str().unwrap_or_else(|| panic!("no refusal: {shown}"));
    assert_eq!(why, "The drawing already has a resource named Clerk.");
    let field = w.get_by_role_and_label(Role::TextInput, "Name");
    assert_eq!(field.value().as_deref(), Some("Clerk"), "the box holds the typed name again");
    assert!(field.accesskit_node().is_focused(), "the box has the keyboard");
    let box_rect = element(&w, "resources.renameBox");
    let words = element(&w, "resources.renameError");
    assert!(words.min.y >= box_rect.max.y - 0.5, "the refusal stands under the box");
    assert_eq!(steps(&w), before, "a refused name writes no step");
    assert_eq!(rows(&w), [("Clerk".to_owned(), "role".to_owned(), 0), ("Finance".to_owned(), "role".to_owned(), 0)]);
}

/// The same refusal with the arrow keys choosing the other row keeps the box with the row it belongs to.
#[test]
fn a_refused_name_stays_with_its_row_when_the_arrow_keys_move() {
    let (mut w, _) = bpmn_window([1280.0, 900.0]);
    add(&mut w, "Clerk");
    add(&mut w, "Finance");
    open_the_list(&mut w);
    let finance = number(&mut w, "Finance");
    let before = steps(&w);
    type_name(&mut w, finance, "Clerk");
    key(&mut w, Key::ArrowUp, Modifiers::NONE);
    let shown = card(&w);
    assert_eq!(shown["chosen"], json!(finance), "the refused row is chosen again: {shown}");
    let why = shown["renameError"].as_str().unwrap_or_else(|| panic!("no refusal: {shown}"));
    assert_eq!(why, "The drawing already has a resource named Clerk.");
    let field = w.get_by_role_and_label(Role::TextInput, "Name");
    assert_eq!(field.value().as_deref(), Some("Clerk"), "the box holds the typed name again");
    assert!(field.accesskit_node().is_focused(), "the box has the keyboard");
    element(&w, "resources.renameBox");
    element(&w, "resources.renameError");
    assert_eq!(steps(&w), before, "a refused name writes no step");
    assert_eq!(rows(&w), [("Clerk".to_owned(), "role".to_owned(), 0), ("Finance".to_owned(), "role".to_owned(), 0)]);
}

/// A name that is accepted leaves the clicked row chosen and its box closed.
#[test]
fn an_accepted_name_leaves_the_clicked_row_chosen() {
    let (mut w, _) = bpmn_window([1280.0, 900.0]);
    add(&mut w, "Clerk");
    add(&mut w, "Finance");
    open_the_list(&mut w);
    let (clerk, finance) = (number(&mut w, "Clerk"), number(&mut w, "Finance"));
    let before = steps(&w);
    type_name(&mut w, finance, "Treasurer");
    click_on(&mut w, &format!("resources.row.{clerk}"));
    let shown = card(&w);
    assert_eq!(shown["chosen"], json!(clerk), "the clicked row stays chosen: {shown}");
    assert!(shown["renameError"].is_null(), "no refusal: {shown}");
    assert!(w.state().element("resources.renameBox").is_none(), "the box is closed");
    assert_eq!(steps(&w), before + 1, "one rename step");
    assert_eq!(rows(&w), [("Clerk".to_owned(), "role".to_owned(), 0), ("Treasurer".to_owned(), "role".to_owned(), 0)]);
}

/// Escape in the box that came back with a refused name takes the rename and the refusal away.
#[test]
fn escape_in_the_box_of_a_refused_name_takes_it_away() {
    let (mut w, _) = bpmn_window([1280.0, 900.0]);
    add(&mut w, "Clerk");
    add(&mut w, "Finance");
    open_the_list(&mut w);
    let (clerk, finance) = (number(&mut w, "Clerk"), number(&mut w, "Finance"));
    let before = steps(&w);
    type_name(&mut w, finance, "Clerk");
    click_on(&mut w, &format!("resources.row.{clerk}"));
    key(&mut w, Key::Escape, Modifiers::NONE);
    let shown = card(&w);
    assert_eq!(shown["card"], "list", "the card stays open: {shown}");
    assert_eq!(shown["chosen"], json!(finance), "{shown}");
    assert!(shown["renameError"].is_null(), "the refusal is gone: {shown}");
    assert!(w.state().element("resources.renameBox").is_none(), "the box is closed");
    assert_eq!(steps(&w), before, "Escape writes nothing");
    assert_eq!(rows(&w), [("Clerk".to_owned(), "role".to_owned(), 0), ("Finance".to_owned(), "role".to_owned(), 0)]);
}
