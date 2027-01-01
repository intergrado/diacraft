//! A control handle that stands on what a master draws on a metric page stands on it on a US page too, so that a drag starts where the part it sizes is drawn.

use std::collections::BTreeMap;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SectionKey, ShapeRef, SheetRef};
use diacraft_geom::kurbo::{ParamCurveNearest as _, Point};

use super::points_on_drawing::drawn;
use crate::draw::Reader;
use crate::stencil::{MasterSpec, Units, all_masters, ensure_master_in};

/// A handle this near to what is drawn, as a share of the longer side of the box, stands on it on a metric page.
const ON: f64 = 0.02;

/// How far the same handle may stand from the drawing of the US form.
const STILL_ON: f64 = 0.06;

/// The distance of each handle of the master `spec`, built for `units`, from what it draws, by row name, as a share of the longer side of the box.
fn distances(spec: &MasterSpec, units: Units) -> BTreeMap<String, f64> {
    let mut doc = Document::new_blank();
    let Ok(master) = ensure_master_in(&mut doc, spec, units) else { return BTreeMap::new() };
    let reader = Reader::new(&doc);
    let at = ShapeRef::top(Owner::Master(master), 0);
    let sheet = SheetRef::Shape(at.clone());
    let res = Resolver::new(&doc);
    let number = |name: &str| reader.addr_number(&sheet, &CellAddr::direct(name));
    let longer = number("Width").abs().max(number("Height").abs());
    let Some(rows) = res.effective_rows(&sheet, &SectionKey::new("Control", None)) else { return BTreeMap::new() };
    let mut lines = Vec::new();
    drawn(&doc, &reader, &at, 0, &mut lines);
    if lines.is_empty() || longer <= 1.0e-3 {
        return BTreeMap::new();
    }
    rows.iter()
        .map(|row| {
            let cell = |name: &str| reader.addr_number(&sheet, &CellAddr::in_row("Control", None, row.key.clone(), name));
            let (x, y) = reader.to_page(&at, (cell("X"), cell("Y")));
            let point = Point::new(x, y);
            let apart = lines.iter().map(|line| line.nearest(point, 1.0e-9).distance_sq).fold(f64::INFINITY, f64::min).sqrt();
            (format!("{:?}", row.key), apart / longer)
        })
        .collect()
}

#[test]
fn a_handle_on_the_drawing_of_a_metric_page_is_on_the_drawing_of_a_us_page() {
    let (mut looked_at, mut failing) = (0, Vec::new());
    for spec in all_masters().filter(|spec| spec.has_unit_sizes()) {
        let (metric, us) = (distances(spec, Units::Metric), distances(spec, Units::Us));
        for (row, apart) in metric.iter().filter(|(_, apart)| **apart <= ON) {
            looked_at += 1;
            if let Some(there) = us.get(row).filter(|there| **there > STILL_ON) {
                failing.push(format!("{}\t{row}\tmetric {apart:.3}, US {there:.3}", spec.id));
            }
        }
    }
    assert!(looked_at > 20, "handles that stand on their drawing are looked at: {looked_at}");
    assert!(failing.is_empty(), "handles that leave the drawing on a US page ({}):\n{}", failing.len(), failing.join("\n"));
}
