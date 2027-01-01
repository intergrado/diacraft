//! How far a glide is along its way (`share`, `along`).
use super::*;

/// `share` for **any** time since a glide began, to the nanosecond: from 0 to 1, 0 at the start and 1 from the end on.
#[kani::proof]
fn a_glide_is_over_by_a_share_of_its_time_from_nothing_to_all() {
    let nanos: u32 = kani::any();
    kani::assume(nanos < 1_000_000_000);
    let passed = Duration::new(kani::any(), nanos);
    let found = share(passed);
    assert!((0.0 <= found) & (found <= 1.0));
    assert!((passed < LASTS) | (found == 1.0));
    assert!((found == 0.0) == passed.is_zero());
    kani::cover!((found > 0.0) & (found < 1.0), "on the way");
    kani::cover!(passed.as_secs() > 1_000_000, "a window that stood still for days");
}

/// `along` for **any** share that is a number, both infinities included: from 0 to 1, so that nothing is ever painted past its place or before the place it came from.
#[kani::proof]
fn a_glide_is_never_past_its_end_nor_before_its_start() {
    let time: f64 = kani::any();
    kani::assume(!time.is_nan());
    let found = along(time);
    assert!((0.0 <= found) & (found <= 1.0));
    assert!((time > 0.0) | (found == 0.0));
    assert!((time < 1.0) | (found == 1.0));
    kani::cover!((0.5 < found) & (found < 1.0), "past the middle");
}
