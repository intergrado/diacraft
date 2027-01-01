//! Where the connection points of every built-in two-dimensional master stand (M7): on what the master draws, inside it, or within 6% of its longer side.
//! A master whose points stand apart from its drawing on purpose is listed in `points_on_drawing.tsv` with the reason, and the list only shrinks.
//! Each master is measured as built for the page its points were read on first, and one with a US size of its own on a US page too.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_doc::{CellAddr, Document, Member, Owner, Resolver, ShapeRef, SheetRef};
use diacraft_geom::build_paths;
use diacraft_geom::kurbo::{Affine, BezPath, ParamCurve as _, ParamCurveArclen as _, ParamCurveNearest as _, PathSeg, Point, Rect, Shape as _, Size};
use diacraft_testkit_base::tsv;

use crate::draw::Reader;
use crate::stencil::fixtures::pinned_units;
use crate::stencil::{MasterSpec, Units, all_masters, ensure_master_in};

/// The masters whose points stand off their drawing: a master id, or `stencil.*` for every master of a stencil with one reason, and the reason.
const BESIDE: &str = include_str!("points_on_drawing.tsv");

/// The masters with a point a little farther than that on a US page alone. Their points stand where they were read on a US page: the two bars are wider against their height there and have a point
/// on their side, the Wall light is lower and has a point on the edge of its box, and the Object model has one just at the limit on a metric page.
const FARTHER_ON_US_PAGES: [&str; 4] =
    ["charting.horizontal-text-3-d-bar", "charting.vertical-text-3-d-bar", "com-ole.object-model", "electrical-telecom.wall-light"];

/// How far a point may stand from what is drawn, as a share of the longer side of the box.
const NEAR: f64 = 0.06;

/// The cells a side of the square that finds what the lines enclose.
const CELLS: usize = 192;

/// How deep the members of a group are walked.
const DEPTH: usize = 8;

/// What places the frame of `at` in the frame of the sheet its owner holds.
pub(super) fn placed(reader: &Reader<'_>, at: &ShapeRef) -> Affine {
    let o = reader.to_page(at, (0.0, 0.0));
    let x = reader.to_page(at, (1.0, 0.0));
    let y = reader.to_page(at, (0.0, 1.0));
    Affine::new([x.0 - o.0, x.1 - o.1, y.0 - o.0, y.1 - o.1, o.0, o.1])
}

/// Whether the cell `name` is found for `sheet`, on itself or on the way to it: a cell found nowhere is answered too, with no value.
fn holds(res: &Resolver<'_>, sheet: &SheetRef, name: &str) -> bool {
    res.resolve(sheet, &CellAddr::direct(name)).is_some_and(|found| found.value.cell.is_some())
}

/// The lines and the edges of the filled areas that the shape `at` and its members show.
pub(super) fn drawn(doc: &Document, reader: &Reader<'_>, at: &ShapeRef, depth: usize, found: &mut Vec<PathSeg>) {
    let res = Resolver::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    let number = |name: &str| reader.addr_number(&sheet, &CellAddr::direct(name));
    let size = Size::new(number("Width"), number("Height"));
    // A pattern of 0 paints nothing; a shape that names no pattern takes its style's.
    let unpainted = |name: &str| holds(&res, &sheet, name) && number(name) == 0.0;
    let (no_lines, no_fills) = (unpainted("LinePattern"), unpainted("FillPattern"));
    let sections = res.effective_sections(&sheet, "Geometry").unwrap_or_default();
    for key in &sections {
        let shown = |cell: &str| reader.addr_number(&sheet, &CellAddr::in_section("Geometry", key.ix, cell)) == 0.0;
        let (lined, filled) = (!no_lines && shown("NoLine"), !no_fills && shown("NoFill"));
        if !shown("NoShow") || !(lined || filled) {
            continue;
        }
        let Some(rows) = res.effective_rows(&sheet, key) else { continue };
        let (geom, _) = reader.worked().geom_rows(&sheet, key, &rows);
        let Ok(built) = build_paths(&geom, size) else { continue };
        let mut path = BezPath::new();
        if lined {
            path.extend(built.stroke);
        }
        if filled {
            path.extend(built.fill);
        }
        path.apply_affine(placed(reader, at));
        found.extend(path.segments());
    }
    if depth < DEPTH {
        for member in res.effective_members(at).unwrap_or_default() {
            let (Member::Local(child) | Member::Omitted(child)) = member;
            drawn(doc, reader, &child, depth + 1, found);
        }
    }
}

/// Whether the border of a square around the lines and the point reaches the cell of `point` without crossing a line: false for a point the lines enclose.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "cell numbers of a grid of 192 a side, each clamped to it"
)]
pub(super) fn reached_from_outside(lines: &[PathSeg], point: Point) -> bool {
    let bounds = lines.iter().fold(Rect::from_points(point, point), |all, line| all.union(line.bounding_box()));
    let span = bounds.width().max(bounds.height()) * 1.1;
    if !(span.is_finite() && span > 0.0) {
        return true;
    }
    let (left, bottom) = (bounds.center().x - span / 2.0, bounds.center().y - span / 2.0);
    let cell = span / CELLS as f64;
    let at = |p: Point| {
        let index = |v: f64| (v / cell).clamp(0.0, (CELLS - 1) as f64) as usize;
        index(p.y - bottom) * CELLS + index(p.x - left)
    };
    let mut wall = vec![false; CELLS * CELLS];
    for line in lines {
        let steps = (line.arclen(1.0e-6) / (cell * 0.4)).ceil().clamp(1.0, 8192.0) as u32;
        for step in 0..=steps {
            let p = line.eval(f64::from(step) / f64::from(steps));
            wall[at(p)] = true;
        }
    }
    let mut outside = vec![false; CELLS * CELLS];
    let mut stack: Vec<usize> = (0..CELLS).flat_map(|k| [k, CELLS * (CELLS - 1) + k, CELLS * k, CELLS * k + CELLS - 1]).collect();
    while let Some(here) = stack.pop() {
        if wall[here] || outside[here] {
            continue;
        }
        outside[here] = true;
        let (x, y) = (here % CELLS, here / CELLS);
        if x > 0 {
            stack.push(here - 1);
        }
        if x + 1 < CELLS {
            stack.push(here + 1);
        }
        if y > 0 {
            stack.push(here - CELLS);
        }
        if y + 1 < CELLS {
            stack.push(here + CELLS);
        }
    }
    outside[at(point)]
}

/// The rows of the connection points of the master `spec` that stand off what it draws, each with its share of the box and its distance to the drawing as a share of the longer side.
/// None for a line or a master with no box. The master is the one of a page in `units`. `looked_at` counts the points measured.
fn off_points(spec: &MasterSpec, units: Units, looked_at: &mut usize) -> Vec<String> {
    let mut doc = Document::new_blank();
    let master = ensure_master_in(&mut doc, spec, units).unwrap();
    let reader = Reader::new(&doc);
    let count = doc.master(master).map_or(0, |m| m.shapes.len());
    let mut found = Vec::new();
    for top in 0..count {
        let at = ShapeRef::top(Owner::Master(master), u32::try_from(top).unwrap());
        let sheet = SheetRef::Shape(at.clone());
        let res = Resolver::new(&doc);
        let number = |name: &str| reader.addr_number(&sheet, &CellAddr::direct(name));
        let (w, h) = (number("Width"), number("Height"));
        if holds(&res, &sheet, "BeginX") || w <= 1.0e-3 || h <= 1.0e-3 {
            continue;
        }
        let points = reader.connection_points(&at);
        if points.is_empty() {
            continue;
        }
        let mut lines = Vec::new();
        drawn(&doc, &reader, &at, 0, &mut lines);
        if lines.is_empty() {
            continue;
        }
        *looked_at += points.len();
        let limit = w.max(h) * NEAR;
        for (row, point) in points.iter().enumerate() {
            let point = Point::new(point.x, point.y);
            let apart = lines.iter().map(|line| line.nearest(point, 1.0e-9).distance_sq).fold(f64::INFINITY, f64::min).sqrt();
            if apart > limit && reached_from_outside(&lines, point) {
                found.push(format!("row {row}: {:.3} of the longer side", apart / w.max(h)));
            }
        }
    }
    found
}

/// Whether the entry of the list names the master `id`.
fn names(entry: &str, id: &str) -> bool {
    match entry.strip_suffix(".*") {
        Some(stencil) => id.strip_prefix(stencil).is_some_and(|rest| rest.starts_with('.')),
        None => entry == id,
    }
}

#[test]
fn every_connection_point_of_a_built_in_shape_stands_on_what_it_draws() {
    let listed: BTreeSet<String> = tsv::rows(BESIDE)
        .iter()
        .map(|row| {
            assert!(!row.get("reason").trim().is_empty(), "{}: the list gives a reason", row.get("master"));
            row.get("master").to_owned()
        })
        .collect();
    let mut off: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    let mut farther = BTreeSet::new();
    let mut looked_at = 0;
    for spec in all_masters() {
        let units = pinned_units(spec);
        let found = off_points(spec, units, &mut looked_at);
        if units != Units::Us && found.is_empty() && !off_points(spec, Units::Us, &mut looked_at).is_empty() {
            farther.insert(spec.id);
        }
        if !found.is_empty() {
            off.insert(spec.id, found);
        }
    }
    assert_eq!(farther, BTreeSet::from(FARTHER_ON_US_PAGES), "off their drawing on a US page alone");
    assert!(looked_at > 10_000, "the points of every master are looked at: {looked_at}");
    let unlisted: Vec<String> =
        off.iter().filter(|(id, _)| !listed.iter().any(|entry| names(entry, id))).map(|(id, rows)| format!("{id}\t{}", rows.join(", "))).collect();
    let stale: Vec<&str> = listed.iter().filter(|entry| !off.keys().any(|id| names(entry, id))).map(String::as_str).collect();
    assert!(
        unlisted.is_empty() && stale.is_empty(),
        "off their drawing and not listed ({}):\n{}\nlisted and on their drawing ({}):\n{}",
        unlisted.len(),
        unlisted.join("\n"),
        stale.len(),
        stale.join("\n")
    );
}
