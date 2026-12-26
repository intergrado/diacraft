//! A page added without `like` takes the measure of the drawing's first page that is not a background: its units, size, orientation, drawing scale and the paper that
//! follows the size. Nothing else of that page. A drawing with no such page keeps the page the program makes.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Owner, SheetRef, Value as CellValue};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::support::odg_build::Dir;
use crate::{blank_session, run};

/// A new metric drawing (A4 portrait, one to one) turned to landscape and set to 1 : 50.
fn metric_a4_landscape_at_1_50() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    run(&mut s, "page.orientation", json!({"orientation": "landscape"}));
    run(&mut s, "page.scale", json!({"preset": "metric_1_50"}));
    s
}

/// What `page.setup` says of page `id`, without the words that name the page and its background, and without Auto Size, which a page added never has.
fn measure(s: &mut Session, id: u32) -> Value {
    let mut setup = run(s, "page.setup", json!({ "page": id }));
    let fields = setup.as_object_mut().unwrap();
    for name in ["page", "name", "background", "back_page", "auto_size"] {
        fields.remove(name);
    }
    setup
}

fn auto_size(s: &mut Session, id: u32) -> Value {
    run(s, "page.setup", json!({ "page": id }))["auto_size"].clone()
}

fn add(s: &mut Session, params: Value) -> u32 {
    id_of(&run(s, "page.add", params))
}

/// The `Width` cell of shape `id` of page `page`, as text and unit.
fn width_of(s: &Session, page: u32, id: u32) -> (String, Option<String>) {
    let at = doc(s).find_shape(Owner::Page(page), id).unwrap();
    let cell = doc(s).shape(&at).unwrap().sheet.cell("Width").unwrap();
    (cell.value.as_ref().unwrap().text().to_owned(), cell.unit.as_deref().map(str::to_owned))
}

fn drop_on(s: &mut Session, page: u32) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": "rectangle", "page": page, "x": 3.0, "y": 3.0})))
}

#[test]
fn a_page_added_to_a_metric_drawing_has_the_measure_of_its_first_page() {
    let mut s = metric_a4_landscape_at_1_50();
    let first = drop_on(&mut s, 1);
    let steps = s.history().unwrap().undo_len();
    let made = add(&mut s, json!({}));
    assert_eq!(measure(&mut s, made), measure(&mut s, 1));
    assert_eq!(measure(&mut s, made)["units"]["code"], "MM");
    assert_eq!(measure(&mut s, made)["scale"]["preset"], "metric_1_50");
    assert_eq!(measure(&mut s, made)["paper"]["kind"], 9, "the paper follows the size");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one step");

    let second = drop_on(&mut s, made);
    assert_eq!(doc(&s).masters.len(), 1, "one master of the shape, not one in each measure");
    assert_eq!(width_of(&s, made, second), width_of(&s, 1, first), "the metric size on both pages");

    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s).pages.len(), 1);
}

#[test]
fn a_background_page_added_to_a_metric_drawing_has_the_measure_too() {
    let mut s = metric_a4_landscape_at_1_50();
    let back = add(&mut s, json!({"background": true}));
    assert!(doc(&s).page(back).unwrap().background);
    assert_eq!(measure(&mut s, back), measure(&mut s, 1));
}

#[test]
fn the_measure_is_that_of_the_first_page_that_is_not_a_background() {
    let mut s = metric_a4_landscape_at_1_50();
    // The model lists a background page first. It is made a Letter page, so that its measure is told from the first foreground page's.
    let back = add(&mut s, json!({"background": true}));
    run(&mut s, "page.size", json!({"page": back, "preset": "letter"}));
    assert_eq!(doc(&s).pages.get(0).map(|p| p.id), Some(back), "the model's first page is the background page");
    let made = add(&mut s, json!({}));
    assert_eq!(measure(&mut s, made), measure(&mut s, 1));
    assert_eq!(measure(&mut s, made)["size"]["id"], "a4");
    assert_eq!(doc(&s).page(made).unwrap().back_page, None, "no background page is taken");
}

#[test]
fn a_page_added_takes_nothing_else_of_the_first_page() {
    let mut s = metric_a4_landscape_at_1_50();
    let back = add(&mut s, json!({"background": true}));
    run(&mut s, "page.background", json!({"page": 1, "background": back}));
    drop_shape(&mut s, "rectangle", 3.0, 4.0);
    s.edit("a shadow, a ruler and a grid of its own", |d| {
        let mut sheet = d.counted_mut(&SheetRef::Page(1)).unwrap();
        for (name, value) in [("ShdwOffsetX", "0.5"), ("XRulerOrigin", "1"), ("XGridDensity", "4")] {
            sheet.set_cell(&CellAddr::direct(name), Cell::constant(CellValue::from_text(value))).unwrap();
        }
        Ok(())
    })
    .unwrap();
    let made = add(&mut s, json!({}));
    let page = doc(&s).page(made).unwrap();
    assert_eq!(page.back_page, None);
    assert_eq!(page.shapes.len(), 0);
    for name in ["ShdwOffsetX", "XRulerOrigin", "XGridDensity"] {
        assert!(page.sheet.cell(name).is_none(), "{name} is the first page's own");
    }
    assert_eq!(measure(&mut s, made)["units"]["code"], "MM", "but the measure is the first page's");
}

#[test]
fn a_page_added_after_a_page_that_fits_its_size_to_its_shapes_has_a_fixed_size() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    drop_shape(&mut s, "rectangle", 2.0, 2.0);
    run(&mut s, "page.fit_to_drawing", json!({}));
    let fitted = measure(&mut s, 1);
    assert_eq!(fitted["size"], Value::Null, "a size no paper has");
    let made = add(&mut s, json!({}));
    let added = measure(&mut s, made);
    for field in ["width", "height", "units", "scale"] {
        assert_eq!(added[field], fitted[field], "{field}: the size the first page has now");
    }
    assert_eq!(auto_size(&mut s, made), false);
    let kind = doc(&s).page(made).unwrap().sheet.cell("DrawingSizeType").unwrap().value.as_ref().unwrap().number().unwrap();
    assert!((kind - 3.0).abs() < 1.0e-9, "a size of its own, fixed: {kind}");
}

#[test]
fn a_page_added_after_a_page_with_auto_size_has_a_fixed_size() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    run(&mut s, "page.auto_size", json!({"on": true}));
    assert_eq!(auto_size(&mut s, 1), true);
    let made = add(&mut s, json!({}));
    assert_eq!(auto_size(&mut s, made), false);
    assert_eq!(measure(&mut s, made)["width"], measure(&mut s, 1)["width"]);
}

#[test]
fn a_page_added_to_a_us_drawing_is_its_letter_page_held_as_the_first_page_is() {
    // The new drawing of US units is a Letter page in portrait.
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    let made = add(&mut s, json!({}));
    let added = measure(&mut s, made);
    assert_eq!(added["size"]["id"], "letter");
    assert_eq!(added["orientation"], "portrait");
    assert_eq!(added["units"]["code"], "IN_F");
    assert_eq!(added, measure(&mut s, 1));

    // The landscape Letter page of the test drawing gives a landscape Letter page, as before.
    let mut s = blank_session();
    let made = add(&mut s, json!({}));
    let added = measure(&mut s, made);
    assert_eq!((added["width"].as_f64(), added["height"].as_f64()), (Some(11.0), Some(8.5)));
    assert_eq!(added["units"]["code"], "IN_F");
}

#[test]
fn a_drawing_with_no_page_that_is_not_a_background_gives_the_page_of_the_program() {
    let mut letter = blank_session();
    let made = add(&mut letter, json!({}));
    let own = measure(&mut letter, made);

    // No page at all.
    let mut s = metric_a4_landscape_at_1_50();
    s.edit("no page", |d| {
        while d.pages.remove(0).is_some() {}
        Ok(())
    })
    .unwrap();
    let made = add(&mut s, json!({}));
    assert_eq!(measure(&mut s, made), own);

    // Background pages alone.
    let mut s = metric_a4_landscape_at_1_50();
    s.edit("every page a background", |d| {
        Arc::make_mut(d.pages.get_mut(0).unwrap()).background = true;
        Ok(())
    })
    .unwrap();
    let made = add(&mut s, json!({}));
    assert_eq!(measure(&mut s, made), own);
}

#[test]
fn a_first_page_with_no_size_gives_the_page_of_the_program() {
    let mut letter = blank_session();
    let made = add(&mut letter, json!({}));
    let own = measure(&mut letter, made);

    // A file may hold a page with no width: it has no measure to give.
    let mut s = metric_a4_landscape_at_1_50();
    s.edit("a page with no width", |d| {
        let mut sheet = d.counted_mut(&SheetRef::Page(1)).unwrap();
        sheet.set_cell(&CellAddr::direct("PageWidth"), Cell::constant(CellValue::from_text("0"))).unwrap();
        Ok(())
    })
    .unwrap();
    let made = add(&mut s, json!({}));
    assert_eq!(measure(&mut s, made), own);
}

#[test]
fn a_drawing_read_from_a_vsdx_and_an_odg_gives_its_measure() {
    let dir = Dir::new();
    for ext in ["vsdx", "odg"] {
        let mut s = metric_a4_landscape_at_1_50();
        drop_on(&mut s, 1);
        let path = dir.path(&format!("metric.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));

        let mut read = Session::isolated();
        run(&mut read, "file.open", json!({ "path": path }));
        let first = doc(&read).first_foreground_page().unwrap().id;
        let made = add(&mut read, json!({}));
        assert_eq!(measure(&mut read, made), measure(&mut read, first), "{ext}");
        assert!(doc(&read).page(made).unwrap().is_metric(), "{ext}: metric units");
        let dropped = drop_on(&mut read, made);
        let again = drop_on(&mut read, first);
        assert_eq!(doc(&read).masters.len(), 1, "{ext}: one master of the shape");
        assert_eq!(width_of(&read, made, dropped), width_of(&read, first, again), "{ext}");
    }
}
