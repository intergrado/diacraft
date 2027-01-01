//! The classic Monitor of Office Equipment is drawn at its real size: its master has a drawing scale, at 1:1 in its metric file too, and holds a `DropOnPageScale` of its own. On a page
//! with a scale a drop keeps both (`docs/commands/stencils.md`).

use diacraft_doc::{CellAddr, Document, FormulaSlot, Resolver, ShapeRef, SheetRef};
use diacraft_engine::Session;
use serde_json::json;

use super::{Page, blank, close, put};

const STENCIL: &str = "office-equipment-classic";
const MONITOR: &str = "office-equipment-classic.monitor";
const SIZE: (f64, f64) = (196.06, 511.45);
const MM_PER_INCH: f64 = 25.4;
/// The size the US master holds, in inches, and its factor.
const US_SIZE_IN: (f64, f64) = (7.71875, 20.13587);
const US_FACTOR: f64 = 1.0 / 48.0;

/// The pages the Monitor is dropped on: an unscaled one, and two plans, both past the range of eight from 1:1.
const PAGES: [Option<&str>; 3] = [None, Some("metric_1_50"), Some("metric_1_100")];

/// A blank drawing of `page` with its page at the preset `scale` of `page.scale`, and the Monitor dropped on it.
fn monitor_on(page: Page, scale: Option<&str>) -> (Session, ShapeRef) {
    let mut s = blank(page);
    if let Some(preset) = scale {
        s.execute("page.scale", &json!({"preset": preset, "page": 1})).unwrap_or_else(|e| panic!("page.scale {preset}: {e}"));
    }
    let at = put(&mut s, STENCIL, MONITOR).unwrap_or_else(|why| panic!("{why}")).at;
    (s, at)
}

fn number(doc: &Document, at: &ShapeRef, name: &str) -> f64 {
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at.clone()), &CellAddr::direct(name));
    let value = found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()));
    value.unwrap_or_else(|| panic!("no number in {name}"))
}

#[track_caller]
fn assert_size(what: &str, s: &Session, at: &ShapeRef, (width, height): (f64, f64)) {
    let doc = s.document().unwrap();
    for (name, want) in [("Width", width), ("Height", height)] {
        let got = number(doc, at, name) * MM_PER_INCH;
        assert!(close(got, want), "{what}: {name} {got} mm, want {want}");
    }
}

#[test]
fn the_classic_monitor_keeps_its_size_and_its_factor_on_a_page_of_1_1_1_50_and_1_100() {
    for scale in PAGES {
        let (s, at) = monitor_on(Page::Metric, scale);
        let what = format!("{scale:?}");
        assert_size(&what, &s, &at, SIZE);
        let doc = s.document().unwrap();
        assert!((number(doc, &at, "DropOnPageScale") - 0.01).abs() <= 1.0e-12, "{what}");
        let shape = doc.shape(&at).unwrap();
        for name in ["Width", "Height", "DropOnPageScale"] {
            assert!(shape.sheet.cell(name).is_none_or(|c| matches!(c.formula, FormulaSlot::Inherit)), "{what}: {name} is the master's");
        }
        let master = SheetRef::Master(shape.master.unwrap());
        let cell = |name: &str| {
            Resolver::new(doc)
                .resolve(&master, &CellAddr::direct(name))
                .and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
        };
        assert_eq!(cell("PageScale"), cell("DrawingScale"), "{what}: the master is 1:1");
    }
}

#[test]
fn a_person_resizes_the_classic_monitor_on_a_plan_to_a_plain_size() {
    let (mut s, at) = monitor_on(Page::Metric, Some("metric_1_50"));
    let id = s.document().unwrap().shape(&at).unwrap().id;
    // On paper: 300 by 600 mm of the world at 1:50.
    let (width, height) = (300.0 / MM_PER_INCH / 50.0, 600.0 / MM_PER_INCH / 50.0);
    s.execute("shape.resize", &json!({"id": id, "x": 4.0, "y": 4.0, "width": width, "height": height})).unwrap();
    assert_size("resized", &s, &at, (300.0, 600.0));
    let shape = s.document().unwrap().shape(&at).unwrap();
    for name in ["Width", "Height"] {
        assert!(shape.sheet.cell(name).is_some_and(|c| matches!(c.formula, FormulaSlot::Absent)), "{name} is a plain value");
    }
}

/// The Monitor declares no Set to Default Size; whatever the command says, its size stays.
#[test]
fn set_to_default_size_leaves_the_classic_monitor_at_its_size() {
    let (mut s, at) = monitor_on(Page::Metric, Some("metric_1_50"));
    let id = s.document().unwrap().shape(&at).unwrap().id;
    let answer = s.execute("shape.restore_default_size", &json!({"id": id}));
    assert_size(&format!("after {answer:?}"), &s, &at, SIZE);
}

#[test]
fn the_us_monitor_keeps_its_size_and_its_factor_on_a_us_plan_at_a_quarter_and_at_an_eighth_of_an_inch() {
    for preset in ["arch_1_4", "arch_1_8"] {
        let (s, at) = monitor_on(Page::Us, Some(preset));
        assert_size(preset, &s, &at, (US_SIZE_IN.0 * MM_PER_INCH, US_SIZE_IN.1 * MM_PER_INCH));
        let factor = number(s.document().unwrap(), &at, "DropOnPageScale");
        assert!((factor - US_FACTOR).abs() <= 1.0e-12, "{preset}: {factor}");
    }
}

/// A page without a scale is past the range of eight from 1:48: size and factor are both taken times 1/48.
#[test]
fn the_us_monitor_keeps_its_size_on_paper_on_a_us_page_without_a_scale() {
    let (s, at) = monitor_on(Page::Us, None);
    assert_size("no scale", &s, &at, (US_SIZE_IN.0 / 48.0 * MM_PER_INCH, US_SIZE_IN.1 / 48.0 * MM_PER_INCH));
    let factor = number(s.document().unwrap(), &at, "DropOnPageScale");
    assert!((factor - US_FACTOR / 48.0).abs() <= 1.0e-12, "{factor}");
}
