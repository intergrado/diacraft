//! The connection points of every built-in master with a US and a metric size: on a US page each stands at the same share of the box as on a metric page.
//! A master whose point stands elsewhere on purpose is listed in `US_SHARE_EXCEPTIONS` with the reason.

use std::collections::BTreeMap;

use diacraft_doc::{CellName, Shape};

use crate::stencil::{MasterSpec, Units, all_masters, build_master_in};

/// The masters whose points may stand at another share of their US box, each with the reason.
const US_SHARE_EXCEPTIONS: [(&str, &str); 50] = [
    ("rounded_rectangle", "a rounded or cut corner's point is a fixed distance from its corner"),
    ("round_corner_rectangle", "a rounded or cut corner's point is a fixed distance from its corner"),
    ("single_round_corner_rectangle", "a rounded or cut corner's point is a fixed distance from its corner"),
    ("round_same_side_corner_rectangle", "a rounded or cut corner's point is a fixed distance from its corner"),
    ("round_diagonal_corner_rectangle", "a rounded or cut corner's point is a fixed distance from its corner"),
    ("snip_corner_rectangle", "a rounded or cut corner's point is a fixed distance from its corner"),
    ("single_snip_corner_rectangle", "a rounded or cut corner's point is a fixed distance from its corner"),
    ("snip_same_side_corner_rectangle", "a rounded or cut corner's point is a fixed distance from its corner"),
    ("snip_diagonal_corner_rectangle", "a rounded or cut corner's point is a fixed distance from its corner"),
    ("snip_and_round_single_corner_rectangle", "a rounded or cut corner's point is a fixed distance from its corner"),
    ("snip_and_round_corner_rectangle", "a rounded or cut corner's point is a fixed distance from its corner"),
    ("cube", "the point follows the fixed depth from the box's edge"),
    ("frame_corner", "the point follows the fixed frame width from the box's edge"),
    ("decorative.vertical-scroll", "the point follows the fixed roll height from the box's edge"),
    ("decorative.horizontal-scroll", "the point follows the fixed roll height from the box's edge"),
    ("dimensioning-engineering.angle-center", "the point follows the fixed radius of the arrow's arc"),
    ("dimensioning-engineering.angle-even", "the point follows the fixed radius of the arrow's arc"),
    ("dimensioning-engineering.angle-outside", "the point follows the fixed radius of the arrow's arc"),
    ("dimensioning-engineering.angle-uneven", "the point follows the fixed radius of the arrow's arc"),
    ("uml-sequence.activation", "the point is a fixed step below the bar's end"),
    ("uml-sequence.actor-lifeline", "the point is a fixed step below the box's edge"),
    ("uml-sequence.lifeline", "the point is a fixed step below the box's edge"),
    ("graph-math.multi-line", "the point follows the fixed distance of its control handles"),
    ("com-ole.com-object", "the point follows its interface's control handle, which keeps its distance from the edge"),
    ("connectors.2-line-elbow", "the point stands at the end of a line whose own height is fixed"),
    ("connectors.4-line-elbow", "the point stands at the end of a line whose own height is fixed"),
    ("connectors.ethernet", "the point stands a fixed length from the line's edge"),
    ("connectors.single-arrowhead", "the point stands a fixed arrowhead length from the line's edge"),
    ("com-ole.interface", "the point stands a fixed distance from the edge in both forms"),
    ("ee-transmission-paths-classic.transmission-path", "the point stands at the end of a line that goes with its own length"),
    ("ee-transmission-paths-classic.2-line-bus", "the point stands at the end of a line that goes with its own length"),
    ("ee-transmission-paths-classic.3-line-bus", "the point stands at the end of a line that goes with its own length"),
    ("ee-transmission-paths-classic.4-line-bus", "the point stands at the end of a line that goes with its own length"),
    ("ee-transmission-paths-classic.2-line-bus-elbow", "the point stands at the end of a line that goes with its own length"),
    ("ee-transmission-paths-classic.4-line-bus-elbow", "the point stands at the end of a line that goes with its own length"),
    ("ee-transmission-paths-classic.test-point", "the point stands at the end of a line that goes with its own length"),
    ("ee-transmission-paths-classic.junction-crossing", "the point stands at the end of a line that goes with its own length"),
    ("hvac-ductwork.offset-transition", "the page gives the US place: the middle of the right end, which is narrower there"),
    ("hvac-ductwork.tee-junction", "the page gives the US place: the middles of the two openings, which lie elsewhere there"),
    ("hvac-ductwork.vav-box", "the page gives the US place: the middles of the two mouths, which are of other heights there"),
    ("hvac-ductwork.y-junction", "the page gives the US place: the middles of the two branches, which are 18 in long there"),
    (
        "parking-roads.parking-strip-1",
        "a point stands at the end of the last whole stall: a strip of one width holds three stalls of 8 ft and two of 2,500 mm",
    ),
    ("parking-roads.radial-strip-1", "the pages have the far points at other places of the box on a US page"),
    ("parking-roads.radial-strip-2", "the pages have the far points at other places of the box on a US page"),
    (
        "parking-roads-classic.parking-strip-1",
        "a point stands at the end of the last whole stall, and stalls of 8 ft end elsewhere in a strip of one width than those of 2,500 mm",
    ),
    (
        "parking-roads-classic.radial-strip-1",
        "a point stands at the end of the last stall, and 8 ft stalls on a 100 ft curve turn by other angles than 2,500 mm ones on 30,000 mm",
    ),
    ("parking-roads-classic.radial-strip-2", "the pages have the far points at other places of the box on a US page"),
    ("parking-roads-classic.driveway-rounded", "the points stand the radius out from the box, 2 ft on a US page and 600 mm on a metric one"),
    ("parking-roads.intersection", "the points stand the radius out from the box, 15 ft on a US page and 5,000 mm on a metric one"),
    ("cabinets-classic.base-corner", "the metric form keeps its earlier figure and point, the US form has those of the current Base corner"),
];

/// The number of the cell `name` of `shape`'s sheet, 0 for none.
fn number(shape: &Shape, name: &str) -> f64 {
    shape.sheet.cells.get(&CellName::new(name)).and_then(|cell| cell.value.as_ref()?.number()).unwrap_or(0.0)
}

/// The connection points of `shape` in its own frame, in row order.
fn points(shape: &Shape) -> Vec<(f64, f64)> {
    shape
        .sheet
        .sections
        .iter()
        .filter(|section| section.name.as_str() == "Connection")
        .flat_map(|section| section.rows.iter())
        .map(|row| {
            let cell = |name: &str| row.cells.get(name).and_then(|cell| cell.value.as_ref()?.number()).unwrap_or(0.0);
            (cell("X"), cell("Y"))
        })
        .collect()
}

/// The point `at` of a master `units` page, as a share of the box on each side with a length, or its length where the side has none.
fn share(at: (f64, f64), box_size: (f64, f64)) -> (f64, f64) {
    let side = |value: f64, size: f64| if size.abs() > 1.0e-9 { value / size } else { value };
    (side(at.0, box_size.0), side(at.1, box_size.1))
}

/// Why the US form of `spec` fails, `None` when every point is at its metric share; `looked_at` counts the points compared.
fn differing(spec: &MasterSpec, looked_at: &mut usize) -> Option<String> {
    let metric = build_master_in(spec, 1, Units::Metric);
    let us = build_master_in(spec, 1, Units::Us);
    let (Some(metric_shape), Some(us_shape)) = (metric.shapes.iter().next(), us.shapes.iter().next()) else { return None };
    let (metric_points, us_points) = (points(metric_shape), points(us_shape));
    *looked_at += metric_points.len();
    if metric_points.len() != us_points.len() {
        return Some(format!("{} point(s) against {}", us_points.len(), metric_points.len()));
    }
    let (metric_box, us_box) =
        ((number(metric_shape, "Width"), number(metric_shape, "Height")), (number(us_shape, "Width"), number(us_shape, "Height")));
    let same = |metric_value: f64, us_value: f64, metric_side: f64, us_side: f64| {
        if metric_side.abs() <= 1.0e-9 && us_side.abs() <= 1.0e-9 {
            return true;
        }
        if metric_side.abs() <= 1.0e-9 || us_side.abs() <= 1.0e-9 {
            return (metric_value - us_value).abs() <= 1.0e-3;
        }
        (metric_value / metric_side - us_value / us_side).abs() <= 1.0e-3
    };
    for (at, (metric_at, us_at)) in metric_points.iter().zip(&us_points).enumerate() {
        if !same(metric_at.0, us_at.0, metric_box.0, us_box.0) || !same(metric_at.1, us_at.1, metric_box.1, us_box.1) {
            let (metric_share, us_share) = (share(*metric_at, metric_box), share(*us_at, us_box));
            return Some(format!(
                "row {at}: ({:.3}, {:.3}) against ({:.3}, {:.3}); metric box ({:.4}, {:.4}), US box ({:.4}, {:.4})",
                us_share.0, us_share.1, metric_share.0, metric_share.1, metric_box.0, metric_box.1, us_box.0, us_box.1
            ));
        }
    }
    None
}

#[test]
fn the_connection_points_of_a_us_page_keep_their_share_of_the_box() {
    let exceptions: BTreeMap<&str, &str> = US_SHARE_EXCEPTIONS.into_iter().collect();
    let (mut looked_at, mut failing) = (0, BTreeMap::new());
    for spec in all_masters() {
        if !spec.has_unit_sizes() || exceptions.contains_key(spec.id) {
            continue;
        }
        if let Some(why) = differing(spec, &mut looked_at) {
            failing.insert(spec.id, why);
        }
    }
    assert!(looked_at > 1_000, "the points of every master with a US size are looked at: {looked_at}");
    assert!(
        failing.is_empty(),
        "points at another share on a US page ({}):\n{}",
        failing.len(),
        failing.iter().map(|(id, why)| format!("{id}\t{why}")).collect::<Vec<_>>().join("\n")
    );
}
