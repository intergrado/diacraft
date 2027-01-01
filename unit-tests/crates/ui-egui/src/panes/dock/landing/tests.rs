use egui::{Rect, pos2, vec2};

use super::*;

fn area() -> Rect {
    Rect::from_min_size(pos2(200.0, 100.0), vec2(800.0, 600.0))
}

/// 10 points inside an edge a pane docks, and 1 point inside it, beyond it and in the middle it floats.
#[test]
fn a_pane_docks_just_inside_an_edge_and_floats_elsewhere() {
    let edges = [(Side::Left, pos2(200.0, 400.0), vec2(1.0, 0.0)), (Side::Right, pos2(1000.0, 400.0), vec2(-1.0, 0.0))];
    let level = [(Side::Top, pos2(600.0, 100.0), vec2(0.0, 1.0)), (Side::Bottom, pos2(600.0, 700.0), vec2(0.0, -1.0))];
    for (side, edge, inward) in edges.into_iter().chain(level) {
        for docks in [2.0, 10.0, 24.0] {
            assert_eq!(side_at(area(), edge + inward * docks), Some(side), "{docks} points inside the {} edge", side.word());
        }
        for floats in [-30.0, -1.0, 0.0, 1.0, 25.0, 200.0] {
            assert_eq!(side_at(area(), edge + inward * floats), None, "{floats} points inside the {} edge", side.word());
        }
    }
}

#[test]
fn in_a_corner_the_nearer_edge_counts() {
    assert_eq!(side_at(area(), pos2(205.0, 110.0)), Some(Side::Left));
    assert_eq!(side_at(area(), pos2(212.0, 104.0)), Some(Side::Top));
    assert_eq!(side_at(area(), pos2(201.0, 110.0)), Some(Side::Top), "1 point inside an edge is on it");
}

#[test]
fn a_small_drawing_keeps_a_middle_and_an_odd_one_has_no_edge() {
    let small = Rect::from_min_size(pos2(0.0, 0.0), vec2(40.0, 40.0));
    assert_eq!(side_at(small, pos2(20.0, 20.0)), None);
    assert_eq!(side_at(small, pos2(9.0, 20.0)), Some(Side::Left));
    for odd in [Rect::NOTHING, Rect::EVERYTHING, Rect::NAN] {
        assert_eq!(side_at(odd, pos2(10.0, 10.0)), None, "{odd:?}");
    }
    assert_eq!(side_at(area(), pos2(f32::NAN, 400.0)), None);
}

/// For areas of all sizes and a pointer at every point on them and round them: a pane docks at the nearest of the edges that the pointer is 2 to 24 points inside of, and not past a quarter of the way to
/// the edge across, and nowhere else.
#[test]
fn a_pane_docks_at_the_nearest_edge_for_a_pointer_at_every_point() {
    const SIDES: [i32; 7] = [0, 7, 8, 40, 95, 97, 211];
    for (width, height) in SIDES.into_iter().flat_map(|width| SIDES.map(|height| (width, height))) {
        let area = Rect::from_min_size(pos2(200.0, 100.0), vec2(width as f32, height as f32));
        for (x, y) in (-3..=width + 3).flat_map(|x| (-3..=height + 3).map(move |y| (x, y))) {
            let found = side_at(area, pos2(200.0 + x as f32, 100.0 + y as f32));
            let edges = [(x, width), (width - x, width), (y, height), (height - y, height)];
            let inside = x >= 0 && y >= 0 && x <= width && y <= height;
            let docks = |(depth, length): (i32, i32)| inside && (2..=24).contains(&depth) && 4 * depth <= length;
            let nearest = edges.into_iter().filter(|edge| docks(*edge)).map(|(depth, _)| depth).min();
            let its = found.map(|side| edges[side.index()]);
            assert!(its.is_none_or(docks) && its.map(|(depth, _)| depth) == nearest, "{x}, {y} in {width} by {height}: {found:?}");
        }
    }
}
