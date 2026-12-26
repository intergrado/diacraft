//! What is said of a page read in part, and when it is said again.

use crate::draw::route_scene::tests::build::{page, placeable};
use crate::draw::route_scene::tests::plenty;
use crate::draw::route_scene::{Caps, Scene};

use super::Notices;

/// A scene of three boxes that reads at most two of them.
fn cut_scene() -> Scene {
    let doc = page((1..=3).map(|k| placeable(k, (f64::from(k) * 3.0, 0.0, 1.0, 1.0))).collect(), Vec::new());
    let mut scene = Scene::with_caps(1, Caps { shapes: 2, ..Caps::default() });
    scene.put_right(&doc, 1, &mut plenty());
    scene
}

fn said(notices: &mut Notices, scene: &mut Scene) -> usize {
    notices.met(1, scene);
    notices.take().len()
}

#[test]
fn what_is_met_is_said_once_also_of_a_scene_read_again() {
    let mut notices = Notices::default();
    assert_eq!(said(&mut notices, &mut cut_scene()), 1);
    assert_eq!(said(&mut notices, &mut cut_scene()), 0);
}

#[test]
fn what_no_answer_said_is_said_by_the_next_edit_that_meets_it() {
    let mut notices = Notices::default();
    notices.met(1, &mut cut_scene());
    notices.discard();
    assert_eq!(said(&mut notices, &mut cut_scene()), 1);
}

#[test]
fn a_page_read_whole_or_gone_forgets_what_was_said_of_it() {
    let mut notices = Notices::default();
    assert_eq!(said(&mut notices, &mut cut_scene()), 1);
    notices.read_whole(1);
    assert_eq!(said(&mut notices, &mut cut_scene()), 1);
    notices.keep_pages(|page| page != 1);
    assert_eq!(said(&mut notices, &mut cut_scene()), 1);
}
