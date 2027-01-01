use super::*;

/// The numbers a limit could be at, and the ones round it.
fn around(limit: usize) -> Vec<usize> {
    vec![0, 1, limit.saturating_sub(1), limit, limit + 1, limit * 2, limit * 3]
}

/// The room a read spent from `start` leaves: what the build takes from the shared room as it reads.
fn left(start: Room, spent: &Spent) -> Room {
    Room {
        vertices: start.vertices.saturating_sub(spent.vertices),
        bytes: start.bytes.saturating_sub(spent.bytes),
        visits: start.visits.saturating_sub(spent.visits),
    }
}

/// The rule a copy rests on: where a copy is allowed by room (`spares`), the read it copies would have left ample room, so that no limit of the page could have bound it. Checked over the
/// numbers each limit is at, and the ones round it, together.
#[test]
fn a_room_that_spares_a_read_is_one_the_read_leaves_ample() {
    let mut checked = 0_u32;
    for vertices in around(MAX_SHAPE_VERTICES) {
        for bytes in around(SHAPE_CONSTRUCTOR_BYTES) {
            for visits in [0, 1, 2, 50] {
                let spent = Spent { vertices: 100, bytes: 5_000, visits: 1 };
                let start = Room { vertices, bytes, visits };
                if start.spares(&spent) {
                    assert!(left(start, &spent).is_ample(), "{start:?} spares {spent:?} and leaves {:?}", left(start, &spent));
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 0);
}

/// And the other way: a room spares a read exactly when the read leaves ample room, and the room had that much to give: a room that does not spare it is one a read of the same size could
/// leave bound.
#[test]
fn a_room_spares_a_read_exactly_when_the_read_leaves_ample_room() {
    let spent = Spent { vertices: 100, bytes: 5_000, visits: 1 };
    for vertices in around(MAX_SHAPE_VERTICES) {
        for bytes in around(SHAPE_CONSTRUCTOR_BYTES) {
            for visits in [0, 1, 2, 50] {
                let start = Room { vertices, bytes, visits };
                // Ample at the end asks one visit more than the read took (`visits > spent`), and the other limits as much as a shape could ask for: the two agree.
                assert_eq!(
                    start.spares(&spent),
                    left(start, &spent).is_ample() && start.vertices >= spent.vertices && start.bytes >= spent.bytes && start.visits >= spent.visits,
                    "{start:?}"
                );
            }
        }
    }
}

/// A read that took the room to the limit is not ample, and one that left every limit untouched is.
#[test]
fn ample_means_every_limit_has_room_left() {
    let full = Room { vertices: 1_000_000, bytes: 32 * 1024 * 1024, visits: 20_000 };
    assert!(full.is_ample());
    assert!(!Room { vertices: MAX_SHAPE_VERTICES - 1, ..full }.is_ample());
    assert!(!Room { bytes: SHAPE_CONSTRUCTOR_BYTES - 1, ..full }.is_ample());
    assert!(!Room { visits: 0, ..full }.is_ample());
}
