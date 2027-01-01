//! The connectors between the same two shapes: each has a lane of its own past the shapes between them.

use diacraft_layout::{Direction, Lane};
use proptest::prelude::*;

use crate::lanes::{DIRECTIONS, distance, laid};
use crate::support::{graph, near, node, row};

/// The most lines of one pair that have lanes of their own.
const OWN: usize = 64;

/// Whether the flow of `dir` runs along the page's x.
fn is_level(dir: Direction) -> bool {
    matches!(dir, Direction::LeftToRight | Direction::RightToLeft)
}

/// The place `p` as (along, across) of the flow, and back.
fn turned(p: (f64, f64), dir: Direction) -> (f64, f64) {
    if is_level(dir) { p } else { (p.1, p.0) }
}

/// Where `lane` runs across the flow at `along` along it.
fn across_at(lane: &Lane, dir: Direction, along: f64) -> Option<f64> {
    lane.corners.chunks(2).find_map(|pair| {
        let [a, b] = pair else { return None };
        let (a, b) = (turned(*a, dir), turned(*b, dir));
        (a.0.min(b.0) <= along && along <= a.0.max(b.0)).then_some(a.1)
    })
}

#[test]
fn each_line_of_a_pair_has_a_lane_of_its_own_past_the_shape_between() {
    // 0 -> 1 -> 2, the first of the two lines 0 to 1 again, and three lines between 0 and 2, one of them back. Catches lines that share a lane.
    for dir in DIRECTIONS {
        // The line from 2 back to 0 closes a ring, which is broken where the reading starts: shape 0 stands first along each flow, so that it is broken at that line.
        let mut shapes = row(3);
        if dir == Direction::RightToLeft {
            shapes.reverse();
        }
        let g = graph(shapes, &[(0, 1), (1, 2), (0, 1), (0, 2), (0, 2), (2, 0)]);
        let l = laid(&g, &[], dir, 1.0);
        for lane in &l.lanes[..3] {
            assert!(lane.corners.is_empty(), "{dir:?}: two shapes in layers that follow each other need none: {:?}", l.lanes);
        }
        let middle = turned(l.places[1], dir).0;
        let at: Vec<f64> = l.lanes[3..].iter().map(|lane| across_at(lane, dir, middle).unwrap()).collect();
        for (a, b) in [(0, 1), (0, 2), (1, 2)] {
            assert!((at[a] - at[b]).abs() >= 0.5 - 1e-9, "{dir:?}: the lines are half the space apart: {at:?}");
        }
        for lane in &l.lanes[3..] {
            for leg in lane.corners.windows(2) {
                assert!(distance(&g, &l, 1, leg[0], leg[1]) >= 0.5 - 1e-9, "{dir:?}: {l:?}");
            }
        }
        // The line back runs from its own begin, which is where the others end.
        let (forth, back) = (&l.lanes[3].corners, &l.lanes[5].corners);
        assert!(near(turned(back[0], dir).0, turned(forth[forth.len() - 1], dir).0), "{dir:?}: {forth:?} {back:?}");
    }
}

#[test]
fn a_ring_is_broken_where_its_reading_starts_and_the_line_that_then_passes_a_layer_has_a_lane() {
    // Shape 2 is read first along a flow from right to left: the line from 1 to 2 is turned, so it passes the layer of shape 0, and the lines between 0 and 2 pass none.
    let g = graph(row(3), &[(0, 1), (1, 2), (0, 1), (0, 2), (0, 2), (2, 0)]);
    let l = laid(&g, &[], Direction::RightToLeft, 1.0);
    for (i, lane) in l.lanes.iter().enumerate() {
        assert_eq!(lane.corners.is_empty(), i != 1, "line {i}: {:?}", l.lanes);
    }
    for leg in l.lanes[1].corners.windows(2) {
        assert!(distance(&g, &l, 0, leg[0], leg[1]) >= 0.5 - 1e-9, "{l:?}");
    }
}

#[test]
fn one_more_line_of_a_pair_widens_its_part_and_the_parts_after_it_stand_further_on() {
    // Nine parts set in rows. Shapes 2, 4 and 9 make one of them, in which the lines between 2 and 9 pass shape 4: two lines, then three.
    let shapes: Vec<_> = (0..11).map(|i| node(0.2, 0.2, f64::from(i), 0.0)).collect();
    let two = graph(shapes.clone(), &[(2, 4), (2, 9), (9, 2), (9, 4), (4, 9)]);
    let three = graph(shapes, &[(2, 4), (2, 9), (9, 2), (2, 9), (9, 4), (4, 9)]);
    let (before, after) = (laid(&two, &[], Direction::TopToBottom, 0.1), laid(&three, &[], Direction::TopToBottom, 0.1));
    let moved = |i: usize| (after.places[i].0 - before.places[i].0, after.places[i].1 - before.places[i].1);
    // The part itself, the parts before it and those of the next row stay.
    for i in [0, 1, 2, 4, 6, 7, 8, 9, 10] {
        assert!(near(moved(i).0, 0.0) && near(moved(i).1, 0.0), "shape {i}: {:?}", moved(i));
    }
    // The two after it in its row make room for the third line, half the space between shapes.
    for i in [3, 5] {
        assert!(near(moved(i).0, 0.05) && near(moved(i).1, 0.0), "shape {i}: {:?}", moved(i));
    }
    for lane in &after.lanes {
        for leg in lane.corners.windows(2) {
            for i in 0..three.nodes.len() {
                assert!(distance(&three, &after, i, leg[0], leg[1]) >= -1e-9, "{lane:?} meets shape {i}");
            }
        }
    }
}

#[test]
fn each_line_of_a_pair_has_room_for_its_own_label() {
    for dir in DIRECTIONS {
        let g = graph(row(3), &[(0, 1), (1, 2), (0, 2), (0, 2), (0, 2)]);
        let l = laid(&g, &[0.0, 0.0, 2.0, 1.0, 0.0], dir, 1.0);
        let label = |i: usize| turned(l.lanes[i].label.unwrap(), dir);
        let (first, second) = (label(2), label(3));
        assert!(near(first.0, second.0), "{dir:?}: both beside the shape there: {first:?} {second:?}");
        assert!((first.1 - second.1).abs() >= 1.5 + 0.5 - 1e-9, "{dir:?}: half of each label and half the space: {first:?} {second:?}");
        for i in [2, 3] {
            assert!(near(across_at(&l.lanes[i], dir, label(i).0).unwrap(), label(i).1), "{dir:?}: the label stands on its own lane: {l:?}");
        }
        assert_eq!(l.lanes[4].label, None, "{dir:?}: a line with no label has no room");
        for (i, room) in [(2, 2.0), (3, 1.0), (4, 0.0)] {
            for leg in l.lanes[i].corners.windows(2) {
                assert!(distance(&g, &l, 1, leg[0], leg[1]) >= room / 2.0 + 0.5 - 1e-9, "{dir:?}: line {i}: {l:?}");
            }
        }
    }
}

#[test]
fn the_lines_of_a_pair_past_the_most_share_the_lane_of_the_first() {
    // 70 and 1,000 lines between 0 and 2: the drawing is no wider than for the most that have lanes of their own.
    let dir = Direction::TopToBottom;
    for copies in [70, 1_000] {
        let mut edges = vec![(0, 1), (1, 2)];
        edges.extend(std::iter::repeat_n((0, 2), copies));
        let l = laid(&graph(row(3), &edges), &[], dir, 1.0);
        let middle = l.places[1].1;
        let at: Vec<f64> = l.lanes[2..].iter().map(|lane| across_at(lane, dir, middle).unwrap()).collect();
        for (i, one) in at.iter().enumerate().take(OWN) {
            assert!(at.iter().take(i).all(|other| (one - other).abs() >= 0.5 - 1e-9), "{copies}: line {i}: {at:?}");
        }
        assert!(at.iter().skip(OWN).all(|one| near(*one, at[0])), "{copies}: the rest lie on the first: {at:?}");
        let (low, high) = at.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &x| (lo.min(x), hi.max(x)));
        assert!(near(high - low, 0.5 * 63.0), "{copies}: {low} to {high}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 300, ..ProptestConfig::default() })]

    #[test]
    fn repeated_connectors_have_lanes_of_their_own_through_no_shape(
        sizes in proptest::collection::vec((0.2_f64..6.0, 0.2_f64..4.0), 2..14),
        joins in proptest::collection::vec((0_u32..14, 0_u32..14, 0.0_f64..3.0, 1_usize..5), 1..20),
        dir in 0_usize..4,
        gap in 0.1_f64..3.0,
    ) {
        #[expect(clippy::cast_possible_truncation, reason = "the proptest holds at most 14 shapes")]
        let n = sizes.len() as u32;
        #[expect(clippy::cast_precision_loss, reason = "the proptest holds at most 14 shapes")]
        let nodes: Vec<_> = sizes.iter().enumerate().map(|(i, &(w, h))| node(w, h, i as f64, 0.0)).collect();
        let (mut edges, mut rooms) = (Vec::new(), Vec::new());
        for &(a, b, room, copies) in &joins {
            for copy in 0..copies {
                edges.push(if copy % 2 == 1 { (b % n, a % n) } else { (a % n, b % n) });
                rooms.push(room);
            }
        }
        let dir = DIRECTIONS[dir];
        let g = graph(nodes.clone(), &edges);
        let l = laid(&g, &rooms, dir, gap);
        for lane in &l.lanes {
            for leg in lane.corners.windows(2) {
                prop_assert!(near(leg[0].0, leg[1].0) || near(leg[0].1, leg[1].1), "{:?}", lane);
                for i in 0..g.nodes.len() {
                    prop_assert!(distance(&g, &l, i, leg[0], leg[1]) >= -1e-6, "{:?} meets shape {}: {:?}", lane, i, l.places[i]);
                }
            }
        }
        // Repeats move no shape against another of its part. A part is as wide as its lanes, so the parts after it in a row may stand further on.
        let mut once = edges.clone();
        once.sort_unstable();
        once.dedup();
        // For each shape, the least number of the shapes it is joined to by any number of connectors, either way.
        let mut part: Vec<usize> = (0..g.nodes.len()).collect();
        for _ in 0..g.nodes.len() {
            for &(a, b) in &once {
                let low = part[a as usize].min(part[b as usize]);
                part[a as usize] = low;
                part[b as usize] = low;
            }
        }
        let alone = laid(&graph(nodes, &once), &[], dir, gap);
        let moved = |i: usize| (l.places[i].0 - alone.places[i].0, l.places[i].1 - alone.places[i].1);
        for (i, &first) in part.iter().enumerate() {
            let (one, other) = (moved(i), moved(first));
            prop_assert!(near(one.0, other.0) && near(one.1, other.1), "shape {} of the part of {}: {:?} became {:?}", i, first, alone.places, l.places);
        }
        // Lines between the same two shapes, whichever way, keep half the space from each other.
        let pair = |i: usize| (edges[i].0.min(edges[i].1), edges[i].0.max(edges[i].1));
        for i in 0..edges.len() {
            for j in (i + 1..edges.len()).filter(|&j| pair(j) == pair(i)) {
                for corners in l.lanes[i].corners.chunks(2) {
                    let [a, b] = corners else { continue };
                    let along = (turned(*a, dir).0 + turned(*b, dir).0) / 2.0;
                    let (one, other) = (turned(*a, dir).1, across_at(&l.lanes[j], dir, along));
                    prop_assert!(other.is_some_and(|other| (one - other).abs() >= gap / 2.0 - 1e-6), "lines {} and {}: {:?} {:?}", i, j, l.lanes[i], l.lanes[j]);
                }
            }
        }
    }
}
