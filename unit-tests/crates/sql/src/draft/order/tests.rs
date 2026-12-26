//! Where new columns go.

use super::*;

#[test]
fn a_column_goes_last_first_or_after_another() {
    let mut order = Order::default();
    assert_eq!(order.places().count(), 0);
    for position in [Position::First, Position::Last, Position::First, Position::After(0), Position::After(1), Position::Last, Position::After(99)] {
        order.add(position);
    }
    // 0; 0 1; 2 0 1; 2 0 3 1; 2 0 3 1 4; 2 0 3 1 4 5; and after one that is not there it is the first.
    assert_eq!(order.places().collect::<Vec<_>>(), [6, 2, 0, 3, 1, 4, 5]);
}
