//! Every ring of a built-in master is closed: in each run of a `MoveTo` and 12, 16 or 24 `LineTo` whose points but the first lie on one circle, the first point is the last.

use diacraft_doc::{Row, Section, Shape};

use crate::stencil::{Units, all_masters, build_master_in};

/// How deep the members of a master are walked.
const DEPTH: u8 = 8;

/// How close the distances of the ring's points from their middle must be, in inches.
const ROUND: f64 = 1.0e-3;

/// How close the first point of a ring must be to its last, in inches.
const CLOSED: f64 = 1.0e-9;

/// The number a row's cell `name` holds, if it holds one.
fn number(row: &Row, name: &str) -> Option<f64> {
    row.cells.get(name).and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number)
}

/// The place of a `MoveTo` or `LineTo` row.
fn point(row: &Row) -> Option<(f64, f64)> {
    Some((number(row, "X")?, number(row, "Y")?))
}

/// The open rings of the `Geometry` sections of `shape` and its members.
fn open_rings(shape: &Shape, depth: u8, at: &str, wrong: &mut Vec<String>) {
    for section in shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry") {
        open_in_section(section, at, wrong);
    }
    if depth < DEPTH {
        for child in &shape.children {
            open_rings(child, depth + 1, at, wrong);
        }
    }
}

/// Checks each ring of `section`: a run of a `MoveTo` and 12, 16 or 24 `LineTo` whose points but the first lie on one circle.
fn open_in_section(section: &Section, at: &str, wrong: &mut Vec<String>) {
    let rows = &section.rows;
    let mut i = 0usize;
    while let Some(row) = rows.get(i) {
        if row.row_type.as_deref() != Some("MoveTo") {
            i += 1;
            continue;
        }
        let start = i;
        let mut end = i + 1;
        while rows.get(end).and_then(|row| row.row_type.as_deref()) == Some("LineTo") {
            end += 1;
        }
        let lines = end - start - 1;
        if matches!(lines, 12 | 16 | 24)
            && let Some(run) = rows.get(start..end)
        {
            let points: Vec<(f64, f64)> = run.iter().filter_map(|row| point(row.as_ref())).collect();
            if points.len() == lines + 1 {
                open_run(&points, start, section.ix, at, wrong);
            }
        }
        i = end;
    }
}

/// Checks that `run` is closed when its points but the first lie on one circle.
fn open_run(run: &[(f64, f64)], start: usize, ix: Option<u32>, at: &str, wrong: &mut Vec<String>) {
    let Some(lines) = run.get(1..) else { return };
    let count = lines.len() as f64;
    let middle = (lines.iter().map(|p| p.0).sum::<f64>() / count, lines.iter().map(|p| p.1).sum::<f64>() / count);
    let distances: Vec<f64> = lines.iter().map(|p| (p.0 - middle.0).hypot(p.1 - middle.1)).collect();
    let (Some(low), Some(high)) = (distances.iter().copied().reduce(f64::min), distances.iter().copied().reduce(f64::max)) else {
        return;
    };
    if high - low >= ROUND {
        return;
    }
    let (Some(first), Some(last)) = (run.first(), run.last()) else { return };
    if (first.0 - last.0).abs() > CLOSED || (first.1 - last.1).abs() > CLOSED {
        wrong.push(format!("{at}, Geometry {ix:?}, rows {start} to {}: first {first:?} is not last {last:?}", start + run.len() - 1));
    }
}

#[test]
fn every_ring_of_a_built_in_master_is_closed() {
    let mut wrong = Vec::new();
    for spec in all_masters() {
        for units in [Units::Us, Units::Metric] {
            let at = format!("{} ({units:?})", spec.id);
            for shape in &build_master_in(spec, 1, units).shapes {
                open_rings(shape, 0, &at, &mut wrong);
            }
        }
    }
    assert!(wrong.is_empty(), "{} rings are open:\n{}", wrong.len(), wrong.join("\n"));
}
