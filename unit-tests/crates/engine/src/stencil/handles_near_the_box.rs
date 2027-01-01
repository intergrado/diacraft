//! No control handle of a built-in master, in either unit of a drawing, stands farther from its box than four times the box's longer side. A reading of a scaled master gives a place as a share
//! that was taken over the size on paper: on the built shape it puts the handle hundreds of box lengths away, where a person does not find it. The few masters whose handles stand farther stand
//! in `handles_near_the_box.tsv` with the reason. A handle that connects the shape to a point elsewhere on the page is no place on the part.

use std::collections::BTreeSet;

use diacraft_doc::{CellName, Shape};
use diacraft_testkit_base::tsv;

use crate::stencil::{MasterSpec, Units, all_masters, build_master_in};

/// The masters whose handles stand farther than four times the box's longer side from the box, and why.
const REACHING: &str = include_str!("handles_near_the_box.tsv");

/// How many times the longer side of a box a handle of it may stand from it.
const FARTHEST: f64 = 4.0;

/// A side this short is a size of 0: a box with no longer side has no sizes to measure a distance by.
const NO_SIDE: f64 = 1.0e-3;

/// How deep the members of a master are walked.
const DEPTH: u8 = 8;

/// The tip of a handle that is dragged to a point elsewhere, from which the shape measures its place.
const ELSEWHERE: &str = "Connect to Reference Point";

fn number(shape: &Shape, name: &str) -> f64 {
    shape.sheet.cells.get(&CellName::new(name)).and_then(|cell| cell.value.as_ref()?.number()).unwrap_or(0.0)
}

/// The handles of `shape` and its members that stand farther than [`FARTHEST`] longer sides from their box, each with how far.
fn far_handles(shape: &Shape, depth: u8, found: &mut Vec<String>) {
    let (w, h) = (number(shape, "Width").abs(), number(shape, "Height").abs());
    let longer = w.max(h);
    if longer > NO_SIDE {
        for row in shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Control").flat_map(|section| section.rows.iter()) {
            let value = |name: &str| row.cells.get(name).and_then(|cell| cell.value.as_ref());
            if value("Prompt").is_some_and(|tip| tip.text() == ELSEWHERE) {
                continue;
            }
            let (x, y) = (value("X").and_then(|v| v.number()).unwrap_or(0.0), value("Y").and_then(|v| v.number()).unwrap_or(0.0));
            let apart = (-x).max(x - w).max(-y).max(y - h).max(0.0) / longer;
            if apart > FARTHEST {
                found.push(format!("{}: {apart:.1} sizes", row.name.as_deref().unwrap_or("a row")));
            }
        }
    }
    if depth < DEPTH {
        for child in &shape.children {
            far_handles(child, depth + 1, found);
        }
    }
}

/// The far handles of `spec`, dropped in a drawing of `units`. A master whose drop places no shape of its own (a report, a built group) has none.
fn far_of(spec: &MasterSpec, units: Units) -> Vec<String> {
    let mut found = Vec::new();
    if spec.report().is_some() || spec.built().is_some() {
        return found;
    }
    for shape in &build_master_in(spec, 1, units).shapes {
        far_handles(shape, 0, &mut found);
    }
    found
}

#[test]
fn no_handle_of_a_built_in_shape_stands_far_from_its_box() {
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
            let rows = far_of(spec, units);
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
        "handles far from their shape ({}):\n{}\nlisted and near their shape ({}):\n{}",
        unlisted.len(),
        unlisted.join("\n"),
        stale.len(),
        stale.join("\n")
    );
}
