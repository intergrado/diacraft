//! The way the connection points of every built-in master face (M7): an ordinary point on the outline of its shape faces into the shape, or no way at all.

use std::collections::BTreeSet;

use diacraft_doc::{CellName, Shape};
use diacraft_testkit_base::tsv;

use crate::stencil::{Units, all_masters, build_master_in};

/// The points that face out of their shape because a spec records them so.
const RECORDED_OUT: &str = include_str!("point_facing.tsv");

/// How far from a side of the box a point may stand and still be on it, inches: the specs give shares to three or four places.
const ON_SIDE: f64 = 1.0e-3;

/// The number of the cell `name` of `shape`, 0 for none.
fn number(shape: &Shape, name: &str) -> f64 {
    shape.sheet.cells.get(&CellName::new(name)).and_then(|cell| cell.value.as_ref()?.number()).unwrap_or(0.0)
}

/// The rows of `shape` and of its members that hold an ordinary point on the outline of a box, each with whether it faces out of the box: `(row, out)`. A line's box has no inside.
fn ordinary_points(shape: &Shape, found: &mut Vec<(u32, bool)>) {
    let (w, h) = (number(shape, "Width"), number(shape, "Height"));
    if !shape.sheet.cells.contains_key(&CellName::new("BeginX")) && w > ON_SIDE && h > ON_SIDE {
        for row in shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Connection").flat_map(|section| section.rows.iter()) {
            let cell = |name: &str| row.cells.get(name).and_then(|cell| cell.value.as_ref()?.number()).unwrap_or(0.0);
            let (x, y, dx, dy) = (cell("X"), cell("Y"), cell("DirX"), cell("DirY"));
            let on_the_box = (-ON_SIDE..=w + ON_SIDE).contains(&x) && (-ON_SIDE..=h + ON_SIDE).contains(&y);
            // The way out of each side the point is on, times the direction.
            let sides: Vec<f64> = [(x, -dx), (w - x, dx), (y, -dy), (h - y, dy)]
                .into_iter()
                .filter(|(inside, _)| inside.abs() <= ON_SIDE)
                .map(|(_, out)| out)
                .collect();
            if cell("Type") == 0.0 && on_the_box && !sides.is_empty() {
                let (out, into) = (sides.iter().any(|out| *out > 1.0e-6), sides.iter().any(|out| *out < -1.0e-6));
                found.push((row.ix.unwrap_or(u32::MAX), out && !into));
            }
        }
    }
    for member in &shape.children {
        ordinary_points(member, found);
    }
}

#[test]
fn every_ordinary_point_on_the_outline_of_a_built_in_shape_faces_into_it_or_no_way() {
    let recorded: BTreeSet<(String, u32)> =
        tsv::rows(RECORDED_OUT).iter().map(|row| (row.get("master").to_owned(), u32::try_from(row.i64("row")).unwrap())).collect();
    let (mut looked_at, mut out) = (0, BTreeSet::new());
    for spec in all_masters() {
        for units in [Units::Us, Units::Metric] {
            let mut found = Vec::new();
            for shape in &build_master_in(spec, 1, units).shapes {
                ordinary_points(shape, &mut found);
            }
            looked_at += found.len();
            out.extend(found.into_iter().filter(|(_, out)| *out).map(|(row, _)| (spec.id.to_owned(), row)));
        }
    }
    assert!(looked_at > 10_000, "the points of every master are looked at: {looked_at}");
    let list = |rows: Vec<&(String, u32)>| rows.into_iter().map(|(master, row)| format!("{master}\t{row}")).collect::<Vec<_>>().join("\n");
    assert!(
        out.is_subset(&recorded),
        "these points face out of their shape, and no spec records them so:\n{}",
        list(out.difference(&recorded).collect())
    );
    assert!(recorded.is_subset(&out), "these points are listed and do not face out of their shape:\n{}", list(recorded.difference(&out).collect()));
}
