//! A percentage after a press of the plus or the minus button (`stepped`).
//!
//! That each press moves a percentage in hundredths by one is held by a unit test, which goes over all 10,001 of them.
use super::*;

/// `stepped` for **any** percentage that is a number, both infinities included: from 0 to 100, and never past the end the press goes to.
#[kani::proof]
fn a_press_leaves_a_percentage_from_nothing_to_all() {
    let percent: f64 = kani::any();
    kani::assume(!percent.is_nan());
    let step = if kani::any() { Step::Up } else { Step::Down };
    let found = stepped(percent, step);
    assert!((0.0 <= found) & (found <= 100.0));
    assert!((step == Step::Down) | (percent < 99.0) | (found == 100.0));
    assert!((step == Step::Up) | (percent > 1.0) | (found == 0.0));
    kani::cover!((step == Step::Up) & (found == 100.0) & (percent == 99.5), "a step past the end lands on it");
    kani::cover!((step == Step::Down) & (found == 49.0), "a step down");
}
