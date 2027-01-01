//! The documentation of a BPMN shape, a flow, a lane or a page: the card that writes it beside its formatted preview, the one-line box of the
//! Shape Data window with its button, and the preview in Process Properties.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Lookup, RowKey, Value as CellValue};
use diacraft_ui_egui::work;
use egui::accesskit::Role;
use egui::{Galley, Key, Modifiers, Pos2, Rect, Stroke, pos2, vec2};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value, json};

use crate::edit::text::editing::{edit_window, edit_window_on, key, shape_ids, type_text};
use crate::files::saving::ctrl;
use crate::panes::panes::{click_on, is_enabled, open, shown_in, undo};
use crate::support::{Rest, Window, move_to, run_command};

/// The documentation of the vector with a bold word, two lines and a list.
const CHECK: &str = "Check the **total**.\nThen:\n\n- sign\n- file";

const WIDE: [f32; 2] = [1280.0, 900.0];

/// A window of `size` points on a drawing whose first page holds one task, and the task's `ID`.
fn bpmn_window(size: [f32; 2]) -> (Window, u32) {
    let mut w = edit_window(size);
    run_command(&mut w, "shape.drop", json!({"master": "bpmn.task", "page": 1, "x": 3.0, "y": 6.0}));
    let id = *shape_ids(&w).last().unwrap();
    (w, id)
}

/// A window on a drawing whose task holds `text` as a file may hold it, past the most characters that a person can type.
fn holding(text: &str) -> (Window, u32) {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let made = s.execute("shape.drop", &json!({"master": "bpmn.task", "page": 1, "x": 3.0, "y": 6.0})).unwrap();
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    s.execute("shapedata.set", &json!({"id": id, "row": "BpmnDocumentation", "value": "typed"})).unwrap();
    let at = CellAddr::in_row("Property", None, RowKey::name("BpmnDocumentation"), "Value");
    s.edit("A value a file held", |doc| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let k = page.shapes.iter().position(|shape| shape.id == id).unwrap();
        let sheet = Arc::make_mut(&mut Arc::make_mut(page.shapes.get_mut(k).unwrap()).sheet);
        let Lookup::Found(typed) = sheet.lookup(&at) else { panic!("the row that was typed in") };
        let long = Cell { unit: typed.unit.clone(), ..Cell::constant(CellValue::from_text(text)) };
        sheet.set_cell(&at, long).unwrap();
        Ok(())
    })
    .unwrap();
    (edit_window_on(s, WIDE), id)
}

fn set_documentation(w: &mut Window, id: u32, text: &str) {
    run_command(w, "shapedata.set", json!({"id": id, "row": "BpmnDocumentation", "value": text}));
}

/// What the drawing holds as the documentation of shape `id`.
fn stored(w: &mut Window, id: u32) -> String {
    w.state_mut().execute("bpmn.documentation", &json!({"id": id})).unwrap()["text"].as_str().unwrap().to_owned()
}

/// What the open card holds, `null` with none open.
fn card(w: &Window) -> Value {
    w.state().window_state()["documentation"].clone()
}

fn open_card(w: &mut Window, id: u32) {
    run_command(w, "window.documentation", json!({"id": id}));
}

/// Puts `text` in the box of the card in place of what it holds.
fn fill(w: &mut Window, name: &str, text: &str) {
    click_on(w, name);
    key(w, Key::A, ctrl());
    type_text(w, text);
}

fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn undo_label(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label().map(str::to_owned))
}

fn element(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

/// The words of the one preview, as a screen reader is told them.
fn preview_words(w: &Window) -> String {
    let nodes: Vec<String> = w
        .query_all(By::new().role(Role::Document))
        .filter(|node| node.accesskit_node().label().as_deref() == Some("Preview"))
        .map(|node| node.accesskit_node().value().unwrap_or_default())
        .collect();
    assert_eq!(nodes.len(), 1, "one preview: {nodes:?}");
    nodes[0].clone()
}

/// The role and the label of what has the keyboard.
fn focused(w: &Window) -> (Role, String) {
    let node = w.query_all(By::new().predicate(|node| node.is_focused())).next().expect("something has the keyboard");
    let node = node.accesskit_node();
    (node.role(), node.label().unwrap_or_default())
}

/// The texts the last frame painted, each with the place of its top left corner.
fn galleys(w: &Window) -> Vec<(Arc<Galley>, Pos2)> {
    fn walk(shape: &egui::Shape, into: &mut Vec<(Arc<Galley>, Pos2)>) {
        match shape {
            egui::Shape::Text(t) => into.push((t.galley.clone(), t.pos)),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, into)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    w.output().shapes.iter().for_each(|clipped| walk(&clipped.shape, &mut found));
    found
}

fn painted(w: &Window, words: &str) -> bool {
    galleys(w).iter().any(|(galley, _)| galley.text() == words)
}

/// The parts of the painted text `words`, each with whether it is italic and whether it is underlined.
fn parts(w: &Window, words: &str) -> Vec<(String, bool, bool)> {
    let (galley, _) = galleys(w).into_iter().find(|(galley, _)| galley.text() == words).unwrap_or_else(|| panic!("{words:?} is not painted"));
    galley
        .job
        .sections
        .iter()
        .map(|s| {
            let part = galley.job.text[s.byte_range.start.0..s.byte_range.end.0].to_owned();
            (part, s.format.italics, s.format.underline != Stroke::NONE)
        })
        .collect()
}

/// The one-line box shows the first line and an ellipsis and takes no typing, Edit Documentation... opens the card with the whole text, and OK without a change makes no step.
#[test]
fn the_box_of_a_long_documentation_is_read_only_and_its_button_opens_the_card() {
    let (mut w, id) = bpmn_window(WIDE);
    set_documentation(&mut w, id, CHECK);
    open(&mut w, "shape_data");
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    assert_eq!(shown_in(&w, "pane.data.BpmnDocumentation"), "Check the **total**.\u{2026}");
    assert!(!is_enabled(&w, "pane.data.BpmnDocumentation"));
    assert!(is_enabled(&w, "pane.data.BpmnDocumentation.edit"));
    let before = steps(&w);
    click_on(&mut w, "pane.data.BpmnDocumentation");
    type_text(&mut w, "x");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(steps(&w), before);
    assert_eq!(stored(&mut w, id), CHECK);
    click_on(&mut w, "pane.data.BpmnDocumentation.edit");
    assert_eq!(card(&w)["id"], id);
    assert_eq!(card(&w)["text"], CHECK);
    click_on(&mut w, "documentation.ok");
    assert!(card(&w).is_null(), "the card has closed");
    assert_eq!(steps(&w), before);
}

/// A documentation of one line is typed in place, with the button still beside it.
#[test]
fn a_documentation_of_one_line_is_typed_in_its_box() {
    let (mut w, id) = bpmn_window(WIDE);
    open(&mut w, "shape_data");
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    assert!(is_enabled(&w, "pane.data.BpmnDocumentation"));
    assert!(is_enabled(&w, "pane.data.BpmnDocumentation.edit"));
    fill(&mut w, "pane.data.BpmnDocumentation", "Checks stock.");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(stored(&mut w, id), "Checks stock.");
}

/// A row of another name keeps its box as it was, and so does a rectangle's row of the same name: neither has the button, and the card refuses the rectangle.
#[test]
fn another_row_and_a_rectangles_row_have_no_button() {
    let (mut w, id) = bpmn_window(WIDE);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 8.0, "y": 3.0}));
    let square = *shape_ids(&w).last().unwrap();
    run_command(
        &mut w,
        "shapedata.define",
        json!({"id": square, "fields": [{"label": "BpmnDocumentation", "name": "BpmnDocumentation", "value": "a\nb"}]}),
    );
    // The command sets the whole list of rows, and the rows of an activity are what makes it one: each stays, and Notes comes after them.
    let listed = w.state_mut().execute("shapedata.list", &json!({"id": id, "hidden": true})).unwrap();
    let mut fields: Vec<Value> = listed["fields"].as_array().unwrap().iter().map(|field| json!({"row": field["row"]})).collect();
    fields.push(json!({"label": "Notes", "name": "Notes", "value": "a\nb"}));
    run_command(&mut w, "shapedata.define", json!({"id": id, "fields": fields}));
    open(&mut w, "shape_data");
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    assert!(w.state().element("pane.data.BpmnDocumentation.edit").is_some());
    assert!(w.state().element("pane.data.Notes").is_some());
    assert!(w.state().element("pane.data.Notes.edit").is_none());
    assert!(is_enabled(&w, "pane.data.Notes"));
    run_command(&mut w, "edit.select", json!({"ids": [square]}));
    assert!(is_enabled(&w, "pane.data.BpmnDocumentation"));
    assert!(w.state().element("pane.data.BpmnDocumentation.edit").is_none());
    let refused = w.state_mut().execute("window.documentation", &json!({"id": square})).unwrap_err().to_string();
    assert!(refused.contains("no BPMN element"), "{refused}");
    assert!(card(&w).is_null());
}

/// A lane's documentation is in a row of its own, which the card writes.
#[test]
fn the_card_of_a_lane_writes_the_lanes_row() {
    let mut w = edit_window(WIDE);
    run_command(&mut w, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 5.0, "y": 5.0}));
    let info = w.state_mut().execute("swimlane.info", &json!({})).unwrap();
    let lane = u32::try_from(info["structures"][0]["lanes"][0]["id"].as_u64().unwrap()).unwrap();
    open_card(&mut w, lane);
    fill(&mut w, "documentation.box", "The *clerks*.");
    click_on(&mut w, "documentation.ok");
    assert!(card(&w).is_null());
    assert_eq!(stored(&mut w, lane), "The *clerks*.");
    open(&mut w, "shape_data");
    run_command(&mut w, "edit.select", json!({"ids": [lane]}));
    assert!(w.state().element("pane.data.BpmnPoolDocumentation.edit").is_some());
}

/// A heading that holds a link is a heading of its level for a screen reader, with its words.
#[test]
fn a_heading_that_holds_a_link_is_a_heading() {
    let (mut w, id) = bpmn_window(WIDE);
    set_documentation(&mut w, id, "# [Guide](https://example.org)");
    open_card(&mut w, id);
    let headings: Vec<(usize, Vec<String>)> = w
        .query_all(By::new().role(Role::Heading))
        .map(|node| {
            let level = node.accesskit_node().level().unwrap_or(0);
            let words = node.children_recursive().filter_map(|child| child.accesskit_node().label()).collect();
            (level, words)
        })
        .collect();
    assert_eq!(headings, [(1, vec!["Guide (https://example.org)".to_owned()])]);
}

/// The preview shows 234 with the 3 in italics, and with backslashes shows the asterisks. The stored text is as typed.
#[test]
fn the_preview_shows_what_the_marks_make_of_the_text() {
    let (mut w, id) = bpmn_window(WIDE);
    set_documentation(&mut w, id, "2*3*4");
    open_card(&mut w, id);
    assert_eq!(parts(&w, "234"), [("2".to_owned(), false, false), ("3".to_owned(), true, false), ("4".to_owned(), false, false)]);
    fill(&mut w, "documentation.box", "2\\*3\\*4");
    assert!(parts(&w, "2*3*4").iter().all(|(_, italic, _)| !italic));
    click_on(&mut w, "documentation.ok");
    assert_eq!(stored(&mut w, id), "2\\*3\\*4");
}

/// Typing two items shows two items of a list, and a screen reader is told their words.
#[test]
fn the_preview_follows_the_typing() {
    let (mut w, id) = bpmn_window(WIDE);
    open_card(&mut w, id);
    type_text(&mut w, "- a");
    key(&mut w, Key::Enter, Modifiers::NONE);
    type_text(&mut w, "- b");
    assert_eq!(card(&w)["text"], "- a\n- b");
    assert_eq!(preview_words(&w), "a\nb");
    assert!(painted(&w, "a") && painted(&w, "b"));
}

/// OK writes the text as one step Shape Data with its line feeds; opened again the card holds the same text, and OK then makes no step.
#[test]
fn ok_writes_the_text_as_one_step_shape_data() {
    let (mut w, id) = bpmn_window(WIDE);
    let before = steps(&w);
    open_card(&mut w, id);
    type_text(&mut w, "Takes the order.");
    key(&mut w, Key::Enter, Modifiers::NONE);
    type_text(&mut w, "Checks stock.");
    assert!(!card(&w).is_null(), "Enter is a new line");
    click_on(&mut w, "documentation.ok");
    assert!(card(&w).is_null());
    assert_eq!(steps(&w), before + 1);
    assert_eq!(undo_label(&w).as_deref(), Some("Shape Data"));
    assert_eq!(stored(&mut w, id), "Takes the order.\nChecks stock.");
    open_card(&mut w, id);
    assert_eq!(card(&w)["text"], "Takes the order.\nChecks stock.");
    click_on(&mut w, "documentation.ok");
    assert_eq!(steps(&w), before + 1);
    undo(&mut w);
    assert_eq!(stored(&mut w, id), "");
}

/// Ctrl+Enter is OK. Escape and Cancel change nothing.
#[test]
fn ctrl_enter_is_ok_and_escape_and_cancel_change_nothing() {
    let (mut w, id) = bpmn_window(WIDE);
    let before = steps(&w);
    for escape in [true, false] {
        open_card(&mut w, id);
        type_text(&mut w, "dropped");
        if escape {
            key(&mut w, Key::Escape, Modifiers::NONE);
        } else {
            click_on(&mut w, "documentation.cancel");
        }
        assert!(card(&w).is_null(), "escape: {escape}");
        assert_eq!(steps(&w), before);
    }
    open_card(&mut w, id);
    type_text(&mut w, "kept");
    key(&mut w, Key::Enter, ctrl());
    assert!(card(&w).is_null());
    assert_eq!(stored(&mut w, id), "kept");
    assert_eq!(steps(&w), before + 1);
}

/// The page's card writes its description, which makes the page's rows when first set, as one step Shape Data.
#[test]
fn the_card_of_a_page_writes_its_description() {
    let (mut w, _) = bpmn_window(WIDE);
    let before = steps(&w);
    run_command(&mut w, "window.documentation", json!({}));
    assert_eq!(card(&w)["id"], Value::Null);
    fill(&mut w, "documentation.box", "The **order** process.");
    click_on(&mut w, "documentation.ok");
    assert!(card(&w).is_null());
    assert_eq!(steps(&w), before + 1);
    assert_eq!(undo_label(&w).as_deref(), Some("Shape Data"));
    let process = w.state_mut().execute("bpmn.process", &json!({"page": 1})).unwrap();
    assert_eq!(process["description"], "The **order** process.");
}

/// A link of an address that a click does not follow shows its words alone. A link that is one shows its address as its tip, is named with it, and a click opens nothing.
#[test]
fn a_link_of_the_preview_opens_nothing() {
    let (mut w, id) = bpmn_window(WIDE);
    set_documentation(&mut w, id, "[a](javascript:x)\n\n[b](https://example.org)");
    open_card(&mut w, id);
    assert_eq!(parts(&w, "a"), [("a".to_owned(), false, false)]);
    assert_eq!(parts(&w, "b"), [("b".to_owned(), false, true)]);
    let links: Vec<String> = w.query_all(By::new().role(Role::Link)).map(|node| node.accesskit_node().label().unwrap_or_default()).collect();
    assert_eq!(links, ["b (https://example.org)"]);
    assert!(w.state().element("documentation.link.1").is_none());
    let link = element(&w, "documentation.link.0").center();
    move_to(&mut w, pos2(2.0, 2.0));
    for _ in 0..3 {
        move_to(&mut w, link);
    }
    for _ in 0..120 {
        w.step();
    }
    assert!(painted(&w, "https://example.org"), "the tip");
    let opened = w.state().window_state()["openedUrl"].clone();
    click_on(&mut w, "documentation.link.0");
    assert_eq!(w.state().window_state()["openedUrl"], opened);
    assert!(!card(&w).is_null());
}

/// In the preview: 70,000 characters from a file are shown as typed with a sentence that says so, the text is read once however many frames pass, and it can only be made shorter.
#[test]
fn a_text_past_a_limit_is_shown_as_typed_and_read_once() {
    let text = "**ab** cd ".repeat(7_000);
    let (mut w, id) = holding(text.trim());
    work::reset();
    open_card(&mut w, id);
    assert_eq!(card(&w)["plain"], true);
    assert!(element(&w, "documentation.plain").height() > 0.0);
    assert!(painted(&w, "This text is too long to format. It is shown as typed."));
    assert_eq!(card(&w)["text"].as_str().unwrap().chars().count(), 69_999, "the whole value is shown");
    for _ in 0..30 {
        w.step();
    }
    assert_eq!(work::work().documentation_reads, 1, "one reading for one text");
    click_on(&mut w, "documentation.box");
    key(&mut w, Key::Backspace, Modifiers::NONE);
    assert_eq!(work::work().documentation_reads, 2, "one reading for one change");
    let before = steps(&w);
    click_on(&mut w, "documentation.ok");
    assert!(card(&w)["error"].as_str().unwrap().contains("32,768"), "{}", card(&w)["error"]);
    assert_eq!(steps(&w), before);
    fill(&mut w, "documentation.box", "short");
    click_on(&mut w, "documentation.ok");
    assert!(card(&w).is_null());
    assert_eq!(stored(&mut w, id), "short");
}

/// A shape deleted under the card: OK says so, writes nothing, and the typed text stays to be copied.
#[test]
fn ok_for_a_shape_that_is_gone_says_so_and_keeps_the_text() {
    let (mut w, id) = bpmn_window(WIDE);
    open_card(&mut w, id);
    type_text(&mut w, "Keep me.");
    run_command(&mut w, "shape.delete", json!({"ids": [id]}));
    let before = steps(&w);
    click_on(&mut w, "documentation.ok");
    assert!(card(&w)["error"].as_str().unwrap().contains("no longer in the drawing"), "{}", card(&w));
    assert_eq!(card(&w)["text"], "Keep me.");
    assert_eq!(steps(&w), before);
}

/// The card goes when its drawing is replaced, and `close` takes it away.
#[test]
fn the_card_goes_with_its_drawing_and_on_close() {
    let (mut w, id) = bpmn_window(WIDE);
    open_card(&mut w, id);
    run_command(&mut w, "window.documentation", json!({"close": true}));
    assert!(card(&w).is_null());
    open_card(&mut w, id);
    run_command(&mut w, "file.new", json!({}));
    assert!(card(&w).is_null());
}

/// The keyboard goes from the box to the preview, then to OK and Cancel, and the preview's words are read.
#[test]
fn tab_goes_from_the_box_to_the_preview_to_the_buttons() {
    let (mut w, id) = bpmn_window(WIDE);
    set_documentation(&mut w, id, CHECK);
    open_card(&mut w, id);
    key(&mut w, Key::Tab, Modifiers::NONE);
    assert_eq!(focused(&w), (Role::Document, "Preview".to_owned()));
    assert_eq!(preview_words(&w), "Check the total.\nThen:\nsign\nfile");
    let mut after = Vec::new();
    for _ in 0..3 {
        key(&mut w, Key::Tab, Modifiers::NONE);
        after.push(focused(&w).1);
    }
    let at = |label: &str| after.iter().position(|l| l == label).unwrap_or_else(|| panic!("no {label} in {after:?}"));
    assert!(at("OK") < at("Cancel"), "{after:?}");
}

/// A preview that has the keyboard scrolls by the keys.
#[test]
fn the_preview_scrolls_by_the_keys() {
    let (mut w, id) = bpmn_window(WIDE);
    let text = (0..40).map(|n| format!("p{n}")).collect::<Vec<_>>().join("\n\n");
    set_documentation(&mut w, id, &text);
    open_card(&mut w, id);
    assert!(painted(&w, "p0") && !painted(&w, "p39"));
    key(&mut w, Key::Tab, Modifiers::NONE);
    for _ in 0..12 {
        key(&mut w, Key::PageDown, Modifiers::NONE);
    }
    assert!(painted(&w, "p39") && !painted(&w, "p0"));
}

/// The preview stands beside the box in a wide window and below it in a narrow one, where nothing is cut.
#[test]
fn the_preview_stands_beside_the_box_or_below_it() {
    for (size, beside) in [(WIDE, true), ([480.0, 420.0], false)] {
        let (mut w, id) = bpmn_window(size);
        set_documentation(&mut w, id, CHECK);
        open_card(&mut w, id);
        let (text_box, preview) = (element(&w, "documentation.box"), element(&w, "documentation.preview"));
        if beside {
            assert!(preview.min.x >= text_box.max.x - 0.5, "{text_box:?} {preview:?}");
        } else {
            assert!(preview.min.y >= text_box.max.y - 0.5, "{text_box:?} {preview:?}");
        }
        let window = Rect::from_min_size(Pos2::ZERO, vec2(size[0], size[1]));
        for name in ["documentation.box", "documentation.preview", "documentation.ok", "documentation.cancel"] {
            assert!(window.contains_rect(element(&w, name)), "{name} of {size:?}: {:?}", element(&w, name));
        }
    }
}

/// Process Properties shows the same preview of its description, beside it in a wide window and below it in a narrow one, and it follows the typing.
#[test]
fn process_properties_shows_the_preview_of_its_description() {
    for (size, beside) in [(WIDE, true), ([480.0, 600.0], false)] {
        let (mut w, _) = bpmn_window(size);
        run_command(&mut w, "bpmn.process_set", json!({"description": "**a**\n\n- b"}));
        run_command(&mut w, "window.processProperties", json!({}));
        let (text_box, preview) = (element(&w, "processprops.description"), element(&w, "processprops.preview"));
        if beside {
            assert!(preview.min.x >= text_box.max.x - 0.5, "{text_box:?} {preview:?}");
        } else {
            assert!(preview.min.y >= text_box.max.y - 0.5, "{text_box:?} {preview:?}");
        }
        assert_eq!(preview_words(&w), "a\nb");
        fill(&mut w, "processprops.description", "- c");
        assert_eq!(preview_words(&w), "c");
        w.rest();
    }
}
