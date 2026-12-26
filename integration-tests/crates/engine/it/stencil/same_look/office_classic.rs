//! What the classic office furniture that drew as a plain rectangle shows now (OF-OLD), and how the seat modules and the tables join in a row.
//!
//! Places are shares of the box from its lower left corner. The back of a seat is at the left, and a module joins the next at the middle of its top and of its lower side.

use diacraft_geom::kurbo::{BezPath, PathEl, PathSeg, Point, Rect, Shape as _};
use serde_json::json;

use super::drop_sizes::{self, Page};
use super::made_by_drop;
use super::reader::Reader;
use super::shell_and_office::{Dropped, runs};

const STENCIL: &str = "office-furniture-classic";

/// How far a length or a place may lie from what is said, as a share of the box.
const NEAR: f64 = 0.015;

fn dropped(master: &str) -> Dropped {
    Dropped::new(STENCIL, master)
}

/// The boxes of the drawn runs that are curves alone, which draw a circle.
fn rounds(shape: &Dropped) -> Vec<Rect> {
    let all_curves =
        |run: &BezPath| run.elements().iter().all(|element| matches!(element, PathEl::MoveTo(_) | PathEl::CurveTo(..) | PathEl::ClosePath));
    shape.lines().iter().flat_map(runs).filter(|run| all_curves(run)).map(|run| run.bounding_box()).collect()
}

#[test]
fn the_desk_has_a_pedestal_at_each_end_of_its_right_side_and_a_free_middle() {
    let desk = dropped("desk");
    desk.block(0.0, 0.0, 1.0, 1.0);
    desk.block(0.5, 0.0, 1.0, 0.25);
    desk.block(0.5, 0.75, 1.0, 1.0);
    // A drawer line in each pedestal.
    desk.line((0.82, 0.05), (0.82, 0.2));
    desk.line((0.82, 0.8), (0.82, 0.95));
    desk.clear((0.75, 0.5));
    desk.clear((0.25, 0.5));
}

#[test]
fn the_file_has_one_drawer_front_drawn_out_by_a_tenth_with_a_handle() {
    let file = dropped("file");
    file.block(0.0, 0.0, 0.8, 1.0);
    file.block(0.8, 0.08, 0.9, 0.92);
    file.block(0.9, 0.35, 1.0, 0.65);
}

#[test]
fn the_lateral_file_has_two_wide_drawer_fronts_side_by_side_with_handles() {
    let file = dropped("lateral-file");
    file.block(0.0, 0.0, 1.0, 1.0);
    file.line((0.55, 0.0), (0.55, 1.0));
    file.line((0.55, 0.5), (1.0, 0.5));
    file.line((0.8, 0.15), (0.8, 0.35));
    file.line((0.8, 0.65), (0.8, 0.85));
}

#[test]
fn the_bookshelf_has_three_uprights_and_a_row_of_book_lines_in_one_bay() {
    let case = dropped("bookshelf");
    case.line((0.2, 0.0), (0.2, 1.0));
    case.block(0.0, 0.0, 1.0, 0.06);
    case.block(0.0, 0.47, 1.0, 0.53);
    case.block(0.0, 0.94, 1.0, 1.0);
    for y in [0.63, 0.73, 0.83] {
        case.line((0.3, y), (0.85, y));
    }
    case.clear((0.6, 0.25));
}

#[test]
fn the_flat_file_has_one_drawer_over_its_whole_width_drawn_out_with_a_sheet_in_it() {
    let file = dropped("flat-file");
    file.block(0.0, 0.0, 0.55, 1.0);
    file.block(0.55, 0.04, 1.0, 0.96);
    file.block(0.62, 0.14, 0.9, 0.86);
}

#[test]
fn the_swivel_tilt_chair_has_a_round_seat_a_curved_back_two_arms_and_five_spokes() {
    let chair = dropped("swivel-tilt-chair");
    chair.block(0.24, 0.24, 0.76, 0.76);
    // The curved back, at the left.
    chair.through((0.04, 0.5));
    chair.through((0.14, 0.5));
    chair.block(0.32, 0.82, 0.68, 0.92);
    chair.block(0.32, 0.08, 0.68, 0.18);
    // Five spokes of the base: four reach the corners, one reaches forward.
    chair.line((0.73, 0.73), (0.98, 0.98));
    chair.line((0.73, 0.27), (0.98, 0.02));
    chair.line((0.27, 0.73), (0.02, 0.98));
    chair.line((0.27, 0.27), (0.02, 0.02));
    chair.line((0.76, 0.5), (1.0, 0.5));
}

#[test]
fn the_two_seat_sofa_has_a_back_at_the_left_arms_at_both_ends_and_two_cushions() {
    let sofa = dropped("2-seat-sofa");
    sofa.block(0.0, 0.0, 1.0, 1.0);
    sofa.line((0.3, 0.14), (0.3, 0.86));
    sofa.line((0.0, 0.14), (1.0, 0.14));
    sofa.line((0.0, 0.86), (1.0, 0.86));
    sofa.line((0.3, 0.5), (1.0, 0.5));
}

#[test]
fn the_high_stool_is_a_circle_in_a_ring() {
    let stool = dropped("high-stool");
    let found = rounds(&stool);
    for width in [1.0, 0.6] {
        let here = |r: &Rect| (r.width() - width).abs() < NEAR && (r.center().x - 0.5).abs() < NEAR && (r.center().y - 0.5).abs() < NEAR;
        assert!(found.iter().any(here), "a circle of width {width}: {found:?}");
    }
    assert_eq!(found.len(), 2, "{found:?}");
}

/// The back and the seat of a side chair.
fn assert_side_chair(chair: &Dropped) {
    chair.block(0.0, 0.15, 0.12, 0.85);
    chair.block(0.22, 0.2, 0.92, 0.8);
}

#[test]
fn a_side_chair_has_a_thin_straight_back_and_the_one_with_arms_has_two_thin_arms() {
    let plain = dropped("side-chair-w-o-arms");
    assert_side_chair(&plain);
    let armed = dropped("side-chair-with-arms");
    assert_side_chair(&armed);
    for (y0, y1) in [(0.0, 0.1), (0.9, 1.0)] {
        armed.block(0.3, y0, 0.85, y1);
        assert!(!plain.has_box(0.3, y0, 0.85, y1), "an arm on the chair without arms");
    }
}

/// The lines of a module's back and front, between `low` and `high`, and that no line closes the sides where the next module joins.
fn assert_open_module(module: &Dropped, low: f64, high: f64) {
    for x in [0.0, 0.25, 1.0] {
        module.line((x, low), (x, high));
    }
    if low < NEAR {
        module.clear((0.6, 0.0));
    }
    if high > 1.0 - NEAR {
        module.clear((0.6, 1.0));
    }
}

#[test]
fn the_seat_module_has_a_back_and_one_cushion_and_is_open_at_the_top_and_the_lower_side() {
    let module = dropped("seat-module");
    assert_open_module(&module, 0.0, 1.0);
    module.block(0.33, 0.06, 0.92, 0.94);
}

#[test]
fn the_one_arm_seat_module_is_the_module_with_an_arm_of_one_millimetre_at_the_top() {
    let module = dropped("1-arm-seat-module");
    let arm = 8.0 / 9.0;
    module.block(0.0, arm, 1.0, 1.0);
    assert_open_module(&module, 0.0, arm);
    module.block(0.33, 0.06 * arm, 0.92, 0.94 * arm);
}

#[test]
fn the_two_arm_seat_module_has_an_arm_at_both_ends() {
    let module = dropped("2-arm-seat-module");
    module.block(0.0, 0.0, 1.0, 0.1);
    module.block(0.0, 0.9, 1.0, 1.0);
    assert_open_module(&module, 0.1, 0.9);
    module.block(0.33, 0.148, 0.92, 0.852);
}

#[test]
fn the_90_degree_table_is_a_square_with_its_outer_corner_rounded() {
    let table = dropped("90-deg-table");
    // The joining sides are the right and the lower one.
    table.line((1.0, 0.0), (1.0, 1.0));
    table.line((0.0, 0.0), (1.0, 0.0));
    table.line((0.0, 0.0), (0.0, 0.5));
    table.line((0.5, 1.0), (1.0, 1.0));
    // A quarter circle of half the side takes the upper left corner.
    table.through((0.146_447, 0.853_553));
    table.clear((0.0, 1.0));
}

/// The sides of a wedge: its corners in shares of the box, in order, each pair of neighbours a line.
fn assert_outline(shape: &Dropped, corners: &[(f64, f64)]) {
    for (i, corner) in corners.iter().enumerate() {
        let next = corners.get((i + 1) % corners.len()).copied().unwrap_or(*corner);
        shape.line(*corner, next);
    }
}

#[test]
fn the_45_degree_table_is_a_wedge_that_turns_the_row_by_45_degrees() {
    let table = dropped("45-deg-table");
    let third = 2.0 / 3.0;
    assert_outline(&table, &[(1.0, 0.0), (1.0, 1.0), (0.0, third)]);
    // The two joining sides pass through the table's points.
    table.through((1.0, 0.57));
    table.through((0.39, 0.41));
    assert_turn(&table, (1.0, 0.57), (0.39, 0.41), 45.0);
}

#[test]
fn the_30_degree_modules_narrow_to_the_front_or_to_the_back() {
    let inward = dropped("seat-30-deg-in-module");
    assert_outline(&inward, &[(0.0, 0.0093), (1.0, 0.3107), (1.0, 0.6893), (0.0, 0.9907)]);
    inward.line((0.25, 0.0846), (0.25, 0.9154));
    let outward = dropped("seat-30-deg-out-module");
    assert_outline(&outward, &[(0.0, 0.3107), (1.0, 0.0093), (1.0, 0.9907), (0.0, 0.6893)]);
    outward.line((0.25, 0.2354), (0.25, 0.7646));
}

#[test]
fn the_joining_sides_of_a_30_degree_module_turn_the_row_by_30_degrees() {
    for master in ["seat-30-deg-in-module", "seat-30-deg-out-module"] {
        assert_turn(&dropped(master), (0.5, 0.16), (0.5, 0.84), 30.0);
    }
}

/// The direction, in degrees from the x axis, of the drawn straight side of `shape` that passes through the share `at`, its lengths measured in the shape's size.
fn side_through(shape: &Dropped, at: (f64, f64)) -> f64 {
    let size = (shape.cell("Width"), shape.cell("Height"));
    let at = Point::new(at.0, at.1);
    let lines = shape.lines();
    let segments = lines.iter().flat_map(|path| path.segments());
    let sides = segments.filter_map(|segment| match segment {
        PathSeg::Line(line) => {
            let way = line.p1 - line.p0;
            let off = way.cross(at - line.p0).abs() / way.hypot();
            let along = (at - line.p0).dot(way) / way.hypot2();
            (off < NEAR && (0.0..=1.0).contains(&along)).then(|| (way.y * size.1).atan2(way.x * size.0).to_degrees())
        }
        _ => None,
    });
    let found: Vec<f64> = sides.collect();
    assert_eq!(found.len(), 1, "{}: one side through {at:?}, not {found:?}", shape.name);
    found[0]
}

/// Asserts that the sides of `shape` through the two shares turn by `degrees` from each other.
fn assert_turn(shape: &Dropped, one: (f64, f64), other: (f64, f64), degrees: f64) {
    let apart = (side_through(shape, one) - side_through(shape, other)).rem_euclid(180.0);
    let apart = apart.min(180.0 - apart);
    assert!((apart - degrees).abs() < 0.5, "{}: the sides are {apart} degrees apart, not {degrees}", shape.name);
}

#[test]
fn a_module_between_two_arm_ends_keeps_the_backs_in_one_line() {
    let mut s = drop_sizes::blank(Page::Metric);
    let names = ["2-arm-seat-module", "seat-module", "2-arm-seat-module"];
    let modules: Vec<_> = names.iter().map(|name| made_by_drop(&mut s, STENCIL, &format!("{STENCIL}.{name}")).unwrap()).collect();
    let mut joined: Option<Point> = None;
    let mut backs = Vec::new();
    for made in &modules {
        let (top, _, id) = joining_points(&s, made);
        if let Some(below) = joined {
            s.execute("shape.move", &json!({"ids": [id], "dx": below.x - top.x, "dy": below.y - top.y})).unwrap();
        }
        let (top_now, low_now, _) = joining_points(&s, made);
        assert!(joined.is_none_or(|below| below.distance(top_now) < 1e-6), "the points meet");
        assert!((top_now.x - low_now.x).abs() < 1e-6, "the row stands upright");
        joined = Some(low_now);
        backs.push(back_x(&s, made));
    }
    assert!(backs.windows(2).all(|pair| (pair[0] - pair[1]).abs() < 1e-6), "the backs make one line: {backs:?}");
}

/// The places on the page of the upper and the lower joining point of the module `made`, and its id.
fn joining_points(s: &diacraft_engine::Session, made: &[diacraft_doc::ShapeRef]) -> (Point, Point, u32) {
    let doc = s.document().unwrap();
    let reader = Reader::new(doc, made);
    let sheet = diacraft_doc::SheetRef::Shape(made[0].clone());
    let side = |name: &str| reader.number(&sheet, &diacraft_doc::CellAddr::direct(name));
    let (wide, high) = (side("Width"), side("Height"));
    let place = |share: f64| reader.shapes[0].to_page * Point::new(0.5 * wide, share * high);
    let id = diacraft_doc::Resolver::new(doc).shape(&made[0]).unwrap().id;
    (place(1.0), place(0.0), id)
}

/// The page x of the back line of the module `made`: the upright line a quarter of the width in from the left.
fn back_x(s: &diacraft_engine::Session, made: &[diacraft_doc::ShapeRef]) -> f64 {
    let doc = s.document().unwrap();
    let reader = Reader::new(doc, made);
    let sheet = diacraft_doc::SheetRef::Shape(made[0].clone());
    let wide = reader.number(&sheet, &diacraft_doc::CellAddr::direct("Width"));
    let drawing = reader.drawing();
    let lines: Vec<BezPath> = drawing.strokes().iter().filter(|stroke| stroke.line).map(|stroke| BezPath::from_vec(stroke.path.clone())).collect();
    let back = lines.iter().flat_map(|path| path.segments()).any(|segment| match segment {
        PathSeg::Line(line) => (line.p0.x - 0.25).abs() < NEAR && (line.p1.x - 0.25).abs() < NEAR,
        _ => false,
    });
    assert!(back, "a back line a quarter of the width in");
    (reader.shapes[0].to_page * Point::new(0.25 * wide, 0.0)).x
}
