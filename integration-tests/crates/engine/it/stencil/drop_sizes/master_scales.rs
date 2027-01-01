//! The scale of each master of the plan stencils: a master without a scale keeps its size on paper on every scaled
//! page, and one with a scale keeps its real size.
//!
//! `master_scales/metric.tsv` holds a row per metric master: the scale it should hold (paper : real), its size on paper and its real size in
//! millimetres (`-` where it has no scale). `master_scales/us.tsv` holds the US masters of the same stencils: the scale and the size in inches, the
//! real one for a master with a scale and the one on paper for a master with none. **The cells are read**, as in `drop_sizes.rs`.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_doc::{CellAddr, Document, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::stencil::{builtin_stencil, find_master_in};
use serde_json::json;

use super::{Page, blank, close, put};

macro_rules! shards {
    ($($name:ident => $rows:expr, $page:expr, $scales:expr, $n:expr;)*) => {
        $(
            #[test]
            fn $name() {
                check(&$rows, $page, &$scales, $n);
            }
        )*
    };
}

shards! {
    a_metric_master_comes_at_its_scale_on_1_50_and_1_100_a => metric_rows(), Page::Metric, METRIC_SCALES, 0;
    a_metric_master_comes_at_its_scale_on_1_50_and_1_100_b => metric_rows(), Page::Metric, METRIC_SCALES, 1;
    a_metric_master_comes_at_its_scale_on_1_50_and_1_100_c => metric_rows(), Page::Metric, METRIC_SCALES, 2;
    a_metric_master_comes_at_its_scale_on_1_50_and_1_100_d => metric_rows(), Page::Metric, METRIC_SCALES, 3;
    a_us_master_comes_at_its_scale_on_the_us_plan_pages_a => us_rows_with_variants(), Page::Us, US_SCALES, 0;
    a_us_master_comes_at_its_scale_on_the_us_plan_pages_b => us_rows_with_variants(), Page::Us, US_SCALES, 1;
    a_us_master_comes_at_its_scale_on_the_us_plan_pages_c => us_rows_with_variants(), Page::Us, US_SCALES, 2;
    a_us_master_comes_at_its_scale_on_the_us_plan_pages_d => us_rows_with_variants(), Page::Us, US_SCALES, 3;
}

const METRIC: &str = include_str!("master_scales/metric.tsv");
const US: &str = include_str!("master_scales/us.tsv");

const MM_PER_INCH: f64 = 25.4;

/// The tests that share a table, so that they run beside each other: the stencils are dealt out to them in turn.
const SHARDS: usize = 4;

/// The lines whose `Width` is the distance between their ends where the table has another side in that cell, so only their `Height` is held: a line of no length on a plain drop
/// (`drop_sizes/expected.tsv`), and the callouts of the crime scenes, of which the table gives the rise.
const NO_LENGTH: [&str; 3] = ["hvac-equipment.fan-blades", "crime-scene-indoor.callout", "crime-scene-outdoor.callout"];

/// The US masters of the table that have a US size of their own; the rest drop with their metric size, which is another matter.
const US_WITH_VARIANTS: usize = 231;

const METRIC_SCALES: [(&str, f64); 2] = [("metric_1_50", 50.0), ("metric_1_100", 100.0)];
const US_SCALES: [(&str, f64); 2] = [("arch_1_4", 48.0), ("arch_1_8", 96.0)];

/// What a master should come to, in millimetres.
#[derive(Clone, Copy, Debug)]
enum Want {
    /// No scale: the size on paper, which is `size` times the page's scale in drawing units.
    Paper((f64, f64)),
    /// The same size in drawing units on every page: a real size, or a size no drop rescales.
    Drawing((f64, f64)),
}

/// One row: the master, the ratio of its scale (paper over real) and what it comes to.
#[derive(Debug)]
struct Row {
    master: &'static str,
    ratio: f64,
    want: Want,
}

fn number(text: &str, line: &str) -> f64 {
    let value: f64 = text.trim().replace(',', "").parse().unwrap_or_else(|_| panic!("not a number: {text:?} in {line:?}"));
    assert!(value.is_finite(), "{line:?}");
    value
}

/// The `W x H` a column starts with.
fn pair(text: &str, line: &str) -> (f64, f64) {
    let mut words = text.split_whitespace();
    let (w, x, h) = (words.next(), words.next(), words.next());
    let (Some(w), Some("x"), Some(h)) = (w, x, h) else { panic!("not a size: {text:?} in {line:?}") };
    (number(w, line), number(h, line))
}

/// The ratio `paper : real` of a scale column: `no scale (1:1)`, `6.25 mm : 304.8 mm`, `0.25 in : 12 in`.
fn ratio(text: &str, line: &str) -> f64 {
    if text.starts_with("no scale") {
        return 1.0;
    }
    let (paper, real) = text.split_once(':').unwrap_or_else(|| panic!("not a scale: {text:?} in {line:?}"));
    let length = |side: &str| number(side.split_whitespace().next().unwrap_or_default(), line);
    length(paper) / length(real)
}

fn data(table: &'static str) -> impl Iterator<Item = (&'static str, Vec<&'static str>)> {
    table.lines().skip(1).filter(|l| !l.is_empty()).map(|l| (l, l.split('\t').collect()))
}

fn metric_rows() -> Vec<Row> {
    data(METRIC)
        .map(|(line, cells)| {
            let [master, scale, _today, paper, real] = cells.as_slice() else { panic!("a row has five columns: {line:?}") };
            let want = match (*real, scale.starts_with("no scale")) {
                ("-", true) => Want::Paper(pair(paper, line)),
                (_, true) => Want::Drawing(pair(paper, line)),
                (real, false) => Want::Drawing(pair(real, line)),
            };
            Row { master, ratio: ratio(scale, line), want }
        })
        .collect()
}

fn us_rows() -> Vec<Row> {
    data(US)
        .map(|(line, cells)| {
            let [master, scale, width, height, kind, _shape, _against] = cells.as_slice() else { panic!("a row has seven columns: {line:?}") };
            let size = (number(width, line) * MM_PER_INCH, number(height, line) * MM_PER_INCH);
            let want = match *kind {
                "paper" => Want::Paper(size),
                "real" => Want::Drawing(size),
                other => panic!("unknown kind {other:?} in {line:?}"),
            };
            Row { master, ratio: ratio(scale, line), want }
        })
        .collect()
}

/// Masters whose scale is right and whose size is wrong: the size of the real thing in millimetres.
fn size_rows() -> Vec<Row> {
    let opening = |master| Row { master, ratio: 1.0 / 100.0, want: Want::Drawing((900.0, 150.0)) };
    let wire = |master, height| Row { master, ratio: 1.0 / 100.0, want: Want::Drawing((3000.0, height)) };
    vec![
        opening("walls-shell-structure.casement"),
        opening("walls-shell-structure.door"),
        opening("walls-shell-structure.double-hung"),
        opening("walls-shell-structure.window"),
        wire("electrical-telecom.wire-connecter", 508.0),
        wire("video-surveillance.wire-connecter", 500.0),
    ]
}

/// The stencil of `master`, the part of its id before the dot.
fn stencil_of(master: &str) -> &str {
    master.split_once('.').map(|(stencil, _)| stencil).unwrap_or_else(|| panic!("no stencil in {master}"))
}

/// The number the cell `name` of `sheet` holds.
fn number_of(doc: &Document, sheet: &SheetRef, name: &str) -> Option<f64> {
    let found = Resolver::new(doc).resolve(sheet, &CellAddr::direct(name))?;
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())
}

/// What the drop of `row` on the page of `s`, `denominator` drawing units to a unit on paper, says against the row.
fn differences(s: &mut Session, row: &Row, denominator: f64) -> Vec<String> {
    let put = match put(s, stencil_of(row.master), row.master) {
        Ok(put) => put,
        Err(why) => return vec![why],
    };
    let doc = s.document().unwrap();
    let sheet = SheetRef::Shape(put.at.clone());
    let mm = |name: &str| number_of(doc, &sheet, name).map(|v| v * MM_PER_INCH);
    let (width, height) = match row.want {
        Want::Paper((w, h)) => (w * denominator, h * denominator),
        Want::Drawing(size) => size,
    };
    let mut found = Vec::new();
    for (name, want) in [("Width", width), ("Height", height)] {
        if name == "Width" && NO_LENGTH.contains(&row.master) {
            continue;
        }
        match mm(name) {
            Some(got) if close(got, want) => {}
            got => found.push(format!("{name} {got:?} mm, want {want:.3}")),
        }
    }
    // The master's own scale, which the drawing holds on the master's page sheet.
    let master = doc.shape(&put.at).and_then(|shape| shape.master);
    match master {
        Some(master) => {
            let sheet = SheetRef::Master(master);
            let (paper, real) = (number_of(doc, &sheet, "PageScale"), number_of(doc, &sheet, "DrawingScale"));
            match paper.zip(real) {
                Some((paper, real)) if ((paper / real) / row.ratio - 1.0).abs() <= 5.0e-3 => {}
                got => found.push(format!("the master's scale {got:?}, want {}", row.ratio)),
            }
        }
        None => found.push("the shape has no master".into()),
    }
    found
}

/// Drops every row of `rows` whose stencil is dealt to `shard` on a `page` of each of `scales`, the preset of `page.scale` with its denominator.
fn check(rows: &[Row], page: Page, scales: &[(&str, f64)], shard: usize) {
    let stencils: BTreeSet<&str> = rows.iter().map(|r| stencil_of(r.master)).collect();
    let mut wrong = Vec::new();
    for (i, stencil) in stencils.iter().enumerate() {
        if i % SHARDS != shard {
            continue;
        }
        for &(preset, denominator) in scales {
            let mut s = blank(page);
            s.execute("page.scale", &json!({"preset": preset, "page": 1})).unwrap_or_else(|e| panic!("page.scale {preset}: {e}"));
            let scaled = s.history().map_or(0, |h| h.undo_len());
            for row in rows.iter().filter(|r| stencil_of(r.master) == *stencil) {
                let found = differences(&mut s, row, denominator);
                while s.history().is_some_and(|h| h.undo_len() > scaled) {
                    s.execute("edit.undo", &json!({})).unwrap_or_else(|e| panic!("edit.undo after {}: {e}", row.master));
                }
                if !found.is_empty() {
                    wrong.push(format!("{}\t{preset}\t{}", row.master, found.join("; ")));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} drops differ:\n{}", wrong.len(), wrong.join("\n"));
}

/// The rows of `us_rows` whose master has a US size of its own.
fn us_rows_with_variants() -> Vec<Row> {
    us_rows()
        .into_iter()
        .filter(|r| {
            let stencil = builtin_stencil(stencil_of(r.master)).unwrap_or_else(|| panic!("no stencil of {}", r.master));
            find_master_in(stencil, r.master).unwrap_or_else(|| panic!("no master {}", r.master)).has_unit_sizes()
        })
        .collect()
}

#[test]
fn a_master_of_a_wrong_size_comes_at_the_size_of_its_scale() {
    for shard in 0..SHARDS {
        check(&size_rows(), Page::Metric, &METRIC_SCALES, shard);
    }
}

/// The tables are read as they are meant: each master once, each a master of its stencil.
#[test]
fn the_scale_tables_are_whole() {
    for rows in [metric_rows(), us_rows()] {
        let mut seen: BTreeMap<&str, ()> = BTreeMap::new();
        for row in &rows {
            let stencil = builtin_stencil(stencil_of(row.master)).unwrap_or_else(|| panic!("no stencil of {}", row.master));
            assert!(find_master_in(stencil, row.master).is_some_and(|m| m.id == row.master), "no master {}", row.master);
            assert!(seen.insert(row.master, ()).is_none(), "{} is listed twice", row.master);
        }
    }
    assert_eq!(metric_rows().len(), 280);
    assert_eq!(us_rows().len(), 326);
    assert_eq!(us_rows_with_variants().len(), US_WITH_VARIANTS);
}
