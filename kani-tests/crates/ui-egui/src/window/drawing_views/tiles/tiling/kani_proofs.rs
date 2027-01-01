//! How many tiles a drawing area has room for (`least_tiles`) and how many windows get one (`Tiling::most`).
//!
//! **What is not proved here:** `Tiling::lines` and `Tiling::places` make lists of a length that follows from the numbers. That the lines hold every window and none holds more than it has
//! room for is held by `the_lines_hold_every_window_that_has_a_tile` of the unit tests, for every number of windows to [`MOST_TILES`] in every room to 40 by 40 tiles, and that the tiles
//! fill the room and do not overlap by `the_tiles_fill_the_room_and_do_not_overlap`.
use super::*;

/// Larger than any screen, in points.
const LARGEST: f32 = 1.0e6;

/// `least_tiles` for **any** room up to a million points, NaN, both infinities under nothing and sizes under nothing included: as many tiles of 170 by 200 points as fit whole, and none in a room
/// that is no size.
#[kani::proof]
fn a_room_holds_as_many_least_tiles_as_fit_whole() {
    let room = vec2(kani::any(), kani::any());
    kani::assume(!(room.x > LARGEST) & !(room.y > LARGEST));
    let (beside, above) = least_tiles(room);
    let fits = |tiles: usize, side: f64, length: f32| {
        let (tiles, length) = (tiles as f64, f64::from(length));
        if length > 0.0 { (tiles * side <= length) & ((tiles + 1.0) * side > length) } else { tiles == 0.0 }
    };
    assert!(fits(beside, 170.0, room.x) & fits(above, 200.0, room.y));
    kani::cover!(room.x.is_nan() & (beside == 0), "a room of no width");
    kani::cover!((beside == 3) & (room.x == 510.0), "three side by side to the point");
    kani::cover!((above == 0) & (room.y > 199.0), "a point too low for one");
}

/// `Tiling::most` for **any** number of windows in any such room: never more than there are, nor more than [`MOST_TILES`], a tile at the least where one fits, and none where none does.
/// Every window of a cascade has one.
#[kani::proof]
fn windows_get_a_tile_while_there_is_room() {
    let room = vec2(kani::any(), kani::any());
    kani::assume(!(room.x > LARGEST) & !(room.y > LARGEST));
    let count: usize = kani::any();
    let tiling = match kani::any::<u8>() % 3 {
        0 => Tiling::SideBySide,
        1 => Tiling::Stacked,
        _ => Tiling::Cascade,
    };
    let most = tiling.most(count, room);
    let one_fits = (room.x >= LEAST.x) & (room.y >= LEAST.y);
    assert!((most <= count) & (most <= MOST_TILES));
    assert!((most == 0) == ((count == 0) | !one_fits));
    assert!((tiling != Tiling::Cascade) | !one_fits | (most == count.min(MOST_TILES)));
    kani::cover!((count > 100) & (most == MOST_TILES), "more windows than tiles");
    kani::cover!((tiling == Tiling::Stacked) & (count == 5) & (most == 4), "one window without a tile");
    kani::cover!(room.y.is_nan(), "a room that is no number");
}
