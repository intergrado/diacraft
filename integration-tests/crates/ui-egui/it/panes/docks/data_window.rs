//! The External Data window in the docks: below the drawing at first, at every side by its title, its menu and the command, and back where it was after it floated.

use egui::{Rect, vec2};
use serde_json::{Value, json};

use super::{SIDES, SIZE, click_on, dock, drawing, drawn, hold, inside_the_edge, let_go, panes_at, rect_of, state};
use crate::edit::text::editing::{at, shape_ids};
use crate::panes::external_data;
use crate::support::{Rest, Window, button, elements_named, move_to, run_command};

fn data_window() -> Window {
    let mut w = external_data::window_on(external_data::drawing(vec![external_data::parts()]), SIZE);
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    run_command(&mut w, "window.externalData", json!({"shown": true}));
    w
}

fn place(w: &Window) -> Value {
    state(w, "externalData")["dock"].clone()
}

#[test]
fn the_data_window_docks_at_every_side_with_its_rows() {
    let mut w = data_window();
    assert_eq!((panes_at(&w, "bottom"), place(&w)), (json!([["external_data"]]), json!("bottom")));
    for side in SIDES {
        dock(&mut w, "external_data", side);
        assert_eq!((panes_at(&w, side), place(&w)), (json!([["external_data"]]), json!(side)));
        let whole = rect_of(&w, if side == "bottom" { "externaldata" } else { "pane.external_data" });
        let lines: Vec<Rect> = elements_named(&w, "externaldata.line.").into_iter().map(|(_, rect, _)| rect).collect();
        assert_eq!(lines.len(), 3, "{side}");
        assert!(lines.iter().all(|line| whole.expand(1.0).contains(line.center())), "{side}: {lines:?} in {whole:?}");
        assert!(drawing(&w).intersect(whole).width() <= 1.0 || drawing(&w).intersect(whole).height() <= 1.0, "{side}");
        // It is closed and shown again there.
        run_command(&mut w, "window.externalData", json!({}));
        assert!(!drawn(&w, "externaldata"), "{side}");
        run_command(&mut w, "window.externalData", json!({}));
        assert_eq!(place(&w), json!(side), "shown again where it was");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// Its title below the drawing is dragged as every title, and Float Window with Dock Window brings it back below.
#[test]
fn the_data_window_is_dragged_by_its_title_and_goes_back_below() {
    let mut w = data_window();
    let to = inside_the_edge(&w, "left", 10.0);
    hold(&mut w, "externaldata.title", to);
    assert_eq!(panes_at(&w, "left"), json!([["external_data"]]));
    let_go(&mut w, to);
    assert_eq!(place(&w), json!("left"));
    click_on(&mut w, "pane.external_data.menu");
    click_on(&mut w, "externaldata.menu.bottom");
    assert_eq!(panes_at(&w, "bottom"), json!([["external_data"]]));
    click_on(&mut w, "externaldata.menu");
    click_on(&mut w, "externaldata.menu.float");
    assert_eq!(state(&w, "paneFloating")[0]["pane"], "external_data");
    click_on(&mut w, "pane.external_data.menu");
    click_on(&mut w, "pane.menu.dock");
    assert_eq!(panes_at(&w, "bottom"), json!([["external_data"]]), "where it was docked last");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Two panes below the drawing share its width, and the data window keeps its strip, its rows and its names.
#[test]
fn the_data_window_shares_the_dock_below_the_drawing() {
    let mut w = data_window();
    dock(&mut w, "size_position", "bottom");
    let (data, pane) = (rect_of(&w, "externaldata"), rect_of(&w, "pane.size_position"));
    assert!(data.right() <= pane.left() + 0.5 && (data.top() - pane.top()).abs() < 1.0, "{data:?} {pane:?}");
    for part in ["close", "menu", "title"] {
        assert!(data.contains_rect(rect_of(&w, &format!("externaldata.{part}"))), "{part}");
    }
    assert_eq!(elements_named(&w, "externaldata.line.").len(), 3);
}

/// Rows let go on the window itself while it lies over the drawing make nothing on the page under it.
#[test]
fn rows_let_go_on_the_floating_window_go_to_no_page() {
    let mut w = data_window();
    let page = at(&w, 5.0, 4.0);
    let ask = json!({"pane": "external_data", "floating": true, "x": page.x - 200.0, "y": page.y - 150.0, "width": 400, "height": 300});
    run_command(&mut w, "window.paneFloat", ask);
    let (from, to) = (rect_of(&w, "externaldata.line.1").center(), rect_of(&w, "externaldata.line.3").center() + vec2(0.0, 40.0));
    assert!(rect_of(&w, "pane.external_data").contains(to) && drawing(&w).contains(to));
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    button(&mut w, from, true);
    for step in 1..=5 {
        move_to(&mut w, from + (to - from) * (step as f32 / 5.0));
    }
    assert_eq!(state(&w, "externalData")["drag"]["over"], "none");
    button(&mut w, to, false);
    w.rest();
    assert!(shape_ids(&w).is_empty(), "nothing was made on the page under the window");
}
