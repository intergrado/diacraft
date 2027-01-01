//! Which key new content gets when others have its stamp.

use super::first_place;

/// Any four entries of one stamp, each with this content or with other content, and any of them missing: the place is the first that is free or has this content, and it is found after at most one
/// turn more than there are entries.
#[kani::proof]
#[kani::unwind(7)]
fn content_gets_the_first_place_that_is_free_or_its_own() {
    let held: [Option<bool>; 4] = kani::any();
    let at = |place: usize| place.checked_sub(1).and_then(|at| held.get(at)).copied().flatten();
    let (place, is_new) = first_place(at);
    assert!((1..=held.len() + 1).contains(&place));
    assert!((1..place).all(|before| at(before) == Some(false)));
    assert!(at(place) == if is_new { None } else { Some(true) });
    kani::cover!(place == 5, "every place has other content");
    kani::cover!(place == 3 && !is_new, "the third has this content");
}
