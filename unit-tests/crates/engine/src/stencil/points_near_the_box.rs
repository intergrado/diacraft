//! No connection point of a built-in two-dimensional master stands farther from its box than the box is wide, in either unit of a drawing. A reading of a scaled master gives places computed from the
//! size of the real thing, box widths away on a page of 1:1: such a place is put on the shape. The few masters whose points reach farther stand in `points_near_the_box.tsv` with the reason.

use std::collections::BTreeSet;

use diacraft_doc::{CellName, Shape};
use diacraft_testkit_base::tsv;

use crate::stencil::{MasterSpec, Units, all_masters, build_master_in};

/// The masters whose points reach farther than a width from the box, and why.
const REACHING: &str = include_str!("points_near_the_box.tsv");

/// The number of the cell `name` of `shape`, 0 for none.
fn number(shape: &Shape, name: &str) -> f64 {
    shape.sheet.cells.get(&CellName::new(name)).and_then(|cell| cell.value.as_ref()?.number()).unwrap_or(0.0)
}

/// The rows of the connection points of `spec`, dropped in a drawing of `units`, that stand farther than a width from the box, each with how far in widths. None for a line or a master
/// with no box.
fn far_points(spec: &MasterSpec, units: Units) -> Vec<String> {
    let mut found = Vec::new();
    for shape in &build_master_in(spec, 1, units).shapes {
        let (w, h) = (number(shape, "Width"), number(shape, "Height"));
        if shape.sheet.cells.contains_key(&CellName::new("BeginX")) || w <= 1.0e-3 || h <= 1.0e-3 {
            continue;
        }
        for row in shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Connection").flat_map(|section| section.rows.iter()) {
            let cell = |name: &str| row.cells.get(name).and_then(|cell| cell.value.as_ref()?.number()).unwrap_or(0.0);
            let (x, y) = (cell("X"), cell("Y"));
            let apart = (-x).max(x - w).max(0.0).hypot((-y).max(y - h).max(0.0));
            if apart > w {
                found.push(format!("row {}: {:.2} widths", row.ix.unwrap_or(u32::MAX), apart / w));
            }
        }
    }
    found
}

#[test]
fn no_connection_point_of_a_built_in_shape_stands_farther_than_a_width_from_its_box() {
    let listed: BTreeSet<String> = tsv::rows(REACHING)
        .iter()
        .map(|row| {
            assert!(!row.get("reason").trim().is_empty(), "{}: the list gives a reason", row.get("master"));
            row.get("master").to_owned()
        })
        .collect();
    let mut far = BTreeSet::new();
    let mut unlisted = Vec::new();
    for spec in all_masters() {
        for units in [Units::Us, Units::Metric] {
            let rows = far_points(spec, units);
            if rows.is_empty() {
                continue;
            }
            far.insert(spec.id.to_owned());
            if !listed.contains(spec.id) {
                unlisted.push(format!("{}\t{}", spec.id, rows.join(", ")));
                break;
            }
        }
    }
    let stale: Vec<&str> = listed.iter().filter(|id| !far.contains(*id)).map(String::as_str).collect();
    assert!(
        unlisted.is_empty() && stale.is_empty(),
        "points far from their shape ({}):\n{}\nlisted and near their shape ({}):\n{}",
        unlisted.len(),
        unlisted.join("\n"),
        stale.len(),
        stale.join("\n")
    );
}
