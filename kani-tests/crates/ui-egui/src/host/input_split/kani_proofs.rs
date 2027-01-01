//! Kani harnesses of how the input of one frame is parted at a release ([`release_end`], [`InputSplit::share`]). The cut of a drag keeps a list of the buttons that are down, which Kani does not
//! reach: a stand-in gives any place. A unit test goes over every list of up to five events, and counts the frames that a key waits behind many drags.

use std::mem::ManuallyDrop;
use std::sync::atomic::{AtomicUsize, Ordering};

use egui::{Modifiers, pos2};

use super::*;

/// The place that [`any_release_end`] gave, or the number of events where it gave none.
static LIMIT: AtomicUsize = AtomicUsize::new(0);

/// [`release_end`]: none, or any place after the first event and before the end.
fn any_release_end(_click_dist: f32, _clicking: Option<Pos2>, events: &[Event]) -> Option<usize> {
    let end: usize = kani::any();
    kani::assume(end >= 1);
    let found = end < events.len();
    LIMIT.store(if found { end } else { events.len() }, Ordering::Relaxed);
    found.then_some(end)
}

/// [`InputSplit::share_drags`]: any place up to the end.
fn any_cut(_split: &mut InputSplit, _click_dist: f32, events: &[Event]) -> usize {
    let end: usize = kani::any();
    kani::assume(end <= events.len());
    end
}

/// `Pos2::distance` of two places on one level.
fn along(a: Pos2, b: Pos2) -> f32 {
    assert!(a.y == b.y);
    (a.x - b.x).abs()
}

/// Any place on the level of the events: at 0, a click away from it or far off.
fn any_place() -> Pos2 {
    let places = [0.0, 3.0, 30.0];
    let at: usize = kani::any();
    kani::assume(at < places.len());
    pos2(places[at], 0.0)
}

/// A press, a release or a move of the primary button, a release of the secondary one, a copy, or a change of the keys held.
fn any_event() -> Event {
    let button = |button, pressed| Event::PointerButton { pos: any_place(), button, pressed, modifiers: Modifiers::NONE };
    match kani::any::<u8>() {
        0 => button(PointerButton::Primary, true),
        1 => button(PointerButton::Primary, false),
        2 => Event::PointerMoved(any_place()),
        3 => button(PointerButton::Secondary, false),
        4 => Event::ModifiersChanged(Modifiers::NONE),
        _ => Event::Copy,
    }
}

/// [`InputSplit::share`], wherever a release and a drag part the events, and however many frames a release has parted: the place is never past the end, a frame that ends at a release counts one,
/// and the frame after [`MAX_PARTED`] of them in a row gives all there is and counts from 0 again.
#[kani::proof]
#[kani::unwind(5)]
#[kani::stub(release_end, any_release_end)]
#[kani::stub(InputSplit::share_drags, any_cut)]
fn a_frame_is_given_no_more_than_there_is_and_the_ninth_parted_one_all() {
    let events = ManuallyDrop::new([Event::Copy, Event::Cut, Event::Copy]);
    let count: usize = kani::any();
    kani::assume(count <= events.len());
    let mut split = ManuallyDrop::new(InputSplit::default());
    let before: u8 = kani::any();
    kani::assume(before <= MAX_PARTED);
    split.parted = before;
    let end = split.share(6.0, &events[..count]);
    assert!(end <= count && split.parted <= MAX_PARTED);
    let limit = LIMIT.load(Ordering::Relaxed);
    if limit == count {
        assert!(split.parted == 0);
    } else if end < limit {
        assert!(split.parted == before);
    } else if before < MAX_PARTED {
        assert!(end == limit && split.parted == before + 1);
    } else {
        assert!(end == count && split.parted == 0);
    }
    kani::cover!((end < count) & (split.parted == MAX_PARTED), "the eighth parted frame");
    kani::cover!((before == MAX_PARTED) & (end == count) & (limit < count), "the ninth");
}

/// [`release_end`] of any three events, with and without a button that was down before them: a place it gives stands right after a release of the primary button and before the end, with something
/// after it that has to wait. It gives none only where nothing that has to wait follows a release, or where the release is a click and the next click of a double click is among what follows.
#[kani::proof]
#[kani::unwind(5)]
#[kani::stub(egui::Pos2::distance, along)]
fn what_waits_stands_right_behind_a_release_of_the_primary_button() {
    let events = ManuallyDrop::new([any_event(), any_event(), any_event()]);
    let clicking = if kani::any() { Some(any_place()) } else { None };
    let got = release_end(6.0, clicking, &events[..]);
    let is_release = |event: &Event| matches!(event, Event::PointerButton { button: PointerButton::Primary, pressed: false, .. });
    let is_press = |event: &Event| matches!(event, Event::PointerButton { button: PointerButton::Primary, pressed: true, .. });
    let waits = |event: &Event| matches!(event, Event::Copy | Event::ModifiersChanged(_));
    match got {
        Some(end) => {
            assert!(end >= 1 && end < events.len());
            assert!(is_release(&events[end - 1]));
            assert!(waits(&events[end]) || (end == 1 && waits(&events[2])));
        }
        None => {
            assert!(!(is_release(&events[1]) && waits(&events[2])));
            let keys_changed = matches!(events[1], Event::ModifiersChanged(_));
            assert!(!(is_release(&events[0]) && waits(&events[1])) || (keys_changed && is_press(&events[2])));
            assert!(!(is_release(&events[0]) && waits(&events[2])) || is_press(&events[1]));
        }
    }
    kani::cover!(got == Some(2), "a key right behind a release");
    kani::cover!(got.is_none() & is_release(&events[0]) & is_press(&events[1]) & waits(&events[2]), "a double click");
}
