//! The figures of the drawn masters that follow a handle, their data or a menu choice: what the drop draws, and what each state draws. The masters whose figure is a file of
//! `assets/stencil-art/` as it is are held to it by the unit tests of `stencil::art`.

mod diagram_bands;
mod diagram_points;
mod duct_points;
mod figflow;
mod figures;
mod formats;
mod marketing_banners;
mod off_points;
mod outlines;
mod own_points;
mod package_tab;
mod parking_figures;
mod parking_points;
mod parking_strips;
mod parking_strips_follow;
mod plant;
mod poly_lines;
mod process_figures;
mod reading;
mod seen;
mod site;
mod strip_read;
mod tiles;

use diacraft_doc::{CellAddr, Owner, RowKey};
use serde_json::json;

use reading::{NEAR, close, drawn, drop_after, drop_master};

/// The page inches of a millimetre.
const MM: f64 = 1.0 / 25.4;

/// The points of the curly brace of the drawing, in shares of the box: its two ends, the tip and where each arm runs level.
const BRACE: [(f64, f64); 6] = [(0.01, 0.04), (0.1, 0.45), (0.4, 0.45), (0.5, 0.94), (0.9, 0.45), (0.99, 0.04)];

/// The wall of a metric page's gate, in shares of the gate's width: 100 mm of the drawing at 1:100 over 30 mm of the gate.
const WALL: f64 = 1.0 / 30.0;

#[test]
fn a_day_has_a_heading_band_deep_enough_for_two_lines_of_its_date() {
    let day = drop_master("calendar.day");
    let height = day.number(None, "Height");
    let parts = day.calendar_parts();
    let heading = parts.iter().find(|(part, _)| close(*part, 1.0, 1e-9)).expect("the heading of the built day");
    assert!(close(heading.1 / height, 0.235, 0.005), "the heading is {} of the day", heading.1 / height);
}

#[test]
fn an_appointment_fills_its_box_with_its_bar_and_stands_the_time_in_its_middle() {
    let appointment = drop_master("calendar.appointment");
    let (height, width) = (appointment.number(None, "Height"), appointment.number(None, "Width"));
    assert!(close(appointment.number(Some("Bar"), "Height"), height, 1e-6), "the bar is as high as the box");
    assert!(close(appointment.number(Some("Bar"), "Width"), width, 1e-6), "and as wide");
    let doc = appointment.s.document().unwrap();
    let top = doc.find_shape(Owner::Page(1), appointment.id).unwrap();
    let words = diacraft_doc::Resolver::new(doc)
        .effective_members(&top)
        .unwrap()
        .pop()
        .map(|held| match held {
            diacraft_doc::Member::Local(at) | diacraft_doc::Member::Omitted(at) => at,
        })
        .unwrap();
    let across = diacraft_engine::draw::worked::Worked::new(doc).number_at(
        &diacraft_doc::Resolver::new(doc),
        &diacraft_doc::SheetRef::Shape(words),
        &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign"),
    );
    assert_eq!(across, Some(1.0), "the time is centred across the bar");
}

#[test]
fn a_summarization_structure_divides_its_lower_box_and_its_handle_moves_the_line() {
    let mut boxes = drop_master("pert.summarization-structure");
    let divider = |pieces: &[reading::Piece], x: f64| pieces.iter().any(|p| p.member.is_empty() && p.passes_all(&[(x, 0.0), (x, 0.5)]));
    assert!(divider(&boxes.pieces(), 0.5), "from the middle down to the bottom");
    boxes.command("shape.move_control", json!({ "id": boxes.id, "row": "Row_1", "dx": -0.25 * boxes.number(None, "Width"), "dy": 0.0 }));
    assert!(divider(&boxes.pieces(), 0.25), "it goes across with the handle");
}

#[test]
fn a_curly_bracket_interval_draws_the_brace_as_curves() {
    let bracket = drop_master("timeline.curly-bracket-interval");
    let pieces = bracket.pieces();
    let brace = pieces.iter().find(|p| p.member == "Figure" && p.passes_all(&BRACE)).expect("the brace of the drawing");
    assert!(brace.curved, "its turns are curves");
}

#[test]
fn every_interval_draws_the_same_brace_when_its_form_is_a_curly_bracket() {
    for (master, before) in [
        ("square-bracket", &[][..]),
        ("block", &[][..]),
        // A synchronized interval follows another, on a timeline.
        ("synchronized", &["timeline.block-timeline", "timeline.block-interval"][..]),
        ("cylindrical", &[][..]),
    ] {
        let mut interval = drop_after(before, &format!("timeline.{master}-interval"));
        interval.command("shapedata.set", json!({ "id": interval.id, "row": "IntervalType", "value": "Curly Bracket" }));
        let pieces = interval.pieces();
        assert!(pieces.iter().any(|p| p.member == "Figure" && p.curved && p.passes_all(&BRACE)), "{master}: the brace in place of its form");
    }
}

/// Whether the closed leaf is drawn: a line from the hinge post to the latch post (the wall's white band, which has no line, is wider than the leaf's slant).
fn leaf(pieces: &[reading::Piece]) -> bool {
    pieces.iter().any(|p| p.lined && p.passes_all(&[(0.017, 0.246 * WALL), (0.923, -0.307 * WALL)]))
}

#[test]
fn a_gate_has_two_solid_posts_and_a_leaf_a_little_open_between_them() {
    let gate = drop_master("warehouse-shipping.gate");
    let pieces = gate.pieces();
    let posts: Vec<&reading::Piece> = pieces.iter().filter(|p| p.filled && p.member == "Posts").collect();
    assert_eq!(posts.len(), 2, "a hinge post and a latch post");
    for (post, left) in posts.iter().zip([0.0, 1.0 - WALL]) {
        let [x0, y0, x1, y1] = post.bounds();
        assert!(close(x0, left, NEAR / 2.0) && close(x1, left + WALL, NEAR / 2.0), "a post at {left}: {x0} to {x1}");
        assert!(close(y1 - y0, WALL, NEAR / 2.0), "as high as the wall is thick: {y0} to {y1}");
        assert!(post.fill.ends_with("!LineColor"), "solid in the line's colour: {}", post.fill);
    }
    assert!(leaf(&pieces), "the leaf, a little open");
}

#[test]
fn a_gate_swings_its_leaf_open_for_open_gate() {
    let mut gate = drop_master("warehouse-shipping.gate");
    let swung = |pieces: &[reading::Piece]| pieces.iter().any(|p| p.lined && p.passes((0.657, 0.649)));
    assert!(!swung(&gate.pieces()));
    gate.choose("OpenGate");
    assert!(swung(&gate.pieces()), "the leaf stands at half a right angle");
    assert!(!leaf(&gate.pieces()), "and no longer across");
}

#[test]
fn a_shipping_container_has_ten_lines_of_its_walls_and_keeps_its_door_clearance() {
    let mut container = drop_master("warehouse-shipping.shipping-container");
    let lines = |pieces: &[reading::Piece]| pieces.iter().filter(|p| p.member == "Drawing 1").count();
    assert_eq!(lines(&container.pieces()), 10);
    for (n, y) in [0.9004, 0.8108, 0.7213, 0.6317, 0.5421, 0.4525, 0.3629, 0.2733, 0.1838, 0.0942].into_iter().enumerate() {
        assert!(drawn(&container.pieces(), &[(0.056, y), (0.944, y)]), "line {n} at {y}");
    }
    let swung = |pieces: &[reading::Piece]| pieces.iter().any(|p| p.passes((0.5, 1.25)));
    assert!(!swung(&container.pieces()));
    container.choose("ShowDoorClearance");
    assert!(swung(&container.pieces()), "the door's swing is still shown");
}

#[test]
fn an_expansion_loop_passes_up_over_and_down_with_both_ends_on_its_ports() {
    let mut pipe = drop_master("pipes-1.expansion-loop");
    let (width, height) = (pipe.number(None, "Width"), pipe.number(None, "Height"));
    assert!(close(pipe.number(None, "LocPinY"), 0.0, 1e-9), "the pipe runs through its two ends");
    assert!(close(height, 5.0 / 25.4, 1e-6), "5 mm high on the page, not the {height} in of the master's page of 1:50");
    let looped = |pieces: &[reading::Piece], width: f64| {
        let half = 0.598 * height / width;
        drawn(pieces, &[(0.0, 0.0), (0.5 - half, 0.0), (0.5 - half, 0.97), (0.5 + half, 0.97), (0.5 + half, 0.0), (1.0, 0.0)])
    };
    assert!(looped(&pipe.pieces(), width), "one line: along, up, across, down and along");
    let pieces = pipe.pieces();
    assert!(pieces.iter().all(|p| !p.passes((0.5, 0.0))), "no pipe across the foot of the loop");
    pipe.command("shape.set_length", json!({ "id": pipe.id, "length": 2.0 * width }));
    assert!(looped(&pipe.pieces(), 2.0 * width), "the loop keeps its size on a longer pipe");
}

#[test]
fn a_flexible_duct_pattern_is_a_tile_of_two_or_four_folds_about_its_box_of_the_same_size() {
    for (master, folds) in [("hvac-ductwork.flexible-duct-pattern", 2), ("hvac-ductwork.flexible-duct-pattern-2", 4)] {
        let tile = drop_master(master);
        assert!(close(tile.number(None, "Width"), 0.02 * MM, 1e-9) && close(tile.number(None, "Height"), 0.06 * MM, 1e-9), "{master}: the box");
        let (wide, high) = (0.4 / (0.02 * MM), 0.4 / (0.06 * MM));
        let at = |x: f64, y: f64| (0.5 + (x - 0.5) * wide, 0.5 + (y - 0.5) * high);
        let pieces = tile.pieces();
        let [x0, y0, x1, y1] = pieces.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |[x0, y0, x1, y1], p| {
            let [a, b, c, d] = p.bounds();
            [x0.min(a), y0.min(b), x1.max(c), y1.max(d)]
        });
        assert!(close(x1 - x0, wide, 1e-3), "{master}: 0.4 in wide, {} shares", x1 - x0);
        assert!(close((y1 - y0) / high, 0.96, 0.01), "{master}: 0.4 in high");
        for k in 0..folds {
            let a = f64::from(k) / f64::from(folds);
            let peak = at(a + 0.25 / f64::from(folds), 0.9);
            assert!(pieces.iter().any(|p| p.passes_all(&[at(a, 0.5), at(a + 1.0 / f64::from(folds), 0.5)]) || p.passes(peak)), "{master}: fold {k}");
        }
        assert!(pieces.iter().all(|p| !p.filled), "{master}: no frame is filled");
    }
}

#[test]
fn a_chart_is_a_round_pie_on_axes_along_the_box_and_its_menu_still_turns_it() {
    for master in ["wireframe-mobile-media.charts", "wireframe-web-media.charts"] {
        let mut chart = drop_master(master);
        let (width, height) = (chart.number(None, "Width"), chart.number(None, "Height"));
        // The bars and the line keep the axes a little inside the box.
        let edges = |pieces: &[reading::Piece]| pieces.iter().any(|p| p.member == "Pie axes" && p.passes_all(&[(0.0, 1.0), (0.0, 0.0), (1.0, 0.0)]));
        let inside =
            |pieces: &[reading::Piece]| pieces.iter().any(|p| p.member == "Axes" && p.passes_all(&[(0.06, 0.94), (0.06, 0.08), (0.96, 0.08)]));
        assert!(edges(&chart.pieces()) && !inside(&chart.pieces()), "{master}: the pie's axes run along the left and lower edges");
        let pieces = chart.pieces();
        let disc = pieces.iter().find(|p| p.member == "Pie" && p.filled).expect("the disc");
        let [x0, y0, x1, y1] = disc.bounds();
        assert!(close((x1 - x0) * width, (y1 - y0) * height, 0.002 * width), "{master}: round");
        assert!(close((y1 - y0) / 2.0, 0.425, 0.005), "{master}: of the drawing's size");
        assert!(close((x0 + x1) / 2.0, 0.53, 0.005) && close((y0 + y1) / 2.0, 0.54, 0.005), "{master}: in its place");
        chart.choose("Row_2");
        assert!(chart.pieces().iter().all(|p| p.member != "Pie"), "{master}: the pie goes");
        assert!(chart.pieces().iter().any(|p| p.member == "Histogram"), "{master}: bars");
        assert!(inside(&chart.pieces()) && !edges(&chart.pieces()), "{master}: bars on their own axes");
        chart.choose("Row_3");
        assert!(chart.pieces().iter().any(|p| p.member == "Line"), "{master}: a line chart");
        assert!(inside(&chart.pieces()) && !edges(&chart.pieces()), "{master}: the line on the bars' axes");
    }
}

#[test]
fn a_spinner_is_three_quarters_of_a_true_circle_and_its_other_type_is_still_the_dots() {
    for (master, radius) in [("wireframe-mobile-navigation.spinner", 0.4655), ("wireframe-web-navigation.spinner", 0.4355)] {
        let mut spinner = drop_master(master);
        let pieces = spinner.pieces();
        let arc = pieces.iter().find(|p| p.member == "Arc").unwrap_or_else(|| panic!("{master}: the arc"));
        assert!(arc.curved, "{master}: a curve");
        let off = arc.points.iter().map(|p| ((p.x - 0.5).hypot(p.y - 0.5) - radius).abs()).fold(0.0, f64::max);
        assert!(off <= NEAR, "{master}: every point is {radius} from the middle, one is {off} off");
        assert!(
            arc.passes_all(&[(0.5 + radius, 0.5), (0.5, 0.5 + radius), (0.5 - radius, 0.5), (0.5, 0.5 - radius)]),
            "{master}: round over the top and the left"
        );
        let lower_right = std::f64::consts::FRAC_1_SQRT_2 * radius;
        assert!(!arc.passes((0.5 + lower_right, 0.5 - lower_right)), "{master}: open at the lower right");
        spinner.choose("Row_1");
        assert!(spinner.pieces().iter().any(|p| p.member == "Dots"), "{master}: the dots");
        assert!(spinner.pieces().iter().all(|p| p.member != "Arc"), "{master}: and no arc");
    }
}
