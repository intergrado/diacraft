//! The names of the months.

use super::month_name;

#[test]
fn a_month_has_its_name_and_a_number_that_is_no_month_has_none() {
    assert_eq!((month_name(1), month_name(12)), ("January", "December"));
    for none in [0, 13, -1] {
        assert_eq!(month_name(none), "", "{none}");
    }
}
