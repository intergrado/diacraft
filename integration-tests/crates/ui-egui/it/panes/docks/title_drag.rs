//! A pane moved by its title: it stands in its place at the side where the pointer is before it is let go, floats elsewhere, and Escape puts it back.

use egui::{Key, Modifiers, Rect, pos2, vec2};
use serde_json::{Value, json};

use super::{SIDES, SIZE, close_to, dock, docked_at, drawing, drawn, hold, inside_the_edge, let_go, open, panes_at, rect_of, room, state};
use crate::edit::text::editing::{edit_window, key};
use crate::support::{Rest, Window, click, move_to, run_command};

fn floating(w: &Window) -> Vec<String> {
    state(w, "paneFloating").as_array().unwrap().iter().map(|f| f["pane"].as_str().unwrap().to_owned()).collect()
}

/// Everything the window says of where the panes stand.
fn arrangement(w: &Window) -> Value {
    json!([state(w, "paneDocks"), state(w, "paneFloating"), state(w, "shapesDock"), state(w, "shapesFloating"), state(w, "paneAutoHide")])
}

/// Held 10 points inside an edge the pane stands docked there, at its whole size, and the page has moved. Escape puts it back at the right, and let go there it stays.
#[test]
fn a_pane_stands_in_its_place_before_it_is_let_go() {
    for side in ["left", "top", "bottom"] {
        let mut w = edit_window(SIZE);
        open(&mut w, "shape_data");
        let (before, page, room) = (arrangement(&w), drawing(&w), room(&w));
        for escape in [true, false] {
            let to = inside_the_edge(&w, side, 10.0);
            hold(&mut w, "pane.shape_data.title", to);
            assert_eq!(panes_at(&w, side), json!([["shape_data"]]), "{side}: docked while it is held");
            assert_eq!(state(&w, "paneDrag"), json!({"pane": "shape_data", "side": side}));
            assert!(drawn(&w, "panes.held"), "{side}: marked");
            let pane = rect_of(&w, "pane.shape_data");
            if side == "left" {
                assert!(close_to(pane.top(), room.top()) && close_to(pane.bottom(), room.bottom()), "the full height: {pane:?} of {room:?}");
                assert!(drawing(&w).left() >= pane.right() - 1.0 && drawing(&w).left() > page.left() + 150.0, "the page gave way");
            } else {
                assert!(close_to(pane.left(), page.left()) && close_to(pane.right(), room.right()), "{side}, the whole width: {pane:?}");
                assert!(drawing(&w).height() < page.height() - 80.0, "{side}: the page gave way");
            }
            if escape {
                key(&mut w, Key::Escape, Modifiers::NONE);
                assert_eq!(arrangement(&w), before, "{side}: Escape puts it back");
                assert_eq!(state(&w, "paneDrag"), Value::Null);
                // The button is still down: the pointer moves nothing any more.
                move_to(&mut w, to + vec2(200.0, 60.0));
                let_go(&mut w, to + vec2(200.0, 60.0));
                assert_eq!(arrangement(&w), before, "{side}: the drag is over");
            } else {
                let_go(&mut w, to);
                assert_eq!(panes_at(&w, side), json!([["shape_data"]]), "{side}: docked there");
                assert!(!drawn(&w, "panes.held") && state(&w, "paneDrag").is_null());
            }
        }
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// 1 point inside an edge, beyond it, over the ribbon and in the middle of the drawing the pane floats, whole inside the window.
#[test]
fn elsewhere_a_pane_floats_under_the_pointer() {
    let mut w = docked_at("right");
    let area = drawing(&w);
    let over_the_ribbon = pos2(area.center().x, area.top() - 40.0);
    let places =
        [area.center(), inside_the_edge(&w, "left", 1.0), inside_the_edge(&w, "top", 1.0), over_the_ribbon, pos2(1279.0, 3.0), pos2(500.0, 899.0)];
    for to in places {
        run_command(&mut w, "window.paneDock", json!({"pane": "size_position", "side": "right"}));
        hold(&mut w, "pane.size_position.title", to);
        assert_eq!(floating(&w), ["size_position"], "{to:?}");
        assert_eq!(state(&w, "paneDrag"), json!({"pane": "size_position", "side": null}), "{to:?}");
        let_go(&mut w, to);
        assert_eq!(floating(&w), ["size_position"], "{to:?}");
        let pane = rect_of(&w, "pane.size_position");
        assert!(w.ctx.content_rect().expand(0.5).contains_rect(pane), "{to:?}: {pane:?}");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// A pane that follows the pointer from edge to edge docks at each and floats between them. The edges are those of the drawing without the pane.
#[test]
fn a_held_pane_goes_from_edge_to_edge() {
    let mut w = edit_window(SIZE);
    run_command(&mut w, "window.paneFloat", json!({"pane": "size_position", "floating": true, "x": 500, "y": 300, "width": 260, "height": 300}));
    let free = drawing(&w);
    hold(&mut w, "pane.size_position.title", free.center());
    for (round, side) in ["left", "bottom", "right", "top", "left"].into_iter().enumerate() {
        let to = match side {
            "left" => pos2(free.left() + 10.0, free.center().y),
            "right" => pos2(w.ctx.content_rect().right() - 10.0, free.center().y),
            "top" => pos2(free.center().x, free.top() + 10.0),
            _ => pos2(free.center().x, free.bottom() - 10.0),
        };
        for _ in 0..3 {
            move_to(&mut w, to);
        }
        assert_eq!(panes_at(&w, side), json!([["size_position"]]), "round {round}");
        // It stays while the pointer rests there, though the drawing's edge has moved away from it.
        for _ in 0..5 {
            w.step();
        }
        assert_eq!(panes_at(&w, side), json!([["size_position"]]), "round {round}");
        for _ in 0..3 {
            move_to(&mut w, free.center());
        }
        assert_eq!(floating(&w), ["size_position"], "round {round}");
        let (now, pane) = (drawing(&w), rect_of(&w, "pane.size_position"));
        assert!((now.size() - free.size()).length() < 2.0, "round {round}: the page is back: {now:?} {free:?}");
        assert!(pane.contains(free.center()) && (pane.size() - vec2(260.0, 300.0)).length() < 2.0, "round {round}: at the size it floated: {pane:?}");
    }
    let_go(&mut w, free.center());
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_pane_let_go_over_the_drawing_docks_again_at_its_home() {
    let edges = ["top", "left", "bottom"];
    let sides = edges.map(|edge| {
        let mut w = docked_at("right");
        let middle = drawing(&w).center();
        let strip = inside_the_edge(&w, edge, 10.0);
        hold(&mut w, "pane.size_position.title", strip);
        assert_eq!(panes_at(&w, edge), json!([["size_position"]]), "held at the {edge}");
        move_to(&mut w, middle);
        let_go(&mut w, middle);
        assert_eq!(floating(&w), ["size_position"], "let go after crossing the {edge}");

        double_click_title(&mut w, "pane.size_position.title");
        SIDES.into_iter().find(|side| panes_at(&w, side) == json!([["size_position"]])).expect("the double-click docks the pane")
    });
    assert_eq!(sides, ["right"; 3], "where the pane docks again after crossing {edges:?}");
}

#[test]
fn a_pane_docks_again_at_the_edge_where_it_was_let_go() {
    let mut w = docked_at("right");
    let top = inside_the_edge(&w, "top", 10.0);
    hold(&mut w, "pane.size_position.title", top);
    let_go(&mut w, top);
    assert_eq!(panes_at(&w, "top"), json!([["size_position"]]));

    let middle = drawing(&w).center();
    hold(&mut w, "pane.size_position.title", middle);
    let_go(&mut w, middle);
    assert_eq!(floating(&w), ["size_position"]);
    double_click_title(&mut w, "pane.size_position.title");
    assert_eq!(panes_at(&w, "top"), json!([["size_position"]]));
}

#[test]
fn a_pane_that_starts_floating_keeps_its_home_after_crossing_an_edge() {
    let mut w = docked_at("left");
    run_command(&mut w, "window.paneFloat", json!({"pane": "size_position", "floating": true, "x": 500, "y": 300}));
    assert_eq!(floating(&w), ["size_position"]);
    let middle = drawing(&w).center();
    let top = inside_the_edge(&w, "top", 10.0);
    hold(&mut w, "pane.size_position.title", top);
    assert_eq!(panes_at(&w, "top"), json!([["size_position"]]));
    move_to(&mut w, middle);
    let_go(&mut w, middle);
    assert_eq!(floating(&w), ["size_position"]);
    double_click_title(&mut w, "pane.size_position.title");
    assert_eq!(panes_at(&w, "left"), json!([["size_position"]]));
}

#[test]
fn the_shapes_window_let_go_over_the_drawing_docks_again_at_its_home() {
    let mut w = edit_window(SIZE);
    assert_eq!(state(&w, "shapesDock"), json!("left"));
    assert_eq!(state(&w, "shapesFloating"), json!(false));
    let middle = drawing(&w).center();
    let right = inside_the_edge(&w, "right", 10.0);
    hold(&mut w, "shapes.title", right);
    assert_eq!(state(&w, "shapesDock"), json!("right"));
    assert_eq!(state(&w, "shapesFloating"), json!(false));
    move_to(&mut w, middle);
    let_go(&mut w, middle);
    assert_eq!(state(&w, "shapesFloating"), json!(true));
    double_click_title(&mut w, "shapes.title");
    assert_eq!(state(&w, "shapesFloating"), json!(false));
    assert_eq!(state(&w, "shapesDock"), json!("left"));
}

fn double_click_title(w: &mut Window, name: &str) {
    // Let more than half a second of frames pass between the drag and the double-click.
    for _ in 0..40 {
        w.step();
    }
    let title = rect_of(w, name).center();
    for _ in 0..2 {
        click(w, title);
    }
    w.rest();
}

/// Dropped on another pane, on its title or its body, a pane does not join it.
#[test]
fn a_pane_let_go_on_another_one_makes_no_tabs() {
    for on in ["pane.pan_zoom.title", "pane.pan_zoom"] {
        for from in ["left", "top"] {
            let mut w = docked_at(from);
            open(&mut w, "pan_zoom");
            let to = rect_of(&w, on).center();
            hold(&mut w, "pane.size_position.title", to);
            let_go(&mut w, to);
            assert_eq!(panes_at(&w, "right"), json!([["pan_zoom"]]), "{on} from {from}");
            assert_eq!(floating(&w), ["size_position"], "{on} from {from}");
            assert!(!drawn(&w, "pane.tab.pan_zoom"));
        }
    }
}

/// Let go over its own dock, a pane stays where it was, and at the edge beside it too.
#[test]
fn a_pane_let_go_at_home_stays() {
    let mut w = docked_at("right");
    open(&mut w, "pan_zoom");
    let before = arrangement(&w);
    let edge = inside_the_edge(&w, "right", 10.0);
    for to in [rect_of(&w, "pane.pan_zoom").center(), rect_of(&w, "pane.pan_zoom.title").center(), edge] {
        hold(&mut w, "pane.size_position.title", to);
        let_go(&mut w, to);
        assert_eq!(arrangement(&w), before, "{to:?}");
    }
}

/// Escape brings back tabs, the order and the shares of the spaces, and the place of a pane that floated.
#[test]
fn escape_puts_back_tabs_shares_and_places() {
    let mut w = docked_at("right");
    for pane in ["pan_zoom", "drawing_explorer"] {
        open(&mut w, pane);
    }
    run_command(&mut w, "window.paneDock", json!({"pane": "pan_zoom", "with": "size_position"}));
    let line = rect_of(&w, "panes.border.0").center();
    super::drag_line(&mut w, line, vec2(0.0, 90.0));
    let before = arrangement(&w);
    let to = inside_the_edge(&w, "top", 12.0);
    hold(&mut w, "pane.pan_zoom.title", to);
    assert_ne!(arrangement(&w), before);
    key(&mut w, Key::Escape, Modifiers::NONE);
    let_go(&mut w, to);
    assert_eq!(arrangement(&w), before);
    // A pane that floated.
    run_command(&mut w, "window.paneFloat", json!({"pane": "drawing_explorer", "floating": true, "x": 500, "y": 300, "width": 260, "height": 300}));
    let before = arrangement(&w);
    let to = inside_the_edge(&w, "left", 12.0);
    hold(&mut w, "pane.drawing_explorer.title", to);
    assert_eq!(panes_at(&w, "left"), json!([["drawing_explorer"]]));
    key(&mut w, Key::Escape, Modifiers::NONE);
    let_go(&mut w, to);
    assert_eq!(arrangement(&w), before);
    // Escape was the drag's: the selection is another matter.
    assert_eq!(w.state().ui_panics(), 0);
}

/// An upright title floats its pane too, and the pointer then holds the header over the pane.
#[test]
fn an_upright_title_is_dragged_as_well() {
    for side in ["left", "top", "bottom"] {
        let mut w = docked_at(side);
        let to = drawing(&w).center() + vec2(60.0, 0.0);
        hold(&mut w, "pane.size_position.title", to);
        assert_eq!(floating(&w), ["size_position"], "{side}");
        let title = rect_of(&w, "pane.size_position.title");
        assert!(title.expand(2.0).contains(to), "{side}: held by its title: {title:?} {to:?}");
        let_go(&mut w, to);
        // A double-click docks it where it was.
        let title = rect_of(&w, "pane.size_position.title").center();
        for _ in 0..2 {
            crate::support::click(&mut w, title);
        }
        w.rest();
        assert_eq!(panes_at(&w, side), json!([["size_position"]]), "{side}");
    }
}

/// Help docks at every side by its title and by the command, and never floats: away from an edge it stands where it was.
#[test]
fn help_docks_at_every_side_and_does_not_float() {
    let mut w = edit_window(SIZE);
    run_command(&mut w, "window.help", json!({}));
    for side in SIDES {
        dock(&mut w, "help", side);
        assert_eq!(panes_at(&w, side), json!([["help"]]));
        assert!(drawn(&w, "pane.help.title"), "{side}");
    }
    dock(&mut w, "help", "right");
    let to = inside_the_edge(&w, "left", 10.0);
    hold(&mut w, "pane.help.title", to);
    assert_eq!(panes_at(&w, "left"), json!([["help"]]));
    let middle = drawing(&w).center();
    move_to(&mut w, middle);
    move_to(&mut w, middle);
    assert_eq!((panes_at(&w, "right"), floating(&w).len()), (json!([["help"]]), 0), "back where it was");
    let_go(&mut w, middle);
    assert_eq!((panes_at(&w, "right"), floating(&w).len()), (json!([["help"]]), 0));
    assert_eq!(w.state().ui_panics(), 0);
}

/// A program that closes the pane under the pointer, opens another drawing or opens the File view ends nothing in a crash.
#[test]
fn what_a_program_does_meanwhile_breaks_nothing() {
    type Act = (&'static str, Value);
    let acts: [Act; 4] = [
        ("window.pane", json!({"pane": "size_position", "shown": false})),
        ("window.pane", json!({"pane": "comments", "shown": true})),
        ("file.new", json!({})),
        ("window.backstage", json!({"page": "info"})),
    ];
    for (id, params) in acts {
        for escape in [true, false] {
            let mut w = docked_at("right");
            let to = inside_the_edge(&w, "top", 10.0);
            hold(&mut w, "pane.size_position.title", to);
            run_command(&mut w, id, params.clone());
            if escape {
                key(&mut w, Key::Escape, Modifiers::NONE);
            }
            move_to(&mut w, to + vec2(0.0, 200.0));
            let_go(&mut w, to + vec2(0.0, 200.0));
            assert_eq!(w.state().ui_panics(), 0, "{id} {params}, Escape {escape}");
            assert!(state(&w, "paneDrag").is_null(), "{id} {params}, Escape {escape}");
        }
    }
}

/// In place of the drawing a ShapeSheet has the edges at which a pane docks.
#[test]
fn a_pane_docks_beside_a_shapesheet_that_fills_the_drawing() {
    let mut w = docked_at("right");
    run_command(&mut w, "window.shapesheet", json!({}));
    run_command(&mut w, "window.sheetDock", json!({"at": "fill"}));
    let sheet: Rect = rect_of(&w, "sheet.area");
    let to = pos2(sheet.left() + 10.0, sheet.center().y);
    hold(&mut w, "pane.size_position.title", to);
    let_go(&mut w, to);
    assert_eq!(panes_at(&w, "left"), json!([["size_position"]]));
    assert!(rect_of(&w, "sheet.area").left() >= rect_of(&w, "pane.size_position").right() - 1.0);
}
