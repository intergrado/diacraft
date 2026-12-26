use super::*;

const PAGE: P = (8.0, 10.0);

fn span(low: P, high: P) -> Span {
    Span::round(&[low, high])
}

#[test]
fn a_box_is_round_its_points_and_one_that_is_no_number_makes_none() {
    let found = Span::round(&[(3.0, 1.0), (1.0, 4.0), (2.0, 2.0)]);
    assert_eq!((found.across(), found.up()), (Some((1.0, 3.0)), Some((1.0, 4.0))));
    assert_eq!(Span::round(&[]), Span::default());
    assert_eq!(Span::round(&[(1.0, 1.0), (f64::NAN, 2.0)]), Span::default());
    assert_eq!(Span::round(&[(1.0, f64::INFINITY)]), Span::default());
}

#[test]
fn joined_boxes_hold_both_and_nothing_adds_nothing() {
    let (a, b) = (span((1.0, 1.0), (2.0, 2.0)), span((4.0, 0.0), (5.0, 1.0)));
    assert_eq!(a.joined(b), span((1.0, 0.0), (5.0, 2.0)));
    assert_eq!((a.joined(Span::default()), Span::default().joined(a)), (a, a));
    assert_eq!(a.carried((3.0, -1.0)), span((4.0, 0.0), (5.0, 1.0)));
    assert_eq!(Span::default().carried((3.0, -1.0)), Span::default());
}

#[test]
fn only_what_is_on_the_page_counts() {
    assert_eq!(span((-1.0, 2.0), (3.0, 12.0)).on_page(PAGE), span((0.0, 2.0), (3.0, 10.0)));
    for off in [span((9.0, 1.0), (10.0, 2.0)), span((8.0, 1.0), (9.0, 2.0)), span((-2.0, 1.0), (0.0, 2.0)), span((1.0, 10.0), (2.0, 11.0))] {
        assert_eq!(off.on_page(PAGE), Span::default(), "{off:?} is off the page, or touches it from outside");
    }
    // A line drawn along the edge has no thickness to touch it with: it is on the page.
    for on in [span((0.0, 1.0), (0.0, 9.0)), span((8.0, 1.0), (8.0, 9.0)), span((1.0, 10.0), (7.0, 10.0))] {
        assert_eq!(on.on_page(PAGE), on);
    }
}

#[test]
fn a_box_is_within_the_page_when_all_of_it_is() {
    assert!(span((0.0, 0.0), PAGE).is_within(PAGE));
    assert!(Span::default().is_within(PAGE));
    assert!(!span((-0.1, 0.0), (1.0, 1.0)).is_within(PAGE));
    assert!(!span((1.0, 1.0), (2.0, 10.1)).is_within(PAGE));
}
