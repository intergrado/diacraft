//! What the planting, sign, fork truck, vehicle, 3-D map, road and data flow shapes that drew like a neighbor show now, each in the state it drops in.
//!
//! Places are shares of the box from its lower left corner.

use diacraft_doc::{CellAddr, Resolver, SheetRef};
use diacraft_geom::kurbo::{PathSeg, Point};

use super::shell_and_office::Dropped;

/// The lengths, as shares of the width, of the straight runs that stay level.
fn level_runs(shape: &Dropped) -> Vec<f64> {
    let lines = shape.lines();
    let segments = lines.iter().flat_map(|path| path.segments());
    segments
        .filter_map(|segment| match segment {
            PathSeg::Line(line) if (line.p0.y - line.p1.y).abs() < 0.005 => Some((line.p1.x - line.p0.x).abs()),
            _ => None,
        })
        .collect()
}

/// The longest level run of `shape`, as a share of the width.
fn longest_level(shape: &Dropped) -> f64 {
    level_runs(shape).into_iter().fold(0.0, f64::max)
}

/// Every point of every drawn line, ends and controls.
fn drawn_points(shape: &Dropped) -> Vec<Point> {
    let lines = shape.lines();
    let segments = lines.iter().flat_map(|path| path.segments());
    segments
        .flat_map(|segment| match segment {
            PathSeg::Line(line) => vec![line.p0, line.p1],
            PathSeg::Quad(quad) => vec![quad.p0, quad.p1, quad.p2],
            PathSeg::Cubic(cubic) => vec![cubic.p0, cubic.p1, cubic.p2, cubic.p3],
        })
        .collect()
}

/// The formula that the top shape has for its cell `name`, its own or its master's.
fn formula(shape: &Dropped, name: &str) -> Option<String> {
    let doc = shape.session.document().unwrap();
    let resolver = Resolver::new(doc);
    let found = resolver.resolve(&SheetRef::Shape(shape.shapes[0].clone()), &CellAddr::direct(name))?;
    found.formula.cell?.formula.text().map(str::to_owned)
}

#[test]
fn conifer_tree_d_is_an_edge_of_points_with_five_boughs() {
    let tree = Dropped::new("planting-classic", "conifer-tree-d");
    // Boughs of unlike length from the trunk to the edge; Conifer tree C has none.
    let boughs = [
        ((0.5, 0.84), (0.504, 0.57)),
        ((0.835, 0.559), (0.57, 0.508)),
        ((0.616, 0.18), (0.52, 0.433)),
        ((0.206, 0.33), (0.437, 0.469)),
        ((0.281, 0.76), (0.458, 0.556)),
    ];
    let other = Dropped::new("planting-classic", "conifer-tree-c");
    for (tip, foot) in boughs {
        tree.line(tip, foot);
        assert!(!other.has_line(tip, foot), "a bough of {} on {}", tree.name, other.name);
    }
    tree.block(0.017, 0.043, 0.979, 0.99);
    assert!(longest_level(&tree) < 0.5, "{}: an outline of points draws no level run as long as half the box", tree.name);
}

#[test]
fn decid_tree_d_is_a_crown_of_lobes_with_two_bent_veins() {
    let tree = Dropped::new("planting-classic", "decid-tree-d");
    tree.block(0.032, 0.04, 0.969, 0.979);
    // Two leaf veins that bend inside the crown; the crown of Deciduous tree C has none there.
    let other = Dropped::new("planting-classic", "decid-tree-c");
    for (x0, y0, x1, y1) in [(0.245, 0.43, 0.47, 0.671), (0.58, 0.33, 0.711, 0.45)] {
        tree.block(x0, y0, x1, y1);
        assert!(!other.has_box(x0, y0, x1, y1), "a vein of {} on {}", tree.name, other.name);
    }
}

#[test]
fn conifer_shrub_d_is_cut_into_four() {
    let shrub = Dropped::new("planting-classic", "conifer-shrub-d");
    shrub.line((0.153_518, 0.846_482), (0.846_482, 0.153_518));
    shrub.line((0.153_518, 0.153_518), (0.846_482, 0.846_482));
    shrub.through((0.5, 0.5));
    Dropped::new("planting-classic", "conifer-shrub-c").clear((0.5, 0.5));
}

#[test]
fn decid_shrub_c_has_a_level_stroke_that_e_lacks_and_d_an_upright_one_too() {
    let c = Dropped::new("planting-classic", "decid-shrub-c");
    let d = Dropped::new("planting-classic", "decid-shrub-d");
    let e = Dropped::new("planting-classic", "decid-shrub-e");
    let level = ((0.01, 0.5), (0.892, 0.5));
    let upright = ((0.5, 0.038_704), (0.5, 0.961_296));
    c.line(level.0, level.1);
    d.line(level.0, level.1);
    d.line(upright.0, upright.1);
    assert!(!c.has_line(upright.0, upright.1), "{}: an upright stroke", c.name);
    assert!(!e.has_line(level.0, level.1), "{}: a level stroke", e.name);
}

#[test]
fn you_are_here_2_is_a_pin_with_no_long_level_stroke() {
    let mut pin = Dropped::new("points-of-interest-classic", "you-are-here-2");
    assert!(longest_level(&Dropped::new("points-of-interest-classic", "you-are-here-1")) > 0.5, "the other sign has one");
    assert!(longest_level(&pin) < 0.25, "{}: {:?}", pin.name, level_runs(&pin));
    pin.through((0.5, 0.02));
    // Hide Border takes the outline of the pin away and leaves the dot of its head.
    pin.run("shape.run_action", serde_json::json!({"row": "HideBorder"}));
    pin.clear((0.5, 0.02));
    pin.through((0.62, 0.63));
}

#[test]
fn dia_de_muertos_has_a_stroke_across_the_whole_skull() {
    let decorated = Dropped::new("icons-holidays", "dia-de-muertos");
    let plain = Dropped::new("icons-holidays", "skull");
    assert!(longest_level(&decorated) > 0.8, "{}: {:?}", decorated.name, level_runs(&decorated));
    assert!(longest_level(&plain) < 0.8, "{}: {:?}", plain.name, level_runs(&plain));
}

#[test]
fn each_fork_truck_drawn_anew_has_its_own_mark() {
    let diesel = Dropped::new("shop-floor-storage", "diesel-forklift");
    let level = ((0.0, 0.35), (1.0, 0.35));
    let upright = ((0.5, 0.0), (0.5, 0.65));
    let rising = Dropped::new("shop-floor-storage", "rising-cab-forklift");
    rising.line(level.0, level.1);
    let stacking = Dropped::new("shop-floor-storage", "stacking-forklift");
    stacking.line(upright.0, upright.1);
    let electric = Dropped::new("shop-floor-storage", "electric-forklift");
    // The battery box with its two terminals.
    electric.block(0.22, 0.08, 0.78, 0.5);
    electric.block(0.3, 0.5, 0.42, 0.56);
    electric.block(0.58, 0.5, 0.7, 0.56);
    assert!(!diesel.has_line(level.0, level.1) && !diesel.has_line(upright.0, upright.1), "the diesel truck has neither stroke");
}

#[test]
fn the_tour_bus_has_a_long_level_stroke_that_the_metro_bus_lacks() {
    let level = ((0.12, 0.55), (0.94, 0.55));
    Dropped::new("vehicles-classic", "tour-bus").line(level.0, level.1);
    assert!(!Dropped::new("vehicles-classic", "metro-bus").has_line(level.0, level.1));
}

#[test]
fn the_cars_of_the_3d_map_face_two_ways_and_differ_in_their_windows_and_roofs() {
    // Cars 1, 3 and 5 drive to the left and 2 and 4 to the right, each with a window as long as its body is.
    let windows = [
        ("car-1", (0.16, 0.59), 0.68),
        ("car-2", (0.41, 0.86), 0.68),
        ("car-3", (0.16, 0.59), 0.64),
        ("car-4", (0.4, 0.87), 0.693),
        ("car-5", (0.13, 0.56), 0.68),
    ];
    let cars: Vec<Dropped> = windows.iter().map(|(master, ..)| Dropped::new("directional-map-3d", master)).collect();
    for (car, (_, (from, to), top)) in cars.iter().zip(windows) {
        car.block(from, 0.467, to, top);
    }
    // The coupe has one pane at the side, and the others a post between two.
    let posts = [Some((0.365, 0.68)), Some((0.655, 0.68)), None, Some((0.675, 0.693)), Some((0.33, 0.68))];
    for (car, post) in cars.iter().zip(posts) {
        if let Some((x, top)) = post {
            car.line((x, 0.467), (x, top));
        }
    }
    cars[2].clear((0.375, 0.55));
    // The sign on the roof of the taxi.
    cars[4].block(0.32, 0.8, 0.47, 0.893);
    assert!(!cars[0].has_box(0.32, 0.8, 0.47, 0.893), "a sign on a car that is no taxi");
}

#[test]
fn train_2_faces_the_other_way() {
    let first = Dropped::new("directional-map-3d", "train-1");
    let other = Dropped::new("directional-map-3d", "train-2");
    // The pane of the front stands at the right of the first and at the left of the other.
    first.block(0.882, 0.514, 0.951, 0.757);
    other.block(0.049, 0.514, 0.118, 0.757);
    assert!(!first.has_box(0.049, 0.514, 0.118, 0.757) && !other.has_box(0.882, 0.514, 0.951, 0.757));
    first.line((0.021, 0.378), (0.736, 0.378));
    other.line((0.264, 0.378), (0.979, 0.378));
}

#[test]
fn petrol_station_2_stands_on_one_pillar() {
    let station = Dropped::new("directional-map-3d", "petrol-station-2");
    station.block(0.45, 0.3, 0.55, 0.7);
    assert!(!station.has_box(0.2, 0.3, 0.28, 0.7), "{}: the pillar of station 1", station.name);
    assert!(!station.has_box(0.0, 0.0, 0.928, 0.04), "{}: the edge of the ground", station.name);
}

#[test]
fn store_2_has_no_bands_on_its_front_and_a_fill_of_its_own() {
    let store = Dropped::new("directional-map-3d", "store-2");
    store.clear((0.2, 0.2));
    store.clear((0.2, 0.35));
    store.line((0.3, 0.3), (0.55, 0.3));
    assert_eq!(formula(&store, "FillForegnd").as_deref(), Some("RGB(240,190,60)"));
    assert_ne!(formula(&Dropped::new("directional-map-3d", "store-1"), "FillForegnd"), formula(&store, "FillForegnd"));
}

#[test]
fn the_alignment_road_does_not_reach_to_the_bottom_of_its_box() {
    let alignment = Dropped::new("transportation-shapes", "alignment-road");
    let lowest = drawn_points(&alignment).into_iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
    assert!(lowest > 0.3, "{}: {lowest}", alignment.name);
    let smart = Dropped::new("transportation-shapes", "smart-road-1");
    assert!(drawn_points(&smart).into_iter().any(|p| p.y < 0.01), "{}: the smart road reaches the bottom", smart.name);
    // The tick over the band.
    alignment.line((0.375, 0.62), (0.375, 1.0));
}

#[test]
fn the_offset_oval_process_is_two_ovals_set_off_from_each_other() {
    let offset = Dropped::new("data-flow", "oval-process-offset");
    let plain = Dropped::new("data-flow", "oval-process");
    // A point of each oval at 45 degrees, clear of the single oval that fills the box.
    let front = (0.128_873, 0.885_772);
    let back = (0.871_127, 0.114_228);
    for at in [front, back] {
        offset.through(at);
        plain.clear(at);
    }
}
