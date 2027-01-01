//! The thumb of a scroll bar on its track (`Thumb`).
//!
//! `Axis::fraction` is stood in for by any number from 0 to 1, which it is for every axis (`axis/kani_proofs.rs`): so the place of the thumb is proved without a division.
use super::*;

/// Any number from 0 to 1.
fn any_fraction(_axis: &Axis) -> f64 {
    let fraction: f64 = kani::any();
    kani::assume((0.0 <= fraction) & (fraction <= 1.0));
    fraction
}

/// `Thumb::of` on a track of **any** length, NaN and both infinities included, for any range that has an end and any view in it: the thumb is as long as its track or shorter, 20 points at the
/// least where the track is, and stands on the track with the room it has beside it.
#[kani::proof]
#[kani::stub(crate::canvas::scroll::axis::Axis::fraction, any_fraction)]
fn a_thumb_lies_on_its_track() {
    let axis = Axis { view_start: 0.0, view_length: kani::any(), low: kani::any(), high: kani::any() };
    kani::assume((axis.view_length > 0.0) & axis.view_length.is_finite());
    kani::assume((-1.0e7 <= axis.low) & (axis.low < axis.high) & (axis.high <= 1.0e7));
    let track: f32 = kani::any();
    let thumb = Thumb::of(&axis, track);
    let long = if track.is_finite() & (track > 0.0) { track } else { 0.0 };
    assert!((thumb.length <= long) & ((thumb.length >= LEAST_THUMB) | (thumb.length == long)));
    assert!(thumb.free == long - thumb.length);
    assert!((0.0 <= thumb.at) & (thumb.at <= thumb.free));
    kani::cover!(track.is_nan(), "a track that is no number");
    kani::cover!((long > 20.0) & (thumb.length == 20.0), "a view of a small part");
    kani::cover!((thumb.length > 20.0) & (thumb.length < long) & (thumb.at > 0.0), "a thumb between");
    kani::cover!((long > 0.0) & (long < 20.0), "a track shorter than the least thumb");
}

/// `Thumb::fraction_at` for the pointer **anywhere** and any room beside the thumb: a share from 0 to 1.
#[kani::proof]
fn a_place_of_the_thumb_stands_for_a_share_from_nothing_to_all() {
    let thumb = Thumb { at: 0.0, length: 20.0, free: kani::any() };
    kani::assume((0.0 <= thumb.free) & thumb.free.is_finite());
    let at: f32 = kani::any();
    kani::assume(!at.is_nan());
    let found = thumb.fraction_at(at);
    assert!((0.0 <= found) & (found <= 1.0));
    assert!((at > 0.0) | (found == 0.0));
    assert!((at < thumb.free) | (thumb.free == 0.0) | (found == 1.0));
    kani::cover!((0.0 < found) & (found < 1.0), "between");
    kani::cover!((thumb.free == 0.0) & (at > 100.0), "a thumb with no room beside it");
}
