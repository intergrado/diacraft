//! A page in a formula has the name of its tab where a person types and reads it, and its universal name in the formula the drawing keeps. So a rename of
//! the page changes what the sheet shows and neither the formula nor its value, and a name typed is the page whose tab has it, also when it was the first name of another page.

use diacraft_doc::{Document, FormulaSlot, Owner};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run, snapshot};

/// A new drawing of the pages `Page-1`, 5 in wide, and `Page-2`, 7 in wide, and a rectangle on the first. → the session and the rectangle.
fn two_pages() -> (Session, u32) {
    let mut s = blank_session();
    run(&mut s, "page.add", json!({}));
    for (page, width) in [(1, "5 in"), (2, "7 in")] {
        run(&mut s, "sheet.set_cell", json!({"page": page, "cell": "PageWidth", "formula": width}));
    }
    let id = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0}))["id"].as_u64().unwrap();
    (s, u32::try_from(id).unwrap())
}

fn rename(s: &mut Session, page: u32, name: &str) {
    run(s, "page.rename", json!({"id": page, "name": name}));
}

fn page_called(s: &Session, tab: &str) -> u32 {
    s.document().unwrap().pages.iter().find(|page| &*page.name == tab).unwrap_or_else(|| panic!("no tab {tab}")).id
}

/// Adds a page `width` wide with the universal name `universal`, whose tab says `tab`.
fn add_page(s: &mut Session, universal: &str, tab: &str, width: &str, background: bool) {
    let page = u32::try_from(run(s, "page.add", json!({"name": universal, "background": background}))["id"].as_u64().unwrap()).unwrap();
    run(s, "sheet.set_cell", json!({"page": page, "cell": "PageWidth", "formula": width}));
    rename(s, page, tab);
}

/// Enters `formula` in the height of the shape `id` of the page whose tab says `tab`.
fn enter(s: &mut Session, tab: &str, id: u32, formula: &str) -> Value {
    let page = page_called(s, tab);
    run(s, "sheet.set_cell", json!({"page": page, "id": id, "cell": "Height", "formula": formula}))
}

/// The height of the shape `id` of the page whose tab says `tab`: the formula shown, the one the model holds, the value (an `.odg` holds lengths in centimetres) and the error.
fn height(s: &mut Session, tab: &str, id: u32) -> (String, String, Value, Value) {
    let page = page_called(s, tab);
    let read = run(s, "sheet.cell", json!({"page": page, "id": id, "cell": "Height"}));
    let value = read["value"].as_f64().map(|inches| (inches * 1e4).round() / 1e4);
    (read["formula"].as_str().unwrap().to_owned(), kept(s.document().unwrap(), page, id), json!(value), read["error"].clone())
}

/// The formula the drawing holds in the height of a shape.
fn kept(doc: &Document, page: u32, id: u32) -> String {
    match &doc.shape(&doc.find_shape(Owner::Page(page), id).unwrap()).unwrap().sheet.cell("Height").unwrap().formula {
        FormulaSlot::Local(formula) => formula.source.to_string(),
        other => panic!("no formula of its own: {other:?}"),
    }
}

/// What [`height`] gives for a page `width` in wide that is shown as `shown` and kept as `kept`.
fn reads(shown: &str, kept: &str, width: f64) -> (String, String, Value, Value) {
    (format!("Pages[{shown}]!ThePage!PageWidth"), format!("Pages[{kept}]!ThePage!PageWidth"), json!(width), Value::Null)
}

/// `check` on the drawing, and on the drawing of a file of each type that it was saved as.
fn here_and_in_each_type(s: &mut Session, check: &dyn Fn(&mut Session, &str)) {
    check(s, "the drawing");
    let dir = Dir::new();
    for name in ["a.vsdx", "a.odg", "a.diacraft"] {
        run(s, "file.save_as", json!({"path": dir.path(name)}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": dir.path(name)}));
        check(&mut again, name);
        check_session(&again).unwrap();
    }
}

#[test]
fn a_name_typed_is_the_page_whose_tab_has_it_and_not_the_page_that_had_it_first() {
    let (mut s, id) = two_pages();
    rename(&mut s, 1, "Intro");
    rename(&mut s, 2, "Page-1");
    let done = enter(&mut s, "Intro", id, "Pages[Page-1]!PageWidth");
    assert_eq!((&done["formula"], &done["value"]), (&json!("Pages[Page-1]!ThePage!PageWidth"), &json!(7.0)), "page 2, 7 in wide: {done}");
    here_and_in_each_type(&mut s, &|s, name| {
        assert_eq!(height(s, "Intro", id), reads("Page-1", "Page-2", 7.0), "{name}");
        // The cell follows the page that was meant.
        let page = page_called(s, "Page-1");
        run(s, "sheet.set_cell", json!({"page": page, "cell": "PageWidth", "formula": "9 in"}));
        assert_eq!(height(s, "Intro", id), reads("Page-1", "Page-2", 9.0), "{name}");
        run(s, "edit.undo", json!({}));
        // The page that had the name first is named by its tab.
        let other = enter(s, "Intro", id, "Pages[Intro]!PageWidth");
        assert_eq!((&other["formula"], &other["value"]), (&json!("Pages[Intro]!ThePage!PageWidth"), &json!(5.0)), "{name}");
        assert_eq!(height(s, "Intro", id), reads("Intro", "Page-1", 5.0), "{name}");
        run(s, "edit.undo", json!({}));
    });
}

/// The reading: a page renamed in its tab is named so by the formula shown, without quotes, and the value and the formula kept stay.
#[test]
fn a_page_renamed_is_shown_by_its_new_name_and_the_formula_kept_and_the_value_stay() {
    let (mut s, id) = two_pages();
    enter(&mut s, "Page-1", id, "Pages[Page-2]!ThePage!PageWidth");
    let before = snapshot(&s);
    rename(&mut s, 2, "Bob's plan");
    assert_eq!(height(&mut s, "Page-1", id), reads("Bob's plan", "Page-2", 7.0));
    // The rename is one step, and it alone changes what is shown.
    run(&mut s, "edit.undo", json!({}));
    assert!(snapshot(&s).document == before.document);
    assert_eq!(height(&mut s, "Page-1", id), reads("Page-2", "Page-2", 7.0), "after Undo");
    run(&mut s, "edit.redo", json!({}));
    here_and_in_each_type(&mut s, &|s, name| {
        assert_eq!(height(s, "Page-1", id), reads("Bob's plan", "Page-2", 7.0), "{name}");
        let page = page_called(s, "Page-1");
        let read = run(s, "sheet.cell", json!({"page": page, "id": id, "cell": "Height"}));
        assert_eq!(read["formula_u"], json!("Pages[Page-2]!ThePage!PageWidth"), "{name}: a program reads both");
        let lines = run(s, "sheet.read", json!({"page": page, "id": id}))["lines"].to_string();
        assert!(lines.contains("Pages[Bob's plan]!ThePage!PageWidth") && !lines.contains("Pages[Page-2]"), "{name}: {lines}");
    });
    rename(&mut s, 2, "Page-2");
    here_and_in_each_type(&mut s, &|s, name| assert_eq!(height(s, "Page-1", id), reads("Page-2", "Page-2", 7.0), "{name}: renamed back"));
}

#[test]
fn a_formula_typed_with_the_name_of_a_tab_goes_on_naming_the_page_through_the_next_rename() {
    let (mut s, id) = two_pages();
    rename(&mut s, 2, "Ground floor");
    enter(&mut s, "Page-1", id, "Pages[Ground floor]!PageWidth");
    here_and_in_each_type(&mut s, &|s, name| {
        assert_eq!(height(s, "Page-1", id), reads("Ground floor", "Page-2", 7.0), "{name}");
        // The text shown, entered again, is what the cell holds.
        let steps = snapshot(s).undo_steps;
        for same in ["Pages[Ground floor]!ThePage!PageWidth", "Pages['Ground floor']!PageWidth", "Pages[Page-2]!PageWidth"] {
            let again = enter(s, "Page-1", id, same);
            assert_eq!((&again["changed"], snapshot(s).undo_steps), (&json!(false), steps), "{name}: {same}");
        }
    });
    rename(&mut s, 2, "First floor");
    here_and_in_each_type(&mut s, &|s, name| assert_eq!(height(s, "Page-1", id), reads("First floor", "Page-2", 7.0), "{name}"));
    // Pages numbered for their places are renamed too.
    rename(&mut s, 2, "Page-2");
    run(&mut s, "page.move", json!({"id": 2, "to": 0, "renumber": true}));
    assert_eq!(height(&mut s, "Page-2", id), reads("Page-1", "Page-2", 7.0));
}

#[test]
fn quotes_digits_letter_case_and_backgrounds_follow_the_tab() {
    let (mut s, id) = two_pages();
    for (n, (universal, tab, background)) in [
        ("2024", "Last year", false),
        ("Plan", "2024", false),
        ("Old", "Bob's [1]", false),
        ("Site", "007", false),
        ("Lower", "roof", false),
        ("Upper", "Attic", false),
        ("Behind", "Backdrop", true),
    ]
    .into_iter()
    .enumerate()
    {
        add_page(&mut s, universal, tab, &format!("{} in", 10 + n), background);
    }
    // No command gives two pages names that differ in letter case alone, and a file may.
    let attic = page_called(&s, "Attic");
    s.edit("a name of a file", |doc| {
        doc.rename_page(attic, "ROOF").unwrap();
        Ok(())
    })
    .unwrap();
    for (typed, shown, held, width) in [
        ("Pages[2024]", "Pages[2024]", "Pages[Plan]", 11.0),
        ("Pages['2024']", "Pages[2024]", "Pages[Plan]", 11.0),
        ("Pages[Plan]", "Pages[2024]", "Pages[Plan]", 11.0),
        ("Pages[ Last year ]", "Pages[Last year]", "Pages[2024]", 10.0),
        ("Pages['Bob''s [1]']", "Pages['Bob''s [1]']", "Pages[Old]", 12.0),
        ("pages[Old]", "pages['Bob''s [1]']", "pages[Old]", 12.0),
        ("Pages[007]", "Pages['007']", "Pages[Site]", 13.0),
        ("Pages['007']", "Pages['007']", "Pages[Site]", 13.0),
        ("Pages[roof]", "Pages[roof]", "Pages[Lower]", 14.0),
        ("Pages[ROOF]", "Pages[ROOF]", "Pages[Upper]", 15.0),
        ("Pages[Backdrop]", "Pages[Backdrop]", "Pages[Behind]", 16.0),
    ] {
        let done = enter(&mut s, "Page-1", id, &format!("{typed}!ThePage!PageWidth"));
        assert_eq!(done["value"], json!(width), "{typed}: {done}");
        let whole = |page: &str| format!("{page}!ThePage!PageWidth");
        assert_eq!(height(&mut s, "Page-1", id), (whole(shown), whole(held), json!(width), Value::Null), "{typed}");
        let again = enter(&mut s, "Page-1", id, &whole(shown));
        assert_eq!(again["changed"], json!(false), "{typed}: what is shown, typed, is what the cell holds");
    }
    check_session(&s).unwrap();
}

#[test]
fn what_names_no_page_of_the_drawing_stays_as_it_was_typed() {
    let (mut s, id) = two_pages();
    rename(&mut s, 2, "Ground floor");
    let master = s.document().unwrap().masters.get(0).unwrap().name_u.clone().unwrap();
    for typed in [
        "Pages[Nowhere]!ThePage!PageWidth".to_owned(),
        // The names of tabs alone: a name is compared as it is written.
        "Pages[GROUND FLOOR]!ThePage!PageWidth".to_owned(),
        "Pages[7]!ThePage!PageWidth".to_owned(),
        "Masters[Ground floor]!ThePage!PageWidth".to_owned(),
        format!("Masters[{master}]!ThePage!PageWidth"),
        "LEN(\"Pages[Page-2]\")*1 in".to_owned(),
    ] {
        let done = enter(&mut s, "Page-1", id, &typed);
        assert_eq!(done["formula"], json!(typed));
        let read = height(&mut s, "Page-1", id);
        assert_eq!((&read.0, &read.1), (&typed, &typed));
    }
    check_session(&s).unwrap();
}

/// A dry run, the fields of a text, the Shape Data and the alt text find and show a page as a cell does.
#[test]
fn a_dry_run_a_field_shape_data_and_alt_text_find_and_show_a_page_by_its_tab() {
    let (mut s, id) = two_pages();
    rename(&mut s, 1, "Intro");
    rename(&mut s, 2, "Page-1");
    let (typed, held) = ("Pages[Page-1]!ThePage!PageWidth", "Pages[Page-2]!ThePage!PageWidth");
    let dry = run(&mut s, "sheet.evaluate", json!({"page": 1, "id": id, "cell": "Height", "formula": format!("={typed}")}));
    assert_eq!((&dry["value"], &dry["error"]), (&json!(7.0), &Value::Null), "{dry}");
    let fault = run(&mut s, "sheet.evaluate", json!({"page": 1, "id": id, "formula": "Pages[Page-1]!ThePage!PageWidth+"}));
    assert_eq!(fault["parse_error"]["offset"], json!("Pages[Page-1]!ThePage!PageWidth+".len()), "the place in the text typed: {fault}");
    for command in ["text.field_sample", "text.insert_field"] {
        let field = run(&mut s, command, json!({"id": id, "page": 1, "category": "custom", "formula": typed, "format": "0.0"}));
        assert_eq!((&field["formula"], &field["shown"]), (&json!(typed), &json!("7.0")), "{command}: {field}");
    }
    let row = run(&mut s, "sheet.cell", json!({"page": 1, "id": id, "cell": "Fields.Value"}));
    assert_eq!((&row["formula"], &row["formula_u"]), (&json!(typed), &json!(held)), "{row}");
    let refused = s.execute("text.insert_field", &json!({"id": id, "page": 1, "category": "custom", "formula": "Pages[Page-1]!Sheet.99!Width"}));
    let words = refused.unwrap_err().to_string();
    assert!(words.contains("Pages[Page-1]!Sheet.99!Width gives"), "{words}");

    run(&mut s, "shapedata.define", json!({"page": 1, "id": id, "fields": [{"label": "Size", "name": "Size", "type": "number"}]}));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "Prop.Size.Value", "formula": typed}));
    let listed = run(&mut s, "shapedata.list", json!({"page": 1, "id": id}));
    assert_eq!(listed["fields"][0]["formula"], json!(typed), "{listed}");
    let several = run(&mut s, "shapedata.list", json!({"page": 1, "ids": [id]}));
    assert_eq!(several["fields"][0]["formula"], json!(typed), "{several}");

    run(&mut s, "shape.alt_text", json!({"page": 1, "id": id, "title": "Plan"}));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": "User.visAltText.Value", "formula": "=Pages[Page-1]!PAGENAME()"}));
    let alt = run(&mut s, "shape.alt_text", json!({"page": 1, "id": id}));
    assert_eq!((&alt["title"], &alt["title_formula"]), (&json!("Page-1"), &json!("Pages[Page-1]!ThePage!PAGENAME()")), "{alt}");
    check_session(&s).unwrap();
}

/// The background of a copied page is sized by formulas that name the copy by a universal name of digits.
#[test]
fn the_formulas_of_a_copied_background_show_the_tab_of_the_page_they_are_sized_by() {
    let mut s = blank_session();
    let back = run(&mut s, "page.add", json!({"background": true}))["id"].clone();
    run(&mut s, "page.background", json!({"background": back, "page": 1}));
    for cell in ["PageWidth", "PageHeight"] {
        run(&mut s, "sheet.set_cell", json!({"page": back, "cell": cell, "formula": format!("Pages[Page-1]!{cell}")}));
    }
    let copy = run(&mut s, "page.duplicate", json!({"id": 1}))["id"].clone();
    let behind = s.document().unwrap().page(u32::try_from(copy.as_u64().unwrap()).unwrap()).unwrap().back_page.unwrap();
    let name = s.document().unwrap().page(u32::try_from(copy.as_u64().unwrap()).unwrap()).unwrap().name.to_string();
    let read = run(&mut s, "sheet.cell", json!({"page": behind, "cell": "PageWidth"}));
    assert_eq!(read["formula"], json!(format!("Pages[{name}]!ThePage!PageWidth")), "{read}");
    assert_eq!(read["formula_u"], json!(format!("Pages[{copy}]!ThePage!PageWidth")), "{read}");
}

/// Counted: the elements of the drawing's lists that a call of `writes` formulas reads, each naming a page by its tab, in a drawing of `pages` pages.
fn reads_of_a_step(pages: u32, writes: u32) -> u64 {
    let (mut s, id) = two_pages();
    s.edit("pages", |doc| {
        for n in 3..=pages {
            let page = doc.add_page(None).unwrap();
            doc.rename_page(page, &format!("Tab {n}")).unwrap();
        }
        Ok(())
    })
    .unwrap();
    // The same few pages are named however many the drawing has.
    let tab = |n: u32| format!("Tab {}", 3 + n % 50);
    let writes_of: Vec<Value> = (0..writes)
        .map(|n| json!({"cell": if n % 2 == 0 { "Width" } else { "Height" }, "formula": format!("Pages[{}]!PageWidth", tab(n))}))
        .collect();
    diacraft_doc::work::reset();
    let done = run(&mut s, "sheet.set_cells", json!({"page": 1, "id": id, "writes": writes_of}));
    let reads = diacraft_doc::work::list_reads();
    // What the first cell holds after the call is what the last write but one gave it.
    assert_eq!(done["results"][0]["formula"], json!(format!("Pages[{}]!ThePage!PageWidth", tab(writes - 2))));
    reads
}

/// The names of the pages are listed for a call and not for each formula that names a page: more pages cost a call of many formulas what they cost a call of few.
#[test]
fn a_step_of_many_formulas_does_not_list_the_pages_for_each() {
    let more_pages = |writes: u32| reads_of_a_step(600, writes) - reads_of_a_step(100, writes);
    let (few, many) = (more_pages(100), more_pages(4_096));
    eprintln!("500 more pages cost 100 formulas {few} reads, and 4096 formulas {many}");
    assert!(many < few + 4 * 500, "500 more pages cost 100 formulas {few} reads, and 4096 formulas {many}");
}
