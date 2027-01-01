//! When the copy is drawn, and what shows until it is there.

use super::*;
use crate::support::button;

#[test]
fn the_outline_goes_until_the_copy_is_there_and_no_frame_waits() {
    let (watched, textures) = (Watched::default(), Textures::default());
    let mut w = drag_window(&textures, |app| app.with_threaded_pictures(watched.drawer()));
    let a = square(&mut w, (2.0, 5.0), "#FF0000");
    watched.copy_gate.shut();
    hold_at(&mut w, &[a], (2.0, 5.0), (2.0, 7.0));
    assert_eq!(ghosts(&w).len(), 1, "the outline");
    assert_colour(&w, &textures, (2.0, 5.0), RED, "the shape stays");
    watched.copy_gate.open();
    until_drawn(&mut w);
    assert_eq!(ghosts(&w), [], "the copy is there");
    assert_colour(&w, &textures, (2.2, 7.2), PALE_RED, "in the place of the outline");
    assert_eq!(watched.copies(), 1);
}

#[test]
fn the_copy_stays_where_it_was_let_go_until_the_page_shows_the_shape_there() {
    let (watched, textures) = (Watched::default(), Textures::default());
    let mut w = drag_window(&textures, |app| app.with_threaded_pictures(watched.drawer()));
    let a = square(&mut w, (2.0, 5.0), "#FF0000");
    hold_at(&mut w, &[a], (2.0, 5.0), (2.0, 7.0));
    until_drawn(&mut w);
    watched.page_gate.shut();
    let place = at(&w, 2.0, 7.0);
    button(&mut w, place, false);
    assert_colour(&w, &textures, (2.2, 7.2), PALE_RED, "let go, and the page is still being drawn");
    assert_eq!(ghosts(&w), [], "no outline between the copy and the shape");
    watched.page_gate.open();
    w.rest();
    assert_colour(&w, &textures, (2.2, 7.2), RED, "the page's own picture");
    assert_colour(&w, &textures, (2.0, 5.0), WHITE, "which has it there alone");
}

#[test]
fn a_drag_draws_its_copy_once_and_again_at_another_zoom() {
    let (watched, textures) = (Watched::default(), Textures::default());
    let mut w = drag_window(&textures, |app| app.with_inline_pictures(watched.drawer()));
    let a = square(&mut w, (2.0, 5.0), "#FF0000");
    hold_at(&mut w, &[a], (2.0, 5.0), (2.0, 7.0));
    assert_eq!(watched.copies(), 1);
    let place = at(&w, 2.0, 7.0);
    for step in 0..20 {
        move_to(&mut w, place + vec2(3.0 * step as f32, 0.0));
        w.step();
    }
    assert_eq!(watched.copies(), 1, "the kept copy is laid somewhere else");
    w.state_mut().execute("view.zoom", &json!({"percent": 80})).unwrap();
    w.step();
    assert_eq!(watched.copies(), 2, "it has the pixels of the new zoom");
}

#[test]
fn a_shape_larger_than_the_view_comes_in_from_beside_it() {
    let (watched, textures) = (Watched::default(), Textures::default());
    let mut w = drag_window(&textures, |app| app.with_inline_pictures(watched.drawer()));
    let bar = boxed(&mut w, [[1.0, 4.0], [10.0, 4.5]], "#FF0000");
    run_command(&mut w, "view.zoom", json!({"percent": 400}));
    let seen = |w: &Window| {
        let canvas = w.state().element("canvas").unwrap().rect;
        (w.state().page_point_at(canvas.left_center()).unwrap().0, w.state().page_point_at(canvas.right_center()).unwrap().0)
    };
    let (left, right) = seen(&w);
    assert!(left > 2.5 && right < 8.5, "the bar goes on past both sides of the view: {left} to {right}");
    let from = ((left + right) / 2.0 - 0.6, 4.25);
    let by = 0.35 * (right - left);
    hold_at(&mut w, &[bar], from, (from.0 + by, from.1 + 0.6));
    assert_eq!(seen(&w), (left, right), "the view stands still");
    for x in [left + 0.05, (left + right) / 2.0, right - 0.05] {
        assert_colour(&w, &textures, (x, 4.8), PALE_RED, "the copy is as wide as the view");
    }
    assert_eq!(watched.copies(), 2, "it was drawn as far as it is seen, and once more on the way");
}
