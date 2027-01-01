//! What the crime scene's vehicles, fences and potted plant, the classic office equipment and accessories and the classic washroom shapes that drew like a neighbor show now, each in the
//! state it drops in, and the menu items that turn their drawing.
//!
//! Places are shares of the box from its lower left corner.

use diacraft_geom::kurbo::{BezPath, PathEl, PathSeg, Point, Rect, Shape as _};
use serde_json::json;

use super::shell_and_office::{Dropped, assert_mirrored, runs};

const SCENE: &str = "crime-scene-outdoor";

/// How far a length or place may lie from what is said, as a share of the box.
const NEAR: f64 = 0.015;

/// The runs of every drawn line.
fn all_runs(shape: &Dropped) -> Vec<BezPath> {
    shape.lines().iter().flat_map(runs).collect()
}

fn has_curve(run: &BezPath) -> bool {
    run.elements().iter().any(|element| matches!(element, PathEl::CurveTo(..)))
}

/// The boxes of the runs that are curves alone, which draw a circle or an ellipse. A filled one ends with a line of no length on its start.
fn rounds(shape: &Dropped) -> Vec<Rect> {
    let all_curves = |run: &BezPath| {
        let start = run.elements().first().and_then(PathEl::end_point);
        run.elements().iter().all(|element| match element {
            PathEl::LineTo(end) => start.is_some_and(|start| start.distance(*end) < 1e-6),
            element => !matches!(element, PathEl::QuadTo(..)),
        }) && has_curve(run)
    };
    all_runs(shape).iter().filter(|run| all_curves(run)).map(|run| run.bounding_box()).collect()
}

/// The width of the box as a multiple of its height.
fn aspect(shape: &Dropped) -> f64 {
    shape.cell("Width") / shape.cell("Height")
}

/// The wheels of a vehicle seen from the side: the rounds that stand a little over the lower edge, as wide as they are high and a third of the height across.
fn wheels(shape: &Dropped) -> usize {
    let across = aspect(shape);
    let wheel =
        |r: &Rect| (r.y0 - 0.042).abs() < NEAR && (r.height() - 0.316).abs() < NEAR && (r.width() * across - r.height()).abs() < NEAR * across;
    rounds(shape).iter().filter(|r| wheel(r)).count()
}

/// The straight segments that are neither level nor upright, as the arms of a cross are.
fn slanting(shape: &Dropped) -> Vec<(Point, Point)> {
    let lines = shape.lines();
    let segments = lines.iter().flat_map(|path| path.segments());
    segments
        .filter_map(|segment| match segment {
            PathSeg::Line(line) if (line.p0.x - line.p1.x).abs() > 1e-4 && (line.p0.y - line.p1.y).abs() > 0.1 => Some((line.p0, line.p1)),
            _ => None,
        })
        .collect()
}

#[test]
fn the_side_views_stand_on_two_round_wheels_of_a_third_of_the_height() {
    for master in ["mid-size-2-dr-car", "mini-pickup", "mini-van", "sport-utility-vehicle", "police-car"] {
        assert_eq!(wheels(&Dropped::new(SCENE, master)), 2, "{master}: two wheels on the ground line");
    }
}

#[test]
fn the_two_door_car_has_one_long_door_line_with_its_handle_and_two_windows() {
    let car = Dropped::new(SCENE, "mid-size-2-dr-car");
    // The door, one line that reaches from the front window's foot to the rear window's, and its handle.
    car.line((0.31, 0.3), (0.6, 0.3));
    car.line((0.3, 0.5), (0.31, 0.3));
    car.line((0.6, 0.3), (0.62, 0.5));
    car.line((0.55, 0.475), (0.58, 0.475));
    car.block(0.29, 0.55, 0.52, 0.825);
    car.block(0.56, 0.575, 0.75, 0.825);
    assert!(!car.has_line((0.49, 0.28), (0.49, 0.78)), "a second door");
}

#[test]
fn the_pickup_has_a_short_cab_and_an_open_bed_with_a_wall_below_the_cabs_window() {
    let pickup = Dropped::new(SCENE, "mini-pickup");
    // The bed's wall, behind the door and below the one window.
    pickup.line((0.55, 0.45), (0.95, 0.45));
    pickup.line((0.5, 0.5), (0.5, 0.3));
    pickup.line((0.42, 0.475), (0.46, 0.475));
    pickup.block(0.23, 0.575, 0.47, 0.825);
    pickup.clear((0.75, 0.7));
}

#[test]
fn the_mini_van_is_one_box_with_three_windows_and_a_sliding_door() {
    let van = Dropped::new(SCENE, "mini-van");
    van.block(0.18, 0.575, 0.39, 0.85);
    van.block(0.44, 0.575, 0.64, 0.85);
    van.block(0.69, 0.575, 0.94, 0.85);
    // The sliding door, below the middle window, with its handle.
    van.line((0.42, 0.275), (0.67, 0.275));
    van.line((0.46, 0.475), (0.5, 0.475));
    van.clear((0.8, 0.45));
}

#[test]
fn the_sport_utility_vehicle_is_a_tall_box_with_three_windows_a_door_and_a_lamp() {
    let suv = Dropped::new(SCENE, "sport-utility-vehicle");
    suv.block(0.22, 0.575, 0.41, 0.825);
    suv.block(0.46, 0.575, 0.64, 0.825);
    suv.block(0.69, 0.575, 0.94, 0.825);
    suv.line((0.44, 0.3), (0.65, 0.3));
    suv.line((0.48, 0.475), (0.51, 0.475));
    // The stroke of the lamp in front, which the mini-van has not.
    suv.line((0.07, 0.45), (0.15, 0.45));
    Dropped::new(SCENE, "mini-van").clear((0.11, 0.45));
}

#[test]
fn the_police_car_has_two_doors_a_badge_and_a_light_bar_in_two_halves_on_its_roof() {
    let car = Dropped::new(SCENE, "police-car");
    // The light bar in two halves, the badge on the door before and the second door behind.
    car.block(0.43, 0.825, 0.55, 0.95);
    car.line((0.49, 0.95), (0.49, 0.825));
    car.block(0.4, 0.275, 0.48, 0.475);
    car.line((0.51, 0.275), (0.66, 0.275));
    car.line((0.51, 0.5), (0.51, 0.275));
}

#[test]
fn the_mini_van_from_above_has_its_windscreen_far_in_front_and_a_straight_rear_window() {
    let van = Dropped::new(SCENE, "mini-van-top");
    van.line((0.27, 0.2), (0.27, 0.8));
    van.line((0.14, 0.12), (0.27, 0.2));
    van.block(0.9, 0.14, 0.95, 0.86);
    van.clear((0.5, 0.2));
    van.clear((0.75, 0.5));
}

#[test]
fn the_sport_utility_vehicle_from_above_has_two_rails_on_its_roof_and_a_spare_wheel_behind() {
    let suv = Dropped::new(SCENE, "sport-utility-vehicle-top");
    suv.line((0.4, 0.25), (0.84, 0.25));
    suv.line((0.4, 0.75), (0.84, 0.75));
    suv.block(0.9, 0.3, 1.0, 0.7);
}

#[test]
fn the_chain_link_fence_has_five_small_crosses_on_its_line() {
    let fence = Dropped::new(SCENE, "chain-link-fence");
    fence.line((0.0, 0.5), (1.0, 0.5));
    let arms = slanting(&fence);
    assert_eq!(arms.len(), 10, "{arms:?}");
    for k in 0..5 {
        let at = (f64::from(k) + 0.5) / 5.0;
        let here = arms.iter().filter(|(a, b)| (a.midpoint(*b).x - at).abs() < NEAR).count();
        assert_eq!(here, 2, "a cross at {at}: {arms:?}");
    }
}

#[test]
fn the_wood_fence_is_two_lines_close_together_with_six_square_posts() {
    let fence = Dropped::new(SCENE, "wood-fence");
    fence.line((0.0, 0.2), (1.0, 0.2));
    fence.line((0.0, 0.8), (1.0, 0.8));
    let across = aspect(&fence);
    let posts: Vec<Rect> = all_runs(&fence)
        .iter()
        .map(|run| run.bounding_box())
        .filter(|r| (r.height() - 1.0).abs() < NEAR && (r.width() * across - 1.0).abs() < NEAR * across)
        .collect();
    assert_eq!(posts.len(), 6, "{posts:?}");
    assert!(
        posts.first().is_some_and(|r| r.x0.abs() < NEAR) && posts.last().is_some_and(|r| (r.x1 - 1.0).abs() < NEAR),
        "a post at each end: {posts:?}"
    );
}

#[test]
fn the_potted_plant_is_a_bold_ring_round_four_leaves_that_reach_over_it() {
    let plant = Dropped::new(SCENE, "potted-plant");
    let ring = rounds(&plant);
    for radius in [0.38, 0.3] {
        assert!(ring.iter().any(|r| (r.width() - 2.0 * radius).abs() < NEAR && (r.center().x - 0.5).abs() < NEAR), "a circle of {radius}: {ring:?}");
    }
    // Each leaf reaches past the ring into its corner of the box.
    for tip in [(0.91, 0.91), (0.09, 0.91), (0.09, 0.09), (0.91, 0.09)] {
        plant.through(tip);
    }
    // The Shrub keeps its picture: it draws no such ring.
    assert!(!rounds(&Dropped::new(SCENE, "shrub")).iter().any(|r| (r.width() - 0.76).abs() < NEAR), "the shrub draws the pot's ring");
}

#[test]
fn the_pc_monitor_is_a_screen_from_above_with_its_housing_and_foot_behind_and_no_keyboard() {
    let monitor = Dropped::new("office-equipment-classic", "pc-monitor");
    monitor.block(0.0, 0.08, 1.0, 0.24);
    monitor.line((0.1, 0.24), (0.26, 0.74));
    monitor.line((0.74, 0.74), (0.9, 0.24));
    monitor.block(0.36, 0.74, 0.64, 0.94);
    assert!(!monitor.has_box(0.05, 0.05, 0.95, 0.4), "a keyboard");
}

#[test]
fn the_typewriter_has_a_roller_wider_than_its_body_and_three_rows_of_keys() {
    let typewriter = Dropped::new("office-equipment-classic", "typewriter");
    typewriter.block(0.0, 0.72, 1.0, 0.92);
    typewriter.block(0.1, 0.0, 0.9, 0.72);
    for y in [0.08, 0.28, 0.48] {
        for x in [0.18, 0.36, 0.54, 0.72] {
            typewriter.block(x, y, x + 0.1, y + 0.11);
        }
    }
}

#[test]
fn the_duplicator_is_a_feeder_with_a_sheet_a_body_and_a_stack_in_a_row() {
    let duplicator = Dropped::new("office-equipment-classic", "duplicator");
    duplicator.block(0.08, 0.72, 0.92, 1.0);
    duplicator.block(0.22, 0.76, 0.78, 0.96);
    duplicator.block(0.0, 0.26, 1.0, 0.72);
    duplicator.block(0.14, 0.0, 0.86, 0.26);
}

#[test]
fn the_desktop_copier_is_a_lid_round_its_glass_with_a_sheet_at_the_side_and_no_tray() {
    let copier = Dropped::new("office-equipment-classic", "desktop-copier");
    copier.block(0.0, 0.0, 0.72, 1.0);
    copier.block(0.09, 0.1, 0.63, 0.9);
    copier.block(0.72, 0.22, 1.0, 0.78);
    assert!(all_runs(&copier).iter().all(|run| run.bounding_box().y1 < 1.0 + NEAR), "no tray above the box");
    assert!(copier.cell("Width") < Dropped::new("office-equipment-classic", "copier").cell("Width"), "smaller than Copier");
}

/// The leaves of a classic plant: the curved runs that are not about the middle of the box, as the pot circle is.
fn leaves(shape: &Dropped) -> Vec<BezPath> {
    let off_middle = |run: &BezPath| run.bounding_box().center().distance(Point::new(0.5, 0.5)) > 0.05;
    all_runs(shape).into_iter().filter(|run| has_curve(run) && off_middle(run)).collect()
}

#[test]
fn the_classic_plants_are_a_pot_circle_with_three_six_and_ten_leaves() {
    for (master, count) in [("small-plant", 3), ("plant", 6), ("large-plant", 10)] {
        let plant = Dropped::new("office-accessories-classic", master);
        let across = aspect(&plant);
        let pot = rounds(&plant)
            .into_iter()
            .filter(|r| (r.width() * across - r.height()).abs() < NEAR * across && (r.center().x - 0.5).abs() < NEAR)
            .count();
        assert_eq!(pot, 1, "{master}: a pot circle");
        assert_eq!(leaves(&plant).len(), count, "{master}");
    }
    // The long leaves of the large plant reach the edge.
    let large = Dropped::new("office-accessories-classic", "large-plant");
    let all = leaves(&large).iter().map(|run| run.bounding_box()).reduce(|a, b| a.union(b)).unwrap();
    assert!(all.width() > 0.9 && all.height() > 0.9, "{all:?}");
}

#[test]
fn the_paper_tray_is_open_at_the_front_with_a_sheet_whose_corner_is_turned() {
    let tray = Dropped::new("office-accessories-classic", "paper-tray");
    tray.line((0.0, 0.0), (0.0, 1.0));
    tray.line((0.12, 0.86), (0.88, 0.86));
    tray.clear((0.5, 0.0));
    tray.line((0.62, 0.74), (0.62, 0.55));
    tray.line((0.62, 0.55), (0.78, 0.55));
    tray.line((0.78, 0.55), (0.62, 0.74));
}

/// The toilet stall of the classic Building Core: two side walls, the door that stands open with its swing and one toilet.
#[test]
fn the_toilet_stall_is_one_stall_with_a_door_that_stands_open_and_one_toilet() {
    let stall = Dropped::new("building-core-classic", "toilet-stall");
    stall.line((0.0, 1.0), (0.0, 0.0));
    stall.line((1.0, 0.0), (1.0, 1.0));
    // The leaf, a radius of 0.4 of the width long, and the arc it swung through to the other jamb.
    let across = aspect(&stall);
    stall.line((0.75, 0.0), (0.75, 0.4 * across));
    stall.through((0.75 - 0.4 * std::f64::consts::FRAC_1_SQRT_2, 0.4 * across * std::f64::consts::FRAC_1_SQRT_2));
    stall.clear((0.55, 0.0));
    // One toilet: one rounded run in the upper half, where the swing of the door is not.
    assert_eq!(rounds(&stall).iter().filter(|r| r.center().y > 0.5).count(), 1, "one bowl");
}

#[test]
fn the_urinal_is_one_bowl_with_a_flat_back_against_the_wall_side() {
    let urinal = Dropped::new("building-core-classic", "urinal");
    urinal.line((0.0, 0.06), (0.0, 0.94));
    urinal.through((1.0, 0.5));
    assert!(!urinal.has_line((1.0, 0.0), (1.0, 1.0)), "a box round the bowl");
}

/// Whether a place of the drawing lies at `x`, `y` on the page.
fn at_page(shape: &Dropped, x: f64, y: f64) -> bool {
    shape.on_page().iter().any(|p| (p.x - x).abs() < 1e-6 && (p.y - y).abs() < 1e-6)
}

#[test]
fn reverse_left_right_and_in_out_turn_the_toilet_stall() {
    let mut stall = Dropped::new("building-core-classic", "toilet-stall");
    let (pin_x, pin_y) = (stall.cell("PinX"), stall.cell("PinY"));
    let (wide, high) = (stall.cell("Width"), stall.cell("Height"));
    let leaf_end = 0.4 * wide;
    // The open end of the door's leaf: a quarter of the width to the right of the pin, its length above the front.
    let (x, y) = (pin_x + 0.25 * wide, pin_y - high / 2.0 + leaf_end);
    assert!(at_page(&stall, x, y), "the leaf stands at the right jamb");
    let before = stall.on_page();
    stall.run("shape.run_action", json!({"page": 1, "row": "ReverseLeftRightOpening"}));
    assert_eq!(stall.cell("FlipX"), 1.0);
    assert!(at_page(&stall, pin_x - 0.25 * wide, y), "the leaf moves to the left jamb");
    assert_mirrored(&before, &stall.on_page(), pin_x, true, &stall.name);
    let turned = stall.on_page();
    stall.run("shape.run_action", json!({"page": 1, "row": "ReverseInOutOpening"}));
    assert_eq!(stall.cell("FlipY"), 1.0);
    assert!(at_page(&stall, pin_x - 0.25 * wide, pin_y + high / 2.0 - leaf_end), "the front turns to the top");
    assert_mirrored(&turned, &stall.on_page(), pin_y, false, &stall.name);
}

#[test]
fn flip_orientation_turns_the_urinal() {
    let mut urinal = Dropped::new("building-core-classic", "urinal");
    let (pin_x, wide) = (urinal.cell("PinX"), urinal.cell("Width"));
    let back = pin_x - wide / 2.0;
    let (low, before) = (urinal.cell("PinY") - urinal.cell("Height") / 2.0 + 0.06 * urinal.cell("Height"), urinal.on_page());
    assert!(at_page(&urinal, back, low), "the flat back is at the left");
    urinal.run("shape.run_action", json!({"page": 1, "row": "FlipOrientation"}));
    assert_eq!(urinal.cell("FlipX"), 1.0);
    assert!(at_page(&urinal, pin_x + wide / 2.0, low), "the flat back moves to the right");
    assert_mirrored(&before, &urinal.on_page(), pin_x, true, &urinal.name);
}
