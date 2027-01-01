//! Unit tests of which connectors go to the new page: the rule of their ends, on plain values.

use super::{EndAt, Line, moving_lines};

const FREE: EndAt = EndAt::Free;
const GOING: EndAt = EndAt::Going;
const STAYING: EndAt = EndAt::Staying;

fn line(begin: EndAt, end: EndAt) -> Line {
    Line { ends: [begin, end], along: false }
}

/// Whether each of `lines`, given by its two ends, goes.
fn goes(lines: &[(EndAt, EndAt)]) -> Vec<bool> {
    moving_lines(&lines.iter().map(|(begin, end)| line(*begin, *end)).collect::<Vec<_>>())
}

#[test]
fn spp_r27_a_connector_goes_when_both_its_ends_are_on_what_goes() {
    // The first is also a connector from a shape to itself.
    for (ends, wanted) in [
        ((GOING, GOING), true),
        ((GOING, STAYING), false),
        ((STAYING, GOING), false),
        ((GOING, FREE), false),
        ((FREE, GOING), false),
        ((STAYING, STAYING), false),
        ((FREE, STAYING), false),
        ((FREE, FREE), false),
    ] {
        assert_eq!(goes(&[ends]), [wanted], "{ends:?}");
    }
}

#[test]
fn spp_r27_a_connector_that_goes_along_goes_when_it_is_glued_to_nothing_and_only_then() {
    for (ends, wanted) in [([FREE, FREE], true), ([GOING, FREE], false), ([FREE, STAYING], false), ([GOING, GOING], true)] {
        assert_eq!(moving_lines(&[Line { ends, along: true }]), [wanted], "{ends:?}");
    }
}

#[test]
fn spp_r27_an_end_on_another_connector_counts_by_where_that_one_goes() {
    let on = EndAt::Line;
    assert_eq!(goes(&[(GOING, on(1)), (GOING, GOING)]), [true, true]);
    assert_eq!(goes(&[(GOING, on(1)), (GOING, STAYING)]), [false, false]);
    assert_eq!(goes(&[(on(1), on(2)), (GOING, GOING), (GOING, GOING)]), [true; 3]);
    assert_eq!(goes(&[(on(1), on(2)), (GOING, GOING), (FREE, GOING)]), [false, true, false]);
    assert_eq!(goes(&[(STAYING, on(1)), (GOING, GOING)]), [false, true]);
}

#[test]
fn spp_r27_a_ring_ends_and_stays() {
    let on = EndAt::Line;
    assert_eq!(goes(&[(GOING, on(1)), (GOING, on(2)), (GOING, on(0))]), [false; 3]);
    assert_eq!(goes(&[(GOING, on(0))]), [false], "one glued to itself");
    assert_eq!(
        goes(&[(on(1), on(1)), (on(0), on(0)), (GOING, on(1)), (GOING, GOING)]),
        [false, false, false, true],
        "what hangs on a ring stays too"
    );
    assert_eq!(goes(&[(GOING, on(7))]), [false], "a place that no connector has");
}

#[test]
fn spp_v28_a_chain_is_settled_with_three_looks_at_a_connector_at_most() {
    const N: usize = 10_000;
    let forward = |last: EndAt| (0..N).map(|at| (GOING, if at + 1 == N { last } else { EndAt::Line(at + 1) })).collect::<Vec<_>>();
    let backward = |first: EndAt| (0..N).map(|at| (if at == 0 { first } else { EndAt::Line(at - 1) }, GOING)).collect::<Vec<_>>();
    for (chain, wanted) in [(forward(GOING), true), (forward(STAYING), false), (backward(GOING), true), (backward(FREE), false)] {
        crate::tally::draw::reset();
        assert_eq!(goes(&chain), vec![wanted; N]);
        let looks = crate::tally::draw::moving_lines_looked_at();
        assert!((N..=3 * N).contains(&looks), "{looks} looks at {N} connectors");
    }
}
