//! The half size of the blue box when one of its sides is dragged (`Side::half_of`).
use super::*;

/// `Side::half_of` for **any** finite box and a side dragged to **any** finite place: a size above 0 the way the side goes, however far past the opposite side it is dragged, and none the
/// other way. `zoom_for` divides by it.
#[kani::proof]
fn a_side_dragged_leaves_a_box_of_some_size() {
    let place = || {
        let at: f32 = kani::any();
        kani::assume(at.abs() <= 1.0e6);
        at
    };
    let shown = Rect::from_min_max(egui::pos2(place(), place()), egui::pos2(place(), place()));
    let side = Side::ALL[usize::from(kani::any::<u8>() & 3)];
    let half = side.half_of(shown, place());
    let (its, other) = if side.upright() { (half.x, half.y) } else { (half.y, half.x) };
    assert!((its >= 0.000_4) & (its <= 1.0e6) & (other == 0.0));
    kani::cover!((its < 0.001) & (side == Side::Top), "past the opposite side");
    kani::cover!((its > 100.0) & (side == Side::Right), "a side dragged out");
}
