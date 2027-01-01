//! What the buckets of the slanted legs hold: a bounded number of pieces for each leg, in whatever order legs of different lengths come, and the count of them kept right.

use super::*;

/// A leg of 2 by 1.5 on a row, and one of 128 by 128 above it, by number.
fn short(k: u32) -> (Point, Point) {
    let x = f64::from(k) * 4.0;
    (Point::new(x, 0.0), Point::new(x + 2.0, 1.5))
}

fn long(k: u32) -> (Point, Point) {
    let (x, y) = (f64::from(k) * 4.0, f64::from(k) + 10.0);
    (Point::new(x, y), Point::new(x + 128.0, y + 128.0))
}

/// The pieces the legs there are would be cut into, counted again.
fn recounted(slants: &Slants) -> usize {
    slants.by_wire.values().map(|legs| weight(legs, slants.cell)).sum()
}

/// A thousand short legs and then two thousand that are 64 times as long: buckets made for the short ones alone would hold 64 pieces of each long one.
#[test]
fn legs_far_longer_than_those_before_them_do_not_fill_the_buckets() {
    let all = || (0..1_000).map(short).chain((0..2_000).map(long)).zip(0u32..);
    let mut slants = Slants::none();
    for (leg, id) in all() {
        slants.keep(id, vec![leg]);
        slants.bucket(id);
        assert!(slants.pieces <= 10 * (slants.live + 16), "{} pieces of {} legs", slants.pieces, slants.live);
    }
    assert_eq!(slants.pieces, recounted(&slants));
    // A page read whole is put in the buckets once, when every leg is known.
    let mut whole = Slants::none();
    for (leg, id) in all() {
        whole.keep(id, vec![leg]);
        assert_eq!(whole.pieces, 0, "no bucket is filled before the last leg is there");
    }
    whole.rebuild();
    assert!(whole.pieces <= 17 * whole.live, "{} pieces of {} legs", whole.pieces, whole.live);
    assert_eq!((whole.live, whole.pieces), (3_000, recounted(&whole)));
}

/// Legs come and go, and the count of the pieces is that of the legs there are; with the last leg gone nothing is left.
#[test]
fn the_pieces_are_counted_as_legs_come_and_go() {
    let mut slants = Slants::none();
    for id in 0..600 {
        let leg = if id % 3 == 0 { long(id) } else { short(id) };
        slants.keep(id, vec![leg, short(id + 1)]);
        slants.bucket(id);
        if id % 2 == 0 {
            slants.remove(id / 2);
        }
        assert_eq!(slants.pieces, recounted(&slants), "after wire {id}");
    }
    for id in 0..600 {
        slants.remove(id);
    }
    assert_eq!((slants.live, slants.pieces, slants.by_wire.len()), (0, 0, 0));
    let everywhere = Rect { x0: -1.0e4, y0: -1.0e4, x1: 1.0e4, y1: 1.0e4 };
    assert!(slants.meeting(&everywhere, &mut Work::new(1_000)).is_empty());
}
