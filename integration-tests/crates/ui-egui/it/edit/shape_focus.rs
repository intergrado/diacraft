//! Tab from shape to shape on the drawing and Enter to select: the order, the start, Enter, the view, the way out,
//! and every place where Tab and Enter are something else's. The keys are given to egui as a person's would be, and what is checked is what the window says and what it painted.

use std::sync::Arc;

use diacraft_doc::{CellAddr, CellEdit, Owner, RawAttrs, RawElement, RawNode, SheetRef, Value as CellValue, WriteOrigin};
use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::clock::Clock;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::snap_reader::SnapReader;
use diacraft_ui_egui::theme::Tokens;
use diacraft_ui_egui::work;
use egui::accesskit::{Live, Role, Toggled};
use egui::{Color32, Event, Key, Modifiers, PointerButton, Pos2, Rect, Shape};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value, json};

use crate::edit::points::edit_points::{pencil_on_a_path, points};
use crate::edit::select_look::selection_look::painted;
use crate::edit::text::editing::{at, click_at, edit_window, edit_window_on, frame_of, key, legacy_drop, shape_ids};
use crate::ribbon::keytips::{alt_tap, keys_shown, linux_window, typed};
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, click, move_to, run_command};
use crate::window::mini_toolbar::mini_toolbar::{right_click_at, strip};

const WIDE: [f32; 2] = [1280.0, 900.0];

/// Three rectangles made in the order A, B, C, none selected.
fn three(w: &mut Window) -> [u32; 3] {
    let a = legacy_drop(w, "rectangle", 2.0, 5.0);
    let b = legacy_drop(w, "rectangle", 4.5, 5.0);
    let c = legacy_drop(w, "rectangle", 7.0, 5.0);
    w.state_mut().select(&[]);
    w.rest();
    [a, b, c]
}

/// A window on a new drawing with [`three`] shapes on it.
fn window_of_three() -> (Window, [u32; 3]) {
    let mut w = edit_window(WIDE);
    let ids = three(&mut w);
    (w, ids)
}

fn state(w: &Window) -> Value {
    w.state().window_state()
}

/// The `ID` of the shape that has the focus.
fn focus(w: &Window) -> Option<u32> {
    state(w)["shape_focus"].as_u64().and_then(|id| u32::try_from(id).ok())
}

fn walking(w: &Window) -> bool {
    state(w)["shape_walk"] == json!(true)
}

fn selection(w: &Window) -> Vec<u32> {
    w.state().selection().to_vec()
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn egui_focused(w: &Window) -> bool {
    w.ctx.memory(|m| m.focused()).is_some()
}

fn tab(w: &mut Window) {
    key(w, Key::Tab, Modifiers::NONE);
}

fn shift_tab(w: &mut Window) {
    key(w, Key::Tab, Modifiers::SHIFT);
}

fn enter(w: &mut Window) {
    key(w, Key::Enter, Modifiers::NONE);
}

fn shift_enter(w: &mut Window) {
    key(w, Key::Enter, Modifiers::SHIFT);
}

fn escape(w: &mut Window) {
    key(w, Key::Escape, Modifiers::NONE);
}

#[test]
fn tab_visits_the_shapes_back_to_front_and_round_the_end() {
    let (mut w, [a, b, c]) = window_of_three();
    for expected in [a, b, c, a] {
        tab(&mut w);
        assert_eq!(focus(&w), Some(expected));
        assert!(walking(&w));
    }
    assert!(selection(&w).is_empty(), "Tab selects nothing");
    assert!(!egui_focused(&w), "egui's own focus does not move");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn shift_tab_with_nothing_selected_begins_at_the_last_shape() {
    let (mut w, [_, b, c]) = window_of_three();
    shift_tab(&mut w);
    assert_eq!(focus(&w), Some(c));
    shift_tab(&mut w);
    assert_eq!(focus(&w), Some(b));
}

#[test]
fn with_a_shape_selected_tab_goes_to_the_one_after_it_and_shift_tab_to_the_one_before() {
    for (back, expected) in [(false, 2), (true, 0)] {
        let (mut w, ids) = window_of_three();
        click_at(&mut w, 4.5, 5.0);
        assert_eq!(selection(&w), [ids[1]]);
        assert_eq!(focus(&w), None, "a click gives no focus");
        if back {
            shift_tab(&mut w)
        } else {
            tab(&mut w)
        }
        assert_eq!(focus(&w), Some(ids[expected]), "back {back}");
    }
}

/// Enter selects the focused shape alone; with Shift held Tab goes back to C and Enter adds it. No undo step is made by any of it.
#[test]
fn enter_selects_the_focused_shape_and_shift_enter_adds_it() {
    let (mut w, [a, b, c]) = window_of_three();
    let before = undo_steps(&w);
    tab(&mut w);
    enter(&mut w);
    assert_eq!(selection(&w), [a]);
    assert_eq!(focus(&w), Some(a), "the focus stays");
    assert!(!walking(&w));
    shift_tab(&mut w);
    assert_eq!(focus(&w), Some(c), "Shift+Tab goes on from the focused shape, round the start");
    shift_enter(&mut w);
    assert_eq!(selection(&w), [a, c]);
    shift_enter(&mut w);
    assert_eq!(selection(&w), [a, c], "one selected already stays selected");
    tab(&mut w);
    tab(&mut w);
    enter(&mut w);
    assert_eq!(selection(&w), [b], "Enter alone selects the focused shape alone");
    assert_eq!(undo_steps(&w), before, "no undo step");
}

#[test]
fn enter_with_no_shape_in_focus_is_not_taken() {
    let (mut w, _) = window_of_three();
    enter(&mut w);
    assert_eq!(focus(&w), None);
    assert!(selection(&w).is_empty());
}

#[test]
fn escape_clears_the_focus_and_the_selection_in_one_press() {
    let (mut w, [a, b, _]) = window_of_three();
    tab(&mut w);
    enter(&mut w);
    tab(&mut w);
    assert_eq!((focus(&w), selection(&w)), (Some(b), vec![a]));
    escape(&mut w);
    assert_eq!(focus(&w), None);
    assert!(selection(&w).is_empty());
    tab(&mut w);
    assert_eq!(focus(&w), Some(a), "the next Tab begins at the first shape");
    assert!(selection(&w).is_empty());
    escape(&mut w);
    assert_eq!(focus(&w), None, "Escape ends a focus with nothing selected too");
}

#[test]
fn a_press_of_the_pointer_ends_the_focus() {
    let (mut w, [a, b, c]) = window_of_three();
    tab(&mut w);
    click_at(&mut w, 4.5, 3.0);
    assert_eq!(focus(&w), None, "a press on the bare page");
    assert!(!walking(&w));
    tab(&mut w);
    click_at(&mut w, 4.5, 5.0);
    assert_eq!((focus(&w), selection(&w)), (None, vec![b]), "a press on a shape");
    tab(&mut w);
    assert_eq!(focus(&w), Some(c), "Tab goes on from what the click selected");
    escape(&mut w);
    tab(&mut w);
    assert_eq!(focus(&w), Some(a));
    let on_page = at(&w, 1.0, 3.0);
    for _ in 0..3 {
        move_to(&mut w, on_page);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(egui::Event::PointerButton { pos: on_page, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
    assert_eq!(focus(&w), None, "a right press");
}

/// A session with five rectangles, A to E: B on a locked layer, C on a hidden one, D protected against selection while the drawing protects shapes.
fn barred_session() -> (Session, [u32; 5]) {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let mut ids = [0_u32; 5];
    for (slot, x) in ids.iter_mut().zip([1.5, 3.5, 5.5, 7.5, 9.5]) {
        let made = s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": 5.0})).unwrap();
        *slot = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    }
    // A locked layer takes no new shapes, so the shape is on the layer before the lock.
    s.execute("layer.add", &json!({"name": "Locked"})).unwrap();
    s.execute("layer.assign", &json!({"ids": [ids[1]], "layers": ["Locked"]})).unwrap();
    s.execute("layer.set", &json!({"layer": "Locked", "lock": true})).unwrap();
    s.execute("layer.add", &json!({"name": "Hidden", "visible": false})).unwrap();
    s.execute("layer.assign", &json!({"ids": [ids[2]], "layers": ["Hidden"]})).unwrap();
    let protected = ids[3];
    s.edit("test: a protected shape", move |d| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), protected).unwrap());
        d.write_cell(&sheet, &CellAddr::direct("LockSelect"), CellEdit::Value(CellValue::from_text("1")), WriteOrigin::Drawing).unwrap();
        let child =
            RawNode::Element(RawElement { name: Arc::from("ProtectShapes"), attrs: RawAttrs::new(), children: vec![RawNode::Text(Arc::from("1"))] });
        d.passthrough.push(0, RawNode::Element(RawElement { name: Arc::from("DocumentSettings"), attrs: RawAttrs::new(), children: vec![child] }));
        Ok(())
    })
    .unwrap();
    (s, ids)
}

#[test]
fn shapes_a_click_could_not_select_are_passed_over() {
    let (session, ids) = barred_session();
    let mut w = edit_window_on(session, WIDE);
    for expected in [ids[0], ids[4], ids[0]] {
        tab(&mut w);
        assert_eq!(focus(&w), Some(expected));
    }
}

#[test]
fn on_a_page_with_no_shape_to_walk_tab_goes_on_to_egui() {
    let mut w = edit_window(WIDE);
    tab(&mut w);
    assert_eq!(focus(&w), None);
    assert!(egui_focused(&w), "egui moved its own focus");

    let mut w = edit_window(WIDE);
    let only = legacy_drop(&mut w, "rectangle", 4.0, 5.0);
    w.state_mut().select(&[]);
    run_command(&mut w, "layer.add", json!({"name": "Locked"}));
    run_command(&mut w, "layer.assign", json!({"ids": [only], "layers": ["Locked"]}));
    run_command(&mut w, "layer.set", json!({"layer": "Locked", "lock": true}));
    tab(&mut w);
    assert_eq!(focus(&w), None);
    assert!(egui_focused(&w));
}

#[test]
fn a_group_is_one_stop() {
    let (mut w, [a, b, c]) = window_of_three();
    run_command(&mut w, "shape.group", json!({"ids": [a, b]}));
    let group = shape_ids(&w).into_iter().find(|id| *id != c).expect("the group is on the page");
    w.state_mut().select(&[]);
    w.rest();
    let mut seen = Vec::new();
    for _ in 0..3 {
        tab(&mut w);
        seen.push(focus(&w).unwrap());
    }
    assert_eq!(seen[0], seen[2], "two stops, round: {seen:?}");
    assert!(seen.contains(&group) && seen.contains(&c), "{seen:?}");
    assert!(!seen.contains(&a) && !seen.contains(&b), "members have no turn: {seen:?}");
}

#[test]
fn a_member_selected_counts_as_its_group() {
    let (mut w, [a, b, c]) = window_of_three();
    run_command(&mut w, "shape.group", json!({"ids": [a, b]}));
    w.state_mut().select(&[a]);
    w.rest();
    tab(&mut w);
    assert_eq!(focus(&w), Some(c));
}

#[test]
fn a_shape_sent_to_the_back_is_visited_first() {
    let (mut w, [_, _, c]) = window_of_three();
    run_command(&mut w, "shape.order", json!({"ids": [c], "to": "back"}));
    tab(&mut w);
    assert_eq!(focus(&w), Some(c));
}

#[test]
fn arrow_keys_nudge_the_selection_and_not_the_focused_shape() {
    let (mut w, [a, b, _]) = window_of_three();
    tab(&mut w);
    enter(&mut w);
    tab(&mut w);
    let (at_a, at_b) = (frame_of(&w, a), frame_of(&w, b));
    let before = undo_steps(&w);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert!(frame_of(&w, a).0 > at_a.0, "the selected shape moved");
    assert_eq!(frame_of(&w, b), at_b, "the focused one did not");
    assert_eq!(focus(&w), Some(b), "and the focus stays");
    assert_eq!(undo_steps(&w), before + 1);
}

#[test]
fn walking_is_on_from_shift_tab_and_off_after_enter() {
    let (mut w, [_, b, _]) = window_of_three();
    click_at(&mut w, 4.5, 5.0);
    assert_eq!((selection(&w), walking(&w)), (vec![b], false));
    shift_tab(&mut w);
    assert!(walking(&w));
    enter(&mut w);
    assert!(!walking(&w));
    assert!(focus(&w).is_some());
}

/// A shape a program makes ends the walk, and leaves the focus where it was.
#[test]
fn a_new_shape_ends_the_walk_and_not_the_focus() {
    let (mut w, [a, ..]) = window_of_three();
    tab(&mut w);
    assert!(walking(&w));
    w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 2.0})).unwrap();
    w.rest();
    assert_eq!((focus(&w), walking(&w)), (Some(a), false));
}

#[test]
fn the_focus_goes_when_its_shape_is_deleted_or_undone_or_its_page_is_left() {
    let (mut w, [a, ..]) = window_of_three();
    tab(&mut w);
    w.state_mut().execute("shape.delete", &json!({"ids": [a], "page": 1})).unwrap();
    w.rest();
    assert_eq!(focus(&w), None, "deleted by a program");

    let (mut w, [.., c]) = window_of_three();
    shift_tab(&mut w);
    assert_eq!(focus(&w), Some(c));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(focus(&w), None, "undone away");

    let (mut w, _) = window_of_three();
    tab(&mut w);
    let added = w.state_mut().execute("page.add", &json!({})).unwrap();
    w.rest();
    run_command(&mut w, "page.select", json!({"id": added["id"]}));
    assert_eq!(focus(&w), None, "its page is not on view");
    run_command(&mut w, "page.select", json!({"id": 1}));
    assert_eq!(focus(&w), None, "and it does not come back with the page");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_layer_locked_over_the_focused_shape_ends_the_focus() {
    let (mut w, [a, ..]) = window_of_three();
    run_command(&mut w, "layer.add", json!({"name": "Walls"}));
    run_command(&mut w, "layer.assign", json!({"ids": [a], "layers": ["Walls"]}));
    tab(&mut w);
    assert_eq!(focus(&w), Some(a));
    run_command(&mut w, "layer.set", json!({"layer": "Walls", "lock": true}));
    assert_eq!(focus(&w), None);
}

#[test]
fn in_a_shapes_text_tab_and_enter_are_the_texts() {
    let (mut w, [a, ..]) = window_of_three();
    w.state_mut().select(&[a]);
    w.rest();
    key(&mut w, Key::F2, Modifiers::NONE);
    assert_eq!(state(&w)["editingText"], json!(true), "the text is open");
    tab(&mut w);
    enter(&mut w);
    assert_eq!(focus(&w), None);
    assert_eq!(state(&w)["editingText"], json!(true), "and stays open");
}

#[test]
fn in_a_text_box_of_a_pane_tab_does_what_it_did() {
    let (mut w, _) = window_of_three();
    let search = w.state().element("shapes.filter").expect("the search box is drawn").rect.center();
    click(&mut w, search);
    w.rest();
    assert!(egui_focused(&w), "the box has the keyboard");
    let before = w.ctx.memory(|m| m.focused());
    tab(&mut w);
    assert_ne!(w.ctx.memory(|m| m.focused()), before, "egui moved on from the box, as before");
    assert_eq!(focus(&w), None);
}

#[test]
fn in_the_shapesheet_window_tab_does_what_it_did() {
    let (mut w, [a, ..]) = window_of_three();
    run_command(&mut w, "window.shapesheet", json!({"of": "shape", "id": a, "page": 1}));
    run_command(&mut w, "window.sheetSelect", json!({"cell": "Width"}));
    let cell = |w: &Window| state(w)["sheet"]["selected"]["cell"].clone();
    assert_eq!(cell(&w), json!("Width"));
    tab(&mut w);
    assert_ne!(cell(&w), json!("Width"), "Tab went on to the next cell, as before");
    assert_eq!(focus(&w), None);
}

#[test]
fn in_the_vertex_editor_tab_selects_a_vertex() {
    let mut w = edit_window(WIDE);
    pencil_on_a_path(&mut w);
    tab(&mut w);
    assert!(!points(&w)["vertex"].is_null(), "the vertex editor took Tab");
    assert_eq!(focus(&w), None);
}

#[test]
fn with_the_mini_toolbar_open_tab_does_what_it_did() {
    let (mut w, _) = window_of_three();
    right_click_at(&mut w, 2.0, 5.0);
    assert!(strip(&w).is_some(), "the strip is open");
    tab(&mut w);
    assert_eq!(focus(&w), None);
}

#[test]
fn with_key_tips_showing_tab_does_what_it_did() {
    let mut w = linux_window(WIDE);
    three(&mut w);
    alt_tap(&mut w);
    assert!(!keys_shown(&w).is_empty());
    tab(&mut w);
    assert_eq!(focus(&w), None);
}

#[test]
fn with_a_drawing_tool_in_hand_tab_does_what_it_did() {
    let (mut w, _) = window_of_three();
    run_command(&mut w, "tool.line", json!({}));
    tab(&mut w);
    assert_eq!(focus(&w), None);
}

/// F6 leaves the drawing for the Shapes window and comes back with the focus and the selection as they were; Alt and F10 show the KeyTips.
fn leads_out_and_back(w: &mut Window, from: &str) {
    let (focused, chosen) = (focus(w), selection(w));
    key(w, Key::F6, Modifiers::NONE);
    assert!(!state(w)["shapesFocus"].is_null() && egui_focused(w), "{from}: F6 goes to the Shapes window");
    key(w, Key::F6, Modifiers::NONE);
    assert!(!egui_focused(w), "{from}: F6 comes back to the drawing");
    alt_tap(w);
    assert!(!keys_shown(w).is_empty(), "{from}: Alt shows the KeyTips");
    alt_tap(w);
    assert!(keys_shown(w).is_empty(), "{from}: Alt again hides them");
    key(w, Key::F10, Modifiers::NONE);
    assert!(!keys_shown(w).is_empty(), "{from}: F10 shows the KeyTips");
    typed(w, Key::Escape, "");
    assert!(keys_shown(w).is_empty(), "{from}: Escape hides them");
    assert_eq!((focus(w), selection(w)), (focused, chosen), "{from}: the focus and the selection are as they were");
}

#[test]
fn f6_alt_and_f10_lead_out_of_the_drawing_from_every_state() {
    let mut w = linux_window(WIDE);
    leads_out_and_back(&mut w, "a page with no shape");
    let [a, b, _] = three(&mut w);
    leads_out_and_back(&mut w, "nothing selected and no focus");
    tab(&mut w);
    assert_eq!(focus(&w), Some(a));
    leads_out_and_back(&mut w, "a focus, walking");
    click_at(&mut w, 4.5, 5.0);
    assert_eq!(selection(&w), [b]);
    leads_out_and_back(&mut w, "a selection");
    tab(&mut w);
    enter(&mut w);
    leads_out_and_back(&mut w, "a focus and a selection, not walking");
    shift_tab(&mut w);
    assert!(walking(&w));
    leads_out_and_back(&mut w, "a focus and a selection, walking");
    escape(&mut w);
    leads_out_and_back(&mut w, "after Escape");
}

#[test]
fn f6_goes_through_the_shapes_window_and_the_open_pane_back_to_the_focused_shape() {
    let (mut w, [a, ..]) = window_of_three();
    run_command(&mut w, "window.pane", json!({"pane": "size_position"}));
    w.ctx.memory_mut(|m| {
        if let Some(id) = m.focused() {
            m.surrender_focus(id);
        }
    });
    w.rest();
    tab(&mut w);
    assert_eq!(focus(&w), Some(a));
    for stop in ["the Shapes window", "the pane's button"] {
        key(&mut w, Key::F6, Modifiers::NONE);
        assert!(egui_focused(&w), "{stop}");
    }
    key(&mut w, Key::F6, Modifiers::NONE);
    assert!(!egui_focused(&w), "and back to the drawing");
    assert_eq!(focus(&w), Some(a), "where the focus was");
    tab(&mut w);
    assert!(focus(&w).is_some_and(|id| id != a), "which Tab goes on from");
}

/// The screen rectangle of the box of the shape `id`, from the page point of its corners.
fn box_on_screen(w: &Window, id: u32) -> Rect {
    let (x, y, width, height) = frame_of(w, id);
    Rect::from_two_pos(at(w, x, y), at(w, x + width, y + height))
}

#[test]
fn a_focused_shape_outside_the_view_comes_into_it_at_the_same_zoom() {
    let (mut w, [a, ..]) = window_of_three();
    run_command(&mut w, "view.zoom", json!({"percent": 400}));
    let area = w.state().element("canvas").expect("the drawing area").rect;
    assert!(!area.contains_rect(box_on_screen(&w, a)), "A is out of the view to begin with");
    let zoom = state(&w)["zoomPercent"].clone();
    tab(&mut w);
    assert_eq!(focus(&w), Some(a));
    let shown = box_on_screen(&w, a);
    assert!(area.contains_rect(shown), "the box is in the drawing area: {shown:?} in {area:?}");
    assert_eq!(state(&w)["zoomPercent"], zoom, "the zoom is the same");
    assert!((shown.left() - area.left()) < 12.0, "and it moved no further than it needed: {shown:?} in {area:?}");
}

#[test]
fn a_focused_shape_in_the_view_does_not_move_it() {
    let (mut w, [a, ..]) = window_of_three();
    let before = box_on_screen(&w, a);
    tab(&mut w);
    assert_eq!(box_on_screen(&w, a), before);
}

/// The dots of the colour `colour` painted within `around`.
fn dots(w: &Window, colour: Color32, around: Rect) -> Vec<Pos2> {
    painted(w)
        .into_iter()
        .filter_map(|shape| match shape {
            Shape::Circle(c) if c.fill == colour && around.contains(c.center) => Some(c.center),
            _ => None,
        })
        .collect()
}

/// The outline is drawn two points outside the box, in a colour the handles do not use, in both looks: on the white page, on a dark shape and on a selected shape.
#[test]
fn the_outline_is_drawn_round_the_focused_shape_in_both_looks() {
    for (theme, t) in [("light", Tokens::light()), ("dark", Tokens::dark())] {
        assert!(t.snap_mark != t.handle_fill && t.snap_mark != t.select_frame && t.snap_mark != t.select_box, "{theme}");
        let (mut w, [a, b, _]) = window_of_three();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "shape.format", json!({"ids": [b], "fill": "#101010"}));
        for (id, label) in [(a, "on the white page"), (b, "round a dark shape")] {
            escape(&mut w);
            tab(&mut w);
            if id == b {
                tab(&mut w);
            }
            assert_eq!(focus(&w), Some(id), "{theme}");
            let around = box_on_screen(&w, id);
            let near = dots(&w, t.snap_mark, around.expand(4.0));
            assert!(near.len() > 40, "{theme}, {label}: {} dots", near.len());
            let inside = near.iter().filter(|p| around.shrink(1.0).contains(**p)).count();
            assert_eq!(inside, 0, "{theme}, {label}: the outline runs outside the box");
        }
        escape(&mut w);
        tab(&mut w);
        enter(&mut w);
        let around = box_on_screen(&w, a);
        assert!(dots(&w, t.snap_mark, around.expand(4.0)).len() > 40, "{theme}: on a selected shape too");
    }
}

#[test]
fn the_focused_shape_is_named_to_a_screen_reader() {
    let (mut w, [a, b, _]) = window_of_three();
    run_command(&mut w, "shape.set_text", json!({"id": a, "text": "Pump station"}));
    tab(&mut w);
    let node = w.get_by_role_and_label(Role::ListItem, "Pump station");
    assert_eq!(node.accesskit_node().toggled(), Some(Toggled::False), "not selected");
    enter(&mut w);
    let node = w.get_by_role_and_label(Role::ListItem, "Pump station");
    assert_eq!(node.accesskit_node().toggled(), Some(Toggled::True), "selected");
    run_command(&mut w, "shape.set_text", json!({"id": b, "text": "x".repeat(200)}));
    escape(&mut w);
    tab(&mut w);
    tab(&mut w);
    let long = w.query_all_by_role(Role::ListItem).filter_map(|n| n.accesskit_node().label()).find(|l| l.starts_with("xxxx"));
    let long = long.expect("the long text names the node");
    assert!(long.chars().count() <= 81 && long.starts_with(&"x".repeat(79)), "cut at 80 characters: {long}");
}

/// Pictures of the outline in both looks, on the page, round a dark shape and on a selected shape, written to the folder `SHAPE_FOCUS_SHOTS` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the shape focus to SHAPE_FOCUS_SHOTS, for a person to look at"]
fn a_look_at_the_shape_focus() {
    let dir = std::path::PathBuf::from(std::env::var_os("SHAPE_FOCUS_SHOTS").expect("SHAPE_FOCUS_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
        let harness = egui_kittest::Harness::builder().with_size(WIDE).with_pixels_per_point(1.0).renderer(textures.clone());
        let mut w = harness.build_eframe(|_| app.with_clock(Clock::manual()).with_snap_reader(SnapReader::inline()));
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        let [_, b, _] = three(&mut w);
        run_command(&mut w, "shape.format", json!({"ids": [b], "fill": "#101010"}));
        for (name, keys) in [("on-the-page", 1), ("round-a-dark-shape", 2)] {
            escape(&mut w);
            for _ in 0..keys {
                tab(&mut w);
            }
            save_png(&dir.join(format!("{theme}-{name}.png")), paint(&w, &textures));
        }
        enter(&mut w);
        save_png(&dir.join(format!("{theme}-on-a-selected-shape.png")), paint(&w, &textures));
        assert_eq!(w.state().ui_panics(), 0);
    }
}

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

/// What the live region `name` says in the tree of nodes.
fn live_words(w: &Window, name: &str) -> String {
    let nodes: Vec<(Live, String)> = w
        .query_all(By::new().role(Role::Status))
        .filter(|node| node.accesskit_node().author_id() == Some(name))
        .map(|node| (node.accesskit_node().live(), node.accesskit_node().label().unwrap_or_default()))
        .collect();
    match nodes.as_slice() {
        [(live, words)] => {
            assert_eq!(*live, Live::Polite, "{name} waits for what is being said");
            words.clone()
        }
        [] => panic!("no live region {name} in the frame"),
        more => panic!("one live region {name}: {more:?}"),
    }
}

fn focus_regions(w: &Window) -> [String; 2] {
    [live_words(w, "canvas.shape_focus"), live_words(w, "canvas.shape_focus.next")]
}

fn focus_words(w: &Window) -> String {
    let [first, next] = focus_regions(w);
    match (first.is_empty(), next.is_empty()) {
        (false, true) => first,
        (true, false) => next,
        _ => panic!("one focus region has words: {first:?} and {next:?}"),
    }
}

fn selection_words(w: &Window) -> String {
    live_words(w, "canvas.selection")
}

/// The `ID` that the command `id` answers with.
fn made(w: &mut Window, id: &str, params: Value) -> u32 {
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

/// Two rectangles named Pump at (2, 5) and Tank at (7, 5), with nothing selected.
fn pump_and_tank() -> (Window, u32, u32) {
    let mut w = edit_window(WIDE);
    let pump = rectangle(&mut w, 2.0, "Pump");
    let tank = rectangle(&mut w, 7.0, "Tank");
    w.state_mut().select(&[]);
    w.rest();
    (w, pump, tank)
}

/// Three rectangles drawn by hand, without text and each named Rectangle: all say "Rectangle, shape".
fn three_rectangles_with_one_name() -> (Window, [u32; 3]) {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let mut ids = [0_u32; 3];
    for (slot, x) in ids.iter_mut().zip([2.0, 4.5, 7.0]) {
        let answer = session.execute("shape.draw", &json!({"page": page, "tool": "rectangle", "points": [[x - 0.5, 4.5], [x + 0.5, 5.5]]})).unwrap();
        *slot = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    }
    session
        .edit("test: shapes with one name", |doc| {
            let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
            for ix in 0..page.shapes.len() {
                let Some(shape) = page.shapes.get_mut(ix) else { continue };
                if ids.contains(&shape.id) {
                    let shape = Arc::make_mut(shape);
                    shape.name = Some(Arc::from("Rectangle"));
                    shape.name_u = Some(Arc::from("Rectangle"));
                }
            }
            Ok(())
        })
        .unwrap();
    let mut w = edit_window_on(session, WIDE);
    w.state_mut().select(&[]);
    w.rest();
    (w, ids)
}

/// Runs one frame of the window with the accessibility tree turned off: the page draws, and nothing is asked for the tree.
fn frame_without_accesskit(w: &mut Window, event: Event) -> egui::FullOutput {
    let ctx = w.ctx.clone();
    ctx.disable_accesskit();
    let mut input = w.input_mut().take();
    input.screen_rect = Some(Rect::from_min_size(Pos2::ZERO, WIDE.into()));
    input.predicted_dt = 1.0 / 60.0;
    input.events = vec![event];
    eframe::App::raw_input_hook(w.state_mut(), &ctx, &mut input);
    let mut frame = eframe::Frame::_new_kittest();
    let app = w.state_mut();
    ctx.run_ui(input, |ui| {
        eframe::App::logic(&mut *app, &ctx, &mut frame);
        eframe::App::ui(&mut *app, ui, &mut frame);
    })
}

#[test]
fn tab_says_each_focused_shape_in_a_region_of_its_own() {
    let (mut w, ..) = pump_and_tank();
    assert_eq!(focus_regions(&w), [String::new(), String::new()], "no shape has the focus");
    tab(&mut w);
    assert_eq!(focus_words(&w), "Pump, Rectangle");
    tab(&mut w);
    assert_eq!(focus_words(&w), "Tank, Rectangle");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn shapes_that_say_the_same_words_change_regions_so_each_step_is_said() {
    let (mut w, _) = three_rectangles_with_one_name();
    assert_eq!(focus_regions(&w), [String::new(), String::new()]);
    let mut held = None;
    for _ in 0..3 {
        tab(&mut w);
        let [first, next] = focus_regions(&w);
        let place = match (first.is_empty(), next.is_empty()) {
            (false, true) => (0, first),
            (true, false) => (1, next),
            _ => panic!("one focus region has words: {first:?} and {next:?}"),
        };
        assert_eq!(place.1, "Rectangle, shape");
        assert_ne!(Some(place.0), held, "the words stand in the other region than before");
        held = Some(place.0);
    }
}

#[test]
fn shift_tab_says_the_shapes_backwards_and_round_the_end() {
    let (mut w, ..) = pump_and_tank();
    let third = rectangle(&mut w, 4.5, "Valve");
    w.state_mut().select(&[]);
    w.rest();
    for expected in ["Valve, Rectangle", "Tank, Rectangle", "Pump, Rectangle", "Valve, Rectangle"] {
        shift_tab(&mut w);
        assert_eq!(focus_words(&w), expected);
        assert_eq!(focus_regions(&w).iter().filter(|words| !words.is_empty()).count(), 1);
    }
    assert_eq!(state(&w)["shape_focus"], json!(third));
}

#[test]
fn escape_a_press_another_page_and_deletion_empty_both_focus_regions() {
    let (mut w, ..) = pump_and_tank();
    tab(&mut w);
    assert_eq!(focus_words(&w), "Pump, Rectangle");
    escape(&mut w);
    assert_eq!(focus_regions(&w), [String::new(), String::new()]);
    tab(&mut w);
    assert_eq!(focus_words(&w), "Pump, Rectangle", "Tab says the shape again after Escape");

    let (mut w, ..) = pump_and_tank();
    tab(&mut w);
    click_at(&mut w, 4.5, 3.0);
    assert_eq!(focus_regions(&w), [String::new(), String::new()], "a press of the pointer");
    tab(&mut w);
    assert_eq!(focus_words(&w), "Pump, Rectangle");

    let (mut w, ..) = pump_and_tank();
    tab(&mut w);
    let other = made(&mut w, "page.add", json!({"name": "Other"}));
    run_command(&mut w, "page.select", json!({"id": other}));
    assert_eq!(focus_regions(&w), [String::new(), String::new()], "another page");
    run_command(&mut w, "page.select", json!({"id": 1}));
    tab(&mut w);
    assert_eq!(focus_words(&w), "Pump, Rectangle");

    let (mut w, pump, _) = pump_and_tank();
    tab(&mut w);
    let page = page_id(&w);
    w.state_mut().execute("shape.delete", &json!({"ids": [pump], "page": page})).unwrap();
    w.rest();
    assert_eq!(focus_regions(&w), [String::new(), String::new()], "the shape deleted");
    tab(&mut w);
    assert_eq!(focus_words(&w), "Tank, Rectangle");
}

#[test]
fn enter_selects_the_focused_shape_and_leaves_the_focus_regions_as_they_are() {
    let (mut w, pump, _) = pump_and_tank();
    tab(&mut w);
    let before = focus_regions(&w);
    assert_eq!(focus_words(&w), "Pump, Rectangle");
    enter(&mut w);
    assert_eq!(selection_words(&w), "Pump, Rectangle");
    assert_eq!(w.state().selection(), [pump]);
    assert_eq!(focus_regions(&w), before, "the focus regions stay as they are");
}

#[test]
fn frames_without_a_key_change_no_region_and_read_no_words_again() {
    let (mut w, ..) = pump_and_tank();
    tab(&mut w);
    let (before, selection) = (focus_regions(&w), selection_words(&w));
    work::reset();
    for n in 0..20 {
        let point = at(&w, 2.0 + f64::from(n) * 0.1, 3.0);
        move_to(&mut w, point);
        assert_eq!(focus_regions(&w), before);
        assert_eq!(selection_words(&w), selection);
    }
    assert_eq!(work::work().selection_words_read, 0, "twenty frames read nothing again");
}

#[test]
fn a_connector_and_a_group_are_said_as_a_click_says_them() {
    let mut w = edit_window(WIDE);
    let pump = rectangle(&mut w, 2.0, "Pump");
    let tank = rectangle(&mut w, 7.0, "Tank");
    let page = page_id(&w);
    let connector = made(&mut w, "connector.add", json!({"from": {"id": pump}, "to": {"id": tank}, "page": page}));
    w.state_mut().select(&[]);
    w.rest();
    click_at(&mut w, 4.5, 5.0);
    assert_eq!(w.state().selection(), [connector]);
    let connector_words = selection_words(&w);
    assert_eq!(connector_words, "Dynamic connector from Pump to Tank");
    escape(&mut w);
    assert_eq!(focus_regions(&w), [String::new(), String::new()]);
    shift_tab(&mut w);
    assert_eq!(focus_words(&w), connector_words);

    let mut w = edit_window(WIDE);
    let a = rectangle(&mut w, 2.0, "Pump");
    let b = rectangle(&mut w, 5.0, "Tank");
    let group = made(&mut w, "shape.group", json!({"ids": [a, b]}));
    w.state_mut().select(&[]);
    w.rest();
    click_at(&mut w, 2.0, 5.0);
    assert_eq!(w.state().selection(), [group]);
    let group_words = selection_words(&w);
    assert!(group_words.ends_with(", group"), "{group_words}");
    escape(&mut w);
    assert_eq!(focus_regions(&w), [String::new(), String::new()]);
    tab(&mut w);
    assert_eq!(focus_words(&w), group_words);
}

#[test]
fn without_assistive_technology_the_page_is_drawn_and_nothing_is_read() {
    let (mut w, pump, _) = pump_and_tank();
    assert_eq!(focus_regions(&w), [String::new(), String::new()]);
    work::reset();
    let event = Event::Key { key: Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE };
    let output = frame_without_accesskit(&mut w, event);
    assert!(output.platform_output.accesskit_update.is_none(), "no tree is asked for");
    assert!(!output.shapes.is_empty(), "the page is drawn as before");
    assert_eq!(state(&w)["shape_focus"], json!(pump), "Tab still moves the focus");
    assert_eq!(work::work().selection_words_read, 0, "nothing is read");
    assert_eq!(w.state().ui_panics(), 0);
}
