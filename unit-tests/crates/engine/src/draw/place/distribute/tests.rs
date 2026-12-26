use super::*;

/// A span whose place in the drawing order is its `ID`.
fn span(id: u32, low: f64, high: f64) -> Span {
    Span { id, low, high, rank: id as usize }
}

fn keyed(layout: &Layout) -> Vec<(u32, f64)> {
    layout.order.iter().zip(&layout.keys).map(|(s, k)| (s.id, *k)).collect()
}

#[test]
fn left_edges_at_0_1_and_10_come_to_0_5_and_10() {
    let shapes = [span(1, 0.0, 1.5), span(2, 1.0, 2.5), span(3, 10.0, 11.5)];
    let layout = layout(&shapes, Way::Low).unwrap();
    assert_eq!(keyed(&layout), [(1, 0.0), (2, 5.0), (3, 10.0)]);
    assert_eq!(layout.shifts(Way::Low), [(2, 4.0)]);
}

#[test]
fn the_order_the_shapes_are_given_in_does_not_matter() {
    let shapes = [span(1, 0.0, 2.0), span(2, 1.0, 1.5), span(3, 5.0, 6.0), span(4, 9.0, 12.0), span(5, 3.0, 3.5)];
    for way in [Way::Spacing, Way::Low, Way::Middle, Way::High] {
        let want = layout(&shapes, way).unwrap();
        let mut turned = shapes;
        for _ in 0..shapes.len() {
            turned.rotate_left(1);
            assert_eq!(layout(&turned, way).unwrap(), want, "{way:?}");
        }
        turned.reverse();
        assert_eq!(layout(&turned, way).unwrap(), want, "{way:?}");
    }
}

#[test]
fn the_first_and_the_last_never_move() {
    let shapes = [span(7, 4.0, 5.0), span(2, 0.0, 3.0), span(9, 20.0, 22.0), span(1, 6.0, 6.5), span(5, 9.0, 15.0)];
    for way in [Way::Spacing, Way::Low, Way::Middle, Way::High] {
        let layout = layout(&shapes, way).unwrap();
        let moved: Vec<u32> = layout.shifts(way).into_iter().map(|(id, _)| id).collect();
        assert!(!moved.contains(&2) && !moved.contains(&9), "{way:?}: {moved:?}");
    }
}

#[test]
fn even_space_makes_the_gaps_equal_and_a_negative_gap_is_still_equal() {
    let shapes = [span(1, 0.0, 2.0), span(2, 0.5, 2.5), span(3, 3.0, 5.0)];
    let layout = layout(&shapes, Way::Spacing).unwrap();
    // The span 0 to 5 holds 6 of boxes: two gaps of -0.5.
    assert_eq!(keyed(&layout), [(1, 0.0), (2, 1.5), (3, 3.0)]);
    let wide = [span(1, 0.0, 1.0), span(2, 2.0, 5.0), span(3, 10.0, 11.0), span(4, 12.0, 13.0)];
    let layout = layout_of(&wide);
    let gaps: Vec<f64> = layout.order.iter().zip(&layout.keys).collect::<Vec<_>>().windows(2).map(|w| w[1].1 - (w[0].1 + w[0].0.size())).collect();
    assert!(gaps.iter().all(|g| (g - gaps[0]).abs() < 1.0e-12), "{gaps:?}");
}

fn layout_of(spans: &[Span]) -> Layout {
    layout(spans, Way::Spacing).unwrap()
}

#[test]
fn shapes_equal_in_the_key_keep_the_pages_drawing_order() {
    // Three share a right edge: they are put as they are drawn (by rank), however they are listed and whatever their other edge is.
    let shapes = [span(4, 0.0, 10.0), span(3, 2.0, 4.0), span(2, 3.0, 4.0), span(1, 1.0, 4.0), span(5, 8.0, 10.0)];
    let layout = layout(&shapes, Way::High).unwrap();
    assert_eq!(layout.order.iter().map(|s| s.id).collect::<Vec<_>>(), [1, 2, 3, 4, 5]);
    // A shape drawn first by rank, not by `ID`: the rank is the order, and `ID` only breaks a tie of rank.
    let later = [Span { id: 1, low: 0.0, high: 4.0, rank: 9 }, Span { id: 2, low: 1.0, high: 4.0, rank: 3 }, span(7, 8.0, 10.0), span(8, 20.0, 24.0)];
    let layout = layout_of_ways(&later);
    assert_eq!(layout.order.iter().map(|s| s.id).collect::<Vec<_>>(), [2, 1, 7, 8]);
}

fn layout_of_ways(spans: &[Span]) -> Layout {
    layout(spans, Way::High).unwrap()
}

#[test]
fn fewer_than_three_shapes_and_numbers_that_are_not_numbers_give_no_layout() {
    assert!(layout(&[span(1, 0.0, 1.0), span(2, 2.0, 3.0)], Way::Spacing).is_none());
    assert!(layout(&[], Way::Low).is_none());
    assert!(layout(&[span(1, 0.0, 1.0), span(2, f64::NAN, 3.0), span(3, 5.0, 6.0)], Way::Low).is_none());
    assert!(layout(&[span(1, 0.0, 1.0), span(2, 2.0, f64::INFINITY), span(3, 5.0, 6.0)], Way::Middle).is_none());
    // A box wider than a number can hold: its size is no number.
    assert!(layout(&[span(1, -f64::MAX, f64::MAX), span(2, 0.0, 1.0), span(3, f64::MAX, f64::MAX)], Way::Spacing).is_none());
}

#[test]
fn a_distribution_already_in_place_moves_nothing() {
    let shapes = [span(1, 0.0, 1.0), span(2, 2.0, 3.0), span(3, 4.0, 5.0), span(4, 6.0, 7.0)];
    for way in [Way::Spacing, Way::Low, Way::Middle, Way::High] {
        assert!(layout(&shapes, way).unwrap().shifts(way).is_empty(), "{way:?}");
    }
}
