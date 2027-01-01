//! `page.handwriting`, the switch of the handwritten labels (and the second half of V11): what it writes
//! and answers, whose words follow it, what stays as it was, and what the files hold. Everything goes through `Session::execute` as the control channel calls it, and "handwritten"
//! is read from the words as the renderer lays them out.

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Lookup, Owner, RowKey, SectionKey, Sheet, SheetRef, Value as CellValue, WriteOrigin};
use diacraft_emf::{EmfArea, EmfOptions};
use diacraft_engine::test_support::side_document;
use diacraft_engine::{EngineError, Session};
use diacraft_render::{HANDWRITING_ROW, Limits, Renderer, SkipKind, is_handwritten};
use serde_json::{Value, json};

use crate::cmd::command_sweep::keys;
use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run, snapshot};

const COMMAND: &str = "page.handwriting";
const LABEL: &str = "Handwritten Labels";
const DOCUMENT_ROW: &str = "User.DiaCraftHandwriting";

fn switch(s: &mut Session, params: Value) -> Value {
    run(s, COMMAND, params)
}

fn refused(s: &mut Session, params: &Value) -> String {
    let before = snapshot(s);
    let words = s.execute(COMMAND, params).expect_err("the call is refused").to_string();
    let after = snapshot(s);
    assert_eq!((after.document, after.undo_steps), (before.document, before.undo_steps), "{params} changes nothing");
    words
}

/// Gives the document's sheet a `User` row `name` with `formula`, its section and itself added where it has none.
fn put_document_row(s: &mut Session, name: &str, formula: &str) {
    if doc(s).sheet.section(&SectionKey::new("User", None)).is_none() {
        run(s, "sheet.add_section", json!({"document": true, "section": "User"}));
    }
    run(s, "sheet.add_row", json!({"document": true, "section": "User", "name": name}));
    run(s, "sheet.set_cell", json!({"document": true, "cell": format!("User.{name}"), "formula": formula}));
}

/// What the row of a sheet holds, and `None` for a sheet without the row.
fn row(sheet: &Sheet) -> Option<String> {
    let user = sheet.section(&SectionKey::new("User", None))?;
    let cell = user.row(&RowKey::name(HANDWRITING_ROW))?.cells.get("Value");
    Some(cell.and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned()).unwrap_or_default())
}

/// The rows of the drawing: the document's, then each page's in the order of the pages.
fn rows(d: &Document) -> Vec<Option<String>> {
    std::iter::once(row(&d.sheet)).chain(d.pages.iter().map(|page| row(&page.sheet))).collect()
}

fn one() -> Option<String> {
    Some("1".to_owned())
}

fn zero() -> Option<String> {
    Some("0".to_owned())
}

/// Whether the words of shape `id` are drawn in the handwriting face, all of them or none.
fn by_hand(d: &Document, page: u32, id: u32) -> bool {
    let text = Renderer::new().shape_text(d, page, id).unwrap_or_else(|| panic!("shape {id} of page {page} has no words"));
    let runs: Vec<bool> = text.laid.lines.iter().flat_map(|line| &line.runs).map(|run| run.by_hand).collect();
    let first = *runs.first().unwrap_or_else(|| panic!("shape {id} of page {page} draws nothing"));
    assert!(runs.iter().all(|hand| *hand == first), "shape {id} of page {page}: {runs:?}");
    first
}

fn type_words(s: &mut Session, page: u32, id: u32, words: &str) {
    run(s, "shape.set_text", json!({"id": id, "page": page, "text": words}));
}

/// A rectangle on `page` that says `words`.
fn label(s: &mut Session, page: u32, words: &str) -> u32 {
    let id = id_of(&run(s, "shape.drop", json!({"master": "rectangle", "page": page, "x": 3.0, "y": 3.0})));
    type_words(s, page, id, words);
    id
}

/// A new drawing with pages A and B and a label on each: the two pages and the labels.
fn two_pages() -> (Session, [(u32, u32); 2]) {
    let mut s = blank_session();
    let first = label(&mut s, 1, "Alpha");
    let b = id_of(&run(&mut s, "page.add", json!({"name": "Second"})));
    let second = label(&mut s, b, "Beta");
    (s, [(1, first), (b, second)])
}

fn hands(s: &Session, labels: &[(u32, u32)]) -> Vec<bool> {
    labels.iter().map(|(page, id)| by_hand(doc(s), *page, *id)).collect()
}

/// The number the cell `name` of a shape holds.
fn saved(s: &Session, (page, id): (u32, u32), name: &str) -> f64 {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(page), id).unwrap();
    let cell = d.shape(&at).and_then(|shape| shape.sheet.cell(name));
    (cell.and_then(|cell| cell.value.as_ref()).and_then(CellValue::number).unwrap() * 1e6).round() / 1e6
}

// ----: the command and the mark ------------------------------------------------------------------------------------------

#[test]
fn v23_the_whole_drawing_a_new_page_and_one_page_call_by_call() {
    let (mut s, labels) = two_pages();
    let b = labels[1].0;
    let steps = snapshot(&s).undo_steps;
    assert_eq!(hands(&s, &labels), [false, false]);

    let said = switch(&mut s, json!({"on": true, "scope": "all"}));
    assert_eq!(said, json!({"on": true, "scope": "all", "pages": [1, b], "changed_pages": [1, b]}));
    assert_eq!(rows(doc(&s)), [one(), None, None], "the mark is on the document and on no page");
    assert_eq!(hands(&s, &labels), [true, true]);
    assert_eq!((snapshot(&s).undo_steps, snapshot(&s).next_undo.as_deref()), (steps + 1, Some(LABEL)));
    let first = snapshot(&s).document;

    let said = switch(&mut s, json!({"on": true, "scope": "all"}));
    assert_eq!(said["changed_pages"], json!([]));
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "a call that changes nothing is no step");

    let c = id_of(&run(&mut s, "page.add", json!({})));
    assert!(is_handwritten(doc(&s), c), "a page inserted now follows the drawing");
    assert_eq!(rows(doc(&s)), [one(), None, None, None], "and holds no row");

    let said = switch(&mut s, json!({"on": false, "page": b}));
    assert_eq!(said, json!({"on": false, "scope": "page", "pages": [b], "changed_pages": [b]}));
    assert_eq!(rows(doc(&s)), [one(), None, zero(), None]);
    assert_eq!(hands(&s, &labels), [true, false]);
    assert!(is_handwritten(doc(&s), c));

    let said = switch(&mut s, json!({"on": true, "page": b}));
    assert_eq!(said["changed_pages"], json!([b]));
    assert_eq!(rows(doc(&s)), [one(), None, None, None], "the drawing says the same, so the page needs no row");

    let said = switch(&mut s, json!({"on": false, "scope": "all"}));
    assert_eq!(said, json!({"on": false, "scope": "all", "pages": [1, b, c], "changed_pages": [1, b, c]}));
    assert_eq!(rows(doc(&s)), [None, None, None, None]);
    assert_eq!(hands(&s, &labels), [false, false]);
    let user = doc(&s).sheet.section(&SectionKey::new("User", None));
    assert!(user.is_none_or(|user| !user.rows.is_empty()), "no empty section stays");

    for _ in 0..4 {
        run(&mut s, "edit.undo", json!({}));
    }
    assert_eq!(snapshot(&s).document, first, "as after the first call");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!((rows(doc(&s)), hands(&s, &labels)), (vec![None, None, None], vec![false, false]));
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(snapshot(&s).document, first, "and redone");
    check_session(&s).unwrap();
}

#[test]
fn without_a_scope_the_switch_turns_the_first_foreground_page() {
    let (mut s, labels) = two_pages();
    let said = switch(&mut s, json!({"on": true}));
    assert_eq!(said, json!({"on": true, "scope": "page", "pages": [1], "changed_pages": [1]}));
    assert_eq!(rows(doc(&s)), [None, one(), None]);
    assert_eq!(hands(&s, &labels), [true, false]);
    // The drawing's own switch takes the rows of the pages out, and a page that was handwritten already looks as it did.
    let said = switch(&mut s, json!({"on": true, "scope": "ALL"}));
    assert_eq!(said["changed_pages"], json!([labels[1].0]));
    assert_eq!(rows(doc(&s)), [one(), None, None]);
}

#[test]
fn v23_a_call_without_on_or_with_both_scopes_or_for_a_page_that_is_not_there_is_refused() {
    assert_eq!(keys(COMMAND), ["on", "scope", "page"]);
    let (mut s, labels) = two_pages();
    assert!(refused(&mut s, &json!({})).contains("`on` is required"));
    for params in [
        json!({"on": 1}),
        json!({"on": "true"}),
        json!({"on": null}),
        json!({"on": true, "scope": "all", "page": labels[1].0}),
        json!({"on": true, "scope": "drawing"}),
        json!({"on": true, "page": 77}),
        json!({"on": true, "page": -1}),
    ] {
        refused(&mut s, &params);
    }
}

#[test]
fn a_copy_of_a_page_takes_its_row_along_and_a_new_page_like_it_does_not() {
    let (mut s, _) = two_pages();
    switch(&mut s, json!({"on": true, "page": 1}));
    let copy = id_of(&run(&mut s, "page.duplicate", json!({"id": 1})));
    assert!(is_handwritten(doc(&s), copy), "a copy looks like its page");
    let like = id_of(&run(&mut s, "page.add", json!({"like": 1})));
    assert!(!is_handwritten(doc(&s), like), "a new page follows the drawing");
    assert_eq!(row(&doc(&s).page(like).unwrap().sheet), None);
}

#[test]
fn rows_that_say_neither_mean_no_and_the_switch_writes_over_them() {
    for (cell, formula) in [("2", "2"), ("a text", "\"x\""), ("an error", "1/0"), ("a guard", "GUARD(0)"), ("one by a formula", "GUARD(0+1)")] {
        let (mut s, labels) = two_pages();
        put_document_row(&mut s, HANDWRITING_ROW, formula);
        let was = cell == "one by a formula";
        assert_eq!(hands(&s, &labels), [was, was], "{cell}");
        let said = switch(&mut s, json!({"on": true, "scope": "all"}));
        assert_eq!(said["changed_pages"].as_array().map(Vec::len), Some(if was { 0 } else { 2 }), "{cell}");
        assert_eq!(rows(doc(&s)), [one(), None, None], "{cell}");
        let held = run(&mut s, "sheet.cell", json!({"document": true, "cell": DOCUMENT_ROW}));
        assert_ne!(held["formula"], json!(formula), "{cell}: the row is a plain number now");
        assert_eq!(hands(&s, &labels), [true, true], "{cell}");
        check_session(&s).unwrap();
    }
}

#[test]
fn rows_in_a_ring_and_a_text_of_a_mebibyte_are_no_mark() {
    let (mut s, labels) = two_pages();
    put_document_row(&mut s, "Other", "1");
    put_document_row(&mut s, HANDWRITING_ROW, "User.Other+1");
    drop(s.execute("sheet.set_cell", &json!({"document": true, "cell": "User.Other", "formula": "User.DiaCraftHandwriting+1"})));
    assert_eq!(hands(&s, &labels), [false, false]);
    let long = "1".repeat(1 << 20);
    s.edit("test: a long row", |d| {
        let cell = CellEdit::Cell(Cell::constant(CellValue::from_text(&long)));
        let addr = CellAddr::in_row("User", None, RowKey::name(HANDWRITING_ROW), "Value");
        d.write_cell(&SheetRef::Page(1), &addr, cell, WriteOrigin::Drawing)
            .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
    assert_eq!(hands(&s, &labels), [false, false]);
    switch(&mut s, json!({"on": true, "scope": "all"}));
    assert_eq!((rows(doc(&s)), hands(&s, &labels)), (vec![one(), None, None], vec![true, true]));
    check_session(&s).unwrap();
}

#[test]
fn a_formula_that_reads_the_mark_is_worked_out_in_the_same_step() {
    let (mut s, labels) = two_pages();
    put_document_row(&mut s, HANDWRITING_ROW, "0");
    // A second row of the drawing that reads the mark, for the formula that names only this one.
    put_document_row(&mut s, "Tall", "User.DiaCraftHandwriting*2");
    let [first, second] = labels;
    for ((page, id), cell, formula) in [
        (first, "Height", "IF(TheDoc!User.DiaCraftHandwriting,2 in,1 in)"),
        (second, "Height", "IF(TheDoc!User.DiaCraftHandwriting,2 in,1 in)"),
        (second, "Width", "IF(TheDoc!User.Tall=2,4 in,3 in)"),
    ] {
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": cell, "formula": formula}));
    }
    let sizes = |s: &Session| [saved(s, first, "Height"), saved(s, second, "Height"), saved(s, second, "Width")];
    assert_eq!(sizes(&s), [1.0, 1.0, 3.0]);
    switch(&mut s, json!({"on": true, "scope": "all"}));
    assert_eq!(sizes(&s), [2.0, 2.0, 4.0]);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(sizes(&s), [1.0, 1.0, 3.0]);
}

#[test]
fn a_saved_value_that_does_not_read_the_mark_stays_as_the_file_has_it() {
    let (mut s, [_, second]) = two_pages();
    let (page, id) = second;
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": "Width", "formula": "1 in+2 in"}));
    let mut d = doc(&s).clone();
    let at = SheetRef::Shape(d.find_shape(Owner::Page(page), id).unwrap());
    let mut cell = d.sheet_of(&at).and_then(|sheet| sheet.cell("Width")).unwrap().clone();
    cell.value = Some(CellValue::from_text("5"));
    d.write_cell(&at, &CellAddr::direct("Width"), CellEdit::Cell(cell), WriteOrigin::Drawing).unwrap();
    let mut s = Session::with_test_document(d).unwrap();
    assert_eq!(saved(&s, second, "Width"), 5.0);
    switch(&mut s, json!({"on": true, "scope": "all"}));
    assert!(is_handwritten(doc(&s), page));
    assert_eq!(saved(&s, second, "Width"), 5.0, "the page is not worked out whole");
}

// ----: which words -------------------------------------------------------------------------------------------------------

#[test]
fn v24_groups_connectors_titles_and_words_on_a_design_are_handwritten_and_the_paper_and_a_page_that_says_no_are_not() {
    let mut s = blank_session();
    let design = |s: &mut Session, command: &str, design: &str, page: u32| {
        let said = run(s, command, json!({"design": design, "page": page}));
        u32::try_from(said["background_page"].as_u64().unwrap()).unwrap()
    };
    let grouped = label(&mut s, 1, "In a group");
    let other = drop_shape(&mut s, "rectangle", 7.0, 3.0);
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [grouped, other]})));
    assert_ne!(group, grouped);
    let ends = [drop_shape(&mut s, "rectangle", 2.0, 6.0), drop_shape(&mut s, "rectangle", 8.0, 6.0)];
    let connector = id_of(&run(&mut s, "connector.add", json!({"from": {"id": ends[0]}, "to": {"id": ends[1]}})));
    type_words(&mut s, 1, connector, "yes");
    let back = design(&mut s, "page.design_border", "harbor-docket", 1);
    run(&mut s, "page.design_title", json!({"text": "Quarterly plan", "page": 1}));
    design(&mut s, "page.design_background", "shallow-sound", 1);
    let title = marked(doc(&s), back, "title:")[0];
    let ground = marked(doc(&s), back, "ground:")[0];
    let piece = marked(doc(&s), back, "background:")[0];
    for id in [ground, piece] {
        type_words(&mut s, back, id, "typed");
    }
    // A second page with the Sketch Paper, and one over a background page of its own.
    let second = id_of(&run(&mut s, "page.add", json!({"name": "Second"})));
    let paper_page = design(&mut s, "page.design_background", "sketch-paper", second);
    let paper = marked(doc(&s), paper_page, "sketch-paper");
    assert!(!paper.is_empty());
    type_words(&mut s, paper_page, paper[0], "typed");
    let plain = id_of(&run(&mut s, "page.add", json!({"name": "Plain", "background": true})));
    let under = label(&mut s, plain, "Under");

    let words = [(1, grouped), (1, connector), (back, title), (back, piece)];
    assert_eq!(hands(&s, &words), [false; 4]);
    switch(&mut s, json!({"on": true, "scope": "all"}));
    switch(&mut s, json!({"on": false, "page": plain}));
    assert_eq!(hands(&s, &words), [true; 4], "a group's member, a connector, a title and a design's shape");
    assert_eq!(hands(&s, &[(back, ground), (paper_page, paper[0]), (plain, under)]), [false; 3], "a ground, the paper and a page that says no");
}

/// The shapes of `page`, members too, whose design mark holds `part`.
fn marked(d: &Document, page: u32, part: &str) -> Vec<u32> {
    let addr = CellAddr::in_row("User", None, RowKey::name("DiaCraftDecor"), "Value");
    let mut open: Vec<_> = d.page(page).unwrap().shapes.iter().collect();
    let mut found = Vec::new();
    while let Some(shape) = open.pop() {
        open.extend(shape.children.iter());
        let held = if let Lookup::Found(cell) = shape.sheet.lookup(&addr) { cell.value.as_ref() } else { None };
        let mark = held.map(|value| value.text().to_owned()).unwrap_or_default();
        if shape.children.is_empty() && (mark.starts_with(part) || (!part.ends_with(':') && mark.ends_with(part))) {
            found.push(shape.id);
        }
    }
    found.sort_unstable();
    found
}

#[test]
fn a_master_keeps_its_face_in_its_own_window_where_the_switch_is_refused() {
    let mut s = blank_session();
    let id = label(&mut s, 1, "On the page");
    switch(&mut s, json!({"on": true, "scope": "all"}));
    run(&mut s, "master.edit", json!({"master": 1}));
    let window = side_document(&s, "master:1").expect("the window's document");
    assert_eq!(rows(&window), [None, None]);
    let page = window.pages.iter().next().unwrap().id;
    assert!(!is_handwritten(&window, page));
    run(&mut s, "document.activate", json!({"document": "master:1"}));
    assert!(refused(&mut s, &json!({"on": true})).contains("master"));
    run(&mut s, "document.activate", json!({"document": "drawing"}));
    assert!(by_hand(doc(&s), 1, id), "the drawing's own words stay as they were");
}

// ----: who sees it, and who does not ----------------------------------------------------------------------------

#[test]
fn v26_no_cell_of_a_shape_changes_and_a_height_by_its_text_stays() {
    let (mut s, [(_, id), _]) = two_pages();
    type_words(&mut s, 1, id, "A label of some words that breaks into more lines than one in a narrow box");
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Char.Size", "formula": "8 pt"}));
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Height", "formula": "TEXTHEIGHT(TheText,Width)"}));
    let before = doc(&s).clone();
    switch(&mut s, json!({"on": true, "scope": "all"}));
    let after = doc(&s).clone();
    assert!(before.pages.iter().zip(after.pages.iter()).all(|(a, b)| a.shapes == b.shapes), "no shape is written");
    assert_eq!(before.styles, after.styles);
    // Worked out again, as an edit of the words does, the cell gives what it gave.
    let height = num(doc(&s), id, "Height");
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Height", "formula": "TEXTHEIGHT(TheText,Width)+0 in"}));
    assert!((num(doc(&s), id, "Height") - height).abs() < 1e-9);
}

#[test]
fn v26_a_pdf_holds_a_subset_of_the_handwriting_face_and_v11_an_svg_and_an_emf_hold_outlines() {
    let (mut s, _) = two_pages();
    let options = diacraft_pdf::PdfOptions { compress: false, ..diacraft_pdf::PdfOptions::default() };
    let pdf = |s: &Session| diacraft_pdf::export_page(&mut Renderer::new(), doc(s), 1, &options).expect("the PDF").bytes;
    let svg = |s: &Session| diacraft_svg::export_page(&mut Renderer::new(), doc(s), 1, &diacraft_svg::SvgOptions::default()).expect("the SVG");
    let emf = |s: &Session| {
        let area = EmfArea { left: 0.0, bottom: 0.0, right: 11.0, top: 8.5 };
        let made = diacraft_emf::export_area(&mut Renderer::new(), doc(s), 1, &area, &EmfOptions::default(), Limits::default()).expect("the EMF");
        text_records(&made.bytes)
    };
    assert!(!holds(&pdf(&s), b"+Caveat"));
    let plain = svg(&s);
    assert!(holds(&plain.bytes, b"<text") && plain.count(SkipKind::TextAsOutlines) == 0);
    assert!(emf(&s) > 0);

    switch(&mut s, json!({"on": true, "scope": "all"}));
    let made = pdf(&s);
    assert!(holds(&made, b"+Caveat"), "a subset of the face is in the file");
    let drawn = svg(&s);
    assert!(!holds(&drawn.bytes, b"<text") && !holds(&drawn.bytes, b"Caveat"));
    assert!(drawn.count(SkipKind::TextAsOutlines) > 0, "{:?}", drawn.skipped);
    assert_eq!(emf(&s), 0, "the letters are paths");

    switch(&mut s, json!({"on": false, "scope": "all"}));
    assert_eq!(svg(&s).bytes, plain.bytes, "turned off, the picture is the one it was");
}

fn holds(bytes: &[u8], word: &[u8]) -> bool {
    bytes.windows(word.len()).any(|at| at == word)
}

/// How many records of an EMF write text (`EMR_EXTTEXTOUTW`, 84).
fn text_records(bytes: &[u8]) -> usize {
    let word = |at: usize| bytes.get(at..at + 4).and_then(|four| <[u8; 4]>::try_from(four).ok()).map(u32::from_le_bytes);
    let (mut at, mut found) = (0, 0);
    while let (Some(kind), Some(size)) = (word(at), word(at + 4)) {
        assert!(size >= 8, "a record of {size} bytes at {at}");
        found += usize::from(kind == 84);
        at += usize::try_from(size).unwrap();
    }
    found
}

// ---- The files -----------------------------------------------------------------------------------------------------------------

#[test]
fn the_marks_are_in_every_file_that_holds_the_drawing() {
    for extension in ["diacraft", "vsdx", "odg"] {
        let (mut s, labels) = two_pages();
        switch(&mut s, json!({"on": true, "scope": "all"}));
        switch(&mut s, json!({"on": false, "page": labels[1].0}));
        let dir = Dir::new();
        let path = dir.path(&format!("marked.{extension}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut open = Session::isolated();
        run(&mut open, "file.open", json!({"path": path}));
        assert_eq!(rows(doc(&open)), [one(), None, zero()], "{extension}");
        let looks: Vec<bool> = doc(&open).pages.iter().map(|page| is_handwritten(doc(&open), page.id)).collect();
        assert_eq!(looks, [true, false], "{extension}");
        // What was read is what the switch wrote, so the same call again is no step.
        let said = switch(&mut open, json!({"on": true, "scope": "all"}));
        assert_eq!(said["changed_pages"].as_array().map(Vec::len), Some(1), "{extension}");
        let steps = snapshot(&open).undo_steps;
        switch(&mut open, json!({"on": true, "scope": "all"}));
        assert_eq!(snapshot(&open).undo_steps, steps, "{extension}");
    }
}
