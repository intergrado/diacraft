//! A pane at each side of the drawing: where it stands, what the drawing keeps, several in one dock, the borders between them and what the commands say.

use egui::{Key, Modifiers, Rect, vec2};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use super::{SIDES, SIZE, click_on, close_to, dock, docked_at, drag_line, drawing, drawn, open, overlap, panes_at, rect_of, refused, room, state};
use crate::edit::text::editing::{at, click_at, drag_tile_to, edit_window, key, shape_ids};
use crate::support::{Rest, Window, click, elements_named, run_command};

/// Over the full height at the left and the right, across the whole width at the top and the bottom, and the page beside it.
#[test]
fn a_pane_docks_at_each_side_and_the_drawing_has_the_rest() {
    for side in SIDES {
        let mut w = edit_window(SIZE);
        let (free, room) = (drawing(&w), room(&w));
        dock(&mut w, "size_position", side);
        assert_eq!(panes_at(&w, side), json!([["size_position"]]), "{side}");
        let (pane, page) = (rect_of(&w, "pane.size_position"), drawing(&w));
        assert!(!overlap(pane, page), "{side}: {pane:?} {page:?}");
        match side {
            "left" | "right" => {
                assert!(close_to(pane.top(), room.top()) && close_to(pane.bottom(), room.bottom()), "{side}, the full height: {pane:?} of {room:?}");
                assert!(close_to(page.width(), free.width() - pane.width()), "{side}: the page gives way: {page:?}");
            }
            _ => {
                assert!(
                    close_to(pane.left(), free.left()) && close_to(pane.right(), room.right()),
                    "{side}, the whole width: {pane:?} beside {free:?}"
                );
                assert!(close_to(page.height(), free.height() - pane.height()), "{side}: the page gives way: {page:?}");
            }
        }
        let beyond = match side {
            "left" => pane.right() <= page.left() + 1.0,
            "right" => pane.left() >= page.right() - 1.0,
            "top" => pane.bottom() <= page.top() + 1.0,
            _ => pane.top() >= page.bottom() - 1.0,
        };
        assert!(beyond, "{side}: {pane:?} {page:?}");
        assert_eq!(state(&w, "panes"), if side == "right" { json!([["size_position"]]) } else { json!([]) }, "`panes` is the dock at the right");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// The title stands upright along the left edge at the left, the top and the bottom, as the External Data window has it below, and over the pane at the right.
#[test]
fn the_title_stands_upright_everywhere_but_at_the_right() {
    for side in SIDES {
        let w = docked_at(side);
        let (pane, title) = (rect_of(&w, "pane.size_position"), rect_of(&w, "pane.size_position.title"));
        assert!(close_to(title.left(), pane.left()), "{side}: at the left edge: {title:?} in {pane:?}");
        if side == "right" {
            assert!(title.width() > title.height() && close_to(title.top(), pane.top()), "{title:?}");
        } else {
            assert!(title.height() > title.width() && close_to(title.bottom(), pane.bottom()), "{side}: {title:?} in {pane:?}");
        }
        for part in ["close", "menu"] {
            assert!(pane.contains_rect(rect_of(&w, &format!("pane.size_position.{part}"))), "{side}: {part}");
        }
        w.get_by_label("Size & Position");
    }
}

/// Two panes in tabs and three spaces in one dock: one above another beside the drawing, and side by side above and below it.
#[test]
fn a_dock_holds_tabs_and_three_spaces_at_every_side() {
    for side in SIDES {
        let mut w = edit_window(SIZE);
        dock(&mut w, "size_position", side);
        open(&mut w, "pan_zoom");
        run_command(&mut w, "window.paneDock", json!({"pane": "pan_zoom", "with": "size_position"}));
        dock(&mut w, "shape_data", side);
        dock(&mut w, "drawing_explorer", side);
        assert_eq!(panes_at(&w, side), json!([["size_position", "pan_zoom"], ["shape_data"], ["drawing_explorer"]]), "{side}");
        let [a, b, c] = ["pan_zoom", "shape_data", "drawing_explorer"].map(|p| rect_of(&w, &format!("pane.{p}")));
        if matches!(side, "left" | "right") {
            assert!(
                a.bottom() <= b.top() + 0.5 && b.bottom() <= c.top() + 0.5 && close_to(a.height(), b.height()) && close_to(b.height(), c.height()),
                "{side}"
            );
            assert!(close_to(a.left(), c.left()));
        } else {
            assert!(
                a.right() <= b.left() + 0.5 && b.right() <= c.left() + 0.5 && close_to(a.width(), b.width()) && close_to(b.width(), c.width()),
                "{side}"
            );
            assert!(close_to(a.top(), c.top()) && close_to(a.bottom(), c.bottom()));
        }
        // The tabs are along the bottom of their space, and a click brings one to the top.
        assert!(close_to(rect_of(&w, "pane.tab.size_position").bottom(), a.bottom()), "{side}");
        click_on(&mut w, "pane.tab.size_position");
        assert!(drawn(&w, "pane.size.x"), "{side}");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// The line between the spaces of a level dock is dragged across, moved with the Left and Right arrow keys and made equal by a double-click.
#[test]
fn the_border_between_two_spaces_side_by_side_moves_across() {
    let mut w = docked_at("top");
    dock(&mut w, "pan_zoom", "top");
    let widths = |w: &Window| [rect_of(w, "pane.size_position").width(), rect_of(w, "pane.pan_zoom").width()];
    let before = widths(&w);
    assert!(close_to(before[0], before[1]), "equal at first: {before:?}");
    let line = rect_of(&w, "panes.top.border.0").center();
    drag_line(&mut w, line, vec2(120.0, 0.0));
    let after = widths(&w);
    assert!(close_to(after[0], before[0] + 120.0) && close_to(after[1], before[1] - 120.0), "{before:?} {after:?}");
    let shares = state(&w, "paneDocks")["top"]["shares"].clone();
    assert!(shares[0].as_f64().unwrap() > shares[1].as_f64().unwrap(), "{shares}");
    let line = rect_of(&w, "panes.top.border.0").center();
    click(&mut w, line);
    w.rest();
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert!(close_to(widths(&w)[0], after[0] + 16.0), "{after:?} {:?}", widths(&w));
    key(&mut w, Key::ArrowLeft, Modifiers::NONE);
    key(&mut w, Key::ArrowUp, Modifiers::NONE);
    assert!(close_to(widths(&w)[0], after[0]), "Up and Down move nothing here");
    let line = rect_of(&w, "panes.top.border.0").center();
    click(&mut w, line);
    click(&mut w, line);
    w.rest();
    assert!(close_to(widths(&w)[0], before[0]), "{:?}", widths(&w));
}

/// The edge of each dock at the drawing is dragged, with the rulers and without them, and has a name for a screen reader.
#[test]
fn the_edge_of_each_dock_is_dragged() {
    for (side, inward, name) in [
        ("left", vec2(40.0, 0.0), "Resize the panes at the left"),
        ("right", vec2(-40.0, 0.0), "Resize the panes"),
        ("top", vec2(0.0, 40.0), "Resize the panes above the drawing"),
        ("bottom", vec2(0.0, -40.0), "Resize the panes below the drawing"),
    ] {
        for rulers in [true, false] {
            let mut w = docked_at(side);
            run_command(&mut w, "view.rulers", json!({"on": rulers}));
            w.get_by_label(name);
            let pane = rect_of(&w, "pane.size_position");
            // A little to the dock's own side of the line, where a person takes it.
            let edge = match side {
                "left" => pane.right_center(),
                "right" => pane.left_center(),
                "top" => pane.center_bottom(),
                _ => pane.center_top(),
            } - inward.normalized();
            drag_line(&mut w, edge, inward);
            let grown = rect_of(&w, "pane.size_position").size() - pane.size();
            assert!((grown - inward.abs()).length() <= 2.5, "{side}, rulers {rulers}: {grown:?}");
        }
    }
}

/// With the rulers off, the drawing's own half of the edge of a dock above it is the dock's too.
#[test]
fn the_drawing_leaves_the_edge_of_a_dock_above_it_to_the_dock() {
    let mut w = docked_at("top");
    for rulers in [true, false] {
        run_command(&mut w, "view.rulers", json!({"on": rulers}));
        let pane = rect_of(&w, "pane.size_position");
        drag_line(&mut w, pane.center_bottom() + vec2(0.0, 3.0), vec2(0.0, 20.0));
        let grown = rect_of(&w, "pane.size_position").height() - pane.height();
        assert!((grown - 20.0).abs() <= 4.0, "rulers {rulers}: {grown}");
    }
    assert!(w.state().session().document().unwrap().pages.get(0).unwrap().shapes.is_empty(), "and nothing was drawn");
}

/// One place says the order: the docks at the left and the right have the full height, and those above and below run between them, in whichever order they were opened.
#[test]
fn the_corners_are_the_same_in_any_order() {
    let names = ["size_position", "pan_zoom", "shape_data", "drawing_explorer"];
    let mut seen = Vec::new();
    for order in [[0, 1, 2, 3], [3, 2, 1, 0], [2, 0, 3, 1]] {
        let mut w = edit_window(SIZE);
        for at in order {
            dock(&mut w, names[at], SIDES[at]);
        }
        let all = names.map(|p| rect_of(&w, &format!("pane.{p}")));
        let [left, right, top, bottom] = all;
        let room = room(&w);
        assert!(close_to(left.height(), room.height()) && close_to(right.height(), room.height()), "{all:?}");
        for level in [top, bottom] {
            assert!(close_to(level.left(), left.right()) && close_to(level.right(), right.left()), "{all:?}");
        }
        let page = drawing(&w);
        assert!(page.width() > 250.0 && page.height() > 150.0, "the drawing keeps a place: {page:?}");
        assert!(all.iter().all(|pane| !overlap(*pane, page)), "{all:?} {page:?}");
        seen.push((all, page));
    }
    assert!(
        seen.iter()
            .all(|(all, page)| all.iter().zip(&seen[0].0).all(|(a, b)| (a.min - b.min).length() < 1.5) && (page.min - seen[0].1.min).length() < 1.5)
    );
}

/// What stands about the drawing goes by the room that is left: the page tabs, the rulers, a ShapeSheet in its three places, and the scroll bar.
#[test]
fn page_tabs_and_a_shapesheet_go_by_the_room_that_is_left() {
    for side in SIDES {
        let mut w = docked_at(side);
        for place in ["none", "below", "beside", "fill"] {
            if place != "none" {
                run_command(&mut w, "window.shapesheet", json!({}));
                run_command(&mut w, "window.sheetDock", json!({"at": place}));
            }
            let pane = rect_of(&w, "pane.size_position");
            let room = room(&w);
            assert!(room.expand(1.0).contains_rect(pane), "{side}, {place}: {pane:?} in {room:?}");
            for part in ["canvas", "sheet.area", "canvas.ruler.top", "canvas.ruler.left", "page-tabs.add"] {
                let Some(part_rect) = w.state().element(part).map(|e| e.rect) else { continue };
                assert!(!overlap(pane, part_rect), "{side}, {place}: {part} {part_rect:?} under {pane:?}");
            }
            if side == "bottom" && place != "fill" {
                assert!(rect_of(&w, "page-tabs.add").bottom() <= pane.top() + 1.0, "the pane is under the page tabs");
            }
        }
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// Two drawings side by side share what the docks leave.
#[test]
fn two_drawings_side_by_side_stand_between_the_docks() {
    let mut w = edit_window([1800.0, 1200.0]);
    run_command(&mut w, "window.newView", json!({}));
    for (pane, side) in ["size_position", "pan_zoom", "shape_data", "drawing_explorer"].into_iter().zip(SIDES) {
        dock(&mut w, pane, side);
    }
    run_command(&mut w, "window.arrangeAll", json!({}));
    let of_a_window = |name: &str| name.trim_start_matches("tile.").parse::<u64>().is_ok();
    let tiles: Vec<Rect> = elements_named(&w, "tile.").into_iter().filter(|(name, _, _)| of_a_window(name)).map(|(_, rect, _)| rect).collect();
    assert_eq!(tiles.len(), 2, "{tiles:?}");
    for pane in ["size_position", "pan_zoom", "shape_data", "drawing_explorer"] {
        let pane = rect_of(&w, &format!("pane.{pane}"));
        assert!(tiles.iter().all(|tile| !overlap(*tile, pane)), "{pane:?} {tiles:?}");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// A drop, a click and a drag on the page land where they are let go with a dock at every side.
#[test]
fn the_page_takes_the_pointer_between_the_docks() {
    let mut w = edit_window(SIZE);
    dock(&mut w, "size_position", "left");
    dock(&mut w, "pan_zoom", "top");
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 1);
    click_at(&mut w, 6.5, 5.0);
    assert!(w.state().selection().is_empty());
    click_at(&mut w, 4.0, 5.0);
    assert_eq!(w.state().selection(), ids);
    let on_page = at(&w, 4.0, 5.0);
    assert!(drawing(&w).contains(on_page));
}

/// The command goes where it is told, and without a side where the pane docked last.
#[test]
fn a_pane_goes_back_to_the_side_it_docked_at_last() {
    let mut w = docked_at("top");
    run_command(&mut w, "window.paneFloat", json!({"pane": "size_position", "floating": true}));
    run_command(&mut w, "window.paneFloat", json!({"pane": "size_position", "floating": false}));
    assert_eq!(panes_at(&w, "top"), json!([["size_position"]]));
    run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": false}));
    open(&mut w, "size_position");
    assert_eq!(panes_at(&w, "top"), json!([["size_position"]]));
    run_command(&mut w, "window.paneFloat", json!({"pane": "size_position", "floating": true}));
    run_command(&mut w, "window.paneDock", json!({"pane": "size_position"}));
    assert_eq!(panes_at(&w, "top"), json!([["size_position"]]));
    // A pane that was never moved opens at the right, as before.
    open(&mut w, "pan_zoom");
    assert_eq!(state(&w, "panes"), json!([["pan_zoom"]]));
    for (params, says) in [
        (json!({"pane": "size_position", "side": "middle"}), "the sides are left, right, top and bottom"),
        (json!({"pane": "size_position", "side": "left", "with": "pan_zoom"}), "one of them"),
        (json!({"pane": "shapes", "with": "pan_zoom"}), "shares its space with no pane"),
        (json!({"pane": "nothing", "side": "left"}), "no pane"),
        (json!({"pane": "size_position", "side": 3}), "must be text"),
    ] {
        let said = refused(&mut w, "window.paneDock", params.clone());
        assert!(said.contains(says), "{params}: {said}");
    }
    assert_eq!(panes_at(&w, "top"), json!([["size_position"]]), "nothing moved");
}

/// Float Window, AutoHide, AutoFit, the rows that belong to the pane, our own, Close.
#[test]
fn the_menu_has_the_rows_of_the_pane_and_docks_it_at_a_side() {
    let mut w = edit_window(SIZE);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    open(&mut w, "shape_data");
    click_on(&mut w, "pane.shape_data.menu");
    let rows = |w: &Window| {
        let mut rows = elements_named(w, "pane.menu.");
        rows.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
        rows.into_iter().map(|(name, _, enabled)| (name.trim_start_matches("pane.menu.").to_owned(), enabled)).collect::<Vec<_>>()
    };
    let expected: Vec<(String, bool)> = [
        ("float", true),
        ("autohide", true),
        ("autofit", true),
        ("link", true),
        ("define", true),
        ("sets", true),
        ("left", true),
        ("right", true),
        ("top", true),
        ("bottom", true),
        ("own", false),
        ("up", false),
        ("down", false),
        ("close", true),
    ]
    .map(|(name, enabled)| (name.to_owned(), enabled))
    .to_vec();
    assert_eq!(rows(&w), expected);
    click_on(&mut w, "pane.menu.top");
    assert_eq!(panes_at(&w, "top"), json!([["shape_data"]]));
    assert_eq!(w.state().ui_panics(), 0, "a pane that changes its dock in the middle of a frame is not drawn twice");
    // Side by side the spaces move to the left and the right.
    dock(&mut w, "pan_zoom", "top");
    click_on(&mut w, "pane.pan_zoom.menu");
    w.get_by_label("Move the space left");
    w.get_by_label("Move the space right");
    click_on(&mut w, "pane.menu.up");
    assert_eq!(panes_at(&w, "top"), json!([["pan_zoom"], ["shape_data"]]));
    // A right click on the title opens the same menu, and Close closes the pane.
    let title = rect_of(&w, "pane.pan_zoom.title").center();
    right_click(&mut w, title);
    click_on(&mut w, "pane.menu.close");
    assert_eq!(panes_at(&w, "top"), json!([["shape_data"]]));
}

fn right_click(w: &mut Window, at: egui::Pos2) {
    for pressed in [true, false] {
        let event = egui::Event::PointerButton { pos: at, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE };
        crate::support::move_to(w, at);
        crate::support::input(w, event);
    }
    w.rest();
}
