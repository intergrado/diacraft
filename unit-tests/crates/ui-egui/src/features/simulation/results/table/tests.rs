use super::*;

#[test]
fn a_line_is_brought_into_view_from_above_and_from_below() {
    assert_eq!(revealed(0, 44.0, 100.0), 0.0);
    assert_eq!(revealed(3, 0.0, 100.0), 0.0, "it is in view");
    assert_eq!(revealed(10, 0.0, 100.0), 10.0 * ROW_H + ROW_H - 100.0);
}
