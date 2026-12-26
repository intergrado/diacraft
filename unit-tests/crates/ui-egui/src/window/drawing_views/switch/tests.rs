use super::*;
use diacraft_testkit::fixtures::blank_session;
use serde_json::json;

/// The view after and before the one in front, going round the ends: over the views of the drawing, and of the next one with two drawings open.
#[test]
fn the_view_after_and_before_the_one_in_front_is_found_over_every_drawing() {
    let mut app = DiacraftApp::new(blank_session(), None);
    let step = |app: &mut DiacraftApp, forward: bool| {
        app.execute(if forward { "window.nextView" } else { "window.previousView" }, &json!({})).unwrap();
        app.ui.drawing_views.active()
    };
    app.execute("window.newView", &json!({})).unwrap();
    app.execute("window.newView", &json!({})).unwrap();
    assert_eq!([(); 3].map(|()| step(&mut app, true)), [1, 2, 3], "the last is followed by the first");
    assert_eq!([(); 3].map(|()| step(&mut app, false)), [2, 1, 3], "the first is preceded by the last");
    app.add_drawing(blank_session()).unwrap();
    assert_eq!([(); 4].map(|()| step(&mut app, true)), [1, 2, 3, 4], "the next drawing's window follows the last of the first");
    assert_eq!([(); 2].map(|()| step(&mut app, false)), [3, 2]);
}

#[test]
fn the_ring_goes_round_in_both_directions_for_any_count() {
    for count in 1..=16_usize {
        for at in 0..count {
            let (next, before) = (ring_step(count, at, true), ring_step(count, at, false));
            assert!(next < count && before < count, "{count} {at}");
            assert_eq!(next, (at + 1) % count, "{count} {at}");
            assert_eq!(before, (at + count - 1) % count, "{count} {at}");
            assert_eq!(ring_step(count, next, false), at, "back from the next is where it was");
        }
    }
}

#[test]
fn a_place_past_the_end_or_no_views_still_give_a_place_among_those_there_are() {
    assert_eq!(ring_step(3, 9, true), 0);
    assert_eq!(ring_step(3, 9, false), 2);
    assert_eq!(ring_step(0, 0, true), 0);
    assert_eq!(ring_step(0, 5, false), 0);
}
