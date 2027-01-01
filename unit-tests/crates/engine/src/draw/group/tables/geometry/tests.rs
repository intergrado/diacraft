//! Where a point of the lines stands when the edges of a table move: the search by halves against a look at every edge.

use proptest::prelude::*;

use super::moved_edge;

/// The place of the edge that [`moved_edge`] goes by for a point at `at`: the new edges stand so far apart that the answer tells it.
fn chosen(edges: &[f64], at: f64) -> usize {
    let far = |place: usize| f64::from(u32::try_from(place).unwrap()) * 1e6;
    let new: Vec<f64> = (0..edges.len()).map(far).collect();
    let moved = moved_edge(edges, &new, at);
    let place = (0..edges.len()).find(|&place| (moved - far(place)).abs() < 5e5).expect("an edge near the point");
    assert!((moved - far(place) - (at - edges[place])).abs() < 1e-3, "the point keeps its distance from the edge {place}");
    place
}

/// The first of the edges next to `at`, looked for among all of them.
fn nearest(edges: &[f64], at: f64) -> usize {
    (0..edges.len()).min_by(|&one, &other| (edges[one] - at).abs().total_cmp(&(edges[other] - at).abs())).expect("an edge")
}

/// Every choice of the edges 0 to 8, and every point from 1 before them to 1 after them in steps of a quarter: a point just between two edges goes by the one before it.
#[test]
fn the_search_by_halves_finds_the_edge_that_a_look_at_all_finds() {
    let mut between = 0;
    for choice in 1_u32..1 << 9 {
        let edges: Vec<f64> = (0..9).filter(|edge| choice >> edge & 1 == 1).map(f64::from).collect();
        for quarter in -4..=36 {
            let at = f64::from(quarter) / 4.0;
            let place = chosen(&edges, at);
            assert_eq!(place, nearest(&edges, at), "{at} among {edges:?}");
            between += usize::from(edges.get(place + 1).is_some_and(|next| (next - at).abs() == (edges[place] - at).abs()));
        }
    }
    assert!(between > 0, "no point stood just between two edges");
}

/// Without an edge a point stays where it is.
#[test]
fn a_point_with_no_edge_stays() {
    assert_eq!(moved_edge(&[], &[], 3.5), 3.5);
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    /// Edges of any table, some of them at one place: no edge is nearer to the point than the one it goes by.
    #[test]
    fn no_edge_is_nearer_than_the_one_a_point_goes_by(steps in proptest::collection::vec(prop_oneof![1 => Just(0.0), 9 => 0.0..100.0f64], 1..40), share in -0.1..1.1f64) {
        let edges: Vec<f64> = steps.iter().scan(0.0, |sum, step| { *sum += step; Some(*sum) }).collect();
        let at = share * edges.last().unwrap();
        let place = chosen(&edges, at);
        let least = (edges[nearest(&edges, at)] - at).abs();
        prop_assert!((edges[place] - at).abs() <= least, "{} of {:?} for {}", place, edges, at);
    }
}
