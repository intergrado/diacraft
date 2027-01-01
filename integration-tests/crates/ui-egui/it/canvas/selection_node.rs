//! What a screen reader is told of the drawing area: the node of the drawing, named by its page, with the words of the selection as its value, and the live region that says those words
//! when the selection changes. The pointer and the keys are given to egui as a person's are, and what is checked is the tree of nodes of each frame.

use diacraft_engine::Session;
use diacraft_testkit::mxfile::{mxfile, plain_page};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::work;
use egui::accesskit::{Live, Role};
use egui::{Key, Modifiers, vec2};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::json;

use crate::edit::guides::guides::add_guide;
use crate::edit::text::editing::{at, click_at, click_with, edit_window, frame_of, key, type_text};
use crate::files::fixture;
use crate::support::{Rest, TempDir, Window, button, fast_window, move_to, press, run_command};

const SIZE: [f32; 2] = [1280.0, 900.0];
const PUMP: &str = "Pump, Rectangle";
const NOTHING: &str = "Nothing selected";

/// The name and the value of the one node of role Canvas: the drawing.
fn drawing(w: &Window) -> (String, String) {
    let nodes: Vec<(String, String)> = w
        .query_all(By::new().role(Role::Canvas))
        .map(|node| (node.accesskit_node().label().unwrap_or_default(), node.accesskit_node().value().unwrap_or_default()))
        .collect();
    assert_eq!(nodes.len(), 1, "one node is the drawing: {nodes:?}");
    nodes[0].clone()
}

/// What the live region of the selection says. A frame without it says "(no live region)".
fn said(w: &Window) -> String {
    let nodes: Vec<(Live, String)> = w
        .query_all(By::new().role(Role::Status))
        .filter(|node| node.accesskit_node().author_id() == Some("canvas.selection"))
        .map(|node| (node.accesskit_node().live(), node.accesskit_node().label().unwrap_or_default()))
        .collect();
    match nodes.as_slice() {
        [(live, words)] => {
            assert_eq!(*live, Live::Polite, "it waits for what is being said");
            words.clone()
        }
        [] => "(no live region)".to_owned(),
        more => panic!("one live region says the selection: {more:?}"),
    }
}

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

/// The `ID` that the command `id` answers with.
fn made(w: &mut Window, id: &str, params: serde_json::Value) -> u32 {
    let answer = w.state_mut().execute(id, &params).unwrap();
    w.rest();
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// A rectangle of the Basic Shapes with its middle at (`x`, 5), which shows `text`.
fn rectangle(w: &mut Window, x: f64, text: &str) -> u32 {
    let page = page_id(w);
    let id = made(w, "shape.drop", json!({"master": "rectangle", "page": page, "x": x, "y": 5.0}));
    if !text.is_empty() {
        run_command(w, "shape.set_text", json!({"id": id, "page": page, "text": text}));
    }
    id
}

/// Pump at (2, 5), Tank at (7, 5) and the connector glued to both, with nothing selected.
fn pump_and_tank() -> (Window, u32, u32, u32) {
    let mut w = edit_window(SIZE);
    let (pump, tank) = (rectangle(&mut w, 2.0, "Pump"), rectangle(&mut w, 7.0, "Tank"));
    let page = page_id(&w);
    let connector = made(&mut w, "connector.add", json!({"from": {"id": pump}, "to": {"id": tank}, "page": page}));
    w.state_mut().select(&[]);
    w.rest();
    (w, pump, tank, connector)
}

/// A click on each shape and on the line between them: the drawing's value and the live region say what is selected, and nothing else has to be read to know it.
#[test]
fn a_click_on_a_shape_says_its_text_and_what_it_is() {
    let (mut w, ..) = pump_and_tank();
    assert_eq!(drawing(&w).1, NOTHING);
    assert_eq!(said(&w), NOTHING);
    for (x, words) in [(2.0, PUMP), (7.0, "Tank, Rectangle"), (4.5, "Dynamic connector from Pump to Tank")] {
        click_at(&mut w, x, 5.0);
        assert_eq!(drawing(&w).1, words);
        assert_eq!(said(&w), words);
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// Escape and a click on the same shape: the words went to nothing in between, so a screen reader says them again.
#[test]
fn the_same_shape_selected_again_after_escape_is_said_again() {
    let (mut w, pump, ..) = pump_and_tank();
    let mut heard = vec![said(&w)];
    let mut hear = |w: &Window| {
        let words = said(w);
        if heard.last() != Some(&words) {
            heard.push(words);
        }
    };
    let on = at(&w, 2.0, 5.0);
    for _ in 0..2 {
        for pressed in [true, false] {
            move_to(&mut w, on);
            button(&mut w, on, pressed);
            hear(&w);
        }
        w.rest();
        hear(&w);
        assert_eq!(w.state().selection(), [pump]);
        key(&mut w, Key::Escape, Modifiers::NONE);
        hear(&w);
        assert!(w.state().selection().is_empty());
        // More than half a second of frames: the next click is not the second of a double click, which opens the shape's text.
        for _ in 0..40 {
            w.step();
            hear(&w);
        }
    }
    assert_eq!(heard, [NOTHING, PUMP, NOTHING, PUMP, NOTHING]);
}

#[test]
fn several_shapes_say_how_many_they_are_and_the_first() {
    let (mut w, ..) = pump_and_tank();
    click_at(&mut w, 2.0, 5.0);
    click_with(&mut w, (7.0, 5.0), Modifiers::SHIFT);
    assert_eq!(said(&w), "2 shapes selected, first Pump");
    click_with(&mut w, (4.5, 5.0), Modifiers::SHIFT);
    assert_eq!(said(&w), "3 shapes selected, first Pump");
    assert_eq!(drawing(&w).1, "3 shapes selected, first Pump");
}

/// A guide, several guides, and shapes with guides (Select by Type takes both).
#[test]
fn a_guide_says_that_it_is_one() {
    let mut w = edit_window(SIZE);
    let guide = add_guide(&mut w, "vertical", 4.0);
    run_command(&mut w, "edit.selectByType", json!({"types": ["guide"]}));
    w.rest();
    assert_eq!(said(&w), format!("Sheet.{guide}, guide"));
    add_guide(&mut w, "horizontal", 6.0);
    run_command(&mut w, "edit.selectByType", json!({"types": ["guide"]}));
    w.rest();
    assert_eq!(said(&w), "2 guides selected");
    rectangle(&mut w, 2.0, "Pump");
    run_command(&mut w, "edit.selectByType", json!({"types": ["shape", "guide"]}));
    w.rest();
    assert_eq!(said(&w), "1 shape and 2 guides selected, first Pump");
}

/// A group, a shape with no text (its name says what it is, once), and a drawn one with neither a text nor a name.
#[test]
fn a_group_and_shapes_with_no_text_say_a_name_and_what_they_are() {
    let mut w = edit_window(SIZE);
    let page = page_id(&w);
    let plain = rectangle(&mut w, 2.0, "");
    w.state_mut().select(&[plain]);
    w.rest();
    assert_eq!(said(&w), "Rectangle");
    let drawn = made(&mut w, "shape.draw", json!({"page": page, "tool": "rectangle", "points": [[6.0, 4.0], [8.0, 6.0]]}));
    let nameless = {
        let doc = w.state().session().document().unwrap();
        let shape = doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == drawn).unwrap();
        shape.name.is_none() && shape.name_u.is_none()
    };
    assert!(nameless, "a shape drawn by hand has no name");
    w.state_mut().select(&[drawn]);
    w.rest();
    assert_eq!(said(&w), format!("Sheet.{drawn}, shape"));
    w.state_mut().select(&[plain, drawn]);
    run_command(&mut w, "arrange.group", json!({}));
    w.rest();
    assert_eq!(w.state().selection().len(), 1);
    assert!(said(&w).ends_with(", group"), "{}", said(&w));
}

/// Line breaks are read as spaces, and a long text is cut.
#[test]
fn a_long_text_is_cut_and_its_line_breaks_are_spaces() {
    let mut w = edit_window(SIZE);
    let id = rectangle(&mut w, 2.0, "Feed\nwater\tpump");
    w.state_mut().select(&[id]);
    w.rest();
    assert_eq!(said(&w), "Feed water pump, Rectangle");
    let page = page_id(&w);
    run_command(&mut w, "shape.set_text", json!({"id": id, "page": page, "text": "x".repeat(5_000)}));
    w.rest();
    assert_eq!(said(&w), format!("{}\u{2026}, Rectangle", "x".repeat(80)));
}

/// The words are read of the drawing when the selection or the drawing changes, never for a frame.
#[test]
fn the_words_are_read_once_for_a_selection_and_once_more_after_an_edit() {
    let (mut w, pump, ..) = pump_and_tank();
    click_at(&mut w, 2.0, 5.0);
    work::reset();
    for n in 0..20 {
        let point = at(&w, 2.0 + f64::from(n) * 0.1, 7.0);
        move_to(&mut w, point);
    }
    assert_eq!(work::work().selection_words_read, 0, "twenty frames of one selection read nothing again");
    let page = page_id(&w);
    run_command(&mut w, "shape.set_text", json!({"id": pump, "page": page, "text": "Feed pump"}));
    w.rest();
    assert_eq!(said(&w), "Feed pump, Rectangle");
    assert_eq!(work::work().selection_words_read, 1, "one edit, one reading");
    click_at(&mut w, 7.0, 5.0);
    assert_eq!(said(&w), "Tank, Rectangle");
    assert_eq!(work::work().selection_words_read, 2, "another selection, one reading");
}

/// Bold, a drag and a letter being typed change nothing that is said.
#[test]
fn what_does_not_change_the_selection_says_nothing() {
    let (mut w, pump, ..) = pump_and_tank();
    click_at(&mut w, 2.0, 5.0);
    assert_eq!(said(&w), PUMP);
    let revision = w.state().session().revision();
    press(&mut w, "ribbon.Home.Bold");
    w.rest();
    assert!(w.state().session().revision() > revision, "Bold wrote the shape");
    assert_eq!(said(&w), PUMP, "Bold");
    let (from, before) = (at(&w, 2.0, 5.0), frame_of(&w, pump));
    move_to(&mut w, from);
    button(&mut w, from, true);
    for step in 1..=6 {
        move_to(&mut w, from + vec2(0.0, 12.0 * step as f32));
        assert_eq!(said(&w), PUMP, "step {step} of a drag");
    }
    button(&mut w, from + vec2(0.0, 72.0), false);
    w.rest();
    assert_ne!(frame_of(&w, pump), before, "the shape moved");
    assert_eq!(said(&w), PUMP, "a move");
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "s");
    assert!(w.state().window_state()["editingText"].as_bool().unwrap(), "the text is open");
    assert_eq!(said(&w), PUMP, "a letter typed");
}

/// The drawing's name is its page's: another page and a new name are followed, and a page left takes its selection with it.
#[test]
fn the_drawing_is_named_by_its_page() {
    let mut w = edit_window(SIZE);
    let id = rectangle(&mut w, 2.0, "Pump");
    let page = page_id(&w);
    run_command(&mut w, "page.rename", json!({"id": page, "name": "Boiler house"}));
    w.state_mut().select(&[id]);
    w.rest();
    assert_eq!(drawing(&w), ("Drawing, Boiler house".to_owned(), PUMP.to_owned()));
    let yard = made(&mut w, "page.add", json!({"name": "Yard"}));
    run_command(&mut w, "page.select", json!({"id": yard}));
    w.rest();
    assert_eq!(drawing(&w), ("Drawing, Yard".to_owned(), NOTHING.to_owned()));
}

/// The letters that a draw.io label hides draw nothing, so a screen reader is not told them.
#[test]
fn hidden_letters_of_a_drawio_label_are_not_said() {
    let dir = TempDir::new("hidden-said");
    let cell = "<mxCell id=\"2\" value=\"&lt;span style=&quot;font-size: 0px&quot;&gt;code &lt;/span&gt;Pump\" style=\"html=1;\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"100\" y=\"100\" width=\"120\" height=\"60\" as=\"geometry\"/></mxCell>";
    let path = fixture::write(dir.path(), "hidden.drawio", mxfile(&[plain_page("P", cell)]).as_bytes());
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None), SIZE);
    w.rest();
    let id = w.state().session().document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id;
    w.state_mut().select(&[id]);
    w.rest();
    let words = said(&w);
    assert!(words.starts_with("Pump") && !words.contains("code"), "{words}");
}
