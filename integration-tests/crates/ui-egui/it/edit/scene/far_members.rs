//! A member that stands far beyond its group's frame, farther than half the frame's longer side, takes a click all the same, also in a group that is selected as one piece (`SelectMode` 0).

use diacraft_engine::Session;
use diacraft_testkit::package::{cell, shape};
use diacraft_ui_egui::edit::scene::Scene;
use serde_json::json;

use crate::edit::scene::curved_shapes::{MOVE, Row, TOL, path};
use crate::edit::text::editing::{click_at, edit_window_on};
use crate::files::fixture::{boxed, group, page_with, placed, write};
use crate::support::TempDir;

/// An arc of a circle from (0, 0) to (2, 0) that stands 1.5 above its chord.
const DEEP: Row<'static> = ("ArcTo", &[("X", "2"), ("Y", "0"), ("A", "-1.5")]);

/// A group 2 by 1 inches at (3, 3), with `cells`, whose members are a box over all of it and, 3 inches above its lower edge, a small box.
fn with_a_box_far_above(id: u32, at: (f64, f64), cells: &str) -> String {
    let members = [boxed(id + 1, 0.0, 0.0, 2.0, 1.0), boxed(id + 2, 0.75, 3.0, 0.5, 0.5)].concat();
    group(id, &placed(at.0, at.1, 2.0, 1.0), cells, &members)
}

fn session_of(dir: &TempDir, shapes: &str) -> Session {
    let file = write(dir.path(), "far.vsdx", &page_with(shapes));
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": file.to_str().unwrap()})).unwrap();
    session
}

fn scene_of(shapes: &str) -> Scene {
    let dir = TempDir::new("far-members");
    let session = session_of(&dir, shapes);
    let doc = session.document().unwrap();
    Scene::build(doc, doc.pages.get(0).unwrap().id, session.revision()).unwrap()
}

fn taken(scene: &Scene, p: (f64, f64)) -> Option<u32> {
    scene.hit(p, TOL).map(|item| item.id)
}

/// A click on the box far above a group that is selected as one piece takes the group, one in the gap between them takes nothing, and the group is met in its own frame as before.
#[test]
fn a_click_on_a_member_far_from_a_group_set_to_group_only_takes_the_group() {
    let scene = scene_of(&with_a_box_far_above(1, (3.0, 3.0), &cell("SelectMode", "0")));
    assert_eq!(taken(&scene, (4.0, 6.25)), Some(1), "in the far box");
    assert_eq!(taken(&scene, (3.75, 6.0)), Some(1), "on its lower edge");
    assert_eq!(taken(&scene, (4.0, 3.5)), Some(1), "in the frame");
    assert_eq!(taken(&scene, (4.0, 5.0)), None, "in the gap");
    assert_eq!(taken(&scene, (4.0, 6.7)), None, "above the far box");
}

/// The same for a group whose members can be taken: the second click there takes the far member.
#[test]
fn a_click_on_a_member_far_from_its_group_takes_the_group_and_then_the_member() {
    let scene = scene_of(&with_a_box_far_above(1, (3.0, 3.0), ""));
    assert_eq!(taken(&scene, (4.0, 6.25)), Some(1));
    assert_eq!(scene.hit_child(1, (4.0, 6.25), TOL).map(|item| item.id), Some(3));
}

/// A member that is a curve, whose highest point is far above the group's frame and above its own box, is met there.
#[test]
fn a_click_on_the_top_of_a_far_curve_in_a_group_set_to_group_only_takes_the_group() {
    let member = shape(2, &[placed(0.0, 3.0, 2.0, 0.1), path(false, &[MOVE, DEEP])].concat());
    let scene = scene_of(&group(1, &placed(3.0, 1.0, 2.0, 1.0), &cell("SelectMode", "0"), &member));
    // The top of the arc: 1.5 above its chord, which is 3 above the group's lower edge at 1.
    assert_eq!(taken(&scene, (4.0, 5.5)), Some(1));
    assert_eq!(taken(&scene, (4.0, 4.0)), None, "on the straight line between its ends");
}

/// A click in the window on the box far above a group selects the group.
#[test]
fn a_click_in_the_window_on_a_far_member_selects_the_group() {
    let dir = TempDir::new("far-window");
    let session = session_of(&dir, &with_a_box_far_above(1, (3.0, 3.0), &cell("SelectMode", "0")));
    let mut w = edit_window_on(session, [1280.0, 900.0]);
    click_at(&mut w, 4.0, 6.25);
    assert_eq!(w.state().selection(), [1]);
    assert_eq!(w.state().ui_panics(), 0);
}
