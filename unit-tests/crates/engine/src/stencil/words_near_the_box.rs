//! The middle of the words of every built-in two-dimensional master, in either unit of a drawing, stands no farther from its box than four times the box's longer side. A reading of a scaled
//! master gives a place as a share that was taken over the size on paper: on the built shape it puts the words hundreds of box lengths away. The few masters whose words stand farther stand in
//! `words_near_the_box.tsv` with the reason.

use std::collections::BTreeSet;

use diacraft_doc::{CellName, Shape};
use diacraft_testkit_base::tsv;

use crate::stencil::{MasterSpec, Units, all_masters, build_master_in};

/// The masters whose words stand farther than four times the box's longer side from the box, and why.
const REACHING: &str = include_str!("words_near_the_box.tsv");

/// How many times the longer side of a box the middle of its words may stand from it: words that hang under an icon reach past three.
const FARTHEST: f64 = 4.0;

/// A side this short is a size of 0: the box has no sizes to measure a distance by.
const NO_SIDE: f64 = 1.0e-3;

/// How deep the members of a master are walked.
const DEPTH: u8 = 8;

/// The number of the cell `name` of `shape`, or `default` where it has none.
fn number_or(shape: &Shape, name: &str, default: f64) -> f64 {
    shape.sheet.cells.get(&CellName::new(name)).and_then(|cell| cell.value.as_ref()?.number()).unwrap_or(default)
}

/// Where the middle of the words of `shape` stands in its own box: the pin of the block, moved from the block's local pin to its middle and turned by the block's angle.
fn middle(shape: &Shape, w: f64, h: f64) -> (f64, f64) {
    let (pin_x, pin_y) = (number_or(shape, "TxtPinX", w / 2.0), number_or(shape, "TxtPinY", h / 2.0));
    let (width, height) = (number_or(shape, "TxtWidth", w), number_or(shape, "TxtHeight", h));
    let (dx, dy) = (width / 2.0 - number_or(shape, "TxtLocPinX", width / 2.0), height / 2.0 - number_or(shape, "TxtLocPinY", height / 2.0));
    let (sin, cos) = number_or(shape, "TxtAngle", 0.0).sin_cos();
    (pin_x + dx * cos - dy * sin, pin_y + dx * sin + dy * cos)
}

/// The shapes of `shape` and its members whose words stand farther than [`FARTHEST`] longer sides from their box, each with how far.
fn far_words(shape: &Shape, depth: u8, found: &mut Vec<String>) {
    let (w, h) = (number_or(shape, "Width", 0.0), number_or(shape, "Height", 0.0));
    if !shape.sheet.cells.contains_key(&CellName::new("BeginX")) && w > NO_SIDE && h > NO_SIDE {
        let (x, y) = middle(shape, w, h);
        let apart = (-x).max(x - w).max(-y).max(y - h).max(0.0) / w.max(h);
        if apart > FARTHEST {
            found.push(format!("{apart:.1} sizes"));
        }
    }
    if depth < DEPTH {
        for child in &shape.children {
            far_words(child, depth + 1, found);
        }
    }
}

/// The far shapes of `spec`, dropped in a drawing of `units`. A master whose drop places no shape of its own (a report, a built group) has no words of its own.
fn far_of(spec: &MasterSpec, units: Units) -> Vec<String> {
    let mut found = Vec::new();
    if spec.report().is_some() || spec.built().is_some() {
        return found;
    }
    for shape in &build_master_in(spec, 1, units).shapes {
        far_words(shape, 0, &mut found);
    }
    found
}

#[test]
fn the_words_of_no_built_in_shape_stand_far_from_its_box() {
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
            let shapes = far_of(spec, units);
            if shapes.is_empty() {
                continue;
            }
            far.insert(spec.id.to_owned());
            if !listed.contains(spec.id) {
                unlisted.push(format!("{}\t{}", spec.id, shapes.join(", ")));
                break;
            }
        }
    }
    let stale: Vec<&str> = listed.iter().filter(|id| !far.contains(*id)).map(String::as_str).collect();
    assert!(
        unlisted.is_empty() && stale.is_empty(),
        "words far from their shape ({}):\n{}\nlisted and near their shape ({}):\n{}",
        unlisted.len(),
        unlisted.join("\n"),
        stale.len(),
        stale.join("\n")
    );
}
