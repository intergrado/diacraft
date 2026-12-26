use std::time::Duration;

use super::{TRANSFER_DWELL, dwell_left, rested};

#[test]
fn a_rest_on_a_tab_shows_its_page_after_the_dwell_and_starts_again_on_another_tab() {
    let ms = Duration::from_millis;
    let rest = rested(None, Some(2), ms(1000));
    assert_eq!(rest, Some((2, ms(1000))));
    assert_eq!(rested(rest, Some(2), ms(1300)), rest, "the same tab keeps its start");
    assert_eq!(rested(rest, Some(3), ms(1300)), Some((3, ms(1300))), "another tab starts again");
    assert_eq!(rested(rest, None, ms(1300)), None, "off the tabs, no rest");
    assert_eq!(dwell_left(ms(1000), ms(1300)), Some(ms(100)));
    assert_eq!(dwell_left(ms(1000), ms(1400)), None, "the page shows once the dwell has passed");
    assert_eq!(dwell_left(ms(1000), ms(5000)), None);
    assert_eq!(dwell_left(ms(1000), ms(900)), Some(TRANSFER_DWELL), "a clock that went back counts no time");
}
