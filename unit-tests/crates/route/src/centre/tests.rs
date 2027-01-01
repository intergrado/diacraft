//! The far end of the room of a leg that turns late: the law the Kani harnesses of this file state, on random boxes whose sides often meet the leg and each other.

use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

use super::{EPS, Rect, Span, Zone, places, slide_bounds, slide_is_clear};

fn quarters(v: i32) -> f64 {
    f64::from(v) / 4.0
}

fn zone() -> impl Strategy<Value = Zone> {
    (0i32..40, 0i32..40, 1i32..16, 1i32..16, prop::bool::weighted(0.2), prop::bool::weighted(0.2)).prop_map(|(x, y, w, h, pass_nb, pass_mid)| Zone {
        r: Rect { x0: quarters(x), y0: quarters(y), x1: quarters(x + w), y1: quarters(y + h) },
        pass_nb,
        pass_mid,
    })
}

/// A leg between two that run to the right.
fn span() -> impl Strategy<Value = Span> {
    (0i32..40, 0i32..20, 0i32..20, 0i32..40, 1i32..40).prop_map(|(from, on, off, y, up)| {
        let (v1, v3) = (quarters(y), quarters(y + up));
        Span { c0: quarters(from + on), v1, v3, vlo: v1, vhi: v3, from: quarters(from), to: quarters(from + on + off) }
    })
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 4_000, failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("proptest-regressions"))), ..ProptestConfig::default() })]

    #[test]
    fn a_slide_to_the_far_end_enters_no_box_and_stays_in_its_room(mut zones in prop::collection::vec(zone(), 0..8), span in span(), beyond in 0i32..12) {
        zones.retain(|z| slide_is_clear(&[*z], span, span.c0));
        let late = span.to + quarters(beyond);
        let [far, middle] = places(&zones, span, Some(late));
        let (lo, reach) = slide_bounds(&zones, span);
        prop_assert!(far.is_some(), "a leg that enters no box has a far end: {span:?}");
        for place in [far, middle].into_iter().flatten() {
            prop_assert!(slide_is_clear(&zones, span, place), "{place} enters a box: {span:?} {zones:?}");
        }
        prop_assert!(far.is_some_and(|far| far >= lo - EPS && (far - late.min(reach)).abs() <= EPS), "{far:?} is not the far end of {lo} to {reach}, {late} at most");
        prop_assert_eq!(places(&zones, span, None)[0], None, "a leg that does not turn late has the middle alone");
    }
}
