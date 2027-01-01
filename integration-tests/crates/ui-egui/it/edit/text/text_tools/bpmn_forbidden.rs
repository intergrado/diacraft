//! A flow that BPMN forbids cannot be drawn by hand: while an end is dragged over a shape that it may not join, the window shows a sign
//! there and says why; letting go there makes nothing; a tile of an arrow's strip whose shape would be refused is dimmed and says why.

use diacraft_ui_egui::edit::autoconnect::FLYOUT_DELAY;
use diacraft_ui_egui::theme::Tokens;
use diacraft_ui_egui::work;
use egui::accesskit::Role;
use egui::epaint::ColorMode;
use egui::{Key, Modifiers, Pos2, Shape};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value, json};

use crate::edit::autoconnect::autoconnect::{arrow, flyout_tiles, rest_at, show_arrows};
use crate::edit::list_place::classifier_lists::undo_steps;
use crate::edit::text::editing::{at, edit_window, frame_of, key, shape_ids};
use crate::support::{Rest, Window, button, click, move_to, run_command};

const OUT_OF_END: &str = "No sequence flow leaves an end event. For a message to another pool, set its result to Message and draw a message flow.";
const EVENT_GATEWAY_TARGET: &str = "An event-based gateway leads to catching events and Receive tasks only.";

fn execute(w: &mut Window, id: &str, params: Value) -> Value {
    let answer = w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("`{id}` failed: {e}"));
    w.rest();
    answer
}

fn drop_at(w: &mut Window, master: &str, (x, y): (f64, f64)) -> u32 {
    let answer = execute(w, "shape.drop", json!({"master": master, "stencil": "bpmn", "page": 1, "x": x, "y": y}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// A window with the BPMN stencil on view and Snap off, on an empty page.
fn bpmn_window() -> Window {
    let mut w = edit_window([1400.0, 900.0]);
    run_command(&mut w, "snap.set", json!({"snap": false}));
    run_command(&mut w, "stencil.open", json!({"id": "bpmn"}));
    run_command(&mut w, "window.stencil", json!({"stencil": "bpmn"}));
    w
}

fn middle(w: &Window, id: u32) -> (f64, f64) {
    let (x, y, width, height) = frame_of(w, id);
    (x + width / 2.0, y + height / 2.0)
}

/// Presses on `from` and moves to `to` in steps, and holds the button there. → the screen point it rests at.
fn hold_to(w: &mut Window, from: (f64, f64), to: (f64, f64)) -> Pos2 {
    let (from, to) = (at(w, from.0, from.1), at(w, to.0, to.1));
    for _ in 0..3 {
        move_to(w, from);
    }
    button(w, from, true);
    for step in 1..=5 {
        move_to(w, from + (to - from) * (step as f32 / 5.0));
    }
    w.step();
    to
}

fn let_go(w: &mut Window, at: Pos2) {
    button(w, at, false);
    w.rest();
}

fn connector_count(w: &Window) -> usize {
    let page = w.state().session().document().unwrap().pages.get(0).unwrap();
    page.connects.iter().filter(|c| c.from_cell.as_deref() == Some("EndX")).count()
}

fn notice(w: &Window) -> Option<String> {
    w.state().notice().map(str::to_owned)
}

/// Every shape the last frame painted, the `Shape::Vec`s opened.
fn painted(w: &Window) -> Vec<Shape> {
    fn open(shape: &Shape, into: &mut Vec<Shape>) {
        match shape {
            Shape::Vec(inner) => inner.iter().for_each(|s| open(s, into)),
            other => into.push(other.clone()),
        }
    }
    let mut found = Vec::new();
    for clipped in &w.output().shapes {
        open(&clipped.shape, &mut found);
    }
    found
}

/// The sign as painted in the colour of an error: the circles stroked in it, the lines stroked in it, and the outlines stroked in it.
fn painted_sign(w: &Window, tokens: &Tokens) -> (usize, usize, usize) {
    let shapes = painted(w);
    let circles = shapes.iter().filter(|s| matches!(s, Shape::Circle(c) if c.stroke.color == tokens.sheet_error)).count();
    let lines = shapes.iter().filter(|s| matches!(s, Shape::LineSegment { stroke, .. } if stroke.color == tokens.sheet_error)).count();
    let outlines = shapes.iter().filter(|s| matches!(s, Shape::Path(path) if path.stroke.color == ColorMode::Solid(tokens.sheet_error))).count();
    (circles, lines, outlines)
}

/// Whether the last frame painted the highlight of a shape that a connector end would be glued to.
fn glue_highlight(w: &Window, tokens: &Tokens) -> bool {
    painted(w).iter().any(|s| matches!(s, Shape::Path(path) if path.fill == tokens.glue_halo))
}

/// The words of the live region that says why a flow was refused, for a screen reader.
fn said_of_refusals(w: &Window) -> Option<String> {
    let found: Vec<Option<String>> = w
        .query_all(By::new().role(Role::Status))
        .filter(|node| node.accesskit_node().author_id() == Some("window.refusal"))
        .map(|node| node.accesskit_node().label())
        .collect();
    assert_eq!(found.len(), 1, "one live region for refusals");
    found.into_iter().next().flatten()
}

/// The labels of the dimmed buttons that say `words` as their description, sorted.
fn dimmed_saying(w: &Window, words: &str) -> Vec<String> {
    let mut names: Vec<String> = w
        .query_all(By::new().role(Role::Button))
        .filter(|node| node.accesskit_node().is_disabled() && node.accesskit_node().description().as_deref() == Some(words))
        .filter_map(|node| node.accesskit_node().label())
        .collect();
    names.sort();
    names
}

/// An End Event at (3, 5) and a Task at (6, 5). → their `ID`s.
fn end_and_task(w: &mut Window) -> (u32, u32) {
    let end = drop_at(w, "bpmn.end-event", (3.0, 5.0));
    let task = drop_at(w, "bpmn.task", (6.0, 5.0));
    w.state_mut().select(&[]);
    w.rest();
    (end, task)
}

/// Rests on the arrow `right` of the shape `id` until its strip is open.
fn open_strip(w: &mut Window, id: u32) {
    let on = middle(w, id);
    let on = at(w, on.0, on.1);
    show_arrows(w, on);
    let right = arrow(w, "right");
    rest_at(w, right);
    w.advance(FLYOUT_DELAY);
    w.step();
    w.step();
    assert!(w.state().autoconnect_flyout().is_some(), "the strip is open");
}

/// A flow dragged with the Connector tool from an End Event onto a Task shows the sign and the reason, and letting go makes nothing.
#[test]
fn a_connector_drag_from_an_end_event_to_a_task_shows_the_sign_and_says_why_and_makes_nothing() {
    let mut w = bpmn_window();
    let (end, task) = end_and_task(&mut w);
    run_command(&mut w, "tool.connector", json!({}));
    let (from, to) = (middle(&w, end), middle(&w, task));
    let (steps, shapes) = (undo_steps(&w), shape_ids(&w));
    let held = hold_to(&mut w, from, to);
    assert_eq!(w.state().forbidden_sign(), Some((task, OUT_OF_END)));
    assert_eq!(notice(&w).as_deref(), Some(OUT_OF_END), "the words are in the status bar while the pointer is there");
    assert_eq!(said_of_refusals(&w).as_deref(), Some(OUT_OF_END), "and a screen reader is told");
    let tokens = Tokens::light();
    assert!(!glue_highlight(&w, &tokens), "no glue highlight on a shape the end may not join");
    let_go(&mut w, held);
    assert_eq!(connector_count(&w), 0, "no connector");
    assert_eq!(undo_steps(&w), steps, "no undo step");
    assert_eq!(shape_ids(&w), shapes, "no new shape");
    assert_eq!(w.state().forbidden_sign(), None, "the sign goes with the drag");
    assert_eq!(notice(&w).as_deref(), Some(OUT_OF_END), "the status bar keeps the words");
}

/// The words go when the pointer leaves the shape for the empty paper.
#[test]
fn dragging_on_to_empty_paper_clears_the_words() {
    let mut w = bpmn_window();
    let (end, task) = end_and_task(&mut w);
    run_command(&mut w, "tool.connector", json!({}));
    let (from, to) = (middle(&w, end), middle(&w, task));
    hold_to(&mut w, from, to);
    assert_eq!(notice(&w).as_deref(), Some(OUT_OF_END));
    let away = at(&w, 6.0, 2.0);
    move_to(&mut w, away);
    w.step();
    w.step();
    assert_eq!(w.state().forbidden_sign(), None);
    assert_eq!(notice(&w), None, "the words go when the pointer leaves");
    assert_eq!(said_of_refusals(&w), None);
    key(&mut w, Key::Escape, Modifiers::NONE);
    let_go(&mut w, away);
}

/// An edit that a program makes while the end is held is asked about again: an end event that is turned into an intermediate event may have the flow.
#[test]
fn an_edit_made_while_the_end_is_held_is_asked_about_again() {
    let mut w = bpmn_window();
    let (end, task) = end_and_task(&mut w);
    run_command(&mut w, "tool.connector", json!({}));
    let (from, to) = (middle(&w, end), middle(&w, task));
    let held = hold_to(&mut w, from, to);
    assert_eq!(w.state().forbidden_sign(), Some((task, OUT_OF_END)));
    // The button is still down, and a held drag asks for a frame after each: no rest is waited for.
    w.state_mut().execute("shapedata.set", &json!({"id": end, "row": "BpmnEventType", "value": "Intermediate (Throwing)"})).unwrap();
    w.step();
    let near = held + egui::vec2(1.0, 0.0);
    move_to(&mut w, near);
    w.step();
    assert_eq!(w.state().forbidden_sign(), None, "what was read before the edit is of no use");
    assert_eq!(notice(&w), None, "and the words go");
    let_go(&mut w, near);
    assert_eq!(connector_count(&w), 1, "the flow is made");
}

/// An end of a flow that is dragged onto a shape it may not join goes back to where it was.
#[test]
fn an_end_handle_let_go_on_a_shape_it_may_not_join_goes_back() {
    let mut w = bpmn_window();
    let start = drop_at(&mut w, "bpmn.start-event", (2.0, 6.0));
    let task = drop_at(&mut w, "bpmn.task", (6.0, 6.0));
    let end = drop_at(&mut w, "bpmn.end-event", (4.0, 3.0));
    let flow = execute(&mut w, "connector.add", json!({"from": {"id": start}, "to": {"id": task}, "context": "tool"}));
    let flow = u32::try_from(flow["id"].as_u64().unwrap()).unwrap();
    w.state_mut().select(&[flow]);
    w.rest();
    let begin = |w: &Window| diacraft_engine::draw::connector_path(w.state().session().document().unwrap(), 1, flow).unwrap().points[0];
    let was = begin(&w);
    let onto = middle(&w, end);
    let (steps, connects) = (undo_steps(&w), w.state().session().document().unwrap().page(1).unwrap().connects.len());
    let held = hold_to(&mut w, was, onto);
    assert_eq!(w.state().forbidden_sign(), Some((end, OUT_OF_END)));
    let_go(&mut w, held);
    assert_eq!(begin(&w), was, "the end is back where it was");
    assert_eq!(undo_steps(&w), steps);
    assert_eq!(w.state().session().document().unwrap().page(1).unwrap().connects.len(), connects);
    assert_eq!(notice(&w).as_deref(), Some(OUT_OF_END));
}

/// A drag between two shapes that are no BPMN elements asks nothing.
#[test]
fn a_drag_between_two_plain_rectangles_never_asks() {
    let mut w = edit_window([1400.0, 900.0]);
    run_command(&mut w, "snap.set", json!({"snap": false}));
    let ids: Vec<u32> = [(3.0, 5.0), (7.0, 5.0)]
        .map(|(x, y)| {
            let answer = execute(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": y}));
            u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
        })
        .to_vec();
    run_command(&mut w, "tool.connector", json!({}));
    let (from, to) = (middle(&w, ids[0]), middle(&w, ids[1]));
    work::reset();
    let held = hold_to(&mut w, from, to);
    assert_eq!((work::work().flow_asks, work::work().process_reads), (0, 0));
    assert_eq!(w.state().forbidden_sign(), None);
    let_go(&mut w, held);
    assert_eq!(connector_count(&w), 1, "a plain connector");
}

/// One drag over thirty shapes reads the page as a process once, and asks once for each shape the pointer comes onto.
#[test]
fn a_drag_across_thirty_shapes_reads_the_page_once_and_asks_no_more_than_thirty_times() {
    let mut w = bpmn_window();
    let end = drop_at(&mut w, "bpmn.end-event", (1.0, 7.0));
    let tasks: Vec<u32> = (0..30).map(|n| drop_at(&mut w, "bpmn.task", (2.0 + 1.5 * f64::from(n % 6), 1.0 + 1.2 * f64::from(n / 6)))).collect();
    w.state_mut().select(&[]);
    w.rest();
    run_command(&mut w, "view.fitPage", json!({}));
    run_command(&mut w, "tool.connector", json!({}));
    let places: Vec<Pos2> = tasks
        .iter()
        .map(|id| {
            let (x, y) = middle(&w, *id);
            at(&w, x, y)
        })
        .collect();
    let from = middle(&w, end);
    let from = at(&w, from.0, from.1);
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    button(&mut w, from, true);
    work::reset();
    for place in &places {
        move_to(&mut w, *place);
        move_to(&mut w, *place);
    }
    let counted = work::work();
    assert_eq!(counted.process_reads, 1, "the page is read once for the drag");
    assert!((1..=30).contains(&counted.flow_asks), "asked {} times for thirty shapes", counted.flow_asks);
    assert_eq!(w.state().forbidden_sign().map(|(shape, _)| shape), tasks.last().copied(), "the sign is on the shape under the pointer");
    let_go(&mut w, places[29]);
}

/// Every tile of an End Event's strip is dimmed and says why; a click on one says it in the status bar and does nothing else.
#[test]
fn every_tile_of_an_end_events_strip_is_dimmed_with_the_reason() {
    let mut w = bpmn_window();
    let (end, _) = end_and_task(&mut w);
    open_strip(&mut w, end);
    let (side, names) = w.state().autoconnect_flyout().unwrap();
    assert_eq!(side, "right");
    let mut names = names;
    names.sort();
    assert_eq!(dimmed_saying(&w, OUT_OF_END), names, "each dimmed, with the reason as its description");
    let (steps, shapes) = (undo_steps(&w), shape_ids(&w));
    let tile = flyout_tiles(&w)[0].center();
    click(&mut w, tile);
    w.step();
    assert_eq!(notice(&w).as_deref(), Some(OUT_OF_END));
    assert_eq!(said_of_refusals(&w).as_deref(), Some(OUT_OF_END));
    assert_eq!((undo_steps(&w), shape_ids(&w)), (steps, shapes), "nothing is made");
    assert!(w.state().autoconnect_flyout().is_some(), "the strip stays");
}

/// From an event-based gateway the tiles for a Gateway and an End Event are dimmed, those for a Task and an Intermediate Event are not.
#[test]
fn an_event_based_gateways_strip_dims_what_it_may_not_lead_to() {
    let mut w = bpmn_window();
    let gateway = drop_at(&mut w, "bpmn.gateway", (3.0, 5.0));
    execute(&mut w, "shapedata.set", json!({"id": gateway, "row": "BpmnExclusiveType", "value": "Event"}));
    w.state_mut().select(&[]);
    w.rest();
    open_strip(&mut w, gateway);
    assert_eq!(dimmed_saying(&w, EVENT_GATEWAY_TARGET), ["End Event", "Gateway"]);
    let names = w.state().autoconnect_flyout().unwrap().1;
    assert!(names.iter().any(|name| name == "Task") && names.iter().any(|name| name == "Intermediate Event"), "{names:?}");
}

/// A click on the arrow of an End Event says why, and makes nothing.
#[test]
fn a_click_on_an_end_events_arrow_says_why_and_makes_nothing() {
    let mut w = bpmn_window();
    let (end, _) = end_and_task(&mut w);
    let on = middle(&w, end);
    let on = at(&w, on.0, on.1);
    show_arrows(&mut w, on);
    let (steps, shapes) = (undo_steps(&w), shape_ids(&w));
    let right = arrow(&w, "right");
    click(&mut w, right);
    w.rest();
    assert!(notice(&w).is_some_and(|words| words.contains(OUT_OF_END)), "{:?}", notice(&w));
    assert_eq!((undo_steps(&w), shape_ids(&w), connector_count(&w)), (steps, shapes, 0));
}

/// The same refusal by AutoConnect's keys is in the status bar and said to a screen reader.
#[test]
fn the_keys_of_autoconnect_say_why_to_the_status_bar_and_to_a_screen_reader() {
    let mut w = bpmn_window();
    let (end, _) = end_and_task(&mut w);
    w.state_mut().select(&[end]);
    w.rest();
    let shapes = shape_ids(&w);
    key(&mut w, Key::ArrowRight, Modifiers::ALT);
    assert!(notice(&w).is_some_and(|words| words.contains(OUT_OF_END)), "{:?}", notice(&w));
    assert!(said_of_refusals(&w).is_some_and(|words| words.contains(OUT_OF_END)), "{:?}", said_of_refusals(&w));
    assert_eq!(shape_ids(&w), shapes);
    // The strip by the keyboard: Enter on a dimmed tile says the reason and drops nothing.
    key(&mut w, Key::ArrowRight, Modifiers::ALT.plus(Modifiers::SHIFT));
    w.step();
    assert!(w.state().autoconnect_flyout().is_some());
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(notice(&w).as_deref(), Some(OUT_OF_END));
    assert_eq!(shape_ids(&w), shapes);
}

/// The sign is a red outline and a barred circle, on both themes, in the theme's colour of an error.
#[test]
fn the_sign_is_painted_on_a_light_and_a_dark_theme() {
    for (theme, tokens) in [("light", Tokens::light()), ("dark", Tokens::dark())] {
        let mut w = bpmn_window();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        let (end, task) = end_and_task(&mut w);
        run_command(&mut w, "tool.connector", json!({}));
        let (from, to) = (middle(&w, end), middle(&w, task));
        let held = hold_to(&mut w, from, to);
        let (circles, lines, outlines) = painted_sign(&w, &tokens);
        assert!(circles == 1 && lines == 1 && outlines >= 1, "{theme}: {circles} circles, {lines} lines, {outlines} outlines");
        let_go(&mut w, held);
        assert_eq!(painted_sign(&w, &tokens), (0, 0, 0), "{theme}: the sign goes with the drag");
    }
}

/// A note dropped on the middle of a flow lands, the flow stays whole, and the status bar says why.
#[test]
fn a_shape_dropped_on_a_flow_that_cannot_be_split_lands_and_the_status_bar_says_why() {
    let mut w = bpmn_window();
    // As the page of a new drawing is: the fixture's page holds no `PageShapeSplit`, and there no shape splits a connector.
    execute(&mut w, "page.set_routing", json!({"page": 1, "split": true}));
    let first = drop_at(&mut w, "bpmn.task", (3.0, 5.0));
    let second = drop_at(&mut w, "bpmn.task", (7.0, 5.0));
    execute(&mut w, "connector.add", json!({"from": {"id": first}, "to": {"id": second}, "context": "tool"}));
    w.state_mut().select(&[]);
    w.rest();
    let ((left, height), (right, _)) = (middle(&w, first), middle(&w, second));
    crate::edit::text::editing::drag_tile_to(&mut w, "Text Annotation", (left + right) / 2.0, height);
    assert_eq!(shape_ids(&w).len(), 4, "the two tasks, the flow and the note: nothing is lost");
    assert_eq!(connector_count(&w), 1, "the flow stays whole");
    let notice = notice(&w);
    assert!(notice.as_deref().is_some_and(|words| words.contains("was not split") && words.contains("A sequence flow joins")), "{notice:?}");
}
