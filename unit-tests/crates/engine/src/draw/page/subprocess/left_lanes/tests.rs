//! Unit tests of the words for swimlanes that stay behind.

use super::LeftLanes;

#[test]
fn spp_r50_the_words_count_the_shapes_that_moved_and_beside_a_copied_flowchart_those_without_lanes() {
    let untold = |untold: usize| LeftLanes { untold, pool: false };
    let without = |who: &str| vec![format!("{who} swimlanes, which DiaCraft cannot copy.")];
    assert!(untold(0).words(3, "Pay", true).is_empty());
    assert_eq!(untold(2).words(3, "Pay", false), without("3 shapes moved to page \"Pay\" without their"));
    assert_eq!(untold(1).words(1, "Pay", false), without("1 shape moved to page \"Pay\" without its"));
    assert_eq!(untold(1).words(3, "Pay", true), without("1 shape moved to page \"Pay\" without its"));
    let pool = LeftLanes { untold: 0, pool: true }.words(2, "Pay", false);
    assert_eq!(pool, ["2 shapes moved to page \"Pay\". The pool stays here: a sub-process page has none."]);
}
