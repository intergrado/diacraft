//! How far a part of the page that glides is from its place (`still_away`).
use super::*;

/// `still_away` for a part that comes from **any** finite way off: at the start of the glide it is where it was, at the end it is at its place, to the last bit.
#[kani::proof]
fn a_part_leaves_from_where_it_was_and_comes_to_its_place() {
    let back: P = (kani::any(), kani::any());
    kani::assume(back.0.is_finite() & back.1.is_finite());
    let (start, end) = (still_away(back, 0.0), still_away(back, 1.0));
    assert!((start.0 == back.0) & (start.1 == back.1));
    assert!((end.0 == 0.0) & (end.1 == 0.0));
    kani::cover!(back.0 < -1.0e300, "a part from very far away");
}

/// `still_away` on the way, at a share of it in 256ths: never farther than where the part came from, and on that side of its place.
#[kani::proof]
fn a_part_on_its_way_is_between_the_two_places() {
    let back: f64 = kani::any();
    kani::assume(back.is_finite());
    let share = f64::from(kani::any::<u8>()) / 256.0;
    let (found, _) = still_away((back, 0.0), share);
    assert!(if back >= 0.0 { (0.0 <= found) & (found <= back) } else { (back <= found) & (found <= 0.0) });
    kani::cover!((share == 0.5) & (found == 1.0), "half way of two inches");
}
