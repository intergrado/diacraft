//! A cell of another page's own sheet is kept and shown as `Pages[Plan]!ThePage!PageWidth`: as a person or a program enters it, through a rename of the page, in what a command
//! writes of itself and in a new file. A file that holds the short form opens as it is, and a save into it leaves the cell no edit wrote. The same holds for a call on that sheet and for a
//! master's, for a page's name in quotes and for a blank outside ASCII between two parts of a formula.
//!
//! A shape of the formula's own page named through `ThePage!` is kept as `Sheet.5!Width`, which what changes or copies the shape follows.

use diacraft_doc::{Document, FormulaSlot};
use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, cell, shape_with};
use serde_json::{Value, json};

use crate::draw::change_shape::change_shape_ids::now_of;
use crate::draw::page::page_readers::full;
use crate::support::odg_build::{Dir, open_bytes_in};
use crate::{blank_session, check_session, run, snapshot};

const SHORT: &str = "Pages[Plan]!PageWidth";
const FULL: &str = "Pages[Plan]!ThePage!PageWidth";

/// A new drawing with a second page called Plan, 20 in wide, and a rectangle on the first. → the session and the rectangle.
fn with_a_plan() -> (Session, u32) {
    let mut s = blank_session();
    let plan = run(&mut s, "page.add", json!({"name": "Plan"}))["id"].clone();
    run(&mut s, "sheet.set_cell", json!({"page": plan, "cell": "PageWidth", "formula": "20 in"}));
    let id = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 2.0}))["id"].as_u64().unwrap();
    (s, u32::try_from(id).unwrap())
}

/// A file of two pages, the second called Plan and 11 in wide, whose shape 11 of the first has its width and its height by the short form.
fn short_file() -> Vec<u8> {
    let by_plan = |name: &str| format!(r#"<Cell N="{name}" V="11" U="IN" F="{SHORT}"/>"#);
    let shape = shape_with(11, " Type=\"Shape\"", &format!("{}{}{}", cell("PinX", "1"), by_plan("Width"), by_plan("Height")));
    let plan = PageSpec::new(2, "Plan").sheet(&cell("PageWidth", "11"));
    VsdxBuilder::new().page(PageSpec::new(1, "Page-1").shapes(&shape)).page(plan).build()
}

/// The formulas of the width and the height of the first shape of the first page of `doc`.
fn sizes(doc: &Document) -> [String; 2] {
    let shape = doc.pages.get(0).unwrap().shapes.get(0).unwrap();
    ["Width", "Height"].map(|name| match &shape.sheet.cell(name).unwrap().formula {
        FormulaSlot::Local(formula) => formula.source.to_string(),
        other => panic!("no formula of its own: {other:?}"),
    })
}

fn saved(dir: &Dir, name: &str) -> [String; 2] {
    sizes(&diacraft_vsdx::read(&dir.read(name), &diacraft_vsdx::Limits::default()).unwrap_or_else(|e| panic!("{e}")).0)
}

#[test]
fn a_formula_entered_with_a_cell_of_a_pages_own_sheet_is_kept_and_shown_in_full() {
    let (mut s, id) = with_a_plan();
    let before = snapshot(&s);
    let done = run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Width", "formula": format!("={SHORT}*0.1")}));
    assert_eq!((&done["formula"], &done["value"], &done["error"]), (&json!(format!("{FULL}*0.1")), &json!(2.0), &Value::Null));
    assert_eq!(full(&mut s, 1, id, "Width")["formula"], json!(format!("{FULL}*0.1")));
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    // The same text once more is what the cell holds.
    let again = run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Width", "formula": format!("{SHORT}*0.1")}));
    assert_eq!((&again["changed"], snapshot(&s).undo_steps), (&json!(false), before.undo_steps + 1));
    // The cell follows the page's own, and a page a person renames is shown by the name of its tab and kept by its universal name.
    run(&mut s, "sheet.set_cell", json!({"page": 2, "cell": "PageWidth", "formula": "30 in"}));
    assert_eq!(full(&mut s, 1, id, "Width")["value"], json!(3.0));
    run(&mut s, "page.rename", json!({"id": 2, "name": "Ground floor"}));
    let renamed = full(&mut s, 1, id, "Width");
    assert_eq!((&renamed["formula"], &renamed["value"]), (&json!("Pages[Ground floor]!ThePage!PageWidth*0.1"), &json!(3.0)));
    assert_eq!((&renamed["formula_u"], &renamed["error"]), (&json!(format!("{FULL}*0.1")), &Value::Null));
    check_session(&s).unwrap();
    for _ in 0..3 {
        run(&mut s, "edit.undo", json!({}));
    }
    assert!(snapshot(&s).document == before.document, "three undos give back the drawing");
}

#[test]
fn a_call_of_many_writes_and_a_field_name_the_cell_in_full_and_a_shape_of_the_page_stands() {
    let (mut s, id) = with_a_plan();
    let there = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 2, "x": 4.0, "y": 2.0}))["id"].as_u64().unwrap();
    let of_a_shape = format!("Pages[Plan]!Sheet.{there}!Width");
    let writes = json!([{"cell": "Width", "formula": SHORT}, {"cell": "Height", "formula": of_a_shape}, {"cell": "PinX", "formula": "Pages[Nowhere]!PageWidth"}]);
    let done = run(&mut s, "sheet.set_cells", json!({"page": 1, "id": id, "writes": writes}));
    let kept: Vec<&Value> = done["results"].as_array().unwrap().iter().map(|one| &one["formula"]).collect();
    assert_eq!(kept, [&json!(FULL), &json!(of_a_shape), &json!("Pages[Nowhere]!ThePage!PageWidth")]);
    let field = run(&mut s, "text.insert_field", json!({"id": id, "category": "custom", "formula": SHORT}));
    assert_eq!(field["formula"], json!(FULL));
    check_session(&s).unwrap();
}

#[test]
fn a_call_on_a_page_a_masters_cell_a_quoted_page_name_and_a_wide_blank_are_kept_as_every_program_reads_them() {
    let (mut s, id) = with_a_plan();
    for (name, width) in [("Bob's plan", "30 in"), ("2024", "40 in"), ("Bob's [1]", "50 in")] {
        let page = run(&mut s, "page.add", json!({"name": name}))["id"].clone();
        run(&mut s, "sheet.set_cell", json!({"page": page, "cell": "PageWidth", "formula": width}));
    }
    let (number, master) = s.document().unwrap().masters.get(0).map(|master| (master.id, master.name_u.clone().unwrap())).unwrap();
    run(&mut s, "sheet.set_cell", json!({"master": number, "cell": "PageWidth", "formula": "6 in", "force": true}));
    let before = snapshot(&s);
    for (typed, kept, value) in [
        ("Pages['Bob''s plan']!PageWidth*0.1".to_owned(), "Pages[Bob's plan]!ThePage!PageWidth*0.1".to_owned(), Some(3.0)),
        ("Pages['2024']!ThePage!PageWidth*0.1".to_owned(), "Pages[2024]!ThePage!PageWidth*0.1".to_owned(), Some(4.0)),
        (
            "1 in+\u{a0}Pages[Plan]!ThePage!PageWidth\u{3000}*\u{2003}0.1".to_owned(),
            "1 in+ Pages[Plan]!ThePage!PageWidth * 0.1".to_owned(),
            Some(3.0),
        ),
        ("LEN(Pages[Plan]!PAGENAME())*1 in".to_owned(), "LEN(Pages[Plan]!ThePage!PAGENAME())*1 in".to_owned(), Some(4.0)),
        (format!("Masters[{master}]!PageWidth"), format!("Masters[{master}]!ThePage!PageWidth"), Some(6.0)),
        // The brackets hold no `]`, and no page has the universal name 7.
        ("Pages['Bob''s [1]']!PageWidth*0.1".to_owned(), "Pages['Bob''s [1]']!ThePage!PageWidth*0.1".to_owned(), Some(5.0)),
        ("Pages['7']!PageWidth".to_owned(), "Pages['7']!ThePage!PageWidth".to_owned(), None),
    ] {
        let done = run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Width", "formula": typed}));
        assert_eq!((&done["formula"], done["error"].is_null()), (&json!(kept), value.is_some()), "{typed}: {done}");
        if let Some(value) = value {
            assert!((done["value"].as_f64().unwrap() - value).abs() < 1e-9, "{typed}: {done}");
        }
        assert_eq!(full(&mut s, 1, id, "Width")["formula"], json!(kept), "{typed}");
        // The text kept is its own form: the same again is no step.
        let steps = snapshot(&s).undo_steps;
        let again = run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Width", "formula": kept}));
        assert_eq!((&again["changed"], snapshot(&s).undo_steps), (&json!(false), steps), "{typed}");
    }
    let field =
        run(&mut s, "text.insert_field", json!({"id": id, "category": "custom", "formula": "Pages['Bob''s plan']!PAGENAME()&\u{a0}\"\u{a0}x\""}));
    assert_eq!(field["formula"], json!("Pages[Bob's plan]!ThePage!PAGENAME()& \"\u{a0}x\""), "a text keeps its blanks");
    check_session(&s).unwrap();
    for _ in 0..8 {
        run(&mut s, "edit.undo", json!({}));
    }
    assert!(snapshot(&s).document == before.document, "an undo for each gives back the drawing");
}

#[test]
fn a_page_copied_with_its_background_sizes_the_copy_in_full_whichever_form_the_background_has() {
    let size = |doc: &Document, page: u32| {
        let sheet = &doc.page(page).unwrap().sheet;
        ["PageWidth", "PageHeight"].map(|name| match &sheet.cell(name).unwrap().formula {
            FormulaSlot::Local(formula) => formula.source.to_string(),
            other => panic!("no formula of its own: {other:?}"),
        })
    };
    for own_sheet in ["", "ThePage!"] {
        let mut s = blank_session();
        let back = run(&mut s, "page.add", json!({"background": true}))["id"].as_u64().unwrap();
        run(&mut s, "page.background", json!({"background": back, "page": 1}));
        let back = u32::try_from(back).unwrap();
        // As a file holds it: an entry would be named in full.
        s.edit("a file's own formulas", |doc| {
            for name in ["PageWidth", "PageHeight"] {
                let edit = diacraft_doc::CellEdit::Cell(diacraft_doc::Cell::with_formula(&format!("Pages[Page-1]!{own_sheet}{name}"), None));
                doc.write_cell(
                    &diacraft_doc::SheetRef::Page(back),
                    &diacraft_doc::CellAddr::direct(name),
                    edit,
                    diacraft_doc::WriteOrigin::AutomationForce,
                )
                .unwrap();
            }
            Ok(())
        })
        .unwrap();
        let copy = u32::try_from(run(&mut s, "page.duplicate", json!({"id": 1}))["id"].as_u64().unwrap()).unwrap();
        let doc = s.document().unwrap();
        let behind = doc.page(copy).unwrap().back_page.unwrap();
        assert_ne!(behind, back, "{own_sheet}: the copy has a background of its own");
        assert_eq!(size(doc, behind), ["PageWidth", "PageHeight"].map(|name| format!("Pages[{copy}]!ThePage!{name}")));
        assert_eq!(size(doc, back), ["PageWidth", "PageHeight"].map(|name| format!("Pages[Page-1]!{own_sheet}{name}")), "the source stands");
        check_session(&s).unwrap();
    }
}

#[test]
fn a_file_with_the_short_form_opens_as_it_is_and_a_save_into_it_writes_in_full_only_what_was_entered() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "short.vsdx", &short_file());
    let read = full(&mut s, 1, 11, "Width");
    assert_eq!((&read["formula"], &read["value"], &read["error"]), (&json!(SHORT), &json!(11.0), &Value::Null));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": 11, "cell": "PinX", "formula": "2 in"}));
    run(&mut s, "file.save", json!({}));
    assert_eq!(saved(&dir, "short.vsdx"), [SHORT, SHORT]);
    // The width follows its page: a new value, and the formula of the file.
    run(&mut s, "sheet.set_cell", json!({"page": 2, "cell": "PageWidth", "formula": "12 in"}));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": 11, "cell": "Height", "formula": format!("{SHORT}*2")}));
    let out = run(&mut s, "file.save", json!({}));
    assert_eq!(saved(&dir, "short.vsdx"), [SHORT.to_owned(), format!("{FULL}*2")]);
    assert_eq!(out["checked"]["classes"], json!([]), "{out}");
    assert_eq!(full(&mut s, 1, 11, "Width")["value"], json!(12.0));
}

#[test]
fn a_new_file_of_another_type_names_the_cell_in_full_and_the_check_after_the_save_finds_no_difference() {
    let dir = Dir::new();
    // The same type under another name is the drawing's file as it is.
    let mut s = open_bytes_in(&dir, "short.vsdx", &short_file());
    run(&mut s, "file.save_as", json!({"path": dir.path("same.vsdx")}));
    assert_eq!(saved(&dir, "same.vsdx"), [SHORT, SHORT]);
    for name in ["other.vstx", "other.vsdm"] {
        let mut s = open_bytes_in(&dir, "short.vsdx", &short_file());
        let out = run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        assert_eq!(saved(&dir, name), [FULL, FULL], "{name}");
        assert_eq!(out["checked"]["classes"], json!([]), "{name}: {out}");
        // The open drawing keeps the formula it was read with: a save makes no drawing of a VSDX file another. A save into the new file, with no edit and after one, leaves the full form there.
        for edited in [false, true] {
            if edited {
                run(&mut s, "sheet.set_cell", json!({"page": 1, "id": 11, "cell": "PinX", "formula": "2 in"}));
            }
            let width = full(&mut s, 1, 11, "Width");
            assert_eq!((&width["formula"], &width["value"]), (&json!(SHORT), &json!(11.0)), "{name}, edited: {edited}");
            let out = run(&mut s, "file.save", json!({}));
            assert_eq!(saved(&dir, name), [FULL, FULL], "{name}, edited: {edited}");
            assert_eq!(out["checked"]["classes"], json!([]), "{name}, edited: {edited}: {out}");
        }
        let mut again = open_bytes_in(&dir, &format!("again-{name}"), &dir.read(name));
        assert_eq!(full(&mut again, 1, 11, "Width")["formula"], json!(FULL), "{name}: opened again");
    }
    // Through a `.diacraft` file: the unchanged drawing comes back as its file had it, and an edited one is written in full.
    for (edit, want) in [(false, SHORT), (true, FULL)] {
        let mut s = open_bytes_in(&dir, "short.vsdx", &short_file());
        if edit {
            run(&mut s, "sheet.set_cell", json!({"page": 1, "id": 11, "cell": "PinX", "formula": "2 in"}));
        }
        run(&mut s, "file.save_as", json!({"path": dir.path("via.diacraft")}));
        let out = run(&mut s, "file.save_as", json!({"path": dir.path("back.vsdx")}));
        assert_eq!(saved(&dir, "back.vsdx"), [want, want], "edited: {edit}");
        assert_eq!(out["checked"]["classes"], json!([]), "edited: {edit}: {out}");
    }
}

/// The first page with a rectangle 3 in wide called Left Door, and an ellipse beside it. → the session and the two.
fn with_a_door() -> (Session, u32, u32) {
    let mut s = blank_session();
    let put = |s: &mut Session, master: &str, x: f64| {
        let id = run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": 2.0}))["id"].as_u64().unwrap();
        u32::try_from(id).unwrap()
    };
    let (door, id) = (put(&mut s, "rectangle", 2.0), put(&mut s, "ellipse", 6.0));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": door, "cell": "Width", "formula": "3 in"}));
    run(&mut s, "shape.rename", json!({"page": 1, "id": door, "name": "Left Door"}));
    (s, door, id)
}

#[test]
fn a_shape_of_the_page_named_through_the_page_is_kept_by_its_id_alone() {
    let (mut s, door, id) = with_a_door();
    let before = snapshot(&s);
    let by_id = format!("Sheet.{door}!Width*2");
    let ways = [format!("ThePage!Sheet.{door}!Width*2"), "ThePage!'Left Door'!Width*2".to_owned(), "=thepage!Left Door!Width*2".to_owned()];
    for (n, typed) in ways.iter().enumerate() {
        let done = run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Height", "formula": typed}));
        assert_eq!((&done["formula"], &done["value"], &done["error"]), (&json!(by_id), &json!(6.0), &Value::Null), "{typed}");
        assert_eq!((&done["changed"], snapshot(&s).undo_steps), (&json!(n == 0), before.undo_steps + 1), "{typed}: the same formula in other words");
    }
    // The page's own sheet names it too, and a field; a cell of the page, a call of the page and a name that finds no shape stay.
    let writes = json!([
        {"page": 1, "cell": "XRulerOrigin", "formula": format!("ThePage!Sheet.{door}!Width")},
        {"page": 1, "id": id, "cell": "Width", "formula": "ThePage!PageWidth/ThePage!SHAPESONPAGE()"},
        {"page": 1, "id": id, "cell": "PinX", "formula": "ThePage!'Right Door'!Width"},
    ]);
    let done = run(&mut s, "sheet.set_cells", json!({"writes": writes}));
    let kept: Vec<&Value> = done["results"].as_array().unwrap().iter().map(|one| &one["formula"]).collect();
    let sheet_of_the_page = format!("Sheet.{door}!Width");
    assert_eq!(kept, [&json!(sheet_of_the_page), &json!("ThePage!PageWidth/ThePage!SHAPESONPAGE()"), &json!("ThePage!'Right Door'!Width")]);
    let field = run(&mut s, "text.insert_field", json!({"id": id, "category": "custom", "formula": "ThePage!'Left Door'!Width"}));
    assert_eq!(field["formula"], json!(sheet_of_the_page));
    check_session(&s).unwrap();
    for _ in 0..3 {
        run(&mut s, "edit.undo", json!({}));
    }
    assert!(snapshot(&s).document == before.document, "three undos give back the drawing");
}

#[test]
fn a_formula_entered_through_the_page_follows_a_changed_shape_and_a_copy() {
    let (mut s, door, id) = with_a_door();
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Height", "formula": format!("ThePage!Sheet.{door}!Width")}));
    let changed = now_of(&run(&mut s, "shape.change", json!({"ids": [door], "master": "ellipse"})), door);
    assert_eq!(full(&mut s, 1, id, "Height")["formula"], json!(format!("Sheet.{changed}!Width")));
    let copies: Vec<u32> = {
        let made = run(&mut s, "shape.duplicate", json!({"page": 1, "ids": [changed, id]}));
        made["ids"].as_array().unwrap_or_else(|| panic!("{made}")).iter().map(|one| u32::try_from(one.as_u64().unwrap()).unwrap()).collect()
    };
    let [door_copy, copy] = copies.as_slice() else { panic!("two copies: {copies:?}") };
    assert_eq!(full(&mut s, 1, *copy, "Height")["formula"], json!(format!("Sheet.{door_copy}!Width")));
    check_session(&s).unwrap();
}

#[test]
fn a_masters_formula_and_a_files_keep_the_page_they_are_read_on() {
    // The shape of a master names a shape of whatever page an instance is on.
    let (mut s, door, id) = with_a_door();
    let doc = s.document().unwrap();
    let master = doc.shape(&doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap()).unwrap().master.unwrap();
    let inside = doc.master(master).unwrap().shapes.get(0).unwrap().id;
    let typed = format!("ThePage!Sheet.{door}!Width");
    let done = run(&mut s, "sheet.set_cell", json!({"master": master, "id": inside, "cell": "Height", "formula": typed, "force": true}));
    assert_eq!(done["formula"], json!(typed));
    // A file that names a shape so opens and is saved as it is.
    let dir = Dir::new();
    let of_the_page = |name: &str| format!(r#"<Cell N="{name}" V="2" U="IN" F="ThePage!Sheet.11!Width"/>"#);
    let shapes =
        [shape_with(11, " Type=\"Shape\"", &cell("Width", "2")), shape_with(12, " Type=\"Shape\"", &(of_the_page("Width") + &of_the_page("Height")))];
    let bytes = VsdxBuilder::new().page(PageSpec::new(1, "Page-1").shapes(&shapes.concat())).build();
    let mut s = open_bytes_in(&dir, "page.vsdx", &bytes);
    let read = full(&mut s, 1, 12, "Width");
    assert_eq!((&read["formula"], &read["value"], &read["error"]), (&json!("ThePage!Sheet.11!Width"), &json!(2.0), &Value::Null));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": 11, "cell": "Width", "formula": "4 in"}));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": 12, "cell": "Height", "formula": "ThePage!Sheet.11!Width*2"}));
    run(&mut s, "file.save", json!({}));
    let back = diacraft_vsdx::read(&dir.read("page.vsdx"), &diacraft_vsdx::Limits::default()).unwrap_or_else(|e| panic!("{e}")).0;
    let second = back.pages.get(0).unwrap().shapes.get(1).unwrap();
    let says = |name: &str| match &second.sheet.cell(name).unwrap().formula {
        FormulaSlot::Local(formula) => formula.source.to_string(),
        other => panic!("no formula of its own: {other:?}"),
    };
    assert_eq!([says("Width"), says("Height")], ["ThePage!Sheet.11!Width", "Sheet.11!Width*2"]);
}
