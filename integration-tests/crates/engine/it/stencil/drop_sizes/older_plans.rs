use std::collections::BTreeMap;

use diacraft_doc::{CellAddr, Document, Resolver, ShapeRef, SheetRef, Value};
use diacraft_engine::Session;
use serde_json::json;

use super::{Page, blank, put};

const MM_PER_INCH: f64 = 25.4;
const METRIC_TOLERANCE_MM: f64 = 0.02;

const OLDER: [OlderShape; 15] = [
    OlderShape { stencil: "bath-kitchen-classic", master: "bath-kitchen-classic.shower", metric_mm: (9.0, 9.0), us_in: (36.0, 36.0) },
    OlderShape { stencil: "building-core-classic", master: "building-core-classic.chute", metric_mm: (12.0, 12.0), us_in: (48.0, 48.0) },
    OlderShape { stencil: "building-core-classic", master: "building-core-classic.multi-stall", metric_mm: (15.0, 18.0), us_in: (60.0, 72.0) },
    OlderShape { stencil: "building-core-classic", master: "building-core-classic.ramp", metric_mm: (60.0, 10.0), us_in: (240.0, 40.0) },
    OlderShape { stencil: "cabinets-classic", master: "cabinets-classic.base-corner", metric_mm: (9.0, 9.0), us_in: (36.0, 36.0) },
    OlderShape { stencil: "cubicles-classic", master: "cubicles-classic.panel", metric_mm: (12.0, 0.5), us_in: (48.0, 2.0) },
    OlderShape { stencil: "cubicles-classic", master: "cubicles-classic.susp-open-shelf", metric_mm: (3.0, 12.0), us_in: (12.0, 48.0) },
    OlderShape { stencil: "cubicles-classic", master: "cubicles-classic.suspended-lateral-file", metric_mm: (3.0, 12.0), us_in: (12.0, 48.0) },
    OlderShape {
        stencil: "office-furniture-classic",
        master: "office-furniture-classic.multi-chair-boat-shape",
        metric_mm: (15.0, 30.0),
        us_in: (60.0, 120.0),
    },
    OlderShape {
        stencil: "office-furniture-classic",
        master: "office-furniture-classic.multi-chair-racetrack",
        metric_mm: (15.0, 30.0),
        us_in: (60.0, 120.0),
    },
    OlderShape {
        stencil: "office-furniture-classic",
        master: "office-furniture-classic.multi-chair-rectangle",
        metric_mm: (15.0, 30.0),
        us_in: (60.0, 120.0),
    },
    OlderShape {
        stencil: "office-furniture-classic",
        master: "office-furniture-classic.multi-chair-round-table",
        metric_mm: (15.0, 15.0),
        us_in: (60.0, 60.0),
    },
    OlderShape { stencil: "planting-classic", master: "planting-classic.palm-tree", metric_mm: (30.0, 30.0), us_in: (120.0, 120.0) },
    OlderShape { stencil: "site-accessories-classic", master: "site-accessories-classic.bird-bath", metric_mm: (7.5, 7.5), us_in: (30.0, 30.0) },
    OlderShape { stencil: "site-accessories-classic", master: "site-accessories-classic.umbrella", metric_mm: (15.0, 15.0), us_in: (60.0, 60.0) },
];

const PANEL: &str = "cubicles-classic.panel";

struct OlderShape {
    stencil: &'static str,
    master: &'static str,
    metric_mm: (f64, f64),
    us_in: (f64, f64),
}

fn number(doc: &Document, at: &ShapeRef, name: &str) -> f64 {
    let sheet = SheetRef::Shape(at.clone());
    Resolver::new(doc)
        .resolve(&sheet, &CellAddr::direct(name))
        .and_then(|found| found.value.cell)
        .and_then(|cell| cell.value.as_ref())
        .and_then(Value::number)
        .unwrap_or_else(|| panic!("no number in {name}"))
}

fn size_mm(s: &Session, at: &ShapeRef) -> (f64, f64) {
    let doc = s.document().expect("drawing");
    (number(doc, at, "Width") * MM_PER_INCH, number(doc, at, "Height") * MM_PER_INCH)
}

fn size_in(s: &Session, at: &ShapeRef) -> (f64, f64) {
    let doc = s.document().expect("drawing");
    (number(doc, at, "Width"), number(doc, at, "Height"))
}

fn ends(s: &Session, at: &ShapeRef) -> (f64, f64) {
    let doc = s.document().expect("drawing");
    (number(doc, at, "EndX") - number(doc, at, "BeginX"), number(doc, at, "EndY") - number(doc, at, "BeginY"))
}

fn drop_on(s: &mut Session, stencil: &str, master: &str) -> ShapeRef {
    put(s, stencil, master).unwrap_or_else(|why| panic!("{master}: {why}")).at
}

fn page_with(page: Page, preset: Option<&str>) -> Session {
    let mut s = blank(page);
    if let Some(preset) = preset {
        s.execute("page.scale", &json!({"page": 1, "preset": preset})).unwrap_or_else(|e| panic!("page.scale {preset}: {e}"));
    }
    s
}

fn page_of(s: &Session) -> u32 {
    s.document().expect("drawing").first_foreground_page().expect("a page").id
}

fn fields_by_label(s: &mut Session, id: u32) -> BTreeMap<String, serde_json::Value> {
    let page = page_of(s);
    let answer = s.execute("shapedata.list", &json!({"page": page, "id": id, "hidden": true})).unwrap_or_else(|e| panic!("shapedata.list {id}: {e}"));
    answer["fields"]
        .as_array()
        .unwrap_or_else(|| panic!("no fields: {answer}"))
        .iter()
        .map(|field| (field["label"].as_str().unwrap_or_default().to_owned(), field.clone()))
        .collect()
}

#[test]
fn the_older_plan_masters_drop_at_their_own_metric_sizes() {
    for shape in &OLDER {
        let mut s = page_with(Page::Metric, None);
        let at = drop_on(&mut s, shape.stencil, shape.master);
        let (width, height) = size_mm(&s, &at);
        assert!(
            (width - shape.metric_mm.0).abs() <= METRIC_TOLERANCE_MM,
            "{} on a blank metric page is {width:.4} mm wide, not {:.4} mm",
            shape.master,
            shape.metric_mm.0
        );
        assert!(
            (height - shape.metric_mm.1).abs() <= METRIC_TOLERANCE_MM,
            "{} on a blank metric page is {height:.4} mm high, not {:.4} mm",
            shape.master,
            shape.metric_mm.1
        );

        let mut s = page_with(Page::Metric, Some("metric_1_100"));
        let at = drop_on(&mut s, shape.stencil, shape.master);
        let (width, height) = size_mm(&s, &at);
        let (want_width, want_height) = (shape.metric_mm.0 * 100.0, shape.metric_mm.1 * 100.0);
        assert!(
            (width - want_width).abs() <= METRIC_TOLERANCE_MM * 100.0,
            "{} on a 1:100 page is {width:.4} mm wide, not {want_width:.4} mm",
            shape.master
        );
        assert!(
            (height - want_height).abs() <= METRIC_TOLERANCE_MM * 100.0,
            "{} on a 1:100 page is {height:.4} mm high, not {want_height:.4} mm",
            shape.master
        );
    }
}

#[test]
fn the_older_plan_masters_keep_their_us_sizes_on_a_us_page() {
    for shape in &OLDER {
        let mut s = page_with(Page::Us, Some("arch_1_8"));
        let at = drop_on(&mut s, shape.stencil, shape.master);
        let (width, height) = size_in(&s, &at);
        assert!((width - shape.us_in.0).abs() < 1.0e-6, "{} on a US 1:96 page is {width} in wide, not {} in", shape.master, shape.us_in.0);
        assert!((height - shape.us_in.1).abs() < 1.0e-6, "{} on a US 1:96 page is {height} in high, not {} in", shape.master, shape.us_in.1);
    }
}

#[test]
fn the_older_panel_drops_upright_on_both_pages() {
    let mut s = page_with(Page::Metric, None);
    let at = drop_on(&mut s, "cubicles-classic", PANEL);
    let (across, up) = ends(&s, &at);
    assert!(across.abs() <= 1.0e-9, "the Panel on a metric page leans across by {across} in");
    assert!((up * MM_PER_INCH - 12.0).abs() <= METRIC_TOLERANCE_MM, "the Panel on a metric page rises {:.4} mm, not 12 mm", up * MM_PER_INCH);

    let mut s = page_with(Page::Us, None);
    let at = drop_on(&mut s, "cubicles-classic", PANEL);
    let (across, up) = ends(&s, &at);
    assert!(across.abs() <= 1.0e-9, "the Panel on a US page leans across by {across} in");
    assert!((up - 0.5).abs() < 1.0e-6, "the Panel on a US page rises {up} in, not 0.5 in");

    let mut s = page_with(Page::Us, Some("arch_1_8"));
    let at = drop_on(&mut s, "cubicles-classic", PANEL);
    let (across, up) = ends(&s, &at);
    assert!(across.abs() <= 1.0e-9, "the Panel on a US 1:96 page leans across by {across} in");
    assert!((up - 48.0).abs() < 1.0e-6, "the Panel on a US 1:96 page rises {up} in, not 48 in");
}

fn shown(s: &mut Session, master: &str, wanted: &[(&str, &str, Option<&str>)]) -> Vec<(String, String, Option<String>)> {
    let stencil = master.split_once('.').map_or(master, |(stencil, _)| stencil);
    let at = drop_on(s, stencil, master);
    let doc = s.document().expect("drawing");
    let id = doc.shape(&at).unwrap_or_else(|| panic!("no shape for {master}")).id;
    let fields = fields_by_label(s, id);
    wanted
        .iter()
        .map(|(label, shown, unit)| {
            let field =
                fields.get(*label).unwrap_or_else(|| panic!("{master}: no Shape Data row labeled {label}: {:?}", fields.keys().collect::<Vec<_>>()));
            let got_label = field["label"].as_str().unwrap_or_default().to_owned();
            let got_shown = field["shown"].as_str().unwrap_or_default().to_owned();
            let got_unit = field["unit"].as_str().map(str::to_owned);
            assert_eq!(got_label, *label, "{master}: label");
            assert_eq!(got_shown, *shown, "{master}: {label} shows {got_shown:?}, not {shown:?}");
            assert_eq!(got_unit.as_deref(), *unit, "{master}: {label} unit");
            (got_label, got_shown, got_unit)
        })
        .collect()
}

#[test]
fn the_size_rows_of_the_older_plan_masters_show_their_units() {
    let shower = OLDER.iter().find(|shape| shape.master == "bath-kitchen-classic.shower").expect("shower");
    let mut s = page_with(Page::Metric, None);
    let at = drop_on(&mut s, shower.stencil, shower.master);
    let doc = s.document().expect("drawing");
    let id = doc.shape(&at).expect("shape").id;
    let fields = fields_by_label(&mut s, id);
    assert_eq!(fields.len(), 5, "the Shower has five Shape Data rows");
    assert!(fields.contains_key("Height"), "the Shower keeps its Height row");
    shown(
        &mut page_with(Page::Metric, None),
        "bath-kitchen-classic.shower",
        &[("Shower width", "90cm x 90cm", Some("STR")), ("Height", "762 mm", Some("STR"))],
    );
    shown(
        &mut page_with(Page::Metric, None),
        "building-core-classic.multi-stall",
        &[
            ("Depth", "1.5 m", Some("M")),
            ("Width", "1.8 m", Some("M")),
            ("Panel thickness", "25 mm", Some("MM")),
            ("Door width", "700 mm", Some("STR")),
        ],
    );
    shown(
        &mut page_with(Page::Metric, None),
        "building-core-classic.ramp",
        &[("Slope", "1:12", Some("STR")), ("Rise", "500 mm", Some("MM")), ("Ramp width", "1 m", Some("M")), ("Run length", "6000 mm", Some("MM"))],
    );
    let ascents = shown(
        &mut page_with(Page::Metric, None),
        "building-core-classic.ramp",
        &[("Rise", "500 mm", Some("MM")), ("Run length", "6000 mm", Some("MM"))],
    );
    let millimetres = |text: &str| text.split_whitespace().next().and_then(|number| number.parse::<f64>().ok()).expect("a number");
    let rise = millimetres(&ascents[0].1);
    let run = millimetres(&ascents[1].1);
    assert!((rise * 12.0 - run).abs() < 1.0e-9, "the rise {rise} mm is not a twelfth of the run {run} mm");
    shown(
        &mut page_with(Page::Metric, None),
        "cubicles-classic.panel",
        &[("Panel length", "1.2 m", Some("STR")), ("Panel thickness", "50 mm", Some("STR"))],
    );
    shown(
        &mut page_with(Page::Metric, None),
        "cubicles-classic.susp-open-shelf",
        &[("Width", "1200 mm", Some("STR")), ("Depth", "300 mm", Some("STR")), ("Height", "150 mm", Some("STR"))],
    );
    shown(
        &mut page_with(Page::Metric, None),
        "cubicles-classic.suspended-lateral-file",
        &[("Width", "1200 mm", Some("STR")), ("Depth", "300 mm", Some("STR"))],
    );
    for master in [
        "office-furniture-classic.multi-chair-boat-shape",
        "office-furniture-classic.multi-chair-racetrack",
        "office-furniture-classic.multi-chair-rectangle",
    ] {
        shown(&mut page_with(Page::Metric, None), master, &[("Width", "1500 mm", Some("STR")), ("Length", "3000 mm", Some("STR"))]);
    }
    shown(&mut page_with(Page::Metric, None), "office-furniture-classic.multi-chair-round-table", &[("Diameter", "1500 mm", Some("STR"))]);
    shown(&mut page_with(Page::Metric, None), "cabinets-classic.base-corner", &[("Width", "0", None), ("Height", "0", None)]);
    shown(&mut page_with(Page::Metric, None), "building-core-classic.chute", &[("Diameter", "2", None)]);
    let mut s = page_with(Page::Metric, None);
    let at = drop_on(&mut s, "site-accessories-classic", "site-accessories-classic.umbrella");
    let id = s.document().expect("drawing").shape(&at).expect("shape").id;
    let fields = fields_by_label(&mut s, id);
    let umbrella = fields.get("Umbrella size").expect("the Umbrella has an Umbrella size row");
    let items: Vec<&str> = umbrella["items"].as_array().into_iter().flatten().filter_map(|item| item.as_str()).collect();
    assert!(items.contains(&"1524 mm"), "the Umbrella size list keeps its size: {items:?}");
    assert!(!items.contains(&"1500 mm"), "the Umbrella size list has no item of 1500 mm: {items:?}");
}
