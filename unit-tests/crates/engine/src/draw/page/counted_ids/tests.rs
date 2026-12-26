use super::*;

/// The last `ID` with as many above it, up to the limit, as a page may hold shapes.
const LAST_WITH_ROOM: u32 = 2_146_483_647;

#[test]
fn a_stray_counts_for_nothing_and_the_limit_itself_counts() {
    assert_eq!(COUNTED_ID_LIMIT, 2_147_483_647);
    assert_eq!([0, 1, COUNTED_ID_LIMIT].map(counted), [0, 1, COUNTED_ID_LIMIT]);
    assert_eq!([COUNTED_ID_LIMIT + 1, u32::MAX].map(counted), [0, 0]);
}

#[test]
fn the_highest_is_the_highest_that_is_no_strays() {
    assert_eq!(counted_highest([]), 0);
    assert_eq!(counted_highest([1, 2, u32::MAX]), 2);
    assert_eq!(counted_highest([COUNTED_ID_LIMIT + 1, 7, 3, u32::MAX]), 7);
    assert_eq!(counted_highest([u32::MAX]), 0, "a page of a stray alone starts at the first ID");
    assert_eq!(counted_highest(Some(9)), 9);
    assert_eq!(counted_highest(None), 0);
}

#[test]
fn a_page_with_no_room_for_as_many_shapes_as_a_page_holds_has_no_next_id() {
    assert_eq!(counted_highest([1, LAST_WITH_ROOM]), LAST_WITH_ROOM);
    assert_eq!(LAST_WITH_ROOM as usize + MAX_SHAPES_PER_PAGE, COUNTED_ID_LIMIT as usize, "the last of a full page of new shapes is at the limit");
    for last in [LAST_WITH_ROOM + 1, COUNTED_ID_LIMIT - 1, COUNTED_ID_LIMIT] {
        for ids in [[1, last, u32::MAX], [last, u32::MAX, 1]] {
            assert_eq!(counted_highest(ids).checked_add(1), None, "{ids:?}");
        }
    }
}
