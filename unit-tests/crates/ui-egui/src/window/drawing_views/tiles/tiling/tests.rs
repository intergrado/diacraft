use super::*;
use egui::{Rect, pos2};

const EVERY: [Tiling; 3] = [Tiling::SideBySide, Tiling::Stacked, Tiling::Cascade];

/// How far a window of a cascade stands from the one before it, with strips for a mouse.
const STEP: f32 = 25.0;

/// The strip of each window of a cascade is in view over the window before it.
const _: () = assert!(STEP >= super::super::STRIP + super::super::FRAME && STEP == super::super::STEP);

fn room(width: f32, height: f32) -> Rect {
    Rect::from_min_size(pos2(200.0, 150.0), vec2(width, height))
}

/// How many tiles stand in each row from the top, and in each column from the left.
fn rows_and_columns(places: &[Rect]) -> (Vec<usize>, Vec<usize>) {
    let count = |of: fn(&Rect) -> f32| {
        let mut at: Vec<f32> = places.iter().map(of).collect();
        at.sort_by(f32::total_cmp);
        at.dedup();
        at.iter().map(|start| places.iter().filter(|tile| of(tile) == *start).count()).collect::<Vec<usize>>()
    };
    (count(Rect::top), count(Rect::left))
}

#[test]
fn two_and_three_windows_stand_in_equal_columns_or_rows() {
    let room = room(900.0, 600.0);
    for count in [2, 3] {
        let beside = Tiling::SideBySide.places(count, room, STEP);
        assert_eq!(rows_and_columns(&beside), (vec![count], vec![1; count]));
        assert!(beside.iter().all(|tile| (tile.width() - 900.0 / count as f32).abs() <= 1.0 && tile.height() == 600.0), "{beside:?}");
        let stacked = Tiling::Stacked.places(count, room, STEP);
        assert_eq!(rows_and_columns(&stacked), (vec![1; count], vec![count]));
        assert!(stacked.iter().all(|tile| (tile.height() - 600.0 / count as f32).abs() <= 1.0 && tile.width() == 900.0), "{stacked:?}");
    }
}

/// Four are two by two, and five two above three. More go on in that way: a lower row never holds fewer than the one above it.
#[test]
fn from_four_windows_on_they_stand_in_rows() {
    let room = room(1600.0, 1000.0);
    for (count, rows) in
        [(4, vec![2, 2]), (5, vec![2, 3]), (6, vec![3, 3]), (7, vec![3, 4]), (8, vec![4, 4]), (9, vec![3, 3, 3]), (11, vec![3, 4, 4])]
    {
        assert_eq!(rows_and_columns(&Tiling::SideBySide.places(count, room, STEP)).0, rows, "{count}");
        assert_eq!(rows_and_columns(&Tiling::Stacked.places(count, room, STEP)).1, rows, "{count} one above the other are the same in columns");
    }
    let five = Tiling::SideBySide.places(5, room, STEP);
    assert!(five[1].width() == 800.0 && (five[2].width() - 533.0).abs() <= 1.0, "equal shares of each row: {five:?}");
}

/// The places of an area of 1200 by 700 points, as the specification gives them: left, top, width and height.
#[test]
fn the_places_are_those_of_the_specification() {
    let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(1200.0, 700.0));
    let places = |tiling: Tiling, count: usize| -> Vec<[f32; 4]> {
        tiling.places(count, area, STEP).iter().map(|tile| [tile.left(), tile.top(), tile.width(), tile.height()]).collect()
    };
    assert_eq!(places(Tiling::SideBySide, 2), [[0.0, 0.0, 600.0, 700.0], [600.0, 0.0, 600.0, 700.0]]);
    assert_eq!(places(Tiling::Stacked, 2), [[0.0, 0.0, 1200.0, 350.0], [0.0, 350.0, 1200.0, 350.0]]);
    assert_eq!(places(Tiling::SideBySide, 3), [[0.0, 0.0, 400.0, 700.0], [400.0, 0.0, 400.0, 700.0], [800.0, 0.0, 400.0, 700.0]]);
    let above = [[0.0, 0.0, 600.0, 350.0], [600.0, 0.0, 600.0, 350.0]];
    assert_eq!(places(Tiling::SideBySide, 4), [above[0], above[1], [0.0, 350.0, 600.0, 350.0], [600.0, 350.0, 600.0, 350.0]]);
    let below = [[0.0, 350.0, 400.0, 350.0], [400.0, 350.0, 400.0, 350.0], [800.0, 350.0, 400.0, 350.0]];
    assert_eq!(places(Tiling::SideBySide, 5), [above[0], above[1], below[0], below[1], below[2]]);
}

/// Tiles neither lie over one another nor leave a part of the room free, whatever its size.
#[test]
fn the_tiles_fill_the_room_and_do_not_overlap() {
    for tiling in [Tiling::SideBySide, Tiling::Stacked] {
        for count in 1..=20 {
            let room = room(1237.0, 811.0);
            let places = tiling.places(count, room, STEP);
            assert_eq!(places.len(), count);
            let covered: f32 = places.iter().map(|tile| tile.area()).sum();
            assert!((covered - room.area()).abs() < 1.0, "{tiling:?} of {count} covers {covered}");
            for (at, tile) in places.iter().enumerate() {
                assert!(room.contains_rect(*tile), "{tile:?}");
                assert!(places.iter().skip(at + 1).all(|other| !tile.shrink(0.5).intersects(*other)), "{tiling:?} of {count}");
            }
        }
    }
}

#[test]
fn a_cascade_steps_down_and_to_the_right() {
    let room = Rect::from_min_size(pos2(0.0, 0.0), vec2(1200.0, 700.0));
    let corners =
        |count: usize, room: Rect| Tiling::Cascade.places(count, room, STEP).iter().map(|tile| (tile.left(), tile.top())).collect::<Vec<_>>();
    assert_eq!(corners(3, room), [(0.0, 0.0), (25.0, 25.0), (50.0, 50.0)]);
    assert!(Tiling::Cascade.places(3, room, STEP).iter().all(|tile| tile.size() == vec2(1150.0, 650.0)));
    assert_eq!(Tiling::Cascade.places(2, room, STEP)[1], Rect::from_min_size(pos2(25.0, 25.0), vec2(1175.0, 675.0)));
}

/// Where the least size leaves room for three steps, the fifth window begins again at the first place.
#[test]
fn a_cascade_past_its_last_step_begins_again() {
    let room = Rect::from_min_size(pos2(0.0, 0.0), vec2(320.0, 275.0));
    let places = Tiling::Cascade.places(5, room, STEP);
    assert_eq!(places.iter().map(|tile| tile.left()).collect::<Vec<_>>(), [0.0, 25.0, 50.0, 75.0, 0.0]);
    assert!(places.iter().all(|tile| tile.size() == vec2(245.0, 200.0)), "{places:?}");
    assert_eq!(Tiling::Cascade.most(5, room.size()), 5);
}

#[test]
fn no_tile_is_smaller_than_the_least() {
    for tiling in EVERY {
        for size in [vec2(440.0, 230.0), vec2(1000.0, 700.0), vec2(300.0, 2000.0), LEAST, vec2(3840.0, 2160.0)] {
            let most = tiling.most(40, size);
            assert!((1..=MOST_TILES).contains(&most), "{tiling:?} in {size:?}: {most}");
            let places = tiling.places(most, Rect::from_min_size(pos2(0.0, 0.0), size), STEP);
            // A place is rounded to whole points.
            assert!(places.iter().all(|tile| tile.width() >= LEAST.x - 1.0 && tile.height() >= LEAST.y - 1.0), "{tiling:?} in {size:?}: {places:?}");
        }
    }
    assert_eq!(Tiling::SideBySide.most(5, vec2(500.0, 450.0)), 4, "two by two have room where five do not");
    assert_eq!(Tiling::SideBySide.most(5, vec2(600.0, 450.0)), 5);
}

/// Where the rows are too low for the area there are fewer, and each holds as many windows as have the least width. In a narrow area there are more.
#[test]
fn a_low_area_has_fewer_rows() {
    let low = Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 380.0));
    assert_eq!(Tiling::SideBySide.most(5, low.size()), 5);
    let places = Tiling::SideBySide.places(5, low, STEP);
    assert!(places.iter().all(|tile| tile.size() == vec2(180.0, 380.0)), "{places:?}");
    assert_eq!(Tiling::SideBySide.most(6, low.size()), 5, "six have no width");
    let high = Rect::from_min_size(pos2(0.0, 0.0), vec2(360.0, 900.0));
    assert_eq!(rows_and_columns(&Tiling::SideBySide.places(Tiling::SideBySide.most(3, high.size()), high, STEP)).0, [1, 2], "a narrow one has more");
    let narrow = Rect::from_min_size(pos2(0.0, 0.0), vec2(300.0, 1000.0));
    assert_eq!(rows_and_columns(&Tiling::Stacked.places(5, narrow, STEP)).1, [5], "and so of the columns of those one above the other");
}

/// An area that a hostile window size gives has no tiles and no place that is no number.
#[test]
fn an_absurd_room_holds_nothing() {
    for size in [vec2(0.0, 0.0), vec2(-10.0, 500.0), vec2(f32::NAN, 500.0), vec2(500.0, f32::NEG_INFINITY)] {
        for tiling in EVERY {
            assert_eq!(tiling.most(3, size), 0, "{tiling:?} in {size:?}");
            assert!(tiling.places(0, Rect::from_min_size(pos2(0.0, 0.0), size), STEP).is_empty());
        }
    }
}

/// The lines hold every window once, and each at most one more than another. Where the windows were let in by [`Tiling::most`], no line holds more than have the least size, nor are there
/// more lines than that: for every number of windows a drawing area may hold, in every room to 40 by 40 tiles.
#[test]
fn the_lines_hold_every_window_that_has_a_tile() {
    for (beside, above, count) in
        (0..=40_usize).flat_map(|beside| (0..=40_usize).flat_map(move |above| (1..=MOST_TILES).map(move |count| (beside, above, count))))
    {
        let room = vec2(beside as f32 * LEAST.x + 1.0, above as f32 * LEAST.y + 1.0);
        for tiling in [Tiling::SideBySide, Tiling::Stacked] {
            let lines = tiling.lines(count, room);
            let what = format!("{tiling:?}, {count} windows in {beside} by {above}: {lines:?}");
            assert_eq!(lines.iter().sum::<usize>(), count, "{what}");
            let (least, most) = (lines.iter().min().copied().unwrap_or(0), lines.iter().max().copied().unwrap_or(0));
            assert!(least >= 1 && most <= least + 1 && lines.is_sorted(), "{what}");
            let (in_a_line, over_one_another) = if tiling == Tiling::Stacked { (above, beside) } else { (beside, above) };
            if tiling.most(count, room) == count {
                assert!(most <= in_a_line && lines.len() <= over_one_another, "{what}");
            }
        }
    }
}

/// The parts of a line follow one another from its start to its end: each begins where the one before it ends, to the last bit.
#[test]
fn the_parts_of_a_line_follow_one_another() {
    for count in 1..=MOST_TILES {
        assert_eq!((part(0, count).0, part(count - 1, count).1), (0.0, 1.0));
        for at in 1..count {
            assert_eq!(part(at - 1, count).1, part(at, count).0, "{at} of {count}");
        }
    }
}
