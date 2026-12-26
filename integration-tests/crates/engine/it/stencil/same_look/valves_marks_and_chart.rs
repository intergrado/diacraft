//! What the valve bodies, the magnetic cylinder, the variable pumps, the chart with level bands, the function box and the two synchronized timeline marks show now, each in the state it drops in,
//! and the items, data rows and handles that change their drawing.
//!
//! Places are shares of the box from its lower left corner. A port or a ring reaches past the box.

use serde_json::json;

use super::shell_and_office::Dropped;

const VALVES: &str = "me-fluid-power-valve-assembly";
const EQUIPMENT: &str = "me-fluid-power-equipment";

/// The valve bodies: the master, the places of the ports on top and those below, all at the square that shows the valve at rest.
const BODIES: [(&str, &[f64], &[f64]); 6] = [
    ("2-position-2-3-4-port", &[0.625, 0.875], &[0.625, 0.875]),
    ("2-position-5-port", &[0.625, 0.875], &[0.625, 0.75, 0.875]),
    ("3-position-2-3-4-port", &[0.417, 0.583], &[0.417, 0.583]),
    ("3-position-5-port", &[0.4, 0.6], &[0.4, 0.5, 0.6]),
    ("4-position-2-3-4-port", &[0.562, 0.688], &[0.562, 0.688]),
    ("4-position-5-port", &[0.562, 0.688], &[0.562, 0.625, 0.688]),
];

/// How far a port reaches past the envelope, in shares of its height.
const PORT: f64 = 0.25;

/// The places across the band of a magnetic piston, 0.05 wide, about the piston line at 0.3.
const BAND: [f64; 4] = [0.275, 0.29, 0.31, 0.325];

fn ports(valve: &Dropped, top: &[f64], bottom: &[f64]) {
    for &x in top {
        valve.line((x, 1.0), (x, 1.0 + PORT));
    }
    for &x in bottom {
        valve.line((x, 0.0), (x, -PORT));
    }
}

#[test]
fn a_valve_body_has_its_ports_above_and_below_the_square_at_rest() {
    for (master, top, bottom) in BODIES {
        let valve = Dropped::new(VALVES, master);
        ports(&valve, top, bottom);
        // No port stands anywhere else: every place a port could stand, seen in the whole list of the masters' points, is empty unless this body names it.
        for x in [0.125, 0.25, 0.375, 0.438, 0.5, 0.625, 0.75, 0.875] {
            if !top.contains(&x) {
                valve.clear((x, 1.0 + PORT / 2.0));
            }
            if !bottom.contains(&x) {
                valve.clear((x, -PORT / 2.0));
            }
        }
        // The level lines of infinite positions are not there on drop.
        assert!(!valve.has_line((0.0, 1.08), (1.0, 1.08)), "{master}");
    }
}

#[test]
fn infinite_positions_draws_the_level_lines_and_keeps_the_ports() {
    for (master, top, bottom) in BODIES {
        let mut valve = Dropped::new(VALVES, master);
        valve.run("shape.run_action", json!({"row": "Row_2"}));
        valve.line((0.0, 1.08), (1.0, 1.08));
        valve.line((0.0, -0.08), (1.0, -0.08));
        ports(&valve, top, bottom);
    }
}

#[test]
fn the_magnetic_cylinder_has_a_filled_band_on_its_piston() {
    let plain = Dropped::new(EQUIPMENT, "double-acting");
    let magnetic = Dropped::new(EQUIPMENT, "double-acting-magnetic");
    for x in BAND {
        magnetic.line((x, 0.0), (x, 1.0));
        assert!(!plain.has_line((x, 0.0), (x, 1.0)), "the plain cylinder has a line at {x}");
    }
    for row in ["Row_1", "Row_2", "Row_3", "Row_4"] {
        let mut cushioned = Dropped::new(EQUIPMENT, "double-acting-magnetic");
        cushioned.run("shape.run_action", json!({"row": row}));
        for x in BAND {
            cushioned.line((x, 0.0), (x, 1.0));
        }
    }
}

/// The arrow of a variable pump, from the lower left of the circle to the upper right, and the head at its end.
fn arrow(pump: &Dropped) -> bool {
    pump.has_line((0.36, 0.2), (0.64, 0.8)) && pump.has_line((0.58, 0.72), (0.64, 0.8)) && pump.has_line((0.64, 0.8), (0.65, 0.7))
}

/// The head at the start of that arrow, which a pump variable on both sides has.
fn second_head(pump: &Dropped) -> bool {
    pump.has_line((0.42, 0.28), (0.36, 0.2)) && pump.has_line((0.36, 0.2), (0.35, 0.3))
}

fn displacement(pump: &mut Dropped, value: &str) {
    pump.run("shapedata.set", json!({"row": "Disp", "value": value}));
}

#[test]
fn the_arrow_of_a_pump_follows_its_displacement() {
    for master in ["pump-motor-1", "pump-motor-2"] {
        let pump = Dropped::new(EQUIPMENT, master);
        assert!(!arrow(&pump), "{master}: a fixed pump has no arrow");
        assert!(!pump.has_line((0.36, 0.2), (0.64, 0.8)), "{master}");
        assert!(!second_head(&pump), "{master}");
    }
    let mut one = Dropped::new(EQUIPMENT, "pump-motor-1");
    displacement(&mut one, "Variable");
    assert!(arrow(&one) && !second_head(&one), "one head for a variable pump");
    displacement(&mut one, "Fixed");
    assert!(!one.has_line((0.36, 0.2), (0.64, 0.8)), "and none once fixed again");

    let mut two = Dropped::new(EQUIPMENT, "pump-motor-2");
    displacement(&mut two, "Variable (single side)");
    assert!(arrow(&two) && !second_head(&two), "a single-sided pump has one head");
    displacement(&mut two, "Variable (double-side)");
    assert!(arrow(&two) && second_head(&two), "a double-sided pump has a head at each end");
    displacement(&mut two, "Fixed");
    assert!(!two.has_line((0.36, 0.2), (0.64, 0.8)) && !second_head(&two));
}

#[test]
fn the_machine_items_of_a_pump_leave_the_arrow_to_the_displacement() {
    for master in ["pump-motor-1", "pump-motor-2"] {
        for row in ["Row_1", "Row_2", "Row_3", "Row_4"] {
            let mut pump = Dropped::new(EQUIPMENT, master);
            pump.run("shape.run_action", json!({"row": row}));
            assert!(!pump.has_line((0.36, 0.2), (0.64, 0.8)), "{master} {row}");
            displacement(&mut pump, if master == "pump-motor-1" { "Variable" } else { "Variable (single side)" });
            assert!(arrow(&pump), "{master} {row}");
        }
    }
}

#[test]
fn the_chart_with_level_bands_has_a_heading_column_at_the_left() {
    let across = Dropped::new("tqm", "x-function-horiz");
    across.line((0.1, 0.0), (0.1, 1.0));
    across.line((0.1, 0.333), (1.0, 0.333));
    across.line((0.1, 0.667), (1.0, 0.667));
    for (from, to) in [((0.333, 0.0), (0.333, 0.9)), ((0.667, 0.0), (0.667, 0.9)), ((0.0, 0.9), (1.0, 0.9))] {
        assert!(!across.has_line(from, to), "the upright chart's line from {from:?}");
    }
    let upright = Dropped::new("tqm", "x-function-vert");
    upright.line((0.333, 0.0), (0.333, 0.9));
}

#[test]
fn the_function_box_has_its_rule_near_the_top_and_the_handle_moves_it() {
    let mut function = Dropped::new("tqm", "organization-function");
    function.line((0.0, 0.8), (1.0, 0.8));
    assert!(!function.has_line((0.0, 0.2), (1.0, 0.2)), "the rule is not near the bottom");
    // The handle keeps its distance from the top: a box twice as high keeps the rule 3 mm below its top.
    let height = function.cell("Height");
    let width = function.cell("Width");
    function.run("shape.resize", json!({"x": 4.0, "y": 4.0, "width": width, "height": 2.0 * height}));
    function.line((0.0, 0.9), (1.0, 0.9));
    let mut moved = Dropped::new("tqm", "organization-function");
    moved.run("shape.move_control", json!({"row": "Row_1", "dx": 0.0, "dy": -height * 0.2}));
    moved.line((0.0, 0.6), (1.0, 0.6));
}

/// The two linked rings of a synchronized mark beside the milestone's marker, which is as wide as its box and stands on the upper edge of the bar. A ring is 0.3 of that width across, and the box is
/// three times as high as wide.
fn milestone_rings(mark: &Dropped) {
    let (first, second, radius) = (1.25, 1.45, 0.15);
    for centre in [first, second] {
        for (x, y) in [(centre - radius, 1.0), (centre + radius, 1.0), (centre, 1.0 + radius / 3.0), (centre, 1.0 - radius / 3.0)] {
            mark.through((x, y));
        }
    }
}

#[test]
fn the_synchronized_milestone_has_two_linked_rings_beside_its_marker_in_each_form() {
    let mark = Dropped::new("timeline", "synchronized-milestone");
    milestone_rings(&mark);
    let diamond = Dropped::new("timeline", "diamond-milestone");
    diamond.clear((1.6, 1.0));
    for row in ["Diamond", "Square", "Circle", "Triangle", "X", "N2Triangle", "Line", "Pin"] {
        let mut mark = Dropped::new("timeline", "synchronized-milestone");
        mark.run("shape.run_action", json!({"row": row}));
        milestone_rings(&mark);
    }
}

/// The two rings at the start of a synchronized interval: their centres stand 0.5 and 1.1 of its height from its left end, their radius is 0.4 of its height.
fn interval_rings(interval: &Dropped) {
    let (width, height) = (interval.cell("Width"), interval.cell("Height"));
    let along = |heights: f64| heights * height / width;
    for centre in [0.5, 1.1] {
        interval.through((along(centre - 0.4), 0.5));
        interval.through((along(centre + 0.4), 0.5));
        interval.through((along(centre), 0.9));
        interval.through((along(centre), 0.1));
    }
}

#[test]
fn the_synchronized_interval_has_the_same_mark_at_its_start_in_each_form() {
    interval_rings(&Dropped::new("timeline", "synchronized-interval"));
    let plain = Dropped::new("timeline", "block-interval");
    let (width, height) = (plain.cell("Width"), plain.cell("Height"));
    plain.clear((1.5 * height / width, 0.5));
    for row in ["Block", "CylindricalBlock", "CurlyBracket", "SquareBracket"] {
        let mut interval = Dropped::new("timeline", "synchronized-interval");
        interval.run("shape.run_action", json!({"row": row}));
        interval_rings(&interval);
    }
}
