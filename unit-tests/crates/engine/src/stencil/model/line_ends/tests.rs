//! The filled diamond and what a connector that uses it does (DD18).

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, FormulaSlot, Master, Owner, Resolver, SheetRef};
use diacraft_mxfile::Diamond;
use diacraft_render::{Renderer, View};

use crate::Session;
use crate::draw;
use crate::stencil::line_ends::filled_diamond_of;
use crate::stencil::*;

/// The height of the diamond's alignment box, `h`.
const H: f64 = 0.05;

/// A connector master of the tests: a solid line whose begin is the filled diamond, as UML composition's will be.
static COMPOSITION_MORE: More = More { dress: None, hidden: false, brings: &["line-end.filled-diamond"] };

static COMPOSITION: MasterSpec = MasterSpec {
    id: "t.composition",
    name: "Test Composition",
    width: 2.0,
    height: 0.0,
    identity: (200, 30),
    outline: Outline::Connector(ConnectorLook::plain(LineEnd::Master { id: "line-end.filled-diamond", name: "Filled Diamond" }, LineEnd::None)),
    points: &[],
    more: &COMPOSITION_MORE,
};

fn diamond() -> &'static MasterSpec {
    find_any("line-end.filled-diamond").expect("the filled diamond is a built-in master")
}

/// The diamond built into a blank document: the document and the master.
fn built() -> (Document, Master) {
    built_of(diamond())
}

/// The master `spec` built into a blank document.
fn built_of(spec: &MasterSpec) -> (Document, Master) {
    let mut doc = Document::new_blank();
    let id = ensure_master(&mut doc, spec).unwrap();
    let master = (**doc.master(id).unwrap()).clone();
    (doc, master)
}

/// A copy of `master` with the square box of the earlier release: `old_guid`, one height wide, its pin on its right edge, and the vertices at `points`.
fn square_master(master: &Master, old_guid: &str, points: &[(f64, f64)]) -> Master {
    let mut old = master.clone();
    old.raw = diacraft_doc::RawAttrs::from_pairs(old.raw.iter().map(|(name, value)| (name, if name == "BaseID" { old_guid } else { value })));
    let top = old.shapes.get_mut(0).expect("one master shape");
    let sheet = Arc::make_mut(&mut Arc::make_mut(top).sheet);
    for (name, value) in [("Width", H), ("Height", H), ("LocPinX", H), ("LocPinY", H / 2.0)] {
        let cell = sheet.cells.get_mut(&diacraft_doc::CellName::new(name)).unwrap_or_else(|| panic!("no {name}"));
        cell.formula = FormulaSlot::Absent;
        cell.value = Some(diacraft_doc::Value::number9(value));
    }
    let section = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Geometry").map(Arc::make_mut).expect("one Geometry section");
    for (at, (x, y)) in points.iter().enumerate() {
        let row = Arc::make_mut(section.rows.get_mut(at).expect("a vertex row"));
        for (name, value) in [("X", *x), ("Y", *y)] {
            let cell = row.cells.get_mut(&diacraft_doc::CellName::new(name)).unwrap_or_else(|| panic!("no {name}"));
            cell.formula = FormulaSlot::Absent;
            cell.value = Some(diacraft_doc::Value::number9(value));
        }
    }
    old
}

/// The square master of the earlier release: the long diamond's last row first, from the tip to the back.
fn old_long_points() -> Vec<(f64, f64)> {
    vec![(H, H / 2.0), (-9.0 * H, 5.5 * H), (-19.0 * H, H / 2.0), (-9.0 * H, -4.5 * H), (H, H / 2.0)]
}

/// The square master of the earlier release: the short diamond's vertices from the tip to the back.
fn old_short_points() -> Vec<(f64, f64)> {
    vec![(H, H / 2.0), (H - 10.0 / 3.0 * H, 13.0 / 6.0 * H), (H - 20.0 / 3.0 * H, H / 2.0), (H - 10.0 / 3.0 * H, -7.0 / 6.0 * H), (H, H / 2.0)]
}

/// What a cell of the master's shape holds: the number, and the formula text when it has one.
fn cell_of(master: &Master, name: &str) -> (Option<f64>, Option<String>) {
    let shape = master.shapes.get(0).unwrap();
    let cell = shape.sheet.cell(name).unwrap_or_else(|| panic!("the master's shape holds no {name}"));
    (cell.value.as_ref().and_then(|v| v.number()), cell.formula.text().map(str::to_owned))
}

#[test]
fn the_filled_diamond_is_a_hidden_line_end_master_of_series_22_that_is_in_no_stencil() {
    let spec = diamond();
    assert_eq!((spec.id, spec.name), ("line-end.filled-diamond", "Filled Diamond"));
    assert!(spec.is_hidden(), "A master that people see only as a line end");
    assert_eq!(spec.guid(), "{D1AC0016-0000-4000-8000-000000000083}");
    assert!(
        all_masters().all(|m| m.id != spec.id) && find_master("Filled Diamond").is_none(),
        "in no stencil, so no listing, search or drop finds it"
    );
    assert!(!spec.is_connector() && spec.point_count() == 0, "a figure drawn at the end of a line has no connection point of its own");
    // The master reaches a drawing as a hidden master.
    let (_, master) = built();
    assert_eq!((master.name.as_deref(), master.name_u.as_deref()), (Some("Filled Diamond"), Some("Filled Diamond")));
    assert_eq!(master.raw.get("Hidden"), Some("1"));
    assert_eq!(master.raw.get("BaseID"), Some("{D1AC0016-0000-4000-8000-000000000083}"), "the BaseID is the fixed identity");
    assert_eq!(master.unique_id.as_deref(), Some(spec.unique_id().as_str()), "and the UniqueID is the one of its own");
}

#[test]
fn the_filled_diamond_is_a_line_end_pattern_pointing_right_with_its_pin_on_its_tip() {
    let (doc, master) = built();
    // A master is a line end when its `PatternFlags` holds 2; no other bit says upright or scaled.
    assert_eq!(master.pattern_flags, Some(2));
    // An alignment box `20 h` long and `h` high, its pin at the middle of its right edge.
    let long = H * 20.0;
    let ((width, _), (height, _)) = (cell_of(&master, "Width"), cell_of(&master, "Height"));
    assert_eq!((width, height), (Some(long), Some(H)), "Width is 20 heights and Height one");
    assert_eq!(cell_of(&master, "LocPinX"), (Some(long), Some("Width".to_owned())), "the pin is on the right edge");
    assert_eq!(cell_of(&master, "LocPinY"), (Some(H / 2.0), Some("Height*0.5".to_owned())), "and halfway up it");
    // One closed filled section that draws no outline: a diamond pointing right, its tip on the pin, its back 20 h behind the tip, its sides 10 h behind and 5 h across.
    let shape = master.shapes.get(0).unwrap();
    let geometry: Vec<_> = shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").collect();
    assert_eq!(geometry.len(), 1, "one section");
    let section = geometry[0];
    let flag = |name: &str| section.cells.get(&diacraft_doc::CellName::new(name)).and_then(|c| c.value.as_ref()).and_then(|v| v.number());
    assert_eq!((flag("NoFill"), flag("NoLine"), flag("NoShow")), (Some(0.0), Some(1.0), Some(0.0)), "filled, and no outline");
    let rows: Vec<(String, f64, f64)> = section
        .rows
        .iter()
        .map(|r| {
            let at = |c: &str| r.cells.get(&diacraft_doc::CellName::new(c)).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap();
            (r.row_type.as_deref().unwrap().to_owned(), at("X"), at("Y"))
        })
        .collect();
    let want = [
        ("MoveTo", long, H / 2.0),
        ("LineTo", long / 2.0, 5.5 * H),
        ("LineTo", 0.0, H / 2.0),
        ("LineTo", long / 2.0, -4.5 * H),
        ("LineTo", long, H / 2.0),
    ];
    assert_eq!(rows.len(), want.len());
    for ((kind, x, y), (want_kind, want_x, want_y)) in rows.iter().zip(want) {
        assert!(
            kind == want_kind && (x - want_x).abs() < 1e-9 && (y - want_y).abs() < 1e-9,
            "{kind} ({x}, {y}) against {want_kind} ({want_x}, {want_y})"
        );
    }
    // The tip is the pin, and the figure is twice as long as it is wide.
    let (tip_x, tip_y) = (rows[0].1, rows[0].2);
    assert!((tip_x - long).abs() < 1e-9 && (tip_y - H / 2.0).abs() < 1e-9);
    let (back, up, down) = (rows[2].1, rows[1].2, rows[3].2);
    assert!(((tip_x - back) / (up - down) - 2.0).abs() < 1e-9, "20 h long and 10 h across");
    // The vertices are formulas of the box, so that the figure follows any size the master is given.
    let formula = |row: usize, name: &str| {
        let cell = section.rows[row].cells.get(&diacraft_doc::CellName::new(name)).unwrap();
        match &cell.formula {
            FormulaSlot::Local(f) => Some(f.source.to_string()),
            _ => None,
        }
    };
    assert_eq!(formula(1, "X").as_deref(), Some("Width*0.5"));
    assert_eq!(formula(2, "X"), None, "the back is the box's left edge");
    assert_eq!(formula(1, "Y").as_deref(), Some("Height*5.5"));
    // The master is in the document it was built into, once.
    assert_eq!(doc.masters.len(), 1);
}

/// The square box of an older drawing and the long box of DiaCraft's own draw the same picture from the pin, and a master of the old identity is still known as the diamond.
#[test]
fn the_old_square_diamond_masters_and_the_long_ones_draw_the_same_picture_and_are_still_recognized() {
    let cases = [
        (diamond(), "{D1AC0016-0000-4000-8000-000000000001}", old_long_points(), Diamond::Long),
        (
            find_any("line-end.short-filled-diamond").expect("the short diamond"),
            "{D1AC0016-0000-4000-8000-000000000002}",
            old_short_points(),
            Diamond::Short,
        ),
    ];
    for (spec, old_guid, old_points, which) in cases {
        let (_, now) = built_of(spec);
        assert_ne!(spec.guid().as_str(), old_guid, "{}: the master has another identity", spec.id);
        assert_eq!(now.raw.get("BaseID"), Some(spec.guid().as_str()), "{}: the master writes its identity", spec.id);
        let old = square_master(&now, old_guid, &old_points);
        let (old_picture, now_picture) = (
            super::picture(&old).expect("the old square master draws a filled outline"),
            super::picture(&now).expect("the master draws a filled outline"),
        );
        assert!(super::same_picture(&old_picture, &now_picture), "{}: the two pictures differ: {old_picture:?} against {now_picture:?}", spec.id);
        assert_eq!(builtin_of_master(&old).map(|built| built.id), Some(spec.id), "{}: the old identity is the master", spec.id);
        assert_eq!(filled_diamond_of(&old), Some(which), "{}: the old master is known as the diamond", spec.id);
    }
}

/// The writer reads the picture of the end of every connector, so a master of a file with very many rows is not read, and is not the filled diamond.
#[test]
fn a_master_with_far_more_rows_than_the_diamond_has_is_not_read_as_the_filled_diamond() {
    let (_, mut master) = built();
    assert_eq!(filled_diamond_of(&master), Some(Diamond::Long), "the master DiaCraft makes is the diamond");
    let top = master.shapes.get_mut(0).unwrap();
    let sheet = Arc::make_mut(&mut Arc::make_mut(top).sheet);
    let section = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Geometry").map(Arc::make_mut).unwrap();
    let mut gone = (**section.rows.last().unwrap()).clone();
    gone.del = true;
    section.rows.extend(std::iter::repeat_n(Arc::new(gone), 100));
    assert_eq!(filled_diamond_of(&master), None, "a hundred more rows, although none of them draws");
}

#[test]
fn only_the_hidden_line_ends_hold_a_pattern_flag_and_every_other_master_holds_none() {
    // A master is a line end only when its flags say so; a drawing that holds a master of the catalogue must not find a stencil figure used as a line end.
    // A master its family declares a pattern holds that pattern's flag (the garden tiles and the pattern stencils, held by its family's tests).
    for spec in all_masters() {
        let mut doc = Document::new_blank();
        let id = ensure_master(&mut doc, spec).unwrap();
        let flags = doc.master(id).unwrap().pattern_flags.unwrap_or(0);
        assert_eq!(flags & 2, 0, "{}: no line-end bit", spec.id);
        if spec.pattern().is_none() {
            assert_eq!(flags, 0, "{}: no flag", spec.id);
        }
    }
    for spec in line_ends::MASTERS.iter() {
        let mut doc = Document::new_blank();
        let id = ensure_master(&mut doc, spec).unwrap();
        assert_eq!(doc.master(id).unwrap().pattern_flags, Some(2), "{}: a line end", spec.id);
    }
}

#[test]
fn a_connector_whose_begin_names_the_filled_diamond_brings_the_master_into_the_document_and_saves_it_as_a_line_end_pattern() {
    // Dropping the connector copies the diamond in first (a master it brings), and the connector's begin names it by `USE`.
    let mut doc = Document::new_blank();
    let id = ensure_master(&mut doc, &COMPOSITION).unwrap();
    let names: Vec<&str> = doc.masters.iter().filter_map(|m| m.name.as_deref()).collect();
    assert_eq!(names, ["Filled Diamond", "Test Composition"], "the line end comes first");
    assert_eq!(doc.master(id).unwrap().pattern_flags, Some(0));
    let begin = doc.master(id).unwrap().shapes.get(0).unwrap().sheet.cell("BeginArrow").unwrap().clone();
    assert_eq!(begin.formula.text(), Some("USE(\"Filled Diamond\")"));
    assert_eq!(begin.value.as_ref().and_then(|v| v.number()), Some(254.0), "the cell holds the custom end's number");
    assert_eq!(ensure_master(&mut doc, &COMPOSITION).unwrap(), id, "found again, and the diamond is not brought twice");
    assert_eq!(doc.masters.len(), 2);
    // Saved as a drawing file, the diamond's master row says it is a line end (`PatternFlags` 2) and is hidden, and a file read again holds the same.
    let bytes = diacraft_vsdx::write(&doc, None).unwrap();
    let (back, _) = diacraft_vsdx::read(&bytes, &diacraft_vsdx::Limits::default()).unwrap();
    let find = |name: &str| back.masters.iter().find(|m| m.name.as_deref() == Some(name)).unwrap_or_else(|| panic!("the file holds {name}"));
    assert_eq!(find("Filled Diamond").pattern_flags, Some(2), "a line end pattern");
    assert_eq!(find("Filled Diamond").raw.get("Hidden"), Some("1"));
    assert_eq!(find("Test Composition").pattern_flags, Some(0));
    let again = find("Test Composition").shapes.get(0).unwrap().sheet.cell("BeginArrow").unwrap().formula.text().map(str::to_owned);
    assert_eq!(again.as_deref(), Some("USE(\"Filled Diamond\")"), "the connector still names the line end");
}

#[test]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a place on the page at 200 pixels to the inch is not negative and fits usize"
)]
fn a_dropped_connector_draws_the_filled_diamond_at_its_begin_pointing_out_of_the_line() {
    // The composition and V18 together, as the engine puts them: the connector is dropped, and its begin shows a diamond 20 box heights long (0.2 inch at the blank
    // document's weight of 0.01 inch), 0.1 inch across, whose tip is the begin point. A plain line there is 0.01 inch wide.
    let mut doc = Document::new_blank();
    let page = doc.pages.get(0).unwrap().id;
    let info = draw::drop_shape(&mut doc, page, &COMPOSITION, 3.0, 4.0).unwrap();
    draw::set_connector_style(&mut doc, page, &[info.id], draw::StyleChoice::Straight).unwrap();
    let at = SheetRef::Shape(doc.find_shape(Owner::Page(page), info.id).unwrap());
    let res = Resolver::new(&doc);
    let cell = |name: &str| {
        res.resolve(&at, &CellAddr::direct(name)).and_then(|r| r.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).unwrap()
    };
    let (bx, by, ex) = (cell("BeginX"), cell("BeginY"), cell("EndX"));
    let weight = cell("LineWeight");
    drop(res);
    let along = if ex > bx { 1.0 } else { -1.0 };
    let (ppi, height) = (200.0, doc.page(page).unwrap().sheet.cell("PageHeight").and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap());
    let view = View::fit_page(&doc, page, ppi).unwrap();
    let mut renderer = Renderer::new();
    renderer.set_paper(Some(diacraft_color::Rgba::WHITE));
    let frame = renderer.render(&doc, page, &view);
    assert!(frame.skipped.is_empty(), "{:?}", frame.skipped);
    let dark = |x: f64, y: f64| {
        let (col, row) = ((x * ppi) as usize, ((height - y) * ppi) as usize);
        let i = (row * frame.width as usize + col) * 4;
        let p = &frame.rgba_premul[i..i + 4];
        p[3] > 128 && u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2]) < 300
    };
    // The box is as tall as the weight: 20 weights (0.2 inch) long, 10 across; the half height 0.1 inch from the tip is 0.05.
    assert!((weight - 0.01).abs() < 1e-9, "the connector takes the blank document's weight of 0.01 inch: {weight}");
    let near = 0.1;
    assert!(
        dark(bx + along * near, by + 0.04) && dark(bx + along * near, by - 0.04),
        "the diamond is 0.08 inch across 0.1 inch from its tip: more than the line is"
    );
    assert!(!dark(bx + along * near, by + 0.07), "and not 0.14");
    assert!(!dark(bx - along * 0.03, by), "nothing before the begin point: the tip is on it");
}

#[test]
fn a_dropped_connector_with_the_filled_diamond_is_saved_as_an_odg_with_the_diamonds_marker_and_reads_back_with_its_use() {
    // The engine's copy of a new connector for an `.odg` keeps the `USE` of its custom end (it holds the end as a constant of the number otherwise), so that the writer knows the master
    // by its name and writes the diamond's marker, and a file read again still draws the line from its master and not as number 4.
    use crate::stencil::flowchart_tests::{Dir, render as render_session, run};
    let mut doc = Document::new_blank();
    let page = doc.pages.get(0).unwrap().id;
    draw::drop_shape(&mut doc, page, &COMPOSITION, 3.0, 4.0).unwrap();
    let mut session = Session::new();
    session.replace_document("test", doc).unwrap();
    let before = render_session(&session);
    assert!(before.skipped.is_empty(), "{:?}", before.skipped);
    let dir = Dir::new();
    let path = dir.path("composition.odg");
    run(&mut session, "file.save_as", serde_json::json!({ "path": path }));
    let bytes = std::fs::read(&path).unwrap();
    let package = diacraft_odg::package::Package::read(&bytes, &diacraft_odg::Limits::default()).unwrap();
    let part = |name: &str| String::from_utf8(package.part(name).unwrap_or_else(|| panic!("no part {name}")).to_vec()).unwrap();
    let (content, styles) = (part("content.xml"), part("styles.xml"));
    assert!(content.contains("draw:marker-start=\"DiaCraft_20_end_20_254\""), "the begin names the diamond's marker: {content}");
    assert!(!content.contains("draw:marker-end="), "and the end has none: {content}");
    assert!(styles.contains("svg:d=\"M 500 0 L 1000 1000 L 500 2000 L 0 1000 Z\""), "the diamond is in office:styles: {styles}");
    let mut again = Session::new();
    run(&mut again, "file.open", serde_json::json!({ "path": path }));
    let reopened = again.document().unwrap();
    let own = reopened
        .pages
        .get(0)
        .unwrap()
        .shapes
        .iter()
        .find_map(|s| s.sheet.cell("BeginArrow").cloned())
        .expect("the connector holds its own BeginArrow after a save and a reopen");
    assert_eq!(own.formula.text(), Some("USE(\"Filled Diamond\")"));
    assert_eq!(own.value.as_ref().and_then(|v| v.number()), Some(254.0));
    assert!(
        reopened.masters.iter().any(|m| m.name.as_deref() == Some("Filled Diamond") && m.pattern_flags == Some(2)),
        "the master is in the file as a line end"
    );
    let after = render_session(&again);
    assert!(after.skipped.iter().all(|s| s.kind != diacraft_render::SkipKind::CustomLineEnd), "drawn from its master: {:?}", after.skipped);
}

/// `DIACRAFT_CUSTOM_ENDS_ODG=/absolute/path.odg cargo nextest run ... the_odg_of_a_dropped_composition` writes the `.odg` of a connector with the diamond at its begin, 3 points heavy, to look at in
/// another program (what the marker draws there is the thing to see).
#[test]
fn the_odg_of_a_dropped_composition_can_be_written_to_look_at() {
    use crate::stencil::flowchart_tests::{Dir, run};
    let mut doc = Document::new_blank();
    let page = doc.pages.get(0).unwrap().id;
    let info = draw::drop_shape(&mut doc, page, &COMPOSITION, 3.0, 4.0).unwrap();
    let mut session = Session::new();
    session.replace_document("test", doc).unwrap();
    run(&mut session, "shape.format", serde_json::json!({ "ids": [info.id], "weight": 3.0 }));
    let dir = Dir::new();
    let path = dir.path("composition.odg");
    run(&mut session, "file.save_as", serde_json::json!({ "path": path }));
    assert!(std::fs::metadata(&path).unwrap().len() > 0);
    if let Ok(out) = std::env::var("DIACRAFT_CUSTOM_ENDS_ODG") {
        std::fs::copy(&path, out).unwrap();
    }
}

/// A UML composition of 3 inches on a 3 pt half-clear line: the diamond's tip is at its begin, its back `20` weights behind it, and the shaft stops there.
#[test]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a place on the page at 200 pixels to the inch is not negative and fits usize"
)]
fn a_uml_composition_of_3_inches_with_a_3_point_half_clear_line_stops_its_shaft_at_the_back_of_the_diamond() {
    use crate::stencil::flowchart_tests::{blank, run};
    let mut session = blank();
    let spec = find_master("uml-class.composition").expect("the UML composition master");
    let stencil = stencil_of_guid(spec.guid().as_str()).expect("the stencil holding the UML composition master");
    let made = run(
        &mut session,
        "connector.add",
        serde_json::json!({
            "page": 1,
            "from": {"x": 1.0, "y": 4.0},
            "to": {"x": 4.0, "y": 4.0},
            "stencil": stencil,
            "master": "uml-class.composition",
        }),
    );
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    run(&mut session, "connector.style", serde_json::json!({"ids": [id], "style": "straight"}));
    run(
        &mut session,
        "shape.format",
        serde_json::json!({
            "page": 1,
            "ids": [id],
            "line": "#000000",
            "weight": 3.0,
            "line_transparency": 50.0,
            "begin_arrow_size": 2,
        }),
    );
    let doc = session.document().unwrap();
    let page = 1;
    let height = doc.page(page).unwrap().sheet.cell("PageHeight").and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap();
    let ppi = 200.0;
    let view = View::fit_page(doc, page, ppi).unwrap();
    let mut renderer = Renderer::new();
    renderer.set_paper(Some(diacraft_color::Rgba::WHITE));
    let frame = renderer.render(doc, page, &view);
    assert!(frame.skipped.is_empty(), "{:?}", frame.skipped);
    let light = |x: f64, y: f64| {
        let (col, row) = ((x * ppi) as usize, ((height - y) * ppi) as usize);
        let at = (row * frame.width as usize + col) * 4;
        frame.rgba_premul[at]
    };
    let weight = 3.0 / 72.0;
    let back = 1.0 + 20.0 * weight;
    for inside in [1.25, 1.5] {
        let grey = light(inside, 4.0);
        assert!(
            (110..=146).contains(&grey),
            "at x {inside}, inside the diamond and before its back at {back}: one half-clear layer, not the shaft under it: {grey}"
        );
    }
    let behind = light(back + 0.15, 4.0);
    assert!((110..=146).contains(&behind), "the shaft behind the diamond at {}: {behind}", back + 0.15);
}

/// The short filled diamond: a line-end master of its own, the same figure a third the size in a box as long as it, known as itself.
#[test]
fn the_short_filled_diamond_is_a_hidden_line_end_a_third_as_long_and_is_known_as_the_short_one() {
    let spec = find_any("line-end.short-filled-diamond").expect("a built-in master");
    assert_eq!((spec.name, spec.guid().as_str()), ("Short Filled Diamond", "{D1AC0016-0000-4000-8000-000000000084}"));
    assert!(spec.is_hidden() && find_master("Short Filled Diamond").is_none(), "in no stencil, as the long one is");
    let mut doc = Document::new_blank();
    let id = ensure_master(&mut doc, spec).unwrap();
    let master = (**doc.master(id).unwrap()).clone();
    assert_eq!((master.pattern_flags, master.raw.get("Hidden")), (Some(2), Some("1")));
    let ((width, _), (height, _)) = (cell_of(&master, "Width"), cell_of(&master, "Height"));
    let short = H * (20.0 / 3.0);
    assert!(
        width.is_some_and(|width| (width - short).abs() < 1e-9) && height.is_some_and(|height| (height - H).abs() < 1e-9),
        "Width is 20 / 3 heights and Height one: {width:?} by {height:?}"
    );
    let (pin_x, pin_x_formula) = cell_of(&master, "LocPinX");
    assert!(pin_x.is_some_and(|pin| (pin - short).abs() < 1e-9) && pin_x_formula.as_deref() == Some("Width"), "the pin is on the right edge");
    assert_eq!(cell_of(&master, "LocPinY"), (Some(H / 2.0), Some("Height*0.5".to_owned())));
    let shape = master.shapes.get(0).unwrap();
    let section = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Geometry").unwrap();
    let rows: Vec<(String, f64, f64)> = section
        .rows
        .iter()
        .map(|r| {
            let at = |c: &str| r.cells.get(&diacraft_doc::CellName::new(c)).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap();
            (r.row_type.as_deref().unwrap().to_owned(), at("X"), at("Y"))
        })
        .collect();
    let want = [
        ("MoveTo", short, H / 2.0),
        ("LineTo", short / 2.0, 13.0 / 6.0 * H),
        ("LineTo", 0.0, H / 2.0),
        ("LineTo", short / 2.0, -7.0 / 6.0 * H),
        ("LineTo", short, H / 2.0),
    ];
    assert_eq!(rows.len(), want.len());
    for ((kind, x, y), (want_kind, want_x, want_y)) in rows.iter().zip(want) {
        assert!(
            kind == want_kind && (x - want_x).abs() < 1e-9 && (y - want_y).abs() < 1e-9,
            "{kind} ({x}, {y}) against {want_kind} ({want_x}, {want_y})"
        );
    }
    let (length, across) = (short - rows[2].1, rows[1].2 - rows[3].2);
    assert!((length - short).abs() < 1e-9 && (across - length / 2.0).abs() < 1e-9, "{length} long, {across} across");
    assert_eq!(filled_diamond_of(&master), Some(Diamond::Short));
}

/// A pattern and a line end are laid in the frame of their only top shape, whose own turn and flips do not count: none of DiaCraft's own has any, so
/// none looks other than its master's window shows it.
#[test]
fn no_pattern_and_no_line_end_of_diacrafts_own_has_a_turned_or_flipped_only_shape() {
    let of_the_stencils = all_masters().filter(|spec| spec.pattern().is_some()).chain(line_ends::MASTERS.iter()).map(|spec| {
        let mut doc = Document::new_blank();
        let id = ensure_master(&mut doc, spec).unwrap();
        (spec.id, doc, id)
    });
    let designs = crate::formatting::line_styles::END_DESIGNS.iter().map(|design| {
        let mut doc = Document::new_blank();
        let id = crate::formatting::line_styles::build::ensure_master(&mut doc, design).unwrap();
        (design.id, doc, id)
    });
    let mut checked = 0;
    for (what, doc, id) in of_the_stencils.chain(designs) {
        let resolver = Resolver::new(&doc);
        let tops = doc.master(id).unwrap().shapes.len();
        for top in (0..tops).filter(|_| tops == 1) {
            let at = SheetRef::Shape(diacraft_doc::ShapeRef::top(Owner::Master(id), u32::try_from(top).unwrap()));
            let held = |name: &str| resolver.resolve(&at, &CellAddr::direct(name)).and_then(|found| found.value.cell?.value.as_ref()?.number());
            assert!(held("Width").is_some() && held("LocPinX").is_some(), "{what}: the cells of the shape are found");
            for name in ["Angle", "FlipX", "FlipY"] {
                assert_eq!(held(name).unwrap_or(0.0), 0.0, "{what}: {name}");
            }
            checked += 1;
        }
    }
    assert!(checked > 32, "{checked} masters of one shape: the 30 designs, the two diamonds and the patterns");
}
