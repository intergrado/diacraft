//! **The road shapes of Directional Map Shapes 3D fit each other on a slant**: a road runs 20 mm to the right and 10 up, or
//! 20 to the right and 10 down, ends in an upright cut at a side of its box, and the node of a neighbor is one such step away. The table here holds the rule's nodes and directions alone: where
//! a road ends is measured on the page, from the `Geometry` of the dropped shapes.

use diacraft_doc::{CellAddr, Owner, SheetRef};
use diacraft_geom::build_paths;
use diacraft_geom::kurbo::{PathEl, Point, Size};
use serde_json::json;

use super::{drawing, number, run};
use crate::Session;
use crate::stencil::{Units, find_master};
use Way::{DownLeft, DownRight, UpLeft, UpRight};

const STENCIL: &str = "directional-map-3d";
const MM: f64 = 1.0 / 25.4;
/// Two ends that lie no further apart meet, in inches: a tenth of what a person could see.
const MEETS: f64 = 0.001;
/// Where a test puts the node of its first tile, in inches on the page.
const NODE: (f64, f64) = (5.0, 4.0);

const MIDDLE: (f64, f64) = (0.5, 0.5);
const U: &[Way] = &[DownLeft, UpRight];
const V: &[Way] = &[UpLeft, DownRight];

const CORNER_1: Tile = tile("directional-map-3d.corner-1", (1.0 / 3.0, 0.5), 10.0, Kind::Narrow, &[UpRight, DownRight]);
const CORNER_2: Tile = tile("directional-map-3d.corner-2", (0.5, 0.25), 10.0, Kind::Narrow, &[UpLeft, UpRight]);
const CROSSROADS: Tile = tile("directional-map-3d.crossroads", MIDDLE, 10.0, Kind::Narrow, &[DownLeft, UpRight, UpLeft, DownRight]);
const STRAIGHT_1: Tile = tile("directional-map-3d.straight-road-1", MIDDLE, 10.0, Kind::Narrow, U);
const STRAIGHT_2: Tile = tile("directional-map-3d.straight-road-2", MIDDLE, 10.0, Kind::Narrow, V);
const ROAD_1: Tile = tile("directional-map-3d.road-1", MIDDLE, 10.0, Kind::Wide, U);
const ROAD_2: Tile = tile("directional-map-3d.road-2", MIDDLE, 20.0, Kind::Wide, U);
const ROAD_3: Tile = tile("directional-map-3d.road-3", MIDDLE, 10.0, Kind::Wide, V);

const TILES: [Tile; 16] = [
    CORNER_1,
    CORNER_2,
    tile("directional-map-3d.elevated-1", (0.5, 0.7), 10.0, Kind::High10, U),
    tile("directional-map-3d.elevated-2", (0.5, 14.5 / 22.0), 10.0, Kind::High7, V),
    tile("directional-map-3d.one-way", MIDDLE, 10.0, Kind::Wide, U),
    ROAD_1,
    ROAD_2,
    ROAD_3,
    tile("directional-map-3d.road-4", MIDDLE, 10.0, Kind::Narrow, U),
    STRAIGHT_1,
    STRAIGHT_2,
    tile("directional-map-3d.three-roads", MIDDLE, 10.0, Kind::Narrow, &[DownLeft, UpRight, UpLeft]),
    tile("directional-map-3d.bridge", MIDDLE, 10.0, Kind::Narrow, U),
    CROSSROADS,
    tile("directional-map-3d.crosswalks", MIDDLE, 10.0, Kind::Narrow, U),
    tile("directional-map-3d.pedestrian-bridge", MIDDLE, 4.0, Kind::Walk, U),
];

/// The way a road leaves the node of its tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    UpRight,
    DownLeft,
    UpLeft,
    DownRight,
}

/// What a road can go on in: a road of its own kind only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Narrow,
    Wide,
    Walk,
    High10,
    High7,
}

/// One row of the rule: the master, its node as shares of its box, how far from the node its roads end (millimetres to the side) and the ways they go.
#[derive(Clone, Copy)]
struct Tile {
    id: &'static str,
    node: (f64, f64),
    reach: f64,
    kind: Kind,
    ways: &'static [Way],
}

/// A run of places on the page that a dropped shape draws, in inches, and whether its section takes the fill.
struct Run {
    fill: bool,
    places: Vec<(f64, f64)>,
}

/// An upright cut: where it is across the page, and from where to where it goes up.
#[derive(Clone, Copy, Debug)]
struct Cut {
    x: f64,
    low: f64,
    high: f64,
}

impl Way {
    /// To the right (1) or the left (-1), and up (1) or down (-1).
    fn signs(self) -> (f64, f64) {
        match self {
            UpRight => (1.0, 1.0),
            DownLeft => (-1.0, -1.0),
            UpLeft => (-1.0, 1.0),
            DownRight => (1.0, -1.0),
        }
    }

    /// The way the neighbor's road comes to meet this one.
    fn back(self) -> Way {
        match self {
            UpRight => DownLeft,
            DownLeft => UpRight,
            UpLeft => DownRight,
            DownRight => UpLeft,
        }
    }
}

impl Kind {
    /// The height of the road on the paper, measured upright, in millimetres.
    fn thickness(self) -> f64 {
        match self {
            Kind::Narrow | Kind::High10 | Kind::High7 => 5.0,
            Kind::Wide => 10.0,
            Kind::Walk => 2.0,
        }
    }
}

impl Tile {
    /// The place `steps` steps of 20 by 10 mm from `from`, the way `way`.
    fn step(from: (f64, f64), way: Way, steps: f64) -> (f64, f64) {
        let (right, up) = way.signs();
        (from.0 + right * steps * 20.0 * MM, from.1 + up * steps * 10.0 * MM)
    }

    /// Where the node of `next` lies when it goes on where this tile's road `way` ends.
    fn node_of_next(&self, next: &Tile, from: (f64, f64), way: Way) -> (f64, f64) {
        Tile::step(from, way, (self.reach + next.reach) / 20.0)
    }

    /// The size the tile drops at, in inches.
    fn size(&self) -> (f64, f64) {
        find_master(self.id).unwrap().size_in(Units::Metric)
    }

    /// Drops the tile with its node at `node`.
    fn put(&self, s: &mut Session, node: (f64, f64)) -> u32 {
        self.put_sized(s, node, self.size())
    }

    /// Drops the tile, which is `w` by `h` inches in this drawing, with its node at `node`.
    fn put_sized(&self, s: &mut Session, node: (f64, f64), (w, h): (f64, f64)) -> u32 {
        let (x, y) = (node.0 + (0.5 - self.node.0) * w, node.1 + (0.5 - self.node.1) * h);
        let answer = run(s, "shape.drop", json!({"master": self.id, "stencil": STENCIL, "page": 1, "x": x, "y": y}));
        u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
    }

    /// The tile as a flip across (`x`) or up and down (`y`) leaves it: its node and its ways are mirrored.
    fn mirrored(&self, x: bool, y: bool, ways: &'static [Way]) -> Tile {
        let across = |share: f64, flip: bool| if flip { 1.0 - share } else { share };
        Tile { node: (across(self.node.0, x), across(self.node.1, y)), ways, ..*self }
    }
}

impl Cut {
    fn meets(&self, other: &Cut) -> bool {
        [self.x - other.x, self.low - other.low, self.high - other.high].iter().all(|d| d.abs() <= MEETS)
    }
}

const fn tile(id: &'static str, node: (f64, f64), reach: f64, kind: Kind, ways: &'static [Way]) -> Tile {
    Tile { id, node, reach, kind, ways }
}

/// Every run of the `Geometry` of shape `id`, where it lies on the page.
fn runs(s: &Session, id: u32) -> Vec<Run> {
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap());
    let reader = crate::draw::Reader::new(doc);
    let pose = reader.pose(&sheet);
    let size = Size::new(reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
    let mut out: Vec<Run> = Vec::new();
    for key in reader.resolver().effective_sections(&sheet, "Geometry").unwrap() {
        let fill = reader.addr_number(&sheet, &CellAddr::in_section("Geometry", key.ix, "NoFill")) == 0.0;
        let rows = reader.resolver().effective_rows(&sheet, &key).unwrap();
        let (rows, _) = reader.worked().geom_rows(&sheet, &key, &rows);
        let place = |p: Point| pose.up((p.x, p.y));
        for element in build_paths(&rows, size).unwrap().stroke.elements() {
            match *element {
                PathEl::MoveTo(p) => out.push(Run { fill, places: vec![place(p)] }),
                PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => out.last_mut().unwrap().places.push(place(p)),
                PathEl::ClosePath => {
                    let run = out.last_mut().unwrap();
                    run.places.extend(run.places.first().copied());
                }
            }
        }
    }
    out
}

/// The upright edges of what `runs` fill at their right (`right`) or left side, from the lowest up.
fn cuts(runs: &[Run], right: bool) -> Vec<Cut> {
    let filled = || runs.iter().filter(|r| r.fill);
    let across = filled().flat_map(|r| &r.places).map(|p| p.0);
    let side = if right { across.fold(f64::NEG_INFINITY, f64::max) } else { across.fold(f64::INFINITY, f64::min) };
    let mut found: Vec<Cut> = filled()
        .flat_map(|r| r.places.windows(2))
        .filter(|edge| edge.iter().all(|p| (p.0 - side).abs() < 1e-6) && (edge[0].1 - edge[1].1).abs() > 1e-6)
        .map(|edge| Cut { x: side, low: edge[0].1.min(edge[1].1), high: edge[0].1.max(edge[1].1) })
        .collect();
    found.sort_by(|a, b| a.low.total_cmp(&b.low));
    found
}

/// The end of the road that leaves `node` the way `way`: the cut of its side above or below the node, whole though the strips of paper of a wide road part it.
fn end(runs: &[Run], node: (f64, f64), way: Way) -> Option<Cut> {
    let (right, up) = way.signs();
    let mut ends: Vec<Cut> = Vec::new();
    for cut in cuts(runs, right > 0.0) {
        match ends.last_mut() {
            Some(last) if cut.low - last.high < MM => last.high = cut.high,
            _ => ends.push(cut),
        }
    }
    ends.into_iter().find(|e| ((e.low + e.high) * 0.5 - node.1) * up > 0.0)
}

/// What keeps the road `way` of the shape `one`, whose node is at `from`, from meeting the shape `next`, whose node is at `there`; `None` when they meet.
fn miss(s: &Session, (one, from): (u32, (f64, f64)), way: Way, (next, there): (u32, (f64, f64))) -> Option<String> {
    let (a, b) = (end(&runs(s, one), from, way), end(&runs(s, next), there, way.back()));
    let meet = a.zip(b).is_some_and(|(a, b)| a.meets(&b));
    (!meet).then(|| format!("{way:?} of shape {one}: {a:?}, and shape {next} {b:?}"))
}

#[test]
fn each_road_ends_in_an_upright_cut_where_the_slant_reaches_the_side_of_its_box() {
    let mut s = drawing("metric", STENCIL);
    let mut wrong = Vec::new();
    for tile in &TILES {
        let id = tile.put(&mut s, NODE);
        let drawn = runs(&s, id);
        for way in tile.ways {
            let middle = Tile::step(NODE, *way, tile.reach / 20.0);
            let half = tile.kind.thickness() * 0.5 * MM;
            let want = Cut { x: middle.0, low: middle.1 - half, high: middle.1 + half };
            let got = end(&drawn, NODE, *way);
            if !got.is_some_and(|got| got.meets(&want)) {
                wrong.push(format!("{} {way:?}: {got:?}, expected {want:?}", tile.id));
            }
        }
        // The figure stays in the box, and a road ends nowhere but where the rule says.
        let (w, h) = tile.size();
        let (left, low) = (NODE.0 - tile.node.0 * w, NODE.1 - tile.node.1 * h);
        let out = |p: &(f64, f64)| p.0 < left - 1e-6 || p.0 > left + w + 1e-6 || p.1 < low - 1e-6 || p.1 > low + h + 1e-6;
        wrong.extend(drawn.iter().flat_map(|r| &r.places).filter(|p| out(p)).map(|p| format!("{}: {p:?} is out of the box", tile.id)));
        for way in [UpRight, DownLeft, UpLeft, DownRight].iter().filter(|way| !tile.ways.contains(way)) {
            if let Some(found) = end(&drawn, NODE, *way) {
                wrong.push(format!("{} has no road {way:?}, and a cut there: {found:?}", tile.id));
            }
        }
    }
    assert!(wrong.is_empty(), "{} faults\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn every_two_road_ends_that_can_meet_do_so_when_the_nodes_are_one_step_apart() {
    let mut s = drawing("metric", STENCIL);
    let mut wrong = Vec::new();
    let mut pairs = 0;
    for a in &TILES {
        let first = a.put(&mut s, NODE);
        for b in TILES.iter().filter(|b| b.kind == a.kind) {
            for way in a.ways.iter().filter(|way| way.signs().0 > 0.0 && b.ways.contains(&way.back())) {
                pairs += 1;
                let there = a.node_of_next(b, NODE, *way);
                let next = b.put(&mut s, there);
                wrong.extend(miss(&s, (first, NODE), *way, (next, there)).map(|why| format!("{} and {}: {why}", a.id, b.id)));
            }
        }
    }
    assert_eq!(pairs, 73, "the pairs of ends that can meet");
    assert!(wrong.is_empty(), "{} of {pairs} pairs do not meet\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn d3_10_v3_a_second_straight_road_meets_the_first_half_a_width_higher_and_not_beside_it_and_none_is_connected() {
    let mut s = drawing("metric", STENCIL);
    let first = STRAIGHT_1.put(&mut s, NODE);
    let width = number(&mut s, first, "Width");
    let higher = (NODE.0 + width, NODE.1 + width * 0.5);
    let next = STRAIGHT_1.put(&mut s, higher);
    assert_eq!(miss(&s, (first, NODE), UpRight, (next, higher)), None);
    let beside = (NODE.0 + width, NODE.1);
    let level = STRAIGHT_1.put(&mut s, beside);
    let (one, other) = (end(&runs(&s, first), NODE, UpRight).unwrap(), end(&runs(&s, level), beside, DownLeft).unwrap());
    assert!(other.high < one.low, "at one height the two roads stand apart: {one:?}, {other:?}");
    assert_eq!(s.document().unwrap().page(1).unwrap().connects.len(), 0, "tiles make no connection");
}

#[test]
fn a_ring_of_the_two_corners_and_their_mirror_images_closes() {
    let mut s = drawing("metric", STENCIL);
    let (left, top) = (NODE, Tile::step(NODE, UpRight, 1.0));
    let (right, bottom) = (Tile::step(top, DownRight, 1.0), Tile::step(NODE, DownRight, 1.0));
    let ring = [
        (CORNER_1.put(&mut s, left), left),
        (CORNER_2.mirrored(false, true, &[DownLeft, DownRight]).put(&mut s, top), top),
        (CORNER_1.mirrored(true, false, &[UpLeft, DownLeft]).put(&mut s, right), right),
        (CORNER_2.put(&mut s, bottom), bottom),
    ];
    run(&mut s, "shape.flip", json!({"ids": [ring[2].0], "page": 1, "axis": "horizontal"}));
    run(&mut s, "shape.flip", json!({"ids": [ring[1].0], "page": 1, "axis": "vertical"}));
    let wrong: Vec<String> = [(0, UpRight, 1), (1, DownRight, 2), (2, DownLeft, 3), (3, UpLeft, 0)]
        .iter()
        .filter_map(|&(a, way, b)| miss(&s, ring[a], way, ring[b]))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_crossing_meets_a_straight_road_on_each_of_its_four_sides() {
    let mut s = drawing("metric", STENCIL);
    let cross = CROSSROADS.put(&mut s, NODE);
    let mut wrong = Vec::new();
    for (way, road) in [(UpRight, STRAIGHT_1), (DownLeft, STRAIGHT_1), (UpLeft, STRAIGHT_2), (DownRight, STRAIGHT_2)] {
        let there = CROSSROADS.node_of_next(&road, NODE, way);
        let next = road.put(&mut s, there);
        wrong.extend(miss(&s, (cross, NODE), way, (next, there)));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The strips of paper along the middle of a narrow road, from the left: each from where to where it goes across the page, its height, and how far its middle is from the road's.
fn dashes(s: &Session, id: u32, node: (f64, f64), way: Way) -> Vec<(f64, f64, f64, f64)> {
    let up = way.signs().1;
    let mut found: Vec<_> = runs(s, id)
        .iter()
        .filter(|r| r.fill)
        .skip(1)
        .map(|r| {
            let across = || r.places.iter().map(|p| p.0);
            // How far above the middle of the road each place is.
            let over = || r.places.iter().map(|p| p.1 - node.1 - up * 0.5 * (p.0 - node.0));
            let (low, high) = (over().fold(f64::INFINITY, f64::min), over().fold(f64::NEG_INFINITY, f64::max));
            (across().fold(f64::INFINITY, f64::min), across().fold(f64::NEG_INFINITY, f64::max), high - low, (high + low) * 0.5)
        })
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found
}

#[test]
fn the_dashes_of_the_center_line_run_on_over_the_joint_of_two_straight_roads() {
    for (road, way) in [(STRAIGHT_1, UpRight), (STRAIGHT_2, DownRight)] {
        let mut s = drawing("metric", STENCIL);
        let there = road.node_of_next(&road, NODE, way);
        let (first, next) = (road.put(&mut s, NODE), road.put(&mut s, there));
        let mut line = dashes(&s, first, NODE, way);
        line.extend(dashes(&s, next, there, way));
        assert_eq!(line.len(), 8, "{}: four strips in each road", road.id);
        let start = NODE.0 - road.reach * MM;
        for (n, (from, to, high, off)) in (0_u8..).zip(line) {
            let want = start + (1.0 + 5.0 * f64::from(n)) * MM;
            assert!(
                (from - want).abs() < 1e-6 && (to - want - 3.0 * MM).abs() < 1e-6,
                "{} strip {n}: {from} to {to}, expected 3 mm from {want}",
                road.id
            );
            assert!((high - 0.6 * MM).abs() < 1e-6 && off.abs() < 1e-6, "{} strip {n}: {high} high, {off} off the middle", road.id);
        }
    }
}

#[test]
fn the_two_strips_of_a_wide_road_are_unbroken_over_a_joint() {
    let mut s = drawing("metric", STENCIL);
    let first = ROAD_1.put(&mut s, NODE);
    let there = ROAD_1.node_of_next(&ROAD_2, NODE, UpRight);
    let long = ROAD_2.put(&mut s, there);
    let (one, other) = (cuts(&runs(&s, first), true), cuts(&runs(&s, long), false));
    assert_eq!((one.len(), other.len()), (3, 3), "two strips of paper part each cut in three");
    assert!(one.iter().zip(&other).all(|(a, b)| a.meets(b)), "{one:?} and {other:?}");
    let strips: Vec<f64> = one.windows(2).map(|w| w[1].low - w[0].high).collect();
    assert!(strips.iter().all(|high| (high - 0.6 * MM).abs() < 1e-6), "each strip is 0.6 mm high: {strips:?}");
    assert!((one[1].high - one[1].low - MM).abs() < 1e-6, "the strips stand 1 mm apart: {one:?}");
}

/// Resizes the tile `id` by a corner to `factor` times its size, its node staying at `node`. A flipped shape is placed by the corner that is the lower left one of its own frame.
fn resize(s: &mut Session, tile: &Tile, id: u32, node: (f64, f64), factor: f64) {
    let (w, h) = (tile.size().0 * factor, tile.size().1 * factor);
    let flipped = number(s, id, "FlipX") != 0.0;
    let x = node.0 - tile.node.0 * w + if flipped { w } else { 0.0 };
    run(s, "shape.resize", json!({"id": id, "page": 1, "x": x, "y": node.1 - tile.node.1 * h, "width": w, "height": h}));
    let got = (number(s, id, "Width"), number(s, id, "Height"));
    assert!((got.0 - w).abs() < 1e-6 && (got.1 - h).abs() < 1e-6, "{}: {got:?}, expected {w} by {h}", tile.id);
}

#[test]
fn two_tiles_resized_as_much_by_a_corner_still_meet() {
    let factor = 1.5;
    let left_corner = CORNER_1.mirrored(true, false, &[UpLeft, DownLeft]);
    for (a, b, way) in [(CORNER_1, STRAIGHT_1, UpRight), (STRAIGHT_2, left_corner, DownRight), (ROAD_1, ROAD_2, UpRight)] {
        let mut s = drawing("metric", STENCIL);
        let there = Tile::step(NODE, way, (a.reach + b.reach) * factor / 20.0);
        let (first, next) = (a.put(&mut s, NODE), b.put(&mut s, there));
        if b.ways == left_corner.ways {
            run(&mut s, "shape.flip", json!({"ids": [next], "page": 1, "axis": "horizontal"}));
        }
        resize(&mut s, &a, first, NODE, factor);
        resize(&mut s, &b, next, there, factor);
        assert_eq!(miss(&s, (first, NODE), way, (next, there)), None, "{} and {}", a.id, b.id);
    }
}

#[test]
fn a_tile_turned_by_half_a_turn_or_flipped_both_ways_meets_its_neighbors() {
    // Half a turn is both flips: a corner that opened to the right opens to the left, and a straight road is as before.
    for turned in [true, false] {
        let mut s = drawing("metric", STENCIL);
        let half_turn = |s: &mut Session, id: u32| {
            if turned {
                run(s, "shape.rotate", json!({"ids": [id], "page": 1, "angle": 180.0}));
            } else {
                run(s, "shape.flip", json!({"ids": [id], "page": 1, "axis": "horizontal"}));
                run(s, "shape.flip", json!({"ids": [id], "page": 1, "axis": "vertical"}));
            }
        };
        let corner = CORNER_1.mirrored(true, true, &[UpLeft, DownLeft]).put(&mut s, NODE);
        half_turn(&mut s, corner);
        for (way, road) in [(DownLeft, STRAIGHT_1), (UpLeft, STRAIGHT_2)] {
            let there = CORNER_1.node_of_next(&road, NODE, way);
            let next = road.put(&mut s, there);
            half_turn(&mut s, next);
            assert_eq!(miss(&s, (corner, NODE), way, (next, there)), None, "turned: {turned}, {}", road.id);
        }
    }
}

#[test]
fn a_straight_road_flipped_either_way_is_the_road_of_the_other_direction() {
    for axis in ["horizontal", "vertical"] {
        let mut s = drawing("metric", STENCIL);
        let cross = CROSSROADS.put(&mut s, NODE);
        let there = CROSSROADS.node_of_next(&STRAIGHT_1, NODE, DownRight);
        let road = STRAIGHT_1.put(&mut s, there);
        run(&mut s, "shape.flip", json!({"ids": [road], "page": 1, "axis": axis}));
        assert_eq!(miss(&s, (cross, NODE), DownRight, (road, there)), None, "{axis}");
    }
}

/// How far apart two cuts lie, in inches: the most of their places across the page, their lower and their upper ends.
fn apart(a: &Cut, b: &Cut) -> f64 {
    [a.x - b.x, a.low - b.low, a.high - b.high].iter().fold(0.0, |most, d| d.abs().max(most))
}

#[test]
fn in_a_us_drawing_the_tiles_drop_at_their_us_sizes_and_the_roads_of_one_width_meet() {
    // In the order of the tiles, in inches. One way and Pedestrian bridge grow less than the others.
    let sizes = [
        (0.75, 0.75),
        (1.0, 0.5),
        (1.0, 1.25),
        (1.0, 1.1),
        (0.8, 0.8),
        (1.0, 1.0),
        (2.0, 1.5),
        (1.0, 1.0),
        (1.0, 0.75),
        (1.0, 0.75),
        (1.0, 0.75),
        (1.0, 0.75),
        (1.0, 0.75),
        (1.0, 0.75),
        (1.0, 0.75),
        (0.33, 0.25),
    ];
    // The road of One way is 0.4 in high there and a wide one 0.5, so it goes on in its own kind only.
    let one_way = |tile: &Tile| tile.id == "directional-map-3d.one-way";
    let mut s = drawing("us", STENCIL);
    // How far from its node a tile's roads end: the same share of its width as in a metric drawing.
    let reach = |tile: &Tile, size: (f64, f64)| tile.reach * MM / tile.size().0 * size.0;
    let (mut wrong, mut pairs) = (Vec::new(), 0);
    for (a, size) in TILES.iter().zip(sizes) {
        let first = a.put_sized(&mut s, NODE, size);
        let got = (number(&mut s, first, "Width"), number(&mut s, first, "Height"));
        if (got.0 - size.0).abs() > 1e-6 || (got.1 - size.1).abs() > 1e-6 {
            wrong.push(format!("{}: {got:?} in, expected {size:?}", a.id));
        }
        for (b, next_size) in TILES.iter().zip(sizes).filter(|(b, _)| b.kind == a.kind && one_way(a) == one_way(b)) {
            for way in a.ways.iter().filter(|way| way.signs().0 > 0.0 && b.ways.contains(&way.back())) {
                pairs += 1;
                let across = reach(a, size) + reach(b, next_size);
                let there = (NODE.0 + across, NODE.1 + way.signs().1 * across * 0.5);
                let next = b.put_sized(&mut s, there, next_size);
                let ends = end(&runs(&s, first), NODE, *way).zip(end(&runs(&s, next), there, way.back()));
                if !ends.is_some_and(|(one, other)| apart(&one, &other) <= 0.01) {
                    wrong.push(format!("{} and {} {way:?}: {ends:?}", a.id, b.id));
                }
            }
        }
    }
    assert_eq!(pairs, 69, "the pairs of ends that can meet");
    assert!(wrong.is_empty(), "{} faults\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_straight_road_at_the_offsets_read_in_the_us_file_meets_the_tile_beside_it() {
    let three_roads = *TILES.iter().find(|tile| tile.id == "directional-map-3d.three-roads").unwrap();
    // The tile, the way its road goes, the straight road beside it, and the offset of that road's pin from the tile's, in inches.
    let joins = [
        (STRAIGHT_1, DownLeft, STRAIGHT_1, (-1.0, -0.4952)),
        (STRAIGHT_1, UpRight, STRAIGHT_1, (1.0, 0.4952)),
        (STRAIGHT_2, UpLeft, STRAIGHT_1, (-1.0, -0.0021)),
        (STRAIGHT_2, DownRight, STRAIGHT_1, (1.0, -0.0021)),
        (CORNER_1, UpRight, STRAIGHT_1, (0.875, 0.4952)),
        (CORNER_1, DownRight, STRAIGHT_1, (0.875, -0.0021)),
        (three_roads, UpLeft, STRAIGHT_1, (-1.0, -0.0021)),
        (three_roads, DownLeft, STRAIGHT_1, (-1.0, -0.4952)),
        (three_roads, UpRight, STRAIGHT_1, (1.0, 0.4952)),
        (CROSSROADS, UpLeft, STRAIGHT_1, (-1.0, -0.0021)),
        (CROSSROADS, DownLeft, STRAIGHT_1, (-1.0, -0.4952)),
        (CROSSROADS, UpRight, STRAIGHT_1, (1.0, 0.4952)),
        (CROSSROADS, DownRight, STRAIGHT_1, (1.0, -0.0021)),
    ];
    let mut wrong = Vec::new();
    for (tile, way, road, (dx, dy)) in joins {
        let mut s = drawing("us", STENCIL);
        let mut put = |id: &str, x: f64, y: f64| {
            let answer = run(&mut s, "shape.drop", json!({"master": id, "stencil": STENCIL, "page": 1, "x": x, "y": y}));
            u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
        };
        let (first, next) = (put(tile.id, NODE.0, NODE.1), put(road.id, NODE.0 + dx, NODE.1 + dy));
        // The end of the straight road that faces the tile. Both nodes are at the height of their pins.
        let facing = road.ways.iter().copied().find(|w| w.signs().0 * way.signs().0 < 0.0).unwrap();
        let ends = end(&runs(&s, first), NODE, way).zip(end(&runs(&s, next), (NODE.0 + dx, NODE.1 + dy), facing));
        if !ends.is_some_and(|(one, other)| apart(&one, &other) <= 0.01) {
            wrong.push(format!("{} {way:?} and {} at ({dx}, {dy}): {ends:?}", tile.id, road.id));
        }
    }
    assert!(wrong.is_empty(), "{} joins do not meet\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn no_road_tile_has_a_connection_point() {
    let mut s = drawing("metric", STENCIL);
    for tile in &TILES {
        let id = tile.put(&mut s, NODE);
        assert!(crate::draw::connection_points(s.document().unwrap(), 1, id).is_empty(), "{}", tile.id);
    }
}
