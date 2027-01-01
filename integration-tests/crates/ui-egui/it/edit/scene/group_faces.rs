//! A Cube is clicked, right-clicked and dragged by every face. Its own path is the front face, and its members, the top and the side face, lie beyond that path. Every
//! press is a real one on the canvas of the window.

use diacraft_engine::doc::Owner;
use diacraft_engine::draw::shape_corners;
use diacraft_testkit::fixtures::landscape_session;
use diacraft_ui_egui::edit::scene::Scene;
use egui::{Event, Key, Modifiers, PointerButton};
use serde_json::json;

use crate::edit::text::editing::{at, click_at, drag_tile_to, drag_with, edit_window, key, shape_ids};
use crate::support::{Rest, Window, move_to, run_command};

/// Places in the Cube's frame, as shares of its width and its height. Each is clear of the lines and of the handles at every zoom the tests use.
const TOP: (f64, f64) = (0.4, 0.9);
const SIDE: (f64, f64) = (0.933, 0.35);
const FRONT: (f64, f64) = (0.267, 0.3);
/// The corners of the box that no face covers: above the left end of the top face, and below the side face.
const EMPTY: [(f64, f64); 2] = [(0.03, 0.95), (0.92, 0.02)];
/// Places on a line of the top face, of the side face and of the front face.
const TOP_LINE: (f64, f64) = (0.33, 1.0);
const SIDE_LINE: (f64, f64) = (1.0, 0.75);
const FRONT_LINE: (f64, f64) = (0.0, 0.3);
/// A place beside the shape.
const BESIDE: (f64, f64) = (-0.25, 0.5);
/// How far a drag goes on the page, in inches.
const BY: (f64, f64) = (0.5, -0.5);

/// A Cube dragged from the Shapes window onto the middle of the page, with the `ID`s of its top and side faces.
struct Cube {
    id: u32,
    top: u32,
    side: u32,
}

impl Cube {
    fn faces(&self) -> [(&'static str, (f64, f64), u32); 3] {
        [("top", TOP, self.top), ("side", SIDE, self.side), ("front", FRONT, self.id)]
    }
}

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

/// More than half a second of frames: the next press is not the second of a double click.
fn pause(w: &mut Window) {
    for _ in 0..40 {
        w.step();
    }
}

fn window() -> Window {
    // Tall, so that the Cube's tile is in view and the Cube is on the canvas at 250%.
    let mut w = edit_window([1280.0, 2200.0]);
    assert!(w.state_mut().show_stencil("basic"));
    w.rest();
    w
}

fn cube_of(w: &Window, id: u32) -> Cube {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(Owner::Page(page_id(w)), id).unwrap();
    let members: Vec<u32> = doc.shape(&at).unwrap().children.iter().map(|member| member.id).collect();
    let [top, side] = <[u32; 2]>::try_from(members).expect("the Cube has two members");
    Cube { id, top, side }
}

fn drop_cube(w: &mut Window) -> Cube {
    drag_tile_to(w, "Cube", 5.5, 4.25);
    let id = *shape_ids(w).last().expect("the drag dropped a shape");
    cube_of(w, id)
}

fn corners(w: &Window, id: u32) -> [(f64, f64); 4] {
    shape_corners(w.state().session().document().unwrap(), page_id(w), id).unwrap()
}

/// The place on the page of the share `(u, v)` of the shape's frame, wherever it is turned, flipped or grouped.
fn on_page(w: &Window, id: u32, (u, v): (f64, f64)) -> (f64, f64) {
    let c = corners(w, id);
    (c[0].0 + u * (c[1].0 - c[0].0) + v * (c[3].0 - c[0].0), c[0].1 + u * (c[1].1 - c[0].1) + v * (c[3].1 - c[0].1))
}

fn nothing_selected(w: &mut Window) {
    run_command(w, "edit.select", json!({"ids": []}));
    assert_eq!(w.state().selection(), [0_u32; 0]);
}

fn click(w: &mut Window, id: u32, place: (f64, f64)) -> Vec<u32> {
    let (x, y) = on_page(w, id, place);
    pause(w);
    click_at(w, x, y);
    w.state().selection().to_vec()
}

/// A right click, what it leaves selected, and the menu closed again.
fn right_click(w: &mut Window, id: u32, place: (f64, f64)) -> Vec<u32> {
    let (x, y) = on_page(w, id, place);
    pause(w);
    let pos = at(w, x, y);
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
    let selected = w.state().selection().to_vec();
    key(w, Key::Escape, Modifiers::NONE);
    selected
}

/// Drags from `place` of the shape `id` and takes the move back: what was selected after it. The shape `moves` went with the pointer.
fn drag(w: &mut Window, id: u32, place: (f64, f64), moves: u32, what: &str) -> Vec<u32> {
    let from = on_page(w, id, place);
    let before = corners(w, moves)[0];
    pause(w);
    drag_with(w, from, (from.0 + BY.0, from.1 + BY.1), Modifiers::NONE);
    w.rest();
    let after = corners(w, moves)[0];
    let off = (after.0 - before.0 - BY.0, after.1 - before.1 - BY.1);
    assert!(off.0.abs() < 0.15 && off.1.abs() < 0.15, "{what}: the shape went from {before:?} to {after:?}");
    let selected = w.state().selection().to_vec();
    run_command(w, "edit.undo", json!({}));
    selected
}

/// A click on each face takes the Cube and then that face, and a right click opens the menu of the Cube, or of the face that is selected.
fn every_face_is_clicked(w: &mut Window, cube: &Cube, what: &str) {
    for (name, place, takes) in cube.faces() {
        nothing_selected(w);
        assert_eq!(click(w, cube.id, place), [cube.id], "{what}: a click on the {name} face takes the Cube");
        assert_eq!(click(w, cube.id, place), [takes], "{what}: a second click on the {name} face");
        assert_eq!(right_click(w, cube.id, place), [takes], "{what}: a right click on the {name} face selected");
        nothing_selected(w);
        assert_eq!(right_click(w, cube.id, place), [cube.id], "{what}: a right click on the {name} face");
        assert_eq!(right_click(w, cube.id, place), [cube.id], "{what}: a right click on the {name} face of the Cube selected");
    }
    for (name, place, takes) in cube.faces() {
        nothing_selected(w);
        click(w, cube.id, FRONT);
        assert_eq!(click(w, cube.id, place), [takes], "{what}: a click on the {name} face with the Cube selected");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// A drag from each face moves the Cube, whether it is selected or not.
fn every_face_is_dragged(w: &mut Window, cube: &Cube, what: &str) {
    for (name, place, _) in cube.faces() {
        nothing_selected(w);
        assert_eq!(drag(w, cube.id, place, cube.id, &format!("{what}, the {name} face")), [cube.id], "{what}: the {name} face");
        nothing_selected(w);
        click(w, cube.id, FRONT);
        let selected = drag(w, cube.id, place, cube.id, &format!("{what}, the {name} face of the Cube selected"));
        assert_eq!(selected, [cube.id], "{what}: the {name} face of the Cube selected");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

fn zoom(w: &mut Window, percent: u32) {
    run_command(w, "view.zoom", json!({"percent": percent}));
}

#[test]
fn a_cube_is_clicked_and_right_clicked_by_every_face_at_two_zooms() {
    let mut w = window();
    let cube = drop_cube(&mut w);
    for percent in [100, 250] {
        zoom(&mut w, percent);
        every_face_is_clicked(&mut w, &cube, &format!("at {percent}%"));
    }
}

#[test]
fn a_cube_is_dragged_by_every_face_at_two_zooms() {
    let mut w = window();
    let cube = drop_cube(&mut w);
    for percent in [100, 250] {
        zoom(&mut w, percent);
        every_face_is_dragged(&mut w, &cube, &format!("at {percent}%"));
    }
}

#[test]
fn a_cube_turned_or_flipped_is_clicked_and_dragged_by_every_face() {
    let mut w = window();
    let cube = drop_cube(&mut w);
    run_command(&mut w, "shape.rotate", json!({"ids": [cube.id], "angle": 30}));
    every_face_is_clicked(&mut w, &cube, "turned by 30 degrees");
    every_face_is_dragged(&mut w, &cube, "turned by 30 degrees");
    run_command(&mut w, "shape.rotate", json!({"ids": [cube.id], "angle": 0}));
    for axis in ["horizontal", "vertical"] {
        run_command(&mut w, "shape.flip", json!({"ids": [cube.id], "axis": axis}));
        every_face_is_clicked(&mut w, &cube, &format!("flipped, {axis}"));
        every_face_is_dragged(&mut w, &cube, &format!("flipped, {axis}"));
        run_command(&mut w, "shape.flip", json!({"ids": [cube.id], "axis": axis}));
    }
}

#[test]
fn a_cube_whose_fill_was_changed_is_clicked_by_every_face() {
    let mut w = window();
    let cube = drop_cube(&mut w);
    run_command(&mut w, "shape.format", json!({"ids": [cube.id], "fill": "#E02020"}));
    every_face_is_clicked(&mut w, &cube, "filled red");
    run_command(&mut w, "shape.format", json!({"ids": [cube.top], "fill": "#20B040"}));
    every_face_is_clicked(&mut w, &cube, "the top face filled green by itself");
}

/// With no fill only the lines are met, as for every shape without a fill: a click inside a face finds nothing, and one on a line of it takes the Cube and then that face.
#[test]
fn a_cube_with_no_fill_is_met_by_its_lines_alone() {
    let mut w = window();
    let cube = drop_cube(&mut w);
    run_command(&mut w, "shape.format", json!({"ids": [cube.id], "fill": "none"}));
    for percent in [100, 250] {
        zoom(&mut w, percent);
        for (name, place, _) in cube.faces() {
            nothing_selected(&mut w);
            assert_eq!(click(&mut w, cube.id, place), [0_u32; 0], "a click inside the {name} face with no fill at {percent}%");
        }
        for (name, place, takes) in [("top", TOP_LINE, cube.top), ("side", SIDE_LINE, cube.side), ("front", FRONT_LINE, cube.id)] {
            nothing_selected(&mut w);
            assert_eq!(click(&mut w, cube.id, place), [cube.id], "a click on a line of the {name} face at {percent}%");
            assert_eq!(click(&mut w, cube.id, place), [takes], "a second click on a line of the {name} face at {percent}%");
        }
    }
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_cube_under_a_theme_is_clicked_by_every_face() {
    let mut w = window();
    run_command(&mut w, "theme.apply", json!({"theme": "fernwood"}));
    let cube = drop_cube(&mut w);
    for percent in [100, 250] {
        zoom(&mut w, percent);
        every_face_is_clicked(&mut w, &cube, &format!("themed before the drop, at {percent}%"));
    }
    zoom(&mut w, 100);
    for theme in ["tidepool", "none"] {
        run_command(&mut w, "theme.apply", json!({"theme": theme}));
        every_face_is_clicked(&mut w, &cube, &format!("the theme then {theme}"));
    }
}

/// Inside another group a click goes one level down: the group, then the Cube, then the face. A drag and a right click on a face that is not selected are the outer group's.
#[test]
fn a_cube_inside_a_group_is_clicked_and_dragged_by_every_face() {
    let mut w = window();
    let cube = drop_cube(&mut w);
    let page = page_id(&w);
    let dropped = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 8.5, "y": 4.25})).unwrap();
    let rectangle = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    let grouped = w.state_mut().execute("shape.group", &json!({"ids": [cube.id, rectangle]})).unwrap();
    let group = u32::try_from(grouped["id"].as_u64().unwrap()).unwrap();
    w.rest();
    for (name, place, takes) in [("top", TOP, cube.top), ("side", SIDE, cube.side)] {
        nothing_selected(&mut w);
        assert_eq!(click(&mut w, cube.id, place), [group], "the first click on the {name} face takes the outer group");
        assert_eq!(click(&mut w, cube.id, place), [cube.id], "the second takes the Cube");
        assert_eq!(click(&mut w, cube.id, place), [takes], "the third takes the {name} face");
        nothing_selected(&mut w);
        assert_eq!(right_click(&mut w, cube.id, place), [group], "a right click on the {name} face");
        nothing_selected(&mut w);
        assert_eq!(drag(&mut w, cube.id, place, cube.id, &format!("the {name} face in a group")), [group], "a drag from the {name} face");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// A second Cube lies over the first, with the empty corner below its side face over the first one's top face: the face below is taken.
#[test]
fn a_face_under_the_empty_corner_of_the_cube_above_is_taken() {
    let mut w = window();
    let below = drop_cube(&mut w);
    let c = corners(&w, below.id);
    let (width, height) = (c[1].0 - c[0].0, c[3].1 - c[0].1);
    let (x, y) = ((c[0].0 + c[2].0) / 2.0 + width * (TOP.0 - EMPTY[1].0), (c[0].1 + c[2].1) / 2.0 + height * (TOP.1 - EMPTY[1].1));
    let page = page_id(&w);
    let dropped = w.state_mut().execute("shape.drop", &json!({"master": "cube", "page": page, "x": x, "y": y})).unwrap();
    let above = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    w.rest();
    zoom(&mut w, 250);
    nothing_selected(&mut w);
    assert_eq!(click(&mut w, below.id, TOP), [below.id], "the first click takes the Cube below");
    assert_eq!(click(&mut w, below.id, TOP), [below.top], "the second its top face");
    // The Cube above is still taken by its own faces.
    nothing_selected(&mut w);
    assert_eq!(click(&mut w, above, TOP), [above]);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_face_on_a_hidden_or_a_locked_layer_is_not_met() {
    let mut w = window();
    let cube = drop_cube(&mut w);
    run_command(&mut w, "layer.add", json!({"name": "away"}));
    run_command(&mut w, "layer.assign", json!({"ids": [cube.top], "layers": ["away"]}));
    for (state, layer) in
        [("hidden", json!({"layer": "away", "visible": false})), ("locked", json!({"layer": "away", "visible": true, "lock": true}))]
    {
        run_command(&mut w, "layer.set", layer);
        nothing_selected(&mut w);
        assert_eq!(click(&mut w, cube.id, TOP), [0_u32; 0], "a click on the {state} face");
        assert_eq!(click(&mut w, cube.id, SIDE), [cube.id], "the side face, on no layer, with the top face {state}");
    }
    run_command(&mut w, "layer.set", json!({"layer": "away", "lock": false}));
    nothing_selected(&mut w);
    assert_eq!(click(&mut w, cube.id, TOP), [cube.id]);
    assert_eq!(click(&mut w, cube.id, TOP), [cube.top]);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_click_beside_the_cube_or_in_an_empty_corner_of_its_box_clears_the_selection() {
    let mut w = window();
    let cube = drop_cube(&mut w);
    zoom(&mut w, 250);
    for place in [BESIDE, EMPTY[0], EMPTY[1]] {
        nothing_selected(&mut w);
        assert_eq!(click(&mut w, cube.id, FRONT), [cube.id]);
        assert_eq!(click(&mut w, cube.id, place), [0_u32; 0], "a click at {place:?} of the frame");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// A face of a 3-D box stands below the box's frame. A click there takes the box, on a page that no one has read before.
#[test]
fn a_face_beyond_the_frame_is_met_by_a_scene_that_has_read_nothing() {
    let mut session = landscape_session();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    // A metric page: the point below is on the lower face of the box that a drop has there.
    session.execute("page.scale", &json!({"page": page, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"})).unwrap();
    let dropped = session.execute("shape.drop", &json!({"master": "blocks.3d-box", "page": page, "x": 5.5, "y": 4.25})).unwrap();
    let id = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    let doc = session.document().unwrap();
    let beyond = (5.992, 3.561);
    let lowest = shape_corners(doc, page, id).unwrap().iter().map(|c| c.1).fold(f64::INFINITY, f64::min);
    assert!(beyond.1 < lowest, "{beyond:?} is under the frame, whose lowest corner is at {lowest}");
    let scene = Scene::build(doc, page, session.revision()).unwrap();
    assert_eq!(scene.hit(beyond, 0.01).map(|item| item.id), Some(id));
}

/// Drops `master` on the page of the window at `(x, y)` by the command, and gives its `ID`.
fn drop_by_command(w: &mut Window, master: &str, (x, y): (f64, f64)) -> u32 {
    let page = page_id(w);
    let dropped = w.state_mut().execute("shape.drop", &json!({"master": master, "page": page, "x": x, "y": y})).unwrap();
    w.rest();
    u32::try_from(dropped["id"].as_u64().unwrap()).unwrap()
}

/// Moves the shape `id` so that the share `(u, v)` of its frame is at `(x, y)` on the page.
fn put(w: &mut Window, id: u32, share: (f64, f64), (x, y): (f64, f64)) {
    let (at_x, at_y) = on_page(w, id, share);
    run_command(w, "shape.move", json!({"ids": [id], "dx": x - at_x, "dy": y - at_y}));
}

/// A group in front that draws nothing of its own is met where a member of it is, and not in its box: a click on the Cube behind it, on none of those members, takes the Cube. A 3-D
/// circle holds the place in the corner of its box, and a person's own group of two boxes holds it between them.
#[test]
fn a_click_behind_a_group_in_front_that_draws_nothing_there_takes_the_cube() {
    let mut w = window();
    let cube = drop_cube(&mut w);
    let place = (0.1, 0.1);
    let spot = on_page(&w, cube.id, place);
    let circle = drop_by_command(&mut w, "blocks.3d-circle", (2.0, 7.0));
    put(&mut w, circle, (0.08, 0.92), spot);
    nothing_selected(&mut w);
    assert_eq!(click(&mut w, cube.id, place), [cube.id], "the corner of the 3-D circle's box holds no part of it");
    run_command(&mut w, "shape.move", json!({"ids": [circle], "dx": -4.0, "dy": 0.0}));
    let left = drop_by_command(&mut w, "rectangle", (2.0, 1.0));
    let right = drop_by_command(&mut w, "rectangle", (6.0, 1.0));
    put(&mut w, left, (1.0, 0.5), (spot.0 - 0.1, spot.1));
    put(&mut w, right, (0.0, 0.5), (spot.0 + 0.1, spot.1));
    run_command(&mut w, "shape.group", json!({"ids": [left, right]}));
    nothing_selected(&mut w);
    assert_eq!(click(&mut w, cube.id, place), [cube.id], "the place is between the two boxes of the group in front");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A block arrow of one dimension that is a group is met by its faces, and is no box: the corner of its box holds no face.
#[test]
fn a_face_of_a_group_of_one_dimension_is_met_and_the_corner_of_its_box_is_not() {
    let mut session = landscape_session();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    // A metric page: the point below is on a face of the arrow that a drop has there.
    session.execute("page.scale", &json!({"page": page, "paper": 1, "paper_unit": "mm", "drawing": 1, "drawing_unit": "mm"})).unwrap();
    let params = json!({"master": "blocks-perspective.1d-left-right-arrow", "page": page, "x": 5.5, "y": 4.25});
    let dropped = session.execute("shape.drop", &params).unwrap();
    let id = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    let doc = session.document().unwrap();
    let scene = Scene::build(doc, page, session.revision()).unwrap();
    assert_eq!(scene.hit((5.218, 3.959), 0.01).map(|item| item.id), Some(id), "a face");
    let corner = shape_corners(doc, page, id).unwrap()[3];
    let inward = (corner.0 + 0.02, corner.1 - 0.02);
    assert_eq!(scene.hit(inward, 0.01).map(|item| item.id), None, "the upper left corner of its box");
}
