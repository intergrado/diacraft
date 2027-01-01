//! The docks at the four sides of the drawing, the menu of a pane's title, the panes that hide by themselves
//! and the arrangement that the next start finds, driven as a person drives them.

mod data_window;
mod fit;
mod hiding;
mod hiding_holds;
mod kept;
mod look;
mod shapes;
mod sides;
mod small;
mod title_drag;

use diacraft_ui_egui::canvas::grid::RULER_THICKNESS;
use egui::{Pos2, Rect, Vec2, pos2, vec2};
use serde_json::{Value, json};

use crate::edit::text::editing::edit_window;
use crate::support::{Rest, Window, button, click, elements_named, move_to, run_command};

const SIDES: [&str; 4] = ["left", "right", "top", "bottom"];
const SIZE: [f32; 2] = [1280.0, 900.0];

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

fn state(w: &Window, key: &str) -> Value {
    w.state().window_state()[key].clone()
}

fn click_on(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    click(w, at);
    w.rest();
}

fn open(w: &mut Window, pane: &str) {
    run_command(w, "window.pane", json!({"pane": pane, "shown": true}));
}

fn dock(w: &mut Window, pane: &str, side: &str) {
    run_command(w, "window.paneDock", json!({"pane": pane, "side": side}));
}

/// Why the window refuses the command.
fn refused(w: &mut Window, id: &str, params: Value) -> String {
    w.state_mut().execute(id, &params).expect_err("refused").to_string()
}

/// The panes of the dock at `side`, a list a space.
fn panes_at(w: &Window, side: &str) -> Value {
    state(w, "paneDocks")[side]["panes"].clone()
}

/// The drawing area with its rulers. The scroll bar at its right is not part of what is measured.
fn drawing(w: &Window) -> Rect {
    let page = rect_of(w, "canvas");
    Rect::from_min_max(page.min - vec2(RULER_THICKNESS, RULER_THICKNESS), page.max)
}

/// The room between the ribbon and the status bar, which the Shapes window at the left has from top to bottom.
fn room(w: &Window) -> Rect {
    let shapes = rect_of(w, "shapes.pane");
    let screen = w.ctx.content_rect();
    Rect::from_min_max(pos2(screen.left(), shapes.top()), pos2(screen.right(), shapes.bottom()))
}

/// The point `inside` points inside the edge of the drawing area at `side`, half way along it.
fn inside_the_edge(w: &Window, side: &str, inside: f32) -> Pos2 {
    let area = drawing(w);
    // The scroll bar stands between the page and the edge at the right.
    let right = elements_named(w, "panes").iter().filter(|(name, _, _)| name == "panes").map(|(_, r, _)| r.left()).next();
    let right = right.unwrap_or(w.ctx.content_rect().right());
    match side {
        "left" => pos2(area.left() + inside, area.center().y),
        "right" => pos2(right - inside, area.center().y),
        "top" => pos2(area.center().x, area.top() + inside),
        _ => pos2(area.center().x, area.bottom() - inside),
    }
}

/// Presses the title `name` and moves it to `to` in steps, without letting go.
fn hold(w: &mut Window, name: &str, to: Pos2) {
    let from = rect_of(w, name).center();
    for _ in 0..3 {
        move_to(w, from);
    }
    button(w, from, true);
    for step in 1..=8 {
        move_to(w, from + (to - from) * (step as f32 / 8.0));
    }
    for _ in 0..3 {
        w.step();
    }
}

fn let_go(w: &mut Window, at: Pos2) {
    button(w, at, false);
    w.rest();
}

/// Drags the line at `from` by `by`.
fn drag_line(w: &mut Window, from: Pos2, by: Vec2) {
    crate::support::drag(w, from, by);
    w.rest();
}

fn close_to(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1.5
}

/// Whether a part of the window lies over another: they share more than a line.
fn overlap(a: Rect, b: Rect) -> bool {
    a.intersect(b).width() > 1.0 && a.intersect(b).height() > 1.0
}

/// Size & Position docked at `side` of a drawing of 1,280 by 900 points.
fn docked_at(side: &str) -> Window {
    let mut w = edit_window(SIZE);
    dock(&mut w, "size_position", side);
    w
}
