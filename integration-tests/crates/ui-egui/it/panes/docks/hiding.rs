//! A pane that hides by itself: the strip with its title, when it opens over the drawing and when it folds, by the window's clock.

use std::time::Duration;

use egui::{Pos2, Rect, ViewportId};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use super::{SIDES, SIZE, click_on, close_to, dock, docked_at, drawing, drawn, open, overlap, panes_at, rect_of, refused, room, state};
use crate::edit::text::editing::edit_window;
use crate::support::{Rest, Window, click, move_to, run_command};

fn hide(w: &mut Window, pane: &str) {
    run_command(w, "window.paneAutoHide", json!({"pane": pane, "on": true}));
}

/// Lets `ms` of the window's time pass, and draws what comes of it.
fn pass(w: &mut Window, ms: u64) {
    w.advance(Duration::from_millis(ms));
    for _ in 0..3 {
        w.step();
    }
}

fn point_at(w: &mut Window, at: Pos2) {
    for _ in 0..3 {
        move_to(w, at);
    }
}

fn unfolded(w: &Window) -> Value {
    state(w, "paneUnfolded")
}

/// Pan & Zoom docked at `side` with AutoHide, and a point of the drawing that is far from it, whether it is open or not.
fn hidden_at(side: &str) -> (Window, Pos2) {
    let mut w = edit_window(SIZE);
    dock(&mut w, "pan_zoom", side);
    hide(&mut w, "pan_zoom");
    let area = drawing(&w);
    let far = area.center() + (area.center() - rect_of(&w, "panes.strip.pan_zoom").center()) * 0.6;
    let far = area.shrink(30.0).clamp(far);
    point_at(&mut w, far);
    (w, far)
}

/// At each side. The page stays where it is, and the open pane lies over it, never over the ribbon or the status bar.
#[test]
fn a_pane_opens_from_its_strip_and_folds_when_the_pointer_has_left() {
    for side in SIDES {
        let (mut w, far) = hidden_at(side);
        let (room, page, strip) = (room(&w), drawing(&w), rect_of(&w, "panes.strip.pan_zoom"));
        let thick = if matches!(side, "left" | "right") { strip.width() } else { strip.height() };
        assert!((thick - 34.0).abs() < 0.6, "{side}: {strip:?}");
        assert!(!overlap(strip, page) && !drawn(&w, "pane.pan_zoom"), "{side}");
        point_at(&mut w, strip.center());
        pass(&mut w, 200);
        assert_eq!(unfolded(&w), Value::Null, "{side}: 0.2 s");
        pass(&mut w, 200);
        assert_eq!(unfolded(&w), json!("pan_zoom"), "{side}: 0.4 s");
        w.rest();
        let pane = rect_of(&w, "pane.pan_zoom");
        assert_eq!(drawing(&w), page, "{side}: the page did not move");
        assert!(overlap(pane, page) && !overlap(pane, strip), "{side}: over the drawing beside its strip: {pane:?} {strip:?}");
        assert!(room.expand(0.5).contains_rect(pane), "{side}: {pane:?} in {room:?}");
        // In the pane the time does not count.
        point_at(&mut w, pane.center());
        pass(&mut w, 5000);
        assert_eq!(unfolded(&w), json!("pan_zoom"), "{side}");
        point_at(&mut w, far);
        pass(&mut w, 600);
        assert_eq!(unfolded(&w), json!("pan_zoom"), "{side}: 0.6 s after the pointer left");
        pass(&mut w, 200);
        assert_eq!(unfolded(&w), Value::Null, "{side}: 0.8 s");
        w.rest();
        assert!(!drawn(&w, "pane.pan_zoom"), "{side}");
        // A click opens it at once.
        click(&mut w, strip.center());
        assert_eq!(unfolded(&w), json!("pan_zoom"), "{side}: a click");
        point_at(&mut w, far);
        pass(&mut w, 800);
        assert_eq!(unfolded(&w), Value::Null, "{side}: it folds in the same way");
        // AutoHide off: docked as before.
        run_command(&mut w, "window.paneAutoHide", json!({"pane": "pan_zoom"}));
        assert!(drawn(&w, "pane.pan_zoom") && !drawn(&w, "panes.strip.pan_zoom"), "{side}");
        assert_eq!(panes_at(&w, side), json!([["pan_zoom"]]));
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// The row AutoHide has a check mark, folds the pane and brings it back. For a pane that floats it is gray.
#[test]
fn the_row_of_the_menu_turns_it_on_and_off() {
    let mut w = docked_at("right");
    let wide = rect_of(&w, "pane.size_position").width();
    click_on(&mut w, "pane.size_position.menu");
    assert!(w.state().element("pane.menu.autohide").unwrap().enabled);
    click_on(&mut w, "pane.menu.autohide");
    assert_eq!(state(&w, "paneAutoHide"), json!(["size_position"]));
    assert!(!drawn(&w, "pane.size_position"));
    w.get_by_label("Show Size & Position");
    click_on(&mut w, "panes.strip.size_position");
    assert!(close_to(rect_of(&w, "pane.size_position").width(), wide), "as wide as it was docked");
    click_on(&mut w, "pane.size_position.menu");
    click_on(&mut w, "pane.menu.autohide");
    assert_eq!(state(&w, "paneAutoHide"), json!([]));
    assert!(close_to(rect_of(&w, "pane.size_position").width(), wide) && !drawn(&w, "panes.unfolded"));
    run_command(&mut w, "window.paneFloat", json!({"pane": "size_position", "floating": true}));
    click_on(&mut w, "pane.size_position.menu");
    assert!(!w.state().element("pane.menu.autohide").unwrap().enabled, "gray for a floating pane");
    let said = refused(&mut w, "window.paneAutoHide", json!({"pane": "size_position", "on": true}));
    assert!(said.contains("is not docked"), "{said}");
    let said = refused(&mut w, "window.paneAutoHide", json!({"pane": "comments"}));
    assert!(said.contains("is not docked"), "{said}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Several folded panes of one side share the strip, each with a part and a title. One opens at a time, and the dock beside the strip stays.
#[test]
fn the_folded_panes_of_a_side_share_one_strip() {
    let mut w = edit_window(SIZE);
    for pane in ["size_position", "pan_zoom", "shape_data"] {
        open(&mut w, pane);
    }
    for pane in ["size_position", "pan_zoom"] {
        hide(&mut w, pane);
    }
    let (strip, dock) = (rect_of(&w, "panes.strip.right"), rect_of(&w, "pane.shape_data"));
    assert!(strip.right() <= dock.left() + 1.0 && close_to(strip.height(), dock.height()), "the strip lies next to the drawing: {strip:?} {dock:?}");
    let parts = ["size_position", "pan_zoom"].map(|p| rect_of(&w, &format!("panes.strip.{p}")));
    assert!(close_to(parts[0].height(), parts[1].height()) && close_to(parts[0].bottom(), parts[1].top()), "{parts:?}");
    click(&mut w, parts[0].center());
    w.rest();
    assert_eq!(unfolded(&w), json!("size_position"));
    assert!(!overlap(rect_of(&w, "pane.size_position"), dock), "over the drawing and not over the dock");
    point_at(&mut w, parts[1].center());
    pass(&mut w, 400);
    assert_eq!(unfolded(&w), json!("pan_zoom"), "the other in its place");
    let shares = state(&w, "paneShares");
    assert_eq!(shares, json!([0.0, 0.0, 1.0]), "the dock is the one that stands");
}

/// Panes in tabs fold and open together.
#[test]
fn a_space_with_tabs_folds_as_one() {
    let mut w = docked_at("left");
    open(&mut w, "pan_zoom");
    run_command(&mut w, "window.paneDock", json!({"pane": "pan_zoom", "with": "size_position"}));
    hide(&mut w, "size_position");
    assert_eq!(state(&w, "paneAutoHide"), json!(["size_position", "pan_zoom"]));
    click_on(&mut w, "panes.strip.pan_zoom");
    assert!(drawn(&w, "pane.pan_zoom") && drawn(&w, "pane.tab.size_position"));
    click_on(&mut w, "pane.tab.size_position");
    w.rest();
    assert!(drawn(&w, "pane.size.x") && drawn(&w, "panes.strip.size_position"), "the strip has the title of the tab on top");
}

/// A still window asks for no frame, whether the pane is folded, open or in the middle of its time with nothing moving.
#[test]
fn a_still_frame_costs_nothing() {
    let delay = |w: &Window| w.output().viewport_output.get(&ViewportId::ROOT).map(|v| v.repaint_delay).unwrap();
    let (mut w, _) = hidden_at("right");
    w.rest();
    w.step();
    assert_eq!(delay(&w), Duration::MAX, "folded");
    let strip = rect_of(&w, "panes.strip.pan_zoom").center();
    click(&mut w, strip);
    w.rest();
    let pane: Rect = rect_of(&w, "pane.pan_zoom");
    // Its lower part, where nothing has a tip.
    point_at(&mut w, pane.center_bottom() - egui::vec2(0.0, 30.0));
    // The picture of the page in it is drawn again once the drawing has stood still.
    pass(&mut w, 400);
    w.rest();
    w.step();
    assert_eq!(delay(&w), Duration::MAX, "open, with the pointer in it");
}
