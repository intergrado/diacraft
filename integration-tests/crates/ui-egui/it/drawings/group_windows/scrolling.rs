//! The scroll bars, the keys that scroll and a drag at an edge in the window of a group: they go over the box round the members as they go over the page,
//! and the lower bar stands in a row without tabs.

use egui::{Rect, vec2};

use super::*;
use crate::support::{drag, press};

fn rect(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

/// What the drawing area shows, in inches of the page: the lower left corner and the upper right one.
fn seen(w: &Window) -> ((f64, f64), (f64, f64)) {
    let (view, area) = w.state().shown_view().expect("a page on view");
    view.visible(area)
}

/// How many points an inch is on the screen.
fn scale(w: &Window) -> f64 {
    f64::from(at(w, 2.0, 0.0).x - at(w, 1.0, 0.0).x)
}

#[track_caller]
fn same(found: f64, wanted: f64, what: &str) {
    assert!((found - wanted).abs() < 0.02, "{what}: {found} and not {wanted}");
}

/// The first press of an arrow of a bar, or of an arrow key, moves the view that is fitted to the members by 64 points and does not jump to the page.
#[test]
fn a_press_of_an_arrow_moves_the_fitted_view_by_64_points() {
    type Press = fn(&mut Window);
    let ways: [(&str, Press, (f64, f64)); 4] = [
        ("the upper arrow", |w| press(w, "canvas.scroll.y.less"), (0.0, 1.0)),
        ("the right arrow", |w| press(w, "canvas.scroll.x.more"), (1.0, 0.0)),
        ("the key up", |w| key(w, Key::ArrowUp, Modifiers::NONE), (0.0, 1.0)),
        ("the key left", |w| key(w, Key::ArrowLeft, Modifiers::NONE), (-1.0, 0.0)),
    ];
    for (what, act, (right, up)) in ways {
        let mut p = Plan::opened();
        let (was, zoom, inches) = (seen(&p.w).0, front(&p.w)["zoomPercent"].clone(), 64.0 / scale(&p.w));
        act(&mut p.w);
        let now = seen(&p.w).0;
        same(now.0, was.0 + right * inches, what);
        same(now.1, was.1 + up * inches, what);
        assert_eq!(front(&p.w)["zoomPercent"], zoom, "{what}");
    }
}

/// The range is the box round the members, 3 by 1 in from (1.5, 2.5), with a width beside it and never less than half a view.
#[test]
fn the_bars_go_over_the_box_round_the_members() {
    let mut p = Plan::opened();
    run_command(&mut p.w, "view.zoom", json!({"percent": 400}));
    let drag_thumb = |p: &mut Plan, bar: &str, by| {
        let thumb = rect(&p.w, &format!("canvas.scroll.{bar}.thumb")).center();
        drag(&mut p.w, thumb, by);
        p.w.rest();
    };
    drag_thumb(&mut p, "x", vec2(-4000.0, 0.0));
    same(seen(&p.w).0.0, 1.5 - 3.0, "the left end");
    drag_thumb(&mut p, "x", vec2(4000.0, 0.0));
    same(seen(&p.w).1.0, 4.5 + 3.0, "the right end");
    let half = (seen(&p.w).1.1 - seen(&p.w).0.1) / 2.0;
    drag_thumb(&mut p, "y", vec2(0.0, 4000.0));
    same(seen(&p.w).0.1, 2.5 - half.max(0.75), "the lower end");
}

/// Home goes to the upper left corner of the box and End to its lower left one, each with the room that the fit leaves.
#[test]
fn home_and_end_go_to_the_corners_of_the_box() {
    let mut p = Plan::opened();
    run_command(&mut p.w, "view.zoom", json!({"percent": 400}));
    let canvas = rect(&p.w, "canvas");
    key(&mut p.w, Key::Home, Modifiers::NONE);
    let corner = at(&p.w, 1.5, 3.5) - canvas.left_top();
    assert!((0.0..60.0).contains(&corner.x) && (0.0..60.0).contains(&corner.y), "{corner:?}");
    key(&mut p.w, Key::End, Modifiers::NONE);
    let corner = at(&p.w, 1.5, 2.5) - canvas.left_bottom();
    assert!((0.0..60.0).contains(&corner.x) && (-60.0..0.0).contains(&corner.y), "{corner:?}");
}

/// The lower bar stands under the drawing in a row that holds no tab, no All menu and no button that adds a page, in front and in a window behind beside others.
#[test]
fn the_lower_bar_stands_in_a_row_without_tabs() {
    let mut p = Plan::opened();
    let (canvas, bar) = (rect(&p.w, "canvas"), rect(&p.w, "canvas.scroll.x"));
    assert!(bar.top() >= canvas.bottom() && bar.right() <= SIZE[0], "{bar:?} under {canvas:?}");
    let of_tabs = |w: &Window| elements_named(w, "page-tab").len();
    assert_eq!(of_tabs(&p.w), 0, "{:?}", elements_named(&p.w, "page-tab"));
    let of_the_group = active(&p.w);
    run_command(&mut p.w, "window.arrangeAll", json!({}));
    assert_eq!(of_tabs(&p.w), 0, "in its tile");
    assert!(p.w.state().element("canvas.scroll.x").is_some());
    show(&mut p.w, 1);
    assert!(of_tabs(&p.w) > 0, "the window of the page has its tabs");
    assert!(elements_named(&p.w, &format!("tile.{of_the_group}.page-tab")).is_empty(), "and the window of the group behind it has none");
    assert_eq!(p.w.state().ui_panics(), 0);
}
