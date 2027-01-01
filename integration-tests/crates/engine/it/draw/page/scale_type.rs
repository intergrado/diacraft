//! The type of a page's drawing scale decides whether a drop follows the scale: a page whose `DrawingScaleType` is 0 has no scale, whatever its
//! `PageScale` and `DrawingScale` say, and a master dropped on it keeps its drawing units. The page is drawn and measured by the two cells alone. So every way that
//! gives a page a scale writes its type, and every file brings it back.

/// The drops and pastes that the scales of a master and a page decide, as tables.
pub(crate) mod drop_rules;

use std::collections::BTreeSet;

use diacraft_doc::{CellAddr, Document, Lookup, Owner, Resolver, RowKey, SheetRef, Value};
use diacraft_engine::Session;
use diacraft_engine::draw::units_per_inch;
use diacraft_engine::snap::{DropMaster, drop_preview};
use diacraft_engine::stencil::find_master;
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, id_of, num};
use crate::draw::shapes::edit_foreign::Dir;
use crate::support::odg_build::{Drawing, rect};
use crate::{blank_session, check_session, run};

#[track_caller]
fn near(what: &str, got: f64, want: f64) {
    assert!((got - want).abs() <= 1.0e-6 * (1.0 + want.abs()), "{what}: got {got}, want {want}");
}

/// The number a cell of page `page`'s own sheet holds.
fn page_cell(d: &Document, page: u32, name: &str) -> Option<f64> {
    d.page(page)?.sheet.cell(name)?.value.as_ref().and_then(Value::number)
}

/// The number a cell directly under shape `id` of page `page` reads, by inheritance.
#[track_caller]
fn number_on(d: &Document, page: u32, id: u32, name: &str) -> f64 {
    let at = SheetRef::Shape(d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}")));
    let found = Resolver::new(d).resolve(&at, &CellAddr::direct(name)).unwrap_or_else(|| panic!("shape {id} has no {name}"));
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(Value::number).unwrap_or_else(|| panic!("shape {id}: {name} is no number"))
}

/// The heading heights that shapes of page 1 hold.
fn heading_heights(d: &Document) -> Vec<f64> {
    let heading = CellAddr::in_row("User", None, RowKey::name("visHeadingHeight"), "Value");
    let held = |shape: &diacraft_doc::Shape| match shape.sheet.lookup(&heading) {
        Lookup::Found(cell) => cell.value.as_ref()?.number(),
        _ => None,
    };
    d.page(1).unwrap().shapes.iter().filter_map(|shape| held(shape)).collect()
}

/// A blank drawing whose page is at 1/4 in = 1 ft with the type Page Setup writes for Architectural, or with `kind` in its place.
fn architectural(kind: Option<u32>) -> Session {
    let mut s = blank_session();
    run(&mut s, "page.scale", json!({"preset": "arch_1_4"}));
    if let Some(kind) = kind {
        run(&mut s, "sheet.set_cell", json!({"page": 1, "cell": "DrawingScaleType", "formula": kind.to_string()}));
    }
    near("the page is drawn at its scale", units_per_inch(doc(&s), 1), 48.0);
    s
}

fn drop_at_middle(s: &mut Session, master: &str) -> u32 {
    let made = id_of(&run(s, "shape.drop", json!({"master": master, "page": 1, "x": 5.0, "y": 4.0, "snap": false})));
    check_session(s).unwrap();
    made
}

/// The type of each page that is drawn at a scale of its own is not 0.
#[track_caller]
fn assert_typed(what: &str, d: &Document) {
    for page in d.pages.iter() {
        if (units_per_inch(d, page.id) - 1.0).abs() > 1.0e-9 {
            assert!(page_cell(d, page.id, "DrawingScaleType").is_some_and(|kind| kind > 0.0), "{what}: page {} has a scale and no type", page.id);
        }
    }
}

// ---- the drop --------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_rectangle_dropped_on_a_page_of_type_0_keeps_its_drawing_units_and_on_one_of_type_1_its_size_on_paper() {
    let mut none = architectural(Some(0));
    let id = drop_at_middle(&mut none, "rectangle");
    let d = doc(&none);
    assert_eq!((num(d, id, "Width"), num(d, id, "Height"), num(d, id, "DropOnPageScale")), (1.5, 1.0, 1.0));
    assert_eq!((num(d, id, "PinX"), num(d, id, "PinY")), (240.0, 192.0), "the place is the pointer's on the page as it is drawn");
    let mut typed = architectural(None);
    let id = drop_at_middle(&mut typed, "rectangle");
    let d = doc(&typed);
    for (cell, want) in [("Width", 72.0), ("Height", 48.0), ("DropOnPageScale", 48.0)] {
        near(cell, num(d, id, cell), want);
    }
}

/// A page that holds no type at all, as a new page of DiaCraft and a drawing it opened from another program's file did, goes by its two scale cells.
#[test]
fn a_page_with_no_type_goes_by_its_scale_cells() {
    let mut s = blank_session();
    for (cell, value) in [("PageScale", "0.25 in"), ("DrawingScale", "1 ft")] {
        run(&mut s, "sheet.set_cell", json!({"page": 1, "cell": cell, "formula": value}));
    }
    assert_eq!(page_cell(doc(&s), 1, "DrawingScaleType"), None);
    let id = drop_at_middle(&mut s, "rectangle");
    near("DropOnPageScale", num(doc(&s), id, "DropOnPageScale"), 48.0);
    near("Width", num(doc(&s), id, "Width"), 72.0);
}

/// A shape of a page of type 0 made into a master (read): the master holds the page's two scale cells and its type 0, so it has no scale to a drop either. Dropped back on that page it has
/// the size it was made at, and the factor the shape held.
#[test]
fn a_master_made_on_a_page_of_type_0_comes_back_at_its_size_and_with_its_factor() {
    let mut s = architectural(None);
    let id = drop_at_middle(&mut s, "rectangle");
    run(&mut s, "shape.resize", json!({"id": id, "x": 4.0, "y": 3.5, "width": 2.0, "height": 1.0}));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "cell": "DrawingScaleType", "formula": "0"}));
    let made = run(&mut s, "master.from_shapes", json!({"stencil": "document", "page": 1, "shapes": [id], "name": "Wall piece"}));
    let master = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    let held = &doc(&s).master(master).unwrap().sheet;
    let cell = |name: &str| held.cell(name).and_then(|c| c.value.as_ref()).and_then(Value::number);
    assert_eq!([cell("PageScale"), cell("DrawingScale"), cell("DrawingScaleType")], [Some(0.25), Some(12.0), Some(0.0)]);
    let params = json!({"master": "Wall piece", "stencil": "document", "page": 1, "x": 8.0, "y": 6.0, "snap": false});
    let back = id_of(&run(&mut s, "shape.drop", params));
    check_session(&s).unwrap();
    for (name, want) in [("Width", 96.0), ("Height", 48.0), ("DropOnPageScale", 48.0)] {
        near(name, num(doc(&s), back, name), want);
    }
}

#[test]
fn the_structures_and_the_ghost_follow_the_type_as_a_drop_does() {
    for (kind, factor) in [(Some(0), 1.0), (None, 48.0)] {
        for master in ["bpmn.pool", "xfunc.swimlane"] {
            let spec = find_master(master).unwrap_or_else(|| panic!("no master {master}"));
            let mut s = architectural(kind);
            let id = drop_at_middle(&mut s, master);
            near(&format!("{master}, type {kind:?}: Width"), num(doc(&s), id, "Width"), spec.width * factor);
            near(&format!("{master}, type {kind:?}: Height"), num(doc(&s), id, "Height"), spec.height * factor);
            // The headings of the frame and of its lists are measured as the lanes are: those of a drop on a page with no scale, times the factor.
            let mut plain = blank_session();
            drop_at_middle(&mut plain, master);
            let (headings, unscaled) = (heading_heights(doc(&s)), heading_heights(doc(&plain)));
            assert!(headings.len() > 1 && headings.len() == unscaled.len(), "{master}: {headings:?}, {unscaled:?}");
            for (got, want) in headings.iter().zip(&unscaled) {
                near(&format!("{master}, type {kind:?}: a heading"), *got, want * factor);
            }
        }
        for master in ["bpmn.pool", "rectangle"] {
            let spec = find_master(master).unwrap();
            let mut s = architectural(kind);
            let ghost = drop_preview(doc(&s), 1, DropMaster::Stock(spec), (5.0, 4.0)).expect("a preview");
            let id = drop_at_middle(&mut s, master);
            near(&format!("the ghost of {master}, type {kind:?}: width"), ghost.width() * 48.0, num(doc(&s), id, "Width"));
            near(&format!("the ghost of {master}, type {kind:?}: height"), ghost.height() * 48.0, num(doc(&s), id, "Height"));
        }
    }
}

#[test]
fn the_shape_autoconnect_adds_follows_the_type() {
    for (kind, factor) in [(Some(0), 1.0), (None, 48.0)] {
        let mut s = architectural(kind);
        let from = drop_at_middle(&mut s, "rectangle");
        let added = id_of(&run(&mut s, "connector.autoconnect", json!({"from": from, "direction": "right", "master": "ellipse"})));
        near(&format!("type {kind:?}"), num(doc(&s), added, "DropOnPageScale"), factor);
    }
}

/// A master made of a group of drawn shapes holds the size and place of each as plain numbers: a drop beyond the range of eight carries them with the group, so the group looks on the paper
/// as it did.
#[test]
fn a_master_of_a_group_of_drawn_shapes_keeps_its_look_on_the_paper() {
    let mut s = blank_session();
    let draw = |s: &mut Session, tool: &str, from: [f64; 2], to: [f64; 2]| {
        id_of(&run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": [from, to]})))
    };
    let (a, b) = (draw(&mut s, "rectangle", [2.0, 4.0], [4.0, 5.0]), draw(&mut s, "rectangle", [5.0, 4.0], [7.0, 5.0]));
    let line = draw(&mut s, "line", [4.0, 4.5], [5.0, 4.5]);
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b, line]})));
    run(&mut s, "master.from_shapes", json!({"stencil": "document", "page": 1, "shapes": [group], "name": "Drawn pair"}));
    let page = id_of(&run(&mut s, "page.add", json!({})));
    run(&mut s, "page.scale", json!({"page": page, "preset": "arch_1_4"}));
    let params = json!({"master": "Drawn pair", "stencil": "document", "page": page, "x": 5.0, "y": 4.0, "snap": false});
    let dropped = id_of(&run(&mut s, "shape.drop", params));
    check_session(&s).unwrap();
    let d = doc(&s);
    near("the group's Width", number_on(d, page, dropped, "Width"), 240.0);
    near("the group's Height", number_on(d, page, dropped, "Height"), 48.0);
    let members: Vec<u32> = d.shape(&d.find_shape(Owner::Page(page), dropped).unwrap()).unwrap().children.iter().map(|member| member.id).collect();
    assert_eq!(members.len(), 3);
    for (member, (x, width, height)) in members.into_iter().zip([(48.0, 96.0, 48.0), (192.0, 96.0, 48.0), (120.0, 48.0, 0.0)]) {
        for (cell, want) in [("PinX", x), ("PinY", 24.0), ("Width", width), ("Height", height)] {
            near(&format!("member {member}: {cell}"), number_on(d, page, member, cell), want);
        }
    }
}

// ---- every way a page gets a scale --------------------------------------------------------------------------------------------------------

#[test]
fn every_scale_a_page_is_given_writes_its_type() {
    let mut s = blank_session();
    let presets: Vec<String> =
        run(&mut s, "page.presets", json!({}))["scales"].as_array().unwrap().iter().map(|scale| scale["id"].as_str().unwrap().to_owned()).collect();
    assert!(presets.len() > 20, "{presets:?}");
    let mut kinds = BTreeSet::new();
    for preset in presets {
        run(&mut s, "page.scale", json!({ "preset": preset }));
        assert_typed(&preset, doc(&s));
        // No scale asked of a page that has none changes nothing, so such a page holds no type: its two scale cells say 1 to 1.
        kinds.insert(page_cell(doc(&s), 1, "DrawingScaleType").unwrap_or(0.0).to_string());
    }
    run(&mut s, "page.scale", json!({"paper": 1.0, "drawing": 50.0}));
    assert_eq!(page_cell(doc(&s), 1, "DrawingScaleType"), Some(3.0), "a custom scale");
    kinds.insert("3".into());
    assert_eq!(kinds.into_iter().collect::<Vec<_>>(), ["0", "1", "2", "3", "4", "5"]);
    // A page like it, a copy of it and the background it is given have its scale and its type.
    run(&mut s, "page.add", json!({"like": 1}));
    run(&mut s, "page.duplicate", json!({"id": 1}));
    assert_eq!(doc(&s).pages.len(), 3);
    for page in doc(&s).pages.iter() {
        near("the scale", units_per_inch(doc(&s), page.id), 50.0);
    }
    assert_typed("the pages made like it", doc(&s));
}

#[test]
fn every_template_with_a_scale_says_its_type() {
    let mut s = Session::isolated();
    let templates: Vec<String> =
        run(&mut s, "template.list", json!({}))["templates"].as_array().unwrap().iter().map(|t| t["id"].as_str().unwrap().to_owned()).collect();
    let mut scaled = 0;
    for template in templates {
        for units in ["metric", "us"] {
            let mut s = Session::isolated();
            run(&mut s, "file.new", json!({"template": template, "units": units}));
            assert_typed(&format!("{template}, {units}"), doc(&s));
            scaled += usize::from((units_per_inch(doc(&s), 1) - 1.0).abs() > 1.0e-9);
        }
    }
    assert!(scaled > 10, "the templates with a scale are among them: {scaled}");
}

// ---- the files ----------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_drop_after_a_save_and_a_reopen_follows_the_type_as_before() {
    for (kind, factor) in [(Some(0), 1.0), (None, 48.0)] {
        for file in ["a.vsdx", "a.odg", "a.diacraft"] {
            let mut s = architectural(kind);
            drop_at_middle(&mut s, "ellipse");
            let dir = Dir::new();
            let path = dir.path(file);
            run(&mut s, "file.save_as", json!({ "path": path }));
            let mut back = Session::isolated();
            run(&mut back, "file.open", json!({ "path": path }));
            assert_eq!(page_cell(doc(&back), 1, "DrawingScaleType"), Some(kind.map_or(1.0, f64::from)), "{file}");
            let id = drop_at_middle(&mut back, "rectangle");
            near(&format!("{file}, type {kind:?}"), num(doc(&back), id, "DropOnPageScale"), factor);
            near(&format!("{file}, type {kind:?}: Width"), num(doc(&back), id, "Width"), 1.5 * factor);
        }
    }
}

/// A drawing that says a scale of 1 to 50: an `.odg` of another program in its settings, a `.drawio` of DiaCraft's in its page scale and its mark.
#[test]
fn a_scale_read_from_a_file_with_no_type_is_a_custom_one_and_a_drop_follows_it() {
    let settings = r#"<?xml version="1.0" encoding="UTF-8"?><office:document-settings xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:config="urn:oasis:names:tc:opendocument:xmlns:config:1.0" office:version="1.3"><office:settings><config:config-item-set config:name="ooo:configuration-settings"><config:config-item config:name="ScaleNumerator" config:type="int">1</config:config-item><config:config-item config:name="ScaleDenominator" config:type="int">50</config:config-item></config:config-item-set></office:settings></office:document-settings>"#;
    let odg = Drawing::new().page(&rect("A", (2.0, 3.0, 4.0, 2.0), "a")).file("settings.xml", settings.as_bytes()).bytes();
    let drawio = r#"<mxGraphModel pageWidth="850" pageHeight="1100" pageScale="50" diacraftScaled="1"><root><mxCell id="0"/><mxCell id="1" parent="0"/><mxCell id="2" value="a" style="rounded=0;" vertex="1" parent="1"><mxGeometry x="40" y="40" width="120" height="60" as="geometry"/></mxCell></root></mxGraphModel>"#;
    for (file, bytes) in [("a.odg", odg), ("a.drawio", drawio.as_bytes().to_vec())] {
        let dir = Dir::new();
        let path = dir.path(file);
        std::fs::write(&path, bytes).unwrap();
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({ "path": path }));
        // The pages of an .odg are numbered from 0.
        let page = doc(&s).pages.get(0).unwrap().id;
        near(file, units_per_inch(doc(&s), page), 50.0);
        assert_eq!(page_cell(doc(&s), page, "DrawingScaleType"), Some(3.0), "{file}: a custom scale");
        let id = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": page, "x": 3.0, "y": 3.0, "snap": false})));
        near(&format!("{file}: DropOnPageScale"), number_on(doc(&s), page, id, "DropOnPageScale"), 50.0);
        let answer: Json = run(&mut s, "page.setup", json!({ "page": page }));
        assert_eq!(answer["scale"]["family"], "custom", "{file}");
    }
}
