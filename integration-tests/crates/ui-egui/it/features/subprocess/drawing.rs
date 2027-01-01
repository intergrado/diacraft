//! What the tests of the sub-process pages share: a window on a landscape page, shapes put on it, and what the window shows.

use egui::{Modifiers, Pos2, Rect};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use diacraft_engine::draw::shape_frame;

use crate::edit::text::editing::{at, edit_window, hold};
use crate::support::{Rest, Window, button, click, move_to, run_command};

/// A window on one empty page with the Process tab on view.
pub(super) fn process_window() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    process_tab(&mut w);
    w
}

pub(super) fn process_tab(w: &mut Window) {
    press(w, "tab.Process");
}

/// A press and release on the element `name`, then the window at rest.
pub(super) fn press(w: &mut Window, name: &str) {
    let at = rect(w, name).center();
    click(w, at);
    w.rest();
}

pub(super) fn rect(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

pub(super) fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

/// Whether a button of the Subprocess group can be used.
pub(super) fn live(w: &Window, control: &str) -> bool {
    let name = format!("ribbon.Process.{control}");
    w.state().element(&name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

/// Whether a tip that holds `words` shows after the pointer has rested on the element `name`.
pub(super) fn tip_says(w: &mut Window, name: &str, words: &str) -> bool {
    let at = rect(w, name).center();
    for _ in 0..3 {
        move_to(w, at);
    }
    for _ in 0..90 {
        w.step();
    }
    let said = w.query_by_label_contains(words).is_some();
    move_to(w, Pos2::ZERO);
    w.rest();
    said
}

pub(super) fn id_of(answer: &Value, key: &str) -> u32 {
    u32::try_from(answer[key].as_u64().unwrap_or_else(|| panic!("no {key} in {answer}"))).unwrap()
}

pub(super) fn execute(w: &mut Window, command: &str, params: Value) -> Value {
    let answer = w.state_mut().execute(command, &params).unwrap_or_else(|e| panic!("{command}: {e}"));
    w.rest();
    answer
}

/// A shape of the master `master` dropped on the first page at (x, y), with the text `text`.
pub(super) fn shape(w: &mut Window, master: &str, (x, y): (f64, f64), text: &str) -> u32 {
    let id = id_of(&execute(w, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y})), "id");
    if !text.is_empty() {
        execute(w, "shape.set_text", json!({"id": id, "page": 1, "text": text}));
    }
    id
}

pub(super) fn connect(w: &mut Window, from: u32, to: u32) -> u32 {
    id_of(&execute(w, "connector.add", json!({"page": 1, "from": {"id": from}, "to": {"id": to}})), "id")
}

pub(super) fn select(w: &mut Window, ids: &[u32]) {
    w.state_mut().select(ids);
    w.rest();
}

/// The names of the pages, in the order of the tabs.
pub(super) fn pages(w: &Window) -> Vec<String> {
    w.state().session().document().unwrap().pages.iter().map(|page| page.name.to_string()).collect()
}

pub(super) fn page_named(w: &Window, name: &str) -> u32 {
    w.state().session().document().unwrap().pages.iter().find(|page| &*page.name == name).unwrap_or_else(|| panic!("no page {name}")).id
}

pub(super) fn on_view(w: &mut Window) -> u32 {
    w.state_mut().current_page().unwrap()
}

pub(super) fn notice(w: &Window) -> String {
    w.state().notice().unwrap_or_default().to_owned()
}

pub(super) fn undo_label(w: &Window) -> String {
    w.state().session().history().and_then(|h| h.next_undo_label().map(str::to_owned)).unwrap_or_default()
}

/// The shape ids of the page `page`, in drawing order.
pub(super) fn ids_on(w: &Window, page: u32) -> Vec<u32> {
    w.state().session().document().unwrap().page(page).unwrap().shapes.iter().map(|s| s.id).collect()
}

/// The box of the shape on screen: the four edges of its frame on page 1.
pub(super) fn screen_box(w: &Window, id: u32) -> Rect {
    let f = shape_frame(w.state().session().document().unwrap(), 1, id).unwrap();
    Rect::from_two_pos(at(w, f.x, f.y), at(w, f.x + f.width, f.y + f.height))
}

/// The name of the marker of shape `id` among the elements a frame draws.
pub(super) fn marker(id: u32) -> String {
    format!("subprocess.marker.{id}")
}

/// A press at `from`, moves in steps to `to` and a release, with keys held.
pub(super) fn drag_from(w: &mut Window, from: Pos2, to: Pos2, modifiers: Modifiers) {
    for _ in 0..3 {
        move_to(w, from);
    }
    hold(w, modifiers);
    button(w, from, true);
    for step in 1..=5 {
        move_to(w, from + (to - from) * (step as f32 / 5.0));
    }
    button(w, to, false);
    hold(w, Modifiers::NONE);
    w.rest();
}

/// Zoom to `percent` with the whole page area as it is.
pub(super) fn zoom(w: &mut Window, percent: u32) {
    run_command(w, "view.zoom", json!({"percent": percent}));
    w.rest();
}
