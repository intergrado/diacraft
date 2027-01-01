//! The preview of a door dragged from the Shapes window stands as the door will: turned to the wall or the side of a room under it, and as thick.

use diacraft_engine::draw::{shape_corners, units_per_inch};
use diacraft_engine::snap::counts;
use diacraft_engine::snap::reads::seams::reset_counts;
use egui::{Pos2, Rect, vec2};
use serde_json::json;

use crate::edit::text::editing::{at, edit_window, shape_ids};
use crate::support::{Rest, Window, button, move_to, run_command};

/// A window at 300% on a page at 1:100 with the stencil of walls and rooms in view, a Room in the middle of the page and a wall that runs up beside it.
fn floor_plan() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "page.scale", json!({"page": 1, "paper": 1.0, "paper_unit": "mm", "drawing": 100.0, "drawing_unit": "mm"}));
    run_command(&mut w, "stencil.open", json!({"id": "walls-shell-structure"}));
    assert!(w.state_mut().show_stencil("walls-shell-structure"));
    run_command(&mut w, "window.shapeFilter", json!({"query": "Door"}));
    run_command(&mut w, "shape.drop", json!({"master": "walls-shell-structure.room", "page": 1, "x": 5.5, "y": 4.25}));
    run_command(&mut w, "shape.drop", json!({"master": "walls-shell-structure.wall", "page": 1, "x": 4.5, "y": 4.25}));
    let wall = shape_ids(&w).into_iter().max().expect("the wall is on the page");
    run_command(&mut w, "shape.set_end", json!({"id": wall, "end": "begin", "x": 4.5, "y": 3.75}));
    run_command(&mut w, "shape.set_end", json!({"id": wall, "end": "end", "x": 4.5, "y": 4.75}));
    run_command(&mut w, "view.zoom", json!({"percent": 300}));
    w.rest();
    w
}

/// Holds the tile of the Door over the page point `to`.
fn hold_door_over(w: &mut Window, to: (f64, f64)) -> Pos2 {
    let from = w.state().element("shapes.tile.Door").expect("the Door's tile is drawn").rect.center();
    let to = at(w, to.0, to.1);
    for _ in 0..3 {
        move_to(w, from);
    }
    button(w, from, true);
    for step in 1..=5 {
        move_to(w, from + (to - from) * (step as f32 / 5.0));
    }
    move_to(w, to);
    to
}

/// The smallest box on the screen round the box of the shape `id`.
fn screen_box(w: &Window, id: u32) -> Rect {
    let doc = w.state().session().document().unwrap();
    let k = units_per_inch(doc, 1);
    let corners = shape_corners(doc, 1, id).unwrap().map(|(x, y)| at(w, x / k, y / k));
    Rect::from_points(&corners)
}

#[test]
fn the_ghost_of_a_door_over_a_side_of_a_room_and_over_a_wall_stands_turned_where_the_drop_puts_it() {
    // The right side of the room (3 m wide, its walls 0.12 m thick) and the wall that runs up.
    for (what, to) in [("the side of the room", (5.5 + 0.48 * 30.0 / 25.4, 4.3)), ("the wall", (4.5, 4.3))] {
        let mut w = floor_plan();
        let before = shape_ids(&w);
        let pos = hold_door_over(&mut w, to);
        let ghost = w.state().tile_ghost_rect().expect("a preview is drawn");
        assert!(ghost.height() > 3.0 * ghost.width(), "over {what} the door stands along it: {ghost:?}");
        button(&mut w, pos, false);
        w.rest();
        let made: Vec<u32> = shape_ids(&w).into_iter().filter(|id| !before.contains(id)).collect();
        let dropped = screen_box(&w, *made.first().expect("the drop makes a door"));
        assert!(ghost.min.distance(dropped.min) < 1.5 && ghost.max.distance(dropped.max) < 1.5, "over {what}: {ghost:?} and the drop {dropped:?}");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

#[test]
fn the_ghost_of_a_door_over_no_wall_lies_as_the_master_does() {
    let mut w = floor_plan();
    hold_door_over(&mut w, (5.5, 4.25));
    let ghost = w.state().tile_ghost_rect().expect("a preview is drawn");
    assert!(ghost.width() > 3.0 * ghost.height(), "in the middle of the room: {ghost:?}");
}

/// The window of [`floor_plan`] with no room, and a wall that runs up the page at each place of `walls`: where it stands (paper inches) and its thickness.
fn walls_at(walls: &[(f64, &str)]) -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "page.scale", json!({"page": 1, "paper": 1.0, "paper_unit": "mm", "drawing": 100.0, "drawing_unit": "mm"}));
    run_command(&mut w, "stencil.open", json!({"id": "walls-shell-structure"}));
    assert!(w.state_mut().show_stencil("walls-shell-structure"));
    run_command(&mut w, "window.shapeFilter", json!({"query": "Door"}));
    for (x, thickness) in walls {
        run_command(&mut w, "shape.drop", json!({"master": "walls-shell-structure.wall", "page": 1, "x": x, "y": 4.25}));
        let wall = shape_ids(&w).into_iter().max().expect("the wall is on the page");
        run_command(&mut w, "shape.set_end", json!({"id": wall, "end": "begin", "x": x, "y": 3.75}));
        run_command(&mut w, "shape.set_end", json!({"id": wall, "end": "end", "x": x, "y": 4.75}));
        run_command(&mut w, "sheet.set_cell", json!({"id": wall, "page": 1, "cell": "Height", "formula": thickness}));
    }
    run_command(&mut w, "view.zoom", json!({"percent": 300}));
    w.rest();
    w
}

/// The screen length of a millimetre of paper.
fn paper_mm(w: &Window) -> f32 {
    at(w, 1.0 / 25.4, 0.0).x - at(w, 0.0, 0.0).x
}

/// The ghost of the tile being dragged, as wide as a wall that runs up is thick: a millimetre of paper is 100 mm at this scale.
#[track_caller]
fn the_ghost_is_as_thick_as(w: &Window, mm: f32, what: &str) {
    let ghost = w.state().tile_ghost_rect().expect("a preview is drawn");
    let wanted = mm * paper_mm(w);
    assert!((ghost.width() - wanted).abs() < 1.0, "{what}: {ghost:?} and not {wanted} points wide");
}

#[test]
fn the_ghost_of_a_door_takes_the_thickness_of_the_wall_under_the_pointer() {
    let mut w = walls_at(&[(4.75, "100 mm"), (6.25, "300 mm")]);
    reset_counts();
    hold_door_over(&mut w, (4.75, 4.3));
    the_ghost_is_as_thick_as(&w, 1.0, "over the wall of 100 mm");
    let over_the_second = at(&w, 6.25, 4.3);
    move_to(&mut w, over_the_second);
    the_ghost_is_as_thick_as(&w, 3.0, "over the wall of 300 mm");
    let asked = counts().drops;
    for step in 1..=10 {
        move_to(&mut w, over_the_second + vec2(0.0, step as f32 * 3.0));
    }
    assert_eq!(counts().drops, asked, "ten moves inside one wall ask nothing again");
    assert_eq!(asked, 1, "one drop on a copy for the whole drag");
}

#[test]
fn the_ghost_of_a_door_off_every_wall_is_as_thick_as_the_door_the_drop_makes() {
    // The wall of 300 mm runs up through the middle of the page, where the drag that starts over the Shapes window works its preview out first.
    let mut w = walls_at(&[(5.5, "300 mm")]);
    let before = shape_ids(&w);
    let from = w.state().element("shapes.tile.Door").expect("the Door's tile is drawn").rect.center();
    let to = at(&w, 4.5, 4.25);
    for _ in 0..3 {
        move_to(&mut w, from);
    }
    button(&mut w, from, true);
    move_to(&mut w, from + vec2(12.0, 0.0));
    for step in 1..=5 {
        move_to(&mut w, from + (to - from) * (step as f32 / 5.0));
    }
    let ghost = w.state().tile_ghost_rect().expect("a preview is drawn");
    button(&mut w, to, false);
    w.rest();
    let made: Vec<u32> = shape_ids(&w).into_iter().filter(|id| !before.contains(id)).collect();
    let dropped = screen_box(&w, *made.first().expect("the drop makes a door"));
    assert!(ghost.min.distance(dropped.min) < 1.5 && ghost.max.distance(dropped.max) < 1.5, "{ghost:?} and the drop {dropped:?}");
}
