use super::*;

fn close(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.01)
}

#[test]
fn equal_shares_give_equal_heights_that_fill_the_room() {
    assert!(close(&heights(&[1.0, 1.0], 400.0, 80.0), &[200.0, 200.0]));
    assert!(close(&heights(&[1.0, 1.0, 1.0], 300.0, 80.0), &[100.0, 100.0, 100.0]));
}

#[test]
fn heights_go_by_the_shares() {
    assert!(close(&heights(&[3.0, 1.0], 400.0, 80.0), &[300.0, 100.0]));
}

#[test]
fn a_space_below_the_least_height_gets_it_and_the_rest_is_shared() {
    assert!(close(&heights(&[9.0, 0.5, 0.5], 500.0, 80.0), &[340.0, 80.0, 80.0]));
}

#[test]
fn room_too_small_for_the_least_height_is_shared_equally() {
    assert!(close(&heights(&[3.0, 1.0], 100.0, 80.0), &[50.0, 50.0]));
}

#[test]
fn a_share_that_is_no_positive_number_counts_as_an_ordinary_one() {
    assert!(close(&heights(&[f32::NAN, -2.0, 0.0], 300.0, 80.0), &[100.0, 100.0, 100.0]));
}

#[test]
fn a_border_moves_height_between_the_two_beside_it() {
    let moved = moved(&[200.0, 200.0, 200.0], 1, 50.0, 80.0).expect("there is such a border");
    assert!(close(&moved, &[200.0, 250.0, 150.0]));
}

#[test]
fn a_border_stops_at_the_least_height() {
    assert!(close(&moved(&[200.0, 200.0], 0, 500.0, 80.0).expect("a border"), &[320.0, 80.0]));
    assert!(close(&moved(&[200.0, 200.0], 0, -500.0, 80.0).expect("a border"), &[80.0, 320.0]));
}

#[test]
fn there_is_no_border_after_the_last_space() {
    assert!(moved(&[200.0, 200.0], 1, 10.0, 80.0).is_none());
    assert!(moved(&[], 0, 10.0, 80.0).is_none());
}

#[test]
fn shares_of_heights_give_the_heights_again() {
    let heights_now = [300.0, 100.0, 200.0];
    let shares = shares_from(&heights_now);
    assert!((shares.iter().sum::<f32>() / 3.0 - 1.0).abs() < 0.001, "one for an average space: {shares:?}");
    assert!(close(&heights(&shares, 600.0, 80.0), &heights_now));
}

/// Whatever the shares are that a person's settings give back, from next to nothing to 20,000 and none at all: the heights fill the room, and none is lower than the least by more than a
/// hair while the room holds that.
#[test]
fn the_heights_fill_the_room_for_every_set_of_shares() {
    const SHARES: [f32; 11] = [f32::NAN, 0.0, 1.0e-30, 1.0e-6, 0.05, 0.3, 1.0, 1.7, 3.0, 18.0, 20_000.0];
    let sets = |spaces: u32| {
        (0..SHARES.len().pow(spaces)).map(move |set| (0..spaces).map(|at| SHARES[set / SHARES.len().pow(at) % SHARES.len()]).collect::<Vec<f32>>())
    };
    for shares in (1..=4).flat_map(sets) {
        let n = shares.len() as f32;
        for (least, room) in [(80.0, 0.0), (80.0, 79.9), (80.0, 80.0 * n), (80.0, 611.3), (200.0, 200.0 * n), (200.0, 3_840.0)] {
            let found = heights(&shares, room, least);
            let what = format!("{shares:?} in {room}, {least} at the least: {found:?}");
            assert!(found.iter().all(|height| height.is_finite() && *height >= 0.0), "{what}");
            assert!((found.iter().sum::<f32>() - room).abs() < 0.01, "{what}");
            assert!(room < least * n || found.iter().all(|height| *height > least - 0.001), "{what}");
        }
    }
}
