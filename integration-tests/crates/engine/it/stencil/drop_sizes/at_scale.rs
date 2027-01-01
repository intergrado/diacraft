use std::collections::BTreeSet;

use diacraft_doc::{CellAddr, Document, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::stencil::{Folder, MasterSpec, Units, builtin_stencil, find_master_in, stencils};
use diacraft_engine::test_support::scale::master_scale_denominator;
use serde_json::json;

use super::{EXPECTED, GAPS, MM_PER_INCH, Page, Put, blank, put};

const RESIZED: [(&str, &str, f64, f64, f64); 21] = [
    ("building-core", "multi-urinal", 100.0, 610.0, 1524.0),
    ("building-core", "ornamental-stair", 100.0, 762.0, 914.0),
    ("building-core", "scissor-staircase", 100.0, 1829.0, 1981.0),
    ("building-core", "spiral-staircase", 100.0, 1676.0, 1676.0),
    ("building-core-classic", "multi-urinal", 100.0, 600.0, 1500.0),
    ("building-core-classic", "ornamental-stair", 100.0, 800.0, 1000.0),
    ("building-core-classic", "scissor-staircase", 100.0, 1800.0, 2200.0),
    ("building-core-classic", "spiral-staircase", 100.0, 1600.0, 1600.0),
    ("building-core-classic", "straight-staircase", 100.0, 2000.0, 1000.0),
    ("cabinets-classic", "l-shaped-countertop", 100.0, 1200.0, 1200.0),
    ("garden-accessories-classic", "patio", 100.0, 4500.0, 3000.0),
    ("parking-roads", "parking-lane-1", 500.0, 12192.0, 3048.0),
    ("parking-roads", "parking-lane-2", 500.0, 18288.0, 4956.0),
    ("parking-roads", "road-junction-1", 500.0, 16100.0, 21768.0),
    ("parking-roads", "road-junction-2", 500.0, 15196.0, 15196.0),
    ("parking-roads", "straight-road", 200.0, 6100.0, 6096.0),
    ("parking-roads-classic", "parking-lane-1", 500.0, 12192.0, 3048.0),
    ("parking-roads-classic", "parking-lane-2", 500.0, 18288.0, 3048.0),
    ("points-of-interest-classic", "legend", 1.0, 48.77, 27.66),
    ("walls-doors-windows", "double-door", 100.0, 1800.0, 200.0),
    ("walls-doors-windows", "opening", 100.0, 900.0, 200.0),
];

const EXCEPTIONS: [(&str, &str); 2] = [
    ("hvac-ductwork.flexible-duct-pattern", "the wavy piece that a flexible duct's line is made of, 1.6 by 6.3 mm at 1:100"),
    ("hvac-ductwork.flexible-duct-pattern-2", "the wavy piece that a flexible duct's line is made of, 1.6 by 6.3 mm at 1:100"),
];

fn close(got: f64, want: f64) -> bool {
    (got - want).abs() <= (0.005 * want.abs()).max(0.05)
}

fn root_id(folder: &'static Folder) -> &'static str {
    let mut at = folder;
    while let Some(parent) = at.parent {
        at = parent;
    }
    at.id
}

fn at_scale(s: &mut Session, denominator: f64) {
    s.execute("page.scale", &json!({"page": 1, "paper": 1.0, "paper_unit": "mm", "drawing": denominator, "drawing_unit": "mm"}))
        .unwrap_or_else(|e| panic!("page.scale 1:{denominator}: {e}"));
}

fn number(doc: &Document, sheet: &SheetRef, name: &str) -> f64 {
    let found = Resolver::new(doc).resolve(sheet, &CellAddr::direct(name)).unwrap_or_else(|| panic!("no cell {name}"));
    found.value.cell.and_then(|cell| cell.value.as_ref()).and_then(|value| value.number()).unwrap_or_else(|| panic!("{name} has no number"))
}

fn size_mm(doc: &Document, put: &Put) -> (f64, f64) {
    let sheet = SheetRef::Shape(put.at.clone());
    (number(doc, &sheet, "Width") * MM_PER_INCH, number(doc, &sheet, "Height") * MM_PER_INCH)
}

fn drop_mm(s: &mut Session, stencil: &str, master: &str) -> (f64, f64) {
    let put = put(s, stencil, master).unwrap_or_else(|e| panic!("{stencil}.{master}: {e}"));
    let doc = s.document().unwrap_or_else(|| panic!("no drawing"));
    size_mm(doc, &put)
}

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(|left, right| left.total_cmp(right));
    values[values.len() / 2]
}

#[test]
fn the_resized_masters_drop_at_their_real_sizes_on_their_own_metric_scales() {
    let mut wrong = Vec::new();
    for &(stencil, master, denominator, width, height) in &RESIZED {
        let mut s = blank(Page::Metric);
        at_scale(&mut s, denominator);
        let full = format!("{stencil}.{master}");
        let (got_width, got_height) = drop_mm(&mut s, stencil, &full);
        if !(close(got_width, width) && close(got_height, height)) {
            wrong.push(format!("{stencil}.{master} on 1:{denominator} dropped {got_width:.3} x {got_height:.3} mm, want {width:.3} x {height:.3}"));
        }
    }
    assert!(wrong.is_empty(), "{} masters differ:\n{}", wrong.len(), wrong.join("\n"));
}

/// On a page without a scale, a master of the list takes its size on paper: the real size over the denominator of its scale. A least size that a master keeps holds its Shape Data, not
/// the paper.
#[test]
fn the_resized_masters_drop_at_their_sizes_on_paper_on_a_page_without_a_scale() {
    let mut wrong = Vec::new();
    for &(stencil, master, denominator, width, height) in &RESIZED {
        let mut s = blank(Page::Metric);
        let full = format!("{stencil}.{master}");
        let (got_width, got_height) = drop_mm(&mut s, stencil, &full);
        let (width, height) = (width / denominator, height / denominator);
        if !(close(got_width, width) && close(got_height, height)) {
            wrong.push(format!("{stencil}.{master} on a blank page dropped {got_width:.3} x {got_height:.3} mm, want {width:.3} x {height:.3}"));
        }
    }
    assert!(wrong.is_empty(), "{} masters differ:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn resized_masters_that_size_themselves_follow_their_shape_data() {
    let cases: [(&str, &str, f64, &str, &str, f64, f64); 3] = [
        ("building-core", "multi-urinal", 100.0, "Prop.UrinalCount", "3", 610.0, 762.0),
        ("building-core-classic", "straight-staircase", 100.0, "Prop.FlightRun", "3000 mm", 3000.0, 1000.0),
        ("building-core", "spiral-staircase", 100.0, "Prop.Size", "2000 mm", 2000.0, 2000.0),
    ];
    for (stencil, master, denominator, cell, formula, width, height) in cases {
        let mut s = blank(Page::Metric);
        at_scale(&mut s, denominator);
        let full = format!("{stencil}.{master}");
        let put = put(&mut s, stencil, &full).unwrap_or_else(|e| panic!("{stencil}.{master}: {e}"));
        let id = shape_id(&s, &put);
        s.execute("sheet.set_cell", &json!({"page": 1, "id": id, "cell": cell, "formula": formula}))
            .unwrap_or_else(|e| panic!("{stencil}.{master} set {cell}: {e}"));
        let doc = s.document().expect("drawing");
        let (got_width, got_height) = size_mm(doc, &put);
        assert!(
            close(got_width, width) && close(got_height, height),
            "{stencil}.{master} after {cell}={formula} is {got_width:.3} x {got_height:.3} mm, want {width:.3} x {height:.3}"
        );
    }
}

fn shape_id(s: &Session, put: &Put) -> u32 {
    let page = s.document().and_then(|doc| doc.pages.iter().next()).expect("page 1");
    let after: BTreeSet<u32> = page.shapes.iter().map(|shape| shape.id).collect();
    after.difference(&put.before).copied().next().expect("the dropped shape")
}

/// The size of a master is the longer side of its box, so that a line, which has no area, is measured too. A listed exception that is no longer far from the middle fails, so the list does
/// not go stale.
#[test]
fn no_master_of_maps_and_floor_plans_is_more_than_fifty_times_the_middle_of_its_stencil() {
    let mut outliers = Vec::new();
    for stencil in stencils().iter().filter(|s| s.offered() && root_id(s.folder) == "maps-floor-plans") {
        let masters: Vec<&MasterSpec> = stencil.listed().filter(|m| !m.is_hidden()).collect();
        if masters.is_empty() {
            continue;
        }
        let mut denominators: Vec<f64> =
            masters.iter().map(|m| master_scale_denominator(m, Units::Metric)).filter(|d| d.is_finite() && *d > 0.0).collect();
        if denominators.is_empty() {
            continue;
        }
        let denominator = median(&mut denominators);
        let mut s = blank(Page::Metric);
        at_scale(&mut s, denominator);
        let mut sizes = Vec::new();
        for master in masters {
            if master.is_pattern_only() {
                continue;
            }
            let (width, height) = drop_mm(&mut s, stencil.id, master.id);
            sizes.push((master.id, width.abs().max(height.abs())));
        }
        if sizes.is_empty() {
            continue;
        }
        let mut longer: Vec<f64> = sizes.iter().map(|(_, size)| *size).collect();
        let middle = median(&mut longer);
        for (id, size) in sizes {
            let far = size > middle * 50.0 || size < middle / 50.0;
            let listed = EXCEPTIONS.iter().any(|(name, _)| *name == id);
            if far != listed {
                let held = if listed { "is listed and is not far" } else { "is far" };
                outliers.push(format!("{id} {held}: {size:.1} mm against middle {middle:.1} mm"));
            }
        }
    }
    assert!(outliers.is_empty(), "masters far from the middle of their stencil:\n{}", outliers.join("\n"));
}

#[test]
fn us_sizes_and_every_other_master_keep_their_blank_page_sizes() {
    let resized: BTreeSet<(&str, &str)> = RESIZED.iter().map(|(stencil, master, ..)| (*stencil, *master)).collect();
    let affected: BTreeSet<&str> = resized.iter().map(|(stencil, _)| *stencil).collect();
    let gaps: BTreeSet<(&str, &str, &str)> = GAPS
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            (fields.len() == 4).then(|| (fields[0], fields[1], fields[2]))
        })
        .collect();
    let mut checked = 0;
    for line in EXPECTED.lines().filter(|line| !line.is_empty() && !line.starts_with('#')) {
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() != 10 {
            panic!("an expected row has ten columns: {line}");
        }
        let (stencil, master, page) = (fields[0], fields[1], fields[2]);
        if !affected.contains(stencil) || gaps.contains(&(stencil, master, page)) {
            continue;
        }
        let local = master.strip_prefix(&format!("{stencil}.")).unwrap_or(master);
        let master_spec = builtin_stencil(stencil).and_then(|spec| find_master_in(spec, local));
        if let Some(spec) = master_spec
            && resized.contains(&(stencil, local))
            && (page == "metric" || !spec.has_unit_sizes())
        {
            continue;
        }
        let scale = match fields[5] {
            "mm" | "-" => 1.0,
            "in" => MM_PER_INCH,
            other => panic!("unit {other} in {line}"),
        };
        let want_width = (fields[3] != "-").then(|| fields[3].parse::<f64>().map(|v| v * scale));
        let want_height = (fields[4] != "-").then(|| fields[4].parse::<f64>().map(|v| v * scale));
        let page_kind = if page == "metric" { Page::Metric } else { Page::Us };
        let mut s = blank(page_kind);
        let (got_width, got_height) = drop_mm(&mut s, stencil, master);
        if let Some(want_width) = want_width {
            let want_width = want_width.unwrap_or_else(|e| panic!("{e}"));
            assert!(close(got_width, want_width), "{master} {page} width {got_width:.3}, want {want_width:.3}");
        }
        if let Some(want_height) = want_height {
            let want_height = want_height.unwrap_or_else(|e| panic!("{e}"));
            assert!(close(got_height, want_height), "{master} {page} height {got_height:.3}, want {want_height:.3}");
        }
        checked += 1;
    }
    assert!(checked > 0, "no row checked");
}
