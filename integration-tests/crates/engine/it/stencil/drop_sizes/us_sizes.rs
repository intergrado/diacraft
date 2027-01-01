//! The US sizes of the built-in masters: a master with a row in the one table drops at that size on a US page
//! and as ever on a metric one, a list, a search and a drop's preview say the size of the page, and an older drawing keeps its shapes and knows them.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::snap::{DropMaster, drop_preview};
use diacraft_engine::stencil::{Units, all_masters, find_master};
use serde_json::{Value, json};

use super::close;

macro_rules! shards {
    ($($name:ident => $n:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                no_us_size_refuses_a_drop($n);
            }
        )*
    };
}

shards!(no_us_size_refuses_a_drop_0 => 0, no_us_size_refuses_a_drop_1 => 1, no_us_size_refuses_a_drop_2 => 2, no_us_size_refuses_a_drop_3 => 3, no_us_size_refuses_a_drop_4 => 4, no_us_size_refuses_a_drop_5 => 5, no_us_size_refuses_a_drop_6 => 6, no_us_size_refuses_a_drop_7 => 7);

const MM_PER_INCH: f64 = 25.4;

/// The tests that share the sweep over the masters, so that they run beside each other.
const SHARDS: usize = 8;

/// The size the built-in master `id` has on a US page, `None` for a master of one size: what a list says of it. (That a drop has the size read on a US page is held by the drop
/// size table, `expected.tsv`.)
pub(crate) fn us_size(id: &str) -> Option<(f64, f64)> {
    find_master(id).filter(|master| master.has_unit_sizes()).map(|master| master.size_in(Units::Us))
}

fn blank(units: &str) -> Session {
    let mut s = Session::isolated();
    s.execute("file.new", &json!({"units": units})).unwrap();
    s
}

fn page_of(s: &Session) -> u32 {
    s.document().unwrap().first_foreground_page().unwrap().id
}

fn drop_at(s: &mut Session, master: &str, x: f64) -> Result<Value, String> {
    let page = page_of(s);
    s.execute("shape.drop", &json!({"master": master, "page": page, "x": x, "y": 5.0})).map_err(|why| why.to_string())
}

/// The number of inches the cell `name` of the shape `id` comes to.
fn cell(doc: &Document, page: u32, id: u32, name: &str) -> f64 {
    let at = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap());
    let resolver = Resolver::new(doc);
    resolver.resolve(&at, &CellAddr::direct(name)).and_then(|found| found.value.cell?.value.as_ref()?.number()).unwrap_or(f64::NAN)
}

fn size(s: &Session, answer: &Value) -> (f64, f64) {
    let (doc, id) = (s.document().unwrap(), u32::try_from(answer["id"].as_u64().unwrap()).unwrap());
    (cell(doc, page_of(s), id, "Width"), cell(doc, page_of(s), id, "Height"))
}

/// The `BaseID` of the master the shape of `answer` is an instance of.
fn identity(s: &Session, answer: &Value) -> String {
    let master = u32::try_from(answer["master"].as_u64().unwrap()).unwrap();
    s.document().unwrap().master(master).unwrap().raw.get("BaseID").unwrap().to_owned()
}

fn same((width, height): (f64, f64), want: (f64, f64)) -> bool {
    close(width * MM_PER_INCH, want.0 * MM_PER_INCH) && close(height * MM_PER_INCH, want.1 * MM_PER_INCH)
}

/// The lifts, the bend and the ramp are as large as the real thing on every page (own size): on a US page that is their US size, also where the page has no scale.
#[test]
fn a_master_that_keeps_its_size_on_every_page_keeps_its_us_one_on_a_us_page() {
    for (master, wide, high) in [
        ("building-core-classic.elevator", 72.0, Some(84.0)),
        ("building-core-classic.freight-elevator", 102.0, Some(84.0)),
        ("hvac-ductwork.variable-bend", 30.0, Some(30.0)),
        // The ramp is as wide as the real one, and as high as on paper.
        ("warehouse-shipping.container-ramp", 288.0, None),
    ] {
        for scale in [None, Some("arch_1_4"), Some("arch_1_8")] {
            let mut s = blank("us");
            if let Some(preset) = scale {
                let page = page_of(&s);
                s.execute("page.scale", &json!({"page": page, "preset": preset})).unwrap();
            }
            let dropped = drop_at(&mut s, master, 5.0).unwrap();
            let (width, height) = size(&s, &dropped);
            assert!(
                (width - wide).abs() < 1e-6 && high.is_none_or(|high| (height - high).abs() < 1e-6),
                "{master} at {scale:?}: {width} by {height} in"
            );
        }
    }
}

#[test]
fn a_shape_drops_at_its_us_size_on_a_us_page_and_as_ever_on_a_metric_one() {
    let (mut us, mut metric) = (blank("us"), blank("metric"));
    let (on_us, on_metric) = (drop_at(&mut us, "pentagon", 4.0).unwrap(), drop_at(&mut metric, "pentagon", 4.0).unwrap());
    assert!(same(size(&us, &on_us), (1.5, 1.5)), "{:?}", size(&us, &on_us));
    let mm = 40.0 / MM_PER_INCH;
    assert!(same(size(&metric, &on_metric), (mm, mm)), "{:?}", size(&metric, &on_metric));
    let (us, metric) = (identity(&us, &on_us), identity(&metric, &on_metric));
    assert!(us.contains("-0001-4000-") && metric.contains("-0000-4000-"), "{us} and {metric}");
    assert_eq!(us.replacen("-0001-", "-0000-", 1), metric, "the two sizes are two masters of one ordinal");
}

/// The Printer's US master is at 1:48 and its metric one at 1:100.
#[test]
fn a_master_with_another_us_scale_drops_as_large_on_paper_as_its_us_master_is() {
    let (mut us, mut metric) = (blank("us"), blank("metric"));
    let (on_us, on_metric) =
        (drop_at(&mut us, "office-equipment.printer", 4.0).unwrap(), drop_at(&mut metric, "office-equipment.printer", 4.0).unwrap());
    assert!(same(size(&us, &on_us), (0.30031, 0.30424)), "{:?}", size(&us, &on_us));
    assert!(same(size(&metric, &on_metric), (0.1441, 0.1461)), "{:?}", size(&metric, &on_metric));
    let master = u32::try_from(on_us["master"].as_u64().unwrap()).unwrap();
    let sheet = us.document().unwrap().master(master).unwrap().sheet.clone();
    let value = |name: &str| sheet.cell(name).unwrap().value.as_ref().unwrap().number().unwrap();
    assert!((value("DrawingScale") / value("PageScale") - 48.0).abs() < 1.0e-9);
}

/// Its size follows a list of metric threads.
#[test]
fn a_master_that_keeps_its_metric_size_has_it_on_both_pages() {
    for units in ["us", "metric"] {
        let mut s = blank(units);
        let dropped = drop_at(&mut s, "me-fasteners-1.hex-socket", 4.0).unwrap();
        assert!(same(size(&s, &dropped), (15.0 / MM_PER_INCH, 5.0 / MM_PER_INCH)), "{units}: {:?}", size(&s, &dropped));
        assert!(identity(&s, &dropped).contains("-0000-4000-"), "{units}: one master for both pages");
    }
}

/// The entries of the master `id` anywhere in an answer.
fn entries<'a>(answer: &'a Value, id: &str, found: &mut Vec<&'a Value>) {
    match answer {
        Value::Object(map) => {
            if map.get("id").and_then(Value::as_str) == Some(id) && map.contains_key("width") {
                found.push(answer);
            }
            map.values().for_each(|value| entries(value, id, found));
        }
        Value::Array(list) => list.iter().for_each(|value| entries(value, id, found)),
        _ => {}
    }
}

#[test]
fn a_list_a_search_and_the_preview_of_a_drop_say_the_size_of_the_page() {
    let mm = 40.0 / MM_PER_INCH;
    for (units, side) in [("us", 1.5), ("metric", mm)] {
        let mut s = blank(units);
        let page = page_of(&s);
        for (command, params) in [
            ("stencil.list", json!({"page": page})),
            ("stencil.quick", json!({"stencil": "basic", "page": page})),
            ("stencil.search", json!({"text": "pentagon", "page": page})),
        ] {
            let answer = s.execute(command, &params).unwrap();
            let mut found = Vec::new();
            entries(&answer, "pentagon", &mut found);
            assert!(!found.is_empty(), "{command} on a {units} page lists it");
            for entry in found {
                let said = (entry["width"].as_f64().unwrap(), entry["height"].as_f64().unwrap());
                assert!(same(said, (side, side)) && entry["units"] == units, "{command} on a {units} page: {entry}");
                assert!((entry["variants"]["us"]["width"].as_f64().unwrap() - 1.5).abs() < 1.0e-9, "{command}: {entry}");
            }
        }
        let shown =
            drop_preview(s.document().unwrap(), page, DropMaster::Stock(find_master("pentagon").unwrap()), (4.0, 5.0)).unwrap().rect_at((4.0, 5.0));
        let dropped = drop_at(&mut s, "pentagon", 4.0).unwrap();
        assert!(same(size(&s, &dropped), (side, side)));
        let wide = shown.x1 - shown.x0;
        assert!(close(wide * MM_PER_INCH, side * MM_PER_INCH), "the preview on a {units} page is {wide} in wide");
    }
}

/// A drawing on a US page as a version with one size made it: the shape has the metric size and its master the identity of the master with one size.
fn older() -> (Session, Value) {
    let mut s = blank("metric");
    let shape = drop_at(&mut s, "pentagon", 2.0).unwrap();
    s.execute("page.units", &json!({"units": "IN", "page": page_of(&s)})).unwrap();
    (s, shape)
}

#[test]
fn an_older_drawing_keeps_its_shape_and_a_drop_beside_it_brings_the_us_master() {
    let (mut s, old) = older();
    let mm = 40.0 / MM_PER_INCH;
    let held = identity(&s, &old);
    let dropped = drop_at(&mut s, "pentagon", 6.0).unwrap();
    assert!(same(size(&s, &old), (mm, mm)) && identity(&s, &old) == held, "the old shape and its master stay as they are");
    assert!(same(size(&s, &dropped), (1.5, 1.5)), "{:?}", size(&s, &dropped));
    assert_eq!(identity(&s, &dropped), held.replacen("-0000-", "-0001-", 1));
    assert_eq!(s.document().unwrap().masters.len(), 2);
    assert_eq!(dropped["name"], "Pentagon.2", "the second shape of that name on the page");
    let again = drop_at(&mut s, "pentagon", 6.0).unwrap();
    assert_eq!(again["master"], dropped["master"], "the next drop takes the US master the drawing holds now");
}

#[test]
fn autoconnect_and_change_shape_go_on_from_an_older_shape() {
    let (mut s, old) = older();
    let page = page_of(&s);
    let copy = s.execute("connector.autoconnect", &json!({"from": old["id"], "direction": "right", "page": page})).unwrap();
    assert_eq!(s.document().unwrap().master(1).unwrap().name.as_deref(), Some("Pentagon"), "{copy}");
    let next = s.execute("connector.autoconnect", &json!({"from": old["id"], "direction": "down", "master": "pentagon", "page": page})).unwrap();
    assert!(s.document().unwrap().masters.iter().any(|master| master.raw.get("BaseID").is_some_and(|id| id.contains("-0001-"))), "{next}");
    let changed = s.execute("shape.change", &json!({"ids": [old["id"]], "master": "hexagon", "page": page})).unwrap();
    assert!(changed["skipped"].as_array().is_none_or(Vec::is_empty), "{changed}");
}

/// Every master with a US and a metric size, dropped on a blank US page: a drop that a metric page takes is not refused there. `drop_sizes` holds the sizes.
fn no_us_size_refuses_a_drop(shard: usize) {
    let two = all_masters().filter(|master| master.has_unit_sizes()).skip(shard).step_by(SHARDS);
    let refused: Vec<String> = two
        .filter_map(|master| {
            let why = drop_at(&mut blank("us"), master.id, 4.0).err()?;
            // What asks for a drawing round it (a second timeline, a fill pattern) says so on a metric page too.
            drop_at(&mut blank("metric"), master.id, 4.0).is_ok().then(|| format!("{}: {why}", master.id))
        })
        .collect();
    assert!(refused.is_empty(), "{refused:#?}");
}
