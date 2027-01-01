use super::*;
use crate::panes::Pane;

const PANE: Window = Window::Pane(Pane::PanZoom);
const OTHER: Window = Window::Pane(Pane::SizePosition);
const AWAY: Seen = Seen { inside: false, keys: false, busy: false, pressed_beside: false };
const INSIDE: Seen = Seen { inside: true, ..AWAY };

fn ms(ms: u64) -> Duration {
    Duration::from_millis(ms)
}

/// The pointer on the strip for 0.2 s opens nothing, and for 0.4 s the pane. Away for 0.6 s the pane is still open, and for 0.8 s it is folded.
#[test]
fn the_pointer_opens_a_pane_after_a_rest_and_it_folds_a_moment_after_the_pointer_left() {
    let mut hiding = Hiding::default();
    assert_eq!(hiding.rest(Some(PANE), ms(1000)), Some(ms(300)));
    assert_eq!(hiding.rest(Some(PANE), ms(1200)), Some(ms(100)));
    assert_eq!(hiding.window(), None);
    assert_eq!(hiding.rest(Some(PANE), ms(1400)), None);
    assert_eq!(hiding.window(), Some(PANE));
    assert_eq!(hiding.watch(INSIDE, ms(1400)), None);
    assert_eq!(hiding.watch(AWAY, ms(2000)), Some(ms(700)));
    assert_eq!(hiding.watch(AWAY, ms(2600)), Some(ms(100)));
    assert_eq!(hiding.window(), Some(PANE));
    assert_eq!(hiding.watch(AWAY, ms(2800)), None);
    assert_eq!(hiding.window(), None);
}

#[test]
fn a_pointer_that_goes_on_opens_nothing_and_one_that_comes_back_folds_nothing() {
    let mut hiding = Hiding::default();
    hiding.rest(Some(PANE), ms(0));
    hiding.rest(None, ms(200));
    assert_eq!(hiding.rest(Some(PANE), ms(400)), Some(ms(300)), "the rest begins again");
    assert_eq!(hiding.rest(Some(OTHER), ms(600)), Some(ms(300)), "and so it does on another pane");
    hiding.bring(PANE, false);
    hiding.watch(AWAY, ms(1000));
    hiding.watch(INSIDE, ms(1600));
    assert_eq!(hiding.watch(AWAY, ms(1700)), Some(ms(700)), "the wait begins again");
    assert_eq!(hiding.rest(Some(PANE), ms(5000)), None, "the pane is open: its strip opens nothing");
    assert_eq!(hiding.window(), Some(PANE));
}

#[test]
fn what_is_not_done_holds_a_pane_open() {
    for holds in [Seen { keys: true, ..AWAY }, Seen { busy: true, ..AWAY }] {
        let mut hiding = Hiding::default();
        hiding.bring(PANE, false);
        for at in [0, 700, 5000, 60_000] {
            assert_eq!(hiding.watch(holds, ms(at)), None);
            assert_eq!(hiding.window(), Some(PANE), "{holds:?} at {at}");
        }
        assert_eq!(hiding.watch(AWAY, ms(60_000)), Some(ms(700)), "the moment begins when it is done");
    }
}

/// Opened by a finger, a key or a command, a pane stays with no pointer near it.
#[test]
fn a_pane_that_was_asked_for_stays_until_it_was_used_or_something_beside_it_is_pressed() {
    let asked = || {
        let mut hiding = Hiding::default();
        hiding.bring(PANE, true);
        assert_eq!(hiding.watch(AWAY, ms(0)), None);
        assert_eq!(hiding.watch(AWAY, ms(10_000)), None);
        assert_eq!(hiding.window(), Some(PANE));
        hiding
    };
    let mut pointer = asked();
    pointer.watch(INSIDE, ms(10_000));
    assert_eq!(pointer.watch(AWAY, ms(10_100)), Some(ms(700)), "the pointer was in it and left");
    let mut keys = asked();
    keys.watch(Seen { keys: true, ..AWAY }, ms(10_000));
    assert_eq!(keys.watch(AWAY, ms(10_100)), Some(ms(700)), "the keyboard was in it and left");
    let mut pressed = asked();
    pressed.watch(Seen { pressed_beside: true, ..AWAY }, ms(10_000));
    assert_eq!(pressed.window(), None, "a press beside it");
}

#[test]
fn one_pane_is_open_at_a_time() {
    let mut hiding = Hiding::default();
    hiding.bring(PANE, true);
    hiding.drawn_in(Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(100.0, 100.0)));
    assert!(hiding.covers(egui::pos2(50.0, 50.0)) && !hiding.covers(egui::pos2(150.0, 50.0)));
    hiding.bring(OTHER, false);
    assert_eq!(hiding.window(), Some(OTHER));
    assert!(!hiding.covers(egui::pos2(50.0, 50.0)), "the other has not been drawn");
    hiding.fold();
    assert!(hiding.window().is_none() && !hiding.covers(egui::pos2(50.0, 50.0)));
}

#[test]
fn a_clock_that_goes_back_breaks_nothing() {
    let mut hiding = Hiding::default();
    assert_eq!(hiding.rest(Some(PANE), ms(5000)), Some(ms(300)));
    assert_eq!(hiding.rest(Some(PANE), ms(0)), Some(ms(300)));
    hiding.bring(PANE, false);
    hiding.watch(AWAY, ms(5000));
    assert_eq!(hiding.watch(AWAY, ms(0)), Some(ms(700)));
}
