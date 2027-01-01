//! The copy and the gray lines, for the shapes a person may drag.

use diacraft_engine::draw::resting_path;
use egui::Modifiers;

use super::*;
use crate::edit::draw::lock_ghost::protect;
use crate::edit::text::editing::{hold, key};
use crate::support::large_page::LargePage;

/// A red square at (2, 5) joined to one at (6, 5), dragged two inches up.
#[test]
fn a_pale_copy_and_a_gray_line_go_with_the_pointer_and_the_page_stays_until_the_release() {
    let textures = Textures::default();
    let mut w = drag_window(&textures, |app| app);
    let (a, b) = (square(&mut w, (2.0, 5.0), "#FF0000"), square(&mut w, (6.0, 5.0), "#FFFF00"));
    straight(&mut w, a, b);
    let undo = |w: &Window| w.state().session().history().and_then(|history| history.next_undo_label()).map(str::to_owned);
    hold_at(&mut w, &[a], (2.0, 5.0), (2.0, 7.0));
    assert_colour(&w, &textures, (2.0, 5.0), RED, "the shape stays");
    assert_colour(&w, &textures, (2.2, 7.2), PALE_RED, "its copy is under the pointer");
    assert_colour(&w, &textures, (4.0, 5.0), BLUE, "the connector stays");
    assert_eq!(ghosts(&w), [], "no outline");
    let want = [at(&w, 2.5, 7.0), at(&w, 5.5, 5.0)];
    assert!(gray_lines(&w).iter().any(|line| same_line(line, &want)), "{:?} and not {want:?}", gray_lines(&w));
    let place = at(&w, 2.0, 7.0);
    release(&mut w, place);
    assert_colour(&w, &textures, (2.2, 7.2), RED, "let go");
    assert_colour(&w, &textures, (2.0, 5.0), WHITE, "and gone from the old place");
    assert_eq!(gray_lines(&w), Vec::<Vec<Pos2>>::new());
    assert_eq!(undo(&w).as_deref(), Some("Move Object"));
}

#[test]
fn escape_takes_the_copy_and_the_gray_line_away_and_changes_nothing() {
    let textures = Textures::default();
    let mut w = drag_window(&textures, |app| app);
    let (a, b) = (square(&mut w, (2.0, 5.0), "#FF0000"), square(&mut w, (6.0, 5.0), "#FFFF00"));
    straight(&mut w, a, b);
    let revision = w.state().session().revision();
    hold_at(&mut w, &[a], (2.0, 5.0), (2.0, 7.0));
    key(&mut w, egui::Key::Escape, Modifiers::NONE);
    assert_colour(&w, &textures, (2.2, 7.2), WHITE, "no copy");
    assert_colour(&w, &textures, (2.0, 5.0), RED, "the shape is where it was");
    assert_eq!(gray_lines(&w), Vec::<Vec<Pos2>>::new());
    assert_eq!(w.state().session().revision(), revision);
}

#[test]
fn a_connector_between_two_dragged_shapes_is_part_of_the_copy() {
    let textures = Textures::default();
    let mut w = drag_window(&textures, |app| app);
    let (a, b) = (square(&mut w, (2.0, 5.0), "#FF0000"), square(&mut w, (6.0, 5.0), "#FFFF00"));
    straight(&mut w, a, b);
    hold_at(&mut w, &[a, b], (2.0, 5.0), (2.0, 7.0));
    assert_colour(&w, &textures, (4.0, 7.0), PALE_BLUE, "it goes along in its color");
    assert_colour(&w, &textures, (4.0, 5.0), BLUE, "and stays");
    assert_eq!(gray_lines(&w), Vec::<Vec<Pos2>>::new());
}

#[test]
fn a_gray_line_goes_by_the_route_that_the_release_gives() {
    let textures = Textures::default();
    let mut w = drag_window(&textures, |app| app);
    let (a, b) = (square(&mut w, (2.0, 6.0), "#FF0000"), square(&mut w, (7.0, 3.0), "#FFFF00"));
    let line = joined(&mut w, a, b, "right_angle");
    hold_at(&mut w, &[b], (7.0, 3.0), (8.0, 7.0));
    let shown = gray_lines(&w);
    let place = at(&w, 8.0, 7.0);
    release(&mut w, place);
    let laid = resting_path(w.state().session().document().unwrap(), 1, line).unwrap().points;
    let want: Vec<Pos2> = laid.iter().map(|(x, y)| at(&w, *x, *y)).collect();
    assert!(want.len() > 2, "a route with corners: {laid:?}");
    assert!(shown.iter().any(|shown| same_line(shown, &want)), "{shown:?} and not {want:?}");
}

#[test]
fn a_copy_goes_only_where_the_locks_let_the_shape_go() {
    let textures = Textures::default();
    let mut w = drag_window(&textures, |app| app);
    let (free, held) = (square(&mut w, (2.0, 3.0), "#FF0000"), square(&mut w, (4.0, 3.0), "#0000FF"));
    protect(&mut w, held, &["move_x"]);
    hold_at(&mut w, &[free, held], (2.0, 3.0), (3.0, 6.0));
    assert_colour(&w, &textures, (3.0, 6.0), PALE_RED, "the free one goes with the pointer");
    assert_colour(&w, &textures, (4.0, 6.0), PALE_BLUE, "the one that a lock holds goes up only");
    assert_colour(&w, &textures, (5.0, 6.0), WHITE, "and not to the right");
}

#[test]
fn a_drag_with_ctrl_shows_the_same_copy_and_pulls_no_connector() {
    let textures = Textures::default();
    let mut w = drag_window(&textures, |app| app);
    let (a, b) = (square(&mut w, (2.0, 5.0), "#FF0000"), square(&mut w, (6.0, 5.0), "#FFFF00"));
    straight(&mut w, a, b);
    select(&mut w, &[a]);
    hold(&mut w, Modifiers::CTRL);
    let (from, to) = (at(&w, 2.0, 5.0), at(&w, 2.0, 7.0));
    press_and_move(&mut w, from, to);
    assert_colour(&w, &textures, (2.2, 7.2), PALE_RED, "the copy to be");
    assert_eq!(gray_lines(&w), Vec::<Vec<Pos2>>::new(), "the connector stays with its shape");
    release(&mut w, to);
    hold(&mut w, Modifiers::NONE);
    assert_colour(&w, &textures, (2.0, 5.0), RED, "the shape");
    assert_colour(&w, &textures, (2.2, 7.2), RED, "and its copy");
}

#[test]
fn a_member_of_a_group_goes_alone_and_a_group_goes_whole() {
    let textures = Textures::default();
    let mut w = drag_window(&textures, |app| app);
    let (a, b) = (square(&mut w, (2.0, 3.0), "#FF0000"), square(&mut w, (4.0, 3.0), "#0000FF"));
    let group = id_of(&execute(&mut w, "shape.group", json!({"page": 1, "ids": [a, b]})));
    hold_at(&mut w, &[a], (2.0, 3.0), (2.0, 6.0));
    assert_colour(&w, &textures, (2.2, 6.2), PALE_RED, "the member");
    assert_colour(&w, &textures, (4.0, 6.0), WHITE, "without the other");
    key(&mut w, egui::Key::Escape, Modifiers::NONE);
    hold_at(&mut w, &[group], (2.0, 3.0), (2.0, 6.0));
    assert_colour(&w, &textures, (2.2, 6.2), PALE_RED, "the group with the one");
    assert_colour(&w, &textures, (4.0, 6.0), PALE_BLUE, "and the other");
}

#[test]
fn a_container_goes_with_its_members_and_their_callout() {
    let textures = Textures::default();
    let mut w = drag_window(&textures, |app| app);
    let (holder, callout) = container(&mut w);
    let (x, y, width, height) = frame_of(&w, callout);
    let noted = (x + width / 2.0, y + height * 0.8);
    let grip = grip_of(&w, holder);
    hold_at(&mut w, &[holder], grip, (grip.0 + 0.3, grip.1 - 3.0));
    let gone = |at: (f64, f64)| (at.0 + 0.3, at.1 - 3.0);
    assert_colour(&w, &textures, gone((3.0, 6.0)), PALE_RED, "a member");
    assert_colour(&w, &textures, gone((6.2, 6.2)), PALE_BLUE, "the other");
    assert_colour(&w, &textures, gone((4.5, 6.0)), PALE_BLUE, "the connector between them");
    assert_colour(&w, &textures, gone(noted), PALE_RED, "the callout");
    let pulled = [at(&w, 6.8, 3.0), at(&w, 8.5, 2.0)];
    assert!(gray_lines(&w).iter().any(|line| same_line(line, &pulled)), "from the member to the box outside: {:?}", gray_lines(&w));
    assert_eq!((gray_lines(&w).len(), ghosts(&w).len()), (1, 0), "one line, and no outline");
    let place = at(&w, grip.0 + 0.3, grip.1 - 3.0);
    release(&mut w, place);
    assert_colour(&w, &textures, gone((3.0, 6.0)), RED, "the release takes the member there");
    assert_colour(&w, &textures, gone(noted), RED, "and the callout");
}

#[test]
fn a_drag_with_ctrl_shows_the_members_that_the_copy_will_have() {
    let textures = Textures::default();
    let mut w = drag_window(&textures, |app| app);
    let (holder, _) = container(&mut w);
    let grip = grip_of(&w, holder);
    let (from, to) = (at(&w, grip.0, grip.1), at(&w, grip.0 + 0.3, grip.1 - 3.0));
    select(&mut w, &[holder]);
    hold(&mut w, Modifiers::CTRL);
    press_and_move(&mut w, from, to);
    assert_colour(&w, &textures, (3.3, 3.0), PALE_RED, "a member of the copy");
    assert_colour(&w, &textures, (3.0, 6.0), RED, "the member stays");
    release(&mut w, to);
    hold(&mut w, Modifiers::NONE);
    assert_colour(&w, &textures, (3.3, 3.0), RED, "and is copied there");
    assert_colour(&w, &textures, (3.0, 6.0), RED, "beside the one there was");
}

#[test]
fn past_the_most_shapes_the_outlines_go_and_nothing_is_drawn() {
    let (watched, textures) = (Watched::default(), Textures::default());
    let made = LargePage::of_rectangles(550);
    let (page, ids, first) = (made.page, made.shapes.clone(), made.middle(0));
    let app = DiacraftApp::new(made.session, None).with_inline_pictures(watched.drawer());
    let mut w = fast_window_with(app.with_clock(Clock::manual()).with_glides(), [1280.0, 900.0], textures.clone());
    w.rest();
    run_command(&mut w, "snap.set", json!({"snap": false}));
    run_command(&mut w, "view.fitPage", json!({}));
    assert_eq!(w.state().session().document().unwrap().pages.get(0).unwrap().id, page);
    hold_at(&mut w, &ids, first, (first.0 + 2.0, first.1));
    assert_eq!(watched.copies(), 0, "no picture is asked for");
    assert!(ghosts(&w).len() > 100, "the outlines: {}", ghosts(&w).len());
}
