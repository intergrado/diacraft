//! A window that shows the members of one group alone: how it opens and what it is called, what is seen in it, that nothing jumps
//! while a person draws there, and when it closes. What the commands do in it is in `group_windows/commands.rs`.

mod commands;
mod links;
mod looked_at;
mod scrolling;
mod with_other_tools;

use diacraft_engine::Session;
use diacraft_testkit::fixtures::landscape_session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Modifiers, Rect, Vec2};
use serde_json::{Value, json};

use super::strip::{show, state};
use crate::edit::text::editing::{at, click_at, drag_with, key};
use crate::files::saving::ctrl;
use crate::stencils::stencils::{Textures, paint};
use crate::support::{Rest, Window, elements_named, fast_window_with, move_to, run_command};

/// High enough that a point an inch over the members is in the drawing area while the window is fitted to them.
pub(super) const SIZE: [f32; 2] = [1200.0, 1100.0];

const BLUE: [u8; 3] = [0, 0, 255];
const RED: [u8; 3] = [255, 0, 0];
const WHITE: [u8; 3] = [255, 255, 255];

/// A drawing whose page has two squares of 1 inch at (2, 3) and (4, 3), grouped, and a red circle beside them at (8, 6), in a window with one view of the page.
pub(super) struct Plan {
    pub(super) w: Window,
    pub(super) textures: Textures,
    pub(super) group: u32,
    pub(super) squares: [u32; 2],
    pub(super) circle: u32,
}

impl Plan {
    /// The plan with the window of its group open and in front.
    pub(super) fn opened() -> Plan {
        let mut plan = plan();
        plan.open();
        plan
    }

    /// Opens the window of the group. → its id.
    pub(super) fn open(&mut self) -> u64 {
        command(&mut self.w, "window.openGroup", json!({"id": self.group, "page": 1}))["view"].as_u64().unwrap()
    }

    /// The colour the window shows at a point of the page, as whole red, green and blue.
    fn colour(&self, x: f64, y: f64) -> [u8; 3] {
        let (width, _, pixels) = paint(&self.w, &self.textures);
        let pos = at(&self.w, x, y);
        let pixel = pixels[pos.y as usize * width + pos.x as usize];
        [0, 1, 2].map(|part| (pixel[part] * 255.0).round() as u8)
    }

    /// The pixels of the frame in the box between two points of the page.
    fn pixels(&self, from: (f64, f64), to: (f64, f64)) -> Vec<[f32; 4]> {
        let (width, _, pixels) = paint(&self.w, &self.textures);
        let area = Rect::from_two_pos(at(&self.w, from.0, from.1), at(&self.w, to.0, to.1));
        let columns = area.left() as usize..area.right() as usize;
        (area.top() as usize..area.bottom() as usize).flat_map(|y| columns.clone().map(move |x| y * width + x)).map(|place| pixels[place]).collect()
    }
}

/// Runs a command as the window would, draws until the window rests and gives the answer.
pub(super) fn command(w: &mut Window, id: &str, params: Value) -> Value {
    let answer = w.state_mut().execute(id, &params).unwrap_or_else(|error| panic!("`{id}` failed: {error}"));
    w.rest();
    answer
}

pub(super) fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("no id in {answer}"))).unwrap()
}

/// The words of a refusal that changed nothing.
pub(super) fn refused(w: &mut Window, id: &str, params: Value) -> String {
    let before = w.state().session().revision();
    let words = w.state_mut().execute(id, &params).expect_err("the command is refused").to_string();
    w.rest();
    assert_eq!(w.state().session().revision(), before, "{id}: a refusal changes nothing");
    words
}

/// Draws a figure by its corners with `tool`, filled with `fill`.
fn drawn(s: &mut Session, tool: &str, corners: [[f64; 2]; 2], fill: &str) -> u32 {
    let id = id_of(&s.execute("shape.draw", &json!({"page": 1, "tool": tool, "points": corners})).unwrap());
    s.execute("shape.format", &json!({"ids": [id], "page": 1, "fill": fill})).unwrap();
    id
}

pub(super) fn plan() -> Plan {
    plan_with(|_, _| {})
}

/// The plan after `prepare` was given its session and the group, before the window opens on it.
pub(super) fn plan_with(prepare: impl FnOnce(&mut Session, u32)) -> Plan {
    let mut s = landscape_session();
    let first = drawn(&mut s, "rectangle", [[1.5, 2.5], [2.5, 3.5]], "#0000FF");
    let second = drawn(&mut s, "rectangle", [[3.5, 2.5], [4.5, 3.5]], "#0000FF");
    let circle = drawn(&mut s, "ellipse", [[7.5, 5.5], [8.5, 6.5]], "#FF0000");
    let group = id_of(&s.execute("shape.group", &json!({"ids": [first, second], "page": 1})).unwrap());
    prepare(&mut s, group);
    let textures = Textures::default();
    let mut w = fast_window_with(DiacraftApp::new(s, None).with_inline_pictures(bundled_drawer()), SIZE, textures.clone());
    w.rest();
    // No line of the grid stands where a test reads a colour.
    run_command(&mut w, "view.grid", json!({"on": false}));
    Plan { w, textures, group, squares: [first, second], circle }
}

/// The windows of the drawing in front: each with its id and its name.
pub(super) fn windows(w: &Window) -> Vec<(u64, String)> {
    let list = state(w)["views"]["list"].as_array().unwrap().clone();
    list.iter().map(|view| (view["view"].as_u64().unwrap(), view["title"].as_str().unwrap().to_owned())).collect()
}

pub(super) fn titles(w: &Window) -> Vec<String> {
    windows(w).into_iter().map(|(_, title)| title).collect()
}

pub(super) fn active(w: &Window) -> u64 {
    state(w)["views"]["active"].as_u64().unwrap()
}

/// The entry of the window in front.
pub(super) fn front(w: &Window) -> Value {
    let (list, active) = (state(w)["views"]["list"].as_array().unwrap().clone(), active(w));
    list.into_iter().find(|view| view["view"] == active).unwrap()
}

/// The members of the group, back to front.
pub(super) fn members(w: &Window, group: u32) -> Vec<u32> {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(diacraft_engine::doc::Owner::Page(1), group).unwrap_or_else(|| panic!("no group {group}"));
    doc.shape(&at).unwrap().children.iter().map(|shape| shape.id).collect()
}

/// The shapes at the top level of page 1, back to front.
pub(super) fn on_page(w: &Window) -> Vec<u32> {
    w.state().session().document().unwrap().page(1).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

pub(super) fn undo_steps(w: &Window) -> usize {
    w.state().session().history().unwrap().undo_len()
}

/// Where the middle of a shape is on the page.
pub(super) fn middle(w: &Window, id: u32) -> (f64, f64) {
    let corners = diacraft_engine::draw::shape_corners(w.state().session().document().unwrap(), 1, id).unwrap();
    (corners.iter().map(|c| c.0).sum::<f64>() / 4.0, corners.iter().map(|c| c.1).sum::<f64>() / 4.0)
}

fn near(a: (f64, f64), b: (f64, f64), within: f64) -> bool {
    (a.0 - b.0).abs() < within && (a.1 - b.1).abs() < within
}

// ---- opening, and the name -------------------------------------------------------------------------------------------------

/// The window of the group is one more window of the drawing, in front, named after the group; the window of the page has no number, for the page has one window. It is no change of the drawing.
#[test]
fn the_window_of_a_group_comes_to_the_front_and_is_named_after_the_group() {
    let mut p = plan();
    let name = p.w.state().display_name();
    let (steps, revision) = (undo_steps(&p.w), p.w.state().session().revision());
    let view = p.open();
    let of_the_group = format!("{name}:Group.{} <GROUP>", p.group);
    let unstarred = |title: &String| title.trim_start_matches('*').to_owned();
    assert_eq!(titles(&p.w).iter().map(unstarred).collect::<Vec<_>>(), [name.clone(), of_the_group.clone()]);
    assert_eq!(active(&p.w), view);
    assert!(p.w.state().window_title().contains(&of_the_group), "{}", p.w.state().window_title());
    let entry = front(&p.w);
    assert_eq!(
        (entry["document"].clone(), entry["group"].clone()),
        (json!("group"), json!({"id": p.group, "page": 1, "name": format!("Group.{}", p.group)}))
    );
    assert!(p.w.state().element(&format!("view-tab.{view}")).is_some(), "it has a tab");
    assert_eq!((undo_steps(&p.w), p.w.state().session().revision()), (steps, revision));

    // Open again brings the same window to the front.
    show(&mut p.w, 1);
    assert_eq!(p.open(), view, "one window for one group");
    assert_eq!((active(&p.w), windows(&p.w).len()), (view, 2));
    // The name follows the shape's.
    run_command(&mut p.w, "shape.rename", json!({"id": p.group, "page": 1, "name": "Pumps"}));
    assert!(titles(&p.w)[1].ends_with(":Pumps <GROUP>"), "{:?}", titles(&p.w));
    assert_eq!(p.w.state().ui_panics(), 0);
}

/// New Window in the window of a group opens a window of the page, and the two windows of the page have numbers then. With eight windows open the group's is refused in words.
#[test]
fn new_window_from_the_window_of_a_group_is_a_window_of_the_page() {
    let mut p = Plan::opened();
    let name = p.w.state().display_name();
    run_command(&mut p.w, "window.newView", json!({}));
    let ends: Vec<String> = titles(&p.w).iter().map(|title| title.trim_start_matches('*').trim_start_matches(&name).to_owned()).collect();
    assert_eq!(ends, [":1".to_owned(), format!(":Group.{} <GROUP>", p.group), ":2".to_owned()]);
    assert_eq!(front(&p.w)["document"], "drawing");
    let mut full = plan();
    for _ in 1..8 {
        run_command(&mut full.w, "window.newView", json!({}));
    }
    let words = refused(&mut full.w, "window.openGroup", json!({"id": full.group, "page": 1}));
    assert!(words.contains("8 windows of this drawing are open, and that is the most: close one first."), "{words}");
}

/// Closing one page window while another and a group window are open numbers the page window left 1, and the group window keeps no number; New Window then gives the old
/// window :1 and the new one :2.
#[test]
fn closing_a_page_window_numbers_the_one_left_one_while_the_group_window_has_none() {
    let mut p = plan();
    run_command(&mut p.w, "window.newView", json!({}));
    let page_two = state(&p.w)["views"]["active"].as_u64().unwrap();
    let group_view = p.open();
    run_command(&mut p.w, "window.closeView", json!({"view": 1}));
    let list = state(&p.w)["views"]["list"].as_array().unwrap().clone();
    let entry = |id: u64| list.iter().find(|v| v["view"].as_u64() == Some(id)).cloned().unwrap();
    assert_eq!(entry(page_two)["number"], 1, "one page window left is numbered 1");
    assert_eq!(entry(group_view)["number"], 0, "the group window has no number");
    run_command(&mut p.w, "window.newView", json!({}));
    let views = windows(&p.w);
    let title = |id: u64| views.iter().find(|(view, _)| *view == id).unwrap().1.clone();
    let page_three = views.iter().map(|(view, _)| *view).find(|id| *id != page_two && *id != group_view).unwrap();
    let name = p.w.state().display_name();
    assert_eq!(title(page_two).trim_start_matches('*'), format!("{name}:1"), "the old window becomes :1");
    assert_eq!(title(page_three).trim_start_matches('*'), format!("{name}:2"), "the new window is :2");
    assert!(title(group_view).contains(" <GROUP>"), "the group window is named after its group");
    assert_eq!(p.w.state().ui_panics(), 0);
}

/// The command says in words what it cannot open: with nothing selected, a shape that is no group, and one that is not there.
#[test]
fn what_is_no_group_opens_no_window() {
    let mut p = plan();
    assert!(p.w.state().command_enabled("window.openGroup").is_err(), "nothing is selected");
    run_command(&mut p.w, "edit.select", json!({"ids": [p.circle]}));
    assert!(p.w.state().command_enabled("window.openGroup").is_err(), "a circle is no group");
    assert!(refused(&mut p.w, "window.openGroup", json!({"id": p.circle, "page": 1})).contains("is not a group"));
    assert!(refused(&mut p.w, "window.openGroup", json!({"id": 4000, "page": 1})).contains("is not a group"));
    assert!(refused(&mut p.w, "window.openGroup", json!({"id": p.group, "page": 9})).contains("there is no page 9"));
    run_command(&mut p.w, "edit.select", json!({"ids": [p.group]}));
    run_command(&mut p.w, "window.openGroup", json!({}));
    assert_eq!(front(&p.w)["group"]["id"], p.group, "the group selected");
}

/// A group inside a group has a window of its own, and with an open window of the outer one there are three.
#[test]
fn a_group_inside_a_group_has_its_own_window() {
    let mut p = Plan::opened();
    show(&mut p.w, 1);
    let outer = id_of(&command(&mut p.w, "shape.group", json!({"ids": [p.group, p.circle], "page": 1})));
    run_command(&mut p.w, "window.openGroup", json!({"id": outer, "page": 1}));
    assert_eq!(windows(&p.w).len(), 3);
    run_command(&mut p.w, "edit.selectAll", json!({}));
    assert_eq!(p.w.state().selection(), [p.circle, p.group], "the members of the outer group, front to back");
    p.open();
    run_command(&mut p.w, "edit.selectAll", json!({}));
    assert_eq!(p.w.state().selection(), [p.squares[1], p.squares[0]], "the members of the inner one, front to back");
}

// ---- what is seen -------------------------------------------------------------------------------------------------------------

/// The members alone, where they stand on the page, on white paper with no edge: neither the shape beside the group nor the group's own figure and words.
#[test]
fn the_window_shows_the_members_alone_on_white_paper_without_an_edge() {
    let mut p = plan();
    // A figure and words of the group's own.
    run_command(&mut p.w, "shape.set_text", json!({"id": p.group, "page": 1, "text": "PUMPS PUMPS PUMPS"}));
    assert_eq!(p.colour(8.0, 6.0), RED);
    p.open();
    run_command(&mut p.w, "view.zoom", json!({"percent": 60}));
    assert_eq!((p.colour(2.0, 3.2), p.colour(4.0, 3.2)), (BLUE, BLUE));
    assert_eq!(p.colour(8.0, 6.0), WHITE, "the circle beside the group is not seen");
    let between = p.pixels((2.6, 2.6), (3.4, 3.4));
    assert!(!between.iter().any(|pixel| pixel[0] < 0.5), "the words of the group are not seen between its members");
    let (left, beyond) = (p.colour(-0.4, 3.13), p.colour(-0.4, -0.63));
    assert_eq!((left, beyond), (WHITE, WHITE), "left of the page and below it the paper goes on");
    assert!(!elements_named(&p.w, "page-tab.").iter().any(|(_, _, live)| *live), "the window of a group has no page tabs");
    show(&mut p.w, 1);
    assert_eq!(p.colour(8.0, 6.0), RED, "the window of the page shows what it did");
}

/// The window is fitted to the members when it opens and at Fit to Window, as a window of the page is to the page: their middle in the middle.
#[test]
fn the_window_is_fitted_to_the_members() {
    let mut p = Plan::opened();
    let middle_of = |w: &Window| w.state().canvas_middle().unwrap();
    let off = |p: &Plan| at(&p.w, 3.0, 3.0) - middle_of(&p.w);
    assert!(off(&p).length() < 1.5, "{:?}", off(&p));
    let fitted = front(&p.w)["zoomPercent"].as_f64().unwrap();
    let wide = at(&p.w, 4.5, 3.0).x - at(&p.w, 1.5, 3.0).x;
    let area = front(&p.w)["rect"][2].as_f64().unwrap() as f32;
    assert!(wide > area * 0.85 && wide < area, "{wide} of {area} points");
    run_command(&mut p.w, "view.zoom", json!({"percent": 100}));
    run_command(&mut p.w, "view.fitPage", json!({}));
    assert_eq!(front(&p.w)["zoomPercent"].as_f64().unwrap(), fitted);
    assert!(off(&p).length() < 1.5);
}

// ---- nothing jumps ----------------------------------------------------------------------------------------------------------------------------

/// A rectangle drawn beside the members with the pointer: a third member, the zoom as it was and the pixels of the others the same.
#[test]
fn a_rectangle_drawn_beside_the_members_moves_nothing_on_the_screen() {
    let mut p = Plan::opened();
    let (zoom, corner) = (front(&p.w)["zoomPercent"].clone(), at(&p.w, 1.5, 2.5));
    let squares = |p: &Plan| (p.pixels((1.45, 2.45), (2.55, 3.55)), p.pixels((3.45, 2.45), (4.55, 3.55)));
    let before = squares(&p);
    let on_the_page = on_page(&p.w);
    run_command(&mut p.w, "tool.rectangle", json!({}));
    drag_with(&mut p.w, (2.5, 3.6), (3.5, 4.0), Modifiers::NONE);
    run_command(&mut p.w, "tool.pointer", json!({}));
    run_command(&mut p.w, "edit.select", json!({"ids": []}));
    // The pointer leaves the drawing, so that nothing is marked under it.
    move_to(&mut p.w, egui::pos2(2.0, 2.0));
    p.w.rest();
    assert_eq!(members(&p.w, p.group).len(), 3, "a third member");
    assert_eq!(on_page(&p.w), on_the_page, "and nothing beside the group");
    assert_eq!(front(&p.w)["zoomPercent"], zoom);
    assert_eq!(at(&p.w, 1.5, 2.5), corner, "the view stands where it stood");
    assert!(squares(&p) == before, "the squares are the same pixels");
    // The window changes its size: a fit holds, and it is the fit of before the rectangle.
    let fit = |w: &Window| (at(w, 1.5, 2.5), at(w, 4.5, 3.5));
    let was = fit(&p.w);
    p.w.set_size(Vec2::new(SIZE[0] - 160.0, SIZE[1]));
    p.w.rest();
    assert_ne!(fit(&p.w), was);
    p.w.set_size(SIZE.into());
    p.w.rest();
    assert!((fit(&p.w).0 - was.0).length() < 0.6 && (fit(&p.w).1 - was.1).length() < 0.6, "{:?} {was:?}", fit(&p.w));
}

/// A page that grows on its left carries the whole drawing, and the members stay where they were on the screen.
#[test]
fn a_page_that_grows_on_its_left_moves_nothing_in_the_window_of_a_group() {
    let mut p = plan();
    run_command(&mut p.w, "page.auto_size", json!({"on": true, "page": 1}));
    p.open();
    let was = middle(&p.w, p.squares[0]);
    let before = at(&p.w, was.0, was.1);
    show(&mut p.w, 1);
    run_command(&mut p.w, "shape.move", json!({"ids": [p.circle], "dx": -12.0, "dy": 0.0, "page": 1}));
    let now = middle(&p.w, p.squares[0]);
    assert!(now.0 > was.0 + 1.0, "the page grew on its left: {was:?} {now:?}");
    p.open();
    let after = at(&p.w, now.0, now.1);
    assert!((after - before).length() < 1.0, "{before:?} {after:?}");
}

/// A member dragged in the window of the group moves in the drawing, and Undo in the window of the page puts it back in both.
#[test]
fn a_member_dragged_in_its_window_moves_in_the_drawing_and_undo_puts_it_back() {
    let mut p = Plan::opened();
    let was = middle(&p.w, p.squares[0]);
    let steps = undo_steps(&p.w);
    drag_with(&mut p.w, (2.0, 3.0), (2.0, 4.0), Modifiers::NONE);
    let now = middle(&p.w, p.squares[0]);
    assert!(near(now, (2.0, 4.0), 0.1), "{now:?}");
    assert_eq!((undo_steps(&p.w), p.w.state().selection()), (steps + 1, &p.squares[..1]));
    show(&mut p.w, 1);
    key(&mut p.w, Key::Z, ctrl());
    assert!(near(middle(&p.w, p.squares[0]), was, 1.0e-6), "one history for the drawing");
}

// ---- when it closes ------------------------------------------------------------------------------------------------------------

/// The group deleted in the window of the page takes its window with it, with no question, and one Undo brings the group back and no window.
#[test]
fn the_window_goes_with_its_group_and_does_not_come_back_with_it() {
    let mut p = Plan::opened();
    show(&mut p.w, 1);
    run_command(&mut p.w, "shape.delete", json!({"ids": [p.group], "page": 1}));
    assert_eq!((windows(&p.w).len(), active(&p.w)), (1, 1));
    assert!(elements_named(&p.w, "view-tab.").is_empty(), "one window has no row of tabs");
    run_command(&mut p.w, "edit.undo", json!({}));
    assert_eq!((members(&p.w, p.group).len(), windows(&p.w).len()), (2, 1));
    assert_eq!(p.w.state().ui_panics(), 0);
}

/// Ungrouped by a command, or by an Undo of the step that grouped it, in its own window: the window of the page comes to the front.
#[test]
fn a_group_ungrouped_in_front_of_its_own_window_leaves_the_window_of_the_page_in_front() {
    let mut p = Plan::opened();
    run_command(&mut p.w, "shape.ungroup", json!({"ids": [p.group], "page": 1}));
    assert_eq!((windows(&p.w).len(), active(&p.w), front(&p.w)["document"].clone()), (1, 1, json!("drawing")));
    assert_eq!(p.colour(8.0, 6.0), RED, "it shows the page");
    let mut p = Plan::opened();
    key(&mut p.w, Key::Z, ctrl());
    assert_eq!((windows(&p.w).len(), active(&p.w)), (1, 1), "the last step was the grouping");
}

/// The last window of the page closed leaves the window of the group; New Window brings the page back; and a group that goes while its window is the only one leaves a window of the page.
#[test]
fn the_only_window_of_a_drawing_becomes_one_of_the_page_when_its_group_goes() {
    let mut p = Plan::opened();
    run_command(&mut p.w, "window.closeView", json!({"view": 1}));
    assert_eq!((windows(&p.w).len(), front(&p.w)["document"].clone()), (1, json!("group")));
    run_command(&mut p.w, "window.newView", json!({}));
    assert_eq!((windows(&p.w).len(), front(&p.w)["document"].clone()), (2, json!("drawing")));
    let of_the_page = active(&p.w);
    run_command(&mut p.w, "window.closeView", json!({"view": of_the_page}));
    let name = p.w.state().display_name();
    key(&mut p.w, Key::Z, ctrl());
    assert_eq!((windows(&p.w).len(), front(&p.w)["document"].clone()), (1, json!("drawing")));
    assert_eq!(titles(&p.w)[0].trim_start_matches('*'), name);
    assert_eq!((p.colour(8.0, 6.0), p.colour(2.0, 3.2)), (RED, BLUE), "it shows the whole page");
    click_at(&mut p.w, 8.0, 6.0);
    assert_eq!(p.w.state().selection(), [p.circle], "and the pointer meets the page's shapes");
}

/// Another drawing opened in the place of this one has one window, of its page.
#[test]
fn a_new_drawing_in_the_place_of_this_one_has_a_window_of_its_page() {
    let mut p = Plan::opened();
    run_command(&mut p.w, "file.new", json!({}));
    assert_eq!((windows(&p.w).len(), front(&p.w)["document"].clone()), (1, json!("drawing")));
    let made = id_of(&command(&mut p.w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.5, 2.5], [2.5, 3.5]]})));
    run_command(&mut p.w, "shape.format", json!({"ids": [made], "page": 1, "fill": "#0000FF"}));
    run_command(&mut p.w, "edit.select", json!({"ids": []}));
    assert_eq!((on_page(&p.w), p.colour(2.0, 3.2)), (vec![made], BLUE));
}
