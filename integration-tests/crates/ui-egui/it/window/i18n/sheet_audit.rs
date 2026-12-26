//! The ShapeSheet window in the pseudo language, the language that writes every text it looks up between `⟦` and `⟧`, so that a word drawn without its marks was written
//! outside the lookup: the sheet of a shape and of the page, a cell in error, the menu of a row, the tips of the bar and the tabs, the Insert Section and Edit Formula cards.
//! The names of sections, rows, cells, units and functions, and every formula and value, stay English, as does the title of a tab, which is the engine's.

use std::collections::BTreeSet;

use diacraft_engine::doc::{DISPLAY_ORDER, Document, RowKey};
use diacraft_i18n::{Catalogs, install};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder, StyleBuilder};
use egui::{Rect, Shape, pos2, vec2};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use super::audit::{Audit, escape, judged, right_click};
use crate::sheet::sheet_window::{geometry_shape, open_shape, window_on};
use crate::support::{Rest, Window, click, move_to, run_command};

/// Tall and wide enough that a menu opened on a row of the sheet stays inside and that no text is cut.
const ROOM: [f32; 2] = [2200.0, 1200.0];
/// Narrow enough that the cards have their least width and the bar its least text box.
const LEAST: [f32; 2] = [600.0, 800.0];

/// Shape 10, with two rows of Geometry, two of Scratch and a formula that reads its width, its line from a style; and shape 11, whose row of Scratch is its master's.
fn drawing() -> Document {
    let mut shape = geometry_shape(10, 2).formula("LocPinX", "Width*0.5", "1").links(Some(1), None, None);
    for (ix, value) in [(0, "10"), (1, "20")] {
        shape = shape.row_cell("Scratch", None, RowKey::Ix(ix), "A", value);
    }
    let given = ShapeBuilder::new(5).cell("Width", "2").row_cell("Scratch", None, RowKey::Ix(0), "A", "1");
    let page = PageBuilder::new().name("Page-1").shape(shape).shape(ShapeBuilder::new(11).master(1));
    DocBuilder::new()
        .style(1, StyleBuilder::new().name("Thin").cell("LineWeight", "0.01"))
        .master(1, MasterBuilder::new().name("Box").shape(given))
        .page(1, page)
        .build()
}

/// A window of `size` in the language `code` with the sheet of shape 10 open.
fn sheet_in(code: &str, size: [f32; 2]) -> Window {
    let mut w = window_on(drawing(), size);
    run_command(&mut w, "window.displayLanguage", json!({"code": code}));
    open_shape(&mut w, 10);
    w.rest();
    w
}

/// Every string of `value`, at any depth, alone and after the `= ` the formula bar puts before a value.
fn strings_of(value: &Value, into: &mut BTreeSet<String>) {
    match value {
        Value::String(text) => {
            into.insert(format!("= {text}"));
            into.insert(text.clone());
        }
        Value::Array(items) => items.iter().for_each(|v| strings_of(v, into)),
        Value::Object(map) => map.values().for_each(|v| strings_of(v, into)),
        _ => {}
    }
}

/// An audit that lets through the engine's words that the sheets `sheets` show as they are: the names of their sections, rows and cells, formulas and values, the titles of
/// their tabs, and the names of the sections Insert Section lists.
fn audit_of(w: &mut Window, sheets: &[Value]) -> Audit {
    let mut audit = Audit::new();
    audit.exempt.extend(["fx", "#DIV/0!", "= #DIV/0!", "Page-1", "Geometry", "Ellipse", "Infinite Line"].map(str::to_owned));
    // A row of the drawing below as the Row column writes it (number and type), and as the bar names it.
    audit.exempt.extend(["1  MoveTo", "2  LineTo", "Geometry1.1", "Scratch.1"].map(str::to_owned));
    audit.exempt.extend(DISPLAY_ORDER.iter().map(|d| d.label.to_owned()));
    for of in sheets {
        let mut params = of.clone();
        // Every line of the sheet, not the first 200.
        params["count"] = json!(2000);
        let answer = w.state_mut().execute("sheet.read", &params).unwrap_or_else(|e| panic!("`sheet.read` failed: {e}"));
        strings_of(&answer, &mut audit.exempt);
    }
    audit
}

/// Every text the last frame painted, with the box its letters take.
fn boxes(w: &Window) -> Vec<(String, Rect)> {
    fn open(shape: &Shape, into: &mut Vec<(String, Rect)>) {
        match shape {
            Shape::Vec(inner) => inner.iter().for_each(|s| open(s, into)),
            Shape::Text(t) => into.push((t.galley.text().to_owned(), Rect::from_min_size(t.pos, t.galley.size()))),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for clipped in &w.output().shapes {
        open(&clipped.shape, &mut found);
    }
    found
}

/// The rect of the element called `name`, which is drawn.
fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

/// The texts of the sheet area and of the formula bar.
fn sheet_texts(w: &Window) -> Vec<String> {
    let parts: Vec<Rect> = ["sheet.area", "sheet.bar"].iter().map(|name| rect_of(w, name).expand(2.0)).collect();
    boxes(w).into_iter().filter(|(_, at)| parts.iter().any(|part| part.contains(at.min))).map(|(text, _)| text).collect()
}

/// The texts painted now that were not painted in `before`.
fn since(w: &Window, before: &[(String, Rect)]) -> Vec<(String, Rect)> {
    let mut old: Vec<&str> = before.iter().map(|(text, _)| text.as_str()).collect();
    boxes(w)
        .into_iter()
        .filter(|(text, _)| match old.iter().position(|t| *t == text) {
            Some(i) => {
                old.swap_remove(i);
                false
            }
            None => true,
        })
        .collect()
}

fn words(found: Vec<(String, Rect)>) -> Vec<String> {
    found.into_iter().map(|(text, _)| text).collect()
}

fn judge_sheet(w: &Window, audit: &mut Audit, at: &str) {
    audit.judge(&sheet_texts(w), at);
}

/// Rests the pointer on the element called `name`, judges the tip it shows, and moves away.
fn judge_tip(w: &mut Window, audit: &mut Audit, name: &str) {
    let before = boxes(w);
    let at = rect_of(w, name).center();
    move_to(w, at);
    for _ in 0..8 {
        w.step();
    }
    let shown = words(since(w, &before));
    assert!(!shown.is_empty(), "{name} showed no tip");
    audit.judge(&shown, &format!("tip of {name}"));
    move_to(w, pos2(1.0, 1.0));
    w.step();
}

fn select(w: &mut Window, params: Value) {
    run_command(w, "window.sheetSelect", params);
    w.rest();
}

/// Selects the header of the section Scratch: a row of it brings it on view, and a press on the header selects it (and folds the section).
fn select_scratch_header(w: &mut Window) {
    // From the top of the sheet: the list then moves up until the row is on view, with the header over it.
    select(w, json!({"cell": "Width"}));
    select(w, json!({"section": "Scratch", "row": 1}));
    let at = rect_of(w, "sheet.section.Scratch").center();
    click(w, at);
    w.rest();
}

/// Selects the cell `cell`, which brings it on view, and judges the footer, the bar and the cell's tip.
fn judge_cell(w: &mut Window, audit: &mut Audit, cell: &str) {
    select(w, json!({"cell": cell}));
    judge_sheet(w, audit, cell);
    judge_tip(w, audit, &format!("sheet.cell.{cell}"));
}

#[test]
fn the_sheet_of_a_shape_draws_no_word_outside_the_lookup() {
    let mut w = sheet_in("pseudo", ROOM);
    let mut audit = audit_of(&mut w, &[json!({"id": 10, "page": 1}), json!({"id": 11, "page": 1})]);
    judge_sheet(&w, &mut audit, "the sheet as it opens");
    // A cell of its own, one the style gives and one nothing gives.
    for cell in ["Width", "LineWeight", "Rounding"] {
        judge_cell(&mut w, &mut audit, cell);
    }
    select(&mut w, json!({"section": "Scratch", "row": 1}));
    judge_sheet(&w, &mut audit, "a row selected");
    select_scratch_header(&mut w);
    judge_sheet(&w, &mut audit, "a section selected");
    // A row the master gives.
    open_shape(&mut w, 11);
    w.rest();
    judge_cell(&mut w, &mut audit, "Scratch.A1");
    judged(audit);
}

#[test]
fn the_sheet_of_the_page_draws_no_word_outside_the_lookup() {
    let mut w = sheet_in("pseudo", ROOM);
    run_command(&mut w, "window.shapesheet", json!({"of": "page", "page": 1}));
    w.rest();
    // The tab of the shape's sheet stays beside the page's.
    let mut audit = audit_of(&mut w, &[json!({"page": 1}), json!({"id": 10, "page": 1})]);
    judge_sheet(&w, &mut audit, "the sheet of the page");
    judge_cell(&mut w, &mut audit, "PageWidth");
    judged(audit);
}

#[test]
fn a_cell_in_error_and_a_recalculation_say_why_in_the_lookup() {
    let mut w = sheet_in("pseudo", ROOM);
    let sheets = [json!({"id": 10, "page": 1})];
    select(&mut w, json!({"cell": "Width"}));
    run_command(&mut w, "window.sheetEdit", json!({"text": "3", "commit": true}));
    // The values the commit worked out are the engine's words too.
    let mut audit = audit_of(&mut w, &sheets);
    judge_sheet(&w, &mut audit, "after a cell that another reads changed");
    select(&mut w, json!({"cell": "Scratch.A1"}));
    run_command(&mut w, "window.sheetEdit", json!({"text": "1/0", "commit": true}));
    assert!(sheet_texts(&w).iter().any(|t| t.contains("#DIV/0!")), "the cell reads an error: {:?}", sheet_texts(&w));
    audit.exempt.extend(audit_of(&mut w, &sheets).exempt);
    judge_sheet(&w, &mut audit, "a cell in error");
    judge_tip(&mut w, &mut audit, "sheet.cell.Scratch.A1");
    judged(audit);
}

#[test]
fn the_menu_of_a_row_draws_no_word_outside_the_lookup() {
    let mut w = sheet_in("pseudo", ROOM);
    let mut audit = audit_of(&mut w, &[json!({"id": 10, "page": 1})]);
    let targets = [
        (json!({"section": "Geometry1", "row": 1}), "sheet.row.Geometry1.1"),
        (json!({"section": "Scratch", "row": 1}), "sheet.row.Scratch.1"),
        (json!({"cell": "Width"}), "sheet.cell.Width"),
    ];
    for (params, on) in targets {
        select(&mut w, params);
        let before = boxes(&w);
        let at = rect_of(&w, on).center();
        right_click(&mut w, at);
        assert!(w.state().element("sheet.menu.Insert Row").is_some(), "{on} opens the menu");
        audit.judge(&words(since(&w, &before)), &format!("the menu of {on}"));
        // A greyed row says why in its tip.
        if on == "sheet.cell.Width" {
            judge_tip(&mut w, &mut audit, "sheet.menu.Delete Row");
        }
        escape(&mut w);
        w.rest();
    }
    judged(audit);
}

#[test]
fn the_tips_of_the_bar_and_the_tabs_and_a_gone_sheet_draw_no_word_outside_the_lookup() {
    let mut w = sheet_in("pseudo", ROOM);
    let mut audit = audit_of(&mut w, &[json!({"id": 10, "page": 1})]);
    for name in ["sheet.bar.formula", "sheet.bar.cancel", "sheet.bar.accept", "sheet.bar.fx", "sheet.dock", "sheet.tab.0.close"] {
        judge_tip(&mut w, &mut audit, name);
    }
    let before = boxes(&w);
    let at = rect_of(&w, "sheet.dock").center();
    click(&mut w, at);
    w.rest();
    assert!(w.state().element("sheet.dock.below").is_some(), "the menu of the sheet's place is open");
    audit.judge(&words(since(&w, &before)), "the menu of the sheet's place");
    escape(&mut w);
    run_command(&mut w, "window.sheetDock", json!({"at": "fill"}));
    w.rest();
    judge_sheet(&w, &mut audit, "the sheet filling the window");
    run_command(&mut w, "shape.delete", json!({"ids": [10], "page": 1}));
    w.rest();
    assert!(w.state().element("sheet.gone").is_some(), "the sheet says its shape is gone");
    judge_sheet(&w, &mut audit, "a gone sheet");
    judged(audit);
}

#[test]
fn the_insert_section_card_draws_no_word_outside_the_lookup() {
    let mut w = sheet_in("pseudo", ROOM);
    let mut audit = audit_of(&mut w, &[json!({"id": 10, "page": 1})]);
    select(&mut w, json!({"cell": "Width"}));
    let before = boxes(&w);
    run_command(&mut w, "window.sheetInsertSection", json!({}));
    w.rest();
    assert!(w.state().element("sheet.card.insert.ok").is_some(), "the card is open");
    audit.judge(&words(since(&w, &before)), "Insert Section");
    // A greyed box says why in its tip: here a section the sheet has.
    judge_tip(&mut w, &mut audit, "sheet.card.insert.Scratch");
    let at = rect_of(&w, "sheet.card.insert.User-defined Cells").center();
    click(&mut w, at);
    let ok = rect_of(&w, "sheet.card.insert.ok").center();
    click(&mut w, ok);
    w.rest();
    assert!(w.state().element("sheet.card.insert.ok").is_none(), "the section went in");
    // The new section's columns are the engine's words too.
    audit.exempt.extend(audit_of(&mut w, &[json!({"id": 10, "page": 1})]).exempt);
    judge_sheet(&w, &mut audit, "the footer after a section went in");
    // And here a section that a page's sheet does not take.
    run_command(&mut w, "window.shapesheet", json!({"of": "page", "page": 1}));
    run_command(&mut w, "window.sheetInsertSection", json!({}));
    w.rest();
    judge_tip(&mut w, &mut audit, "sheet.card.insert.Connection Points");
    judged(audit);
}

#[test]
fn the_edit_formula_card_draws_no_word_outside_the_lookup() {
    let mut w = sheet_in("pseudo", ROOM);
    let mut audit = audit_of(&mut w, &[json!({"id": 10, "page": 1})]);
    // What the engine works the formula out to, which has no unit of its own.
    audit.exempt.insert("= 1.0000 dl".to_owned());
    select(&mut w, json!({"cell": "LocPinX"}));
    let before = boxes(&w);
    run_command(&mut w, "window.sheetEditFormula", json!({}));
    w.rest();
    assert!(w.state().element("sheet.card.formula.ok").is_some(), "the card is open");
    audit.judge(&words(since(&w, &before)), "Edit Formula");
    judged(audit);
}

#[test]
fn the_screen_reader_names_of_the_sheet_are_looked_up() {
    let mut w = sheet_in("pseudo", ROOM);
    select(&mut w, json!({"cell": "Width"}));
    for name in [
        "⟦Insert function⟧",
        "⟦Cancel⟧",
        "⟦Accept⟧",
        "⟦ShapeSheet window position⟧",
        "⟦ShapeSheet⟧",
        "⟦Reference: Width⟧",
        "⟦Close Sheet.10, Page-1⟧",
    ] {
        assert!(w.query_all_by_label(name).next().is_some(), "no control is named {name}");
    }
    // The names that hold a value of the sheet.
    for start in ["⟦Status: ", "⟦Formula: ", "⟦Shape Transform, Width: "] {
        assert!(w.query_all_by_label_contains(start).next().is_some(), "no control is named from {start}");
    }
}

/// The box of every element named from `prefix` lies inside the window, and no two lie over each other.
fn inside_and_apart(w: &Window, prefix: &str) {
    let screen = w.ctx.content_rect();
    let found: Vec<(String, Rect)> = w.state().elements().iter().filter(|e| e.name.starts_with(prefix)).map(|e| (e.name.clone(), e.rect)).collect();
    assert!(!found.is_empty(), "no control named {prefix}");
    for (name, rect) in &found {
        assert!(screen.expand(0.5).contains_rect(*rect), "{name} at {rect:?} is outside {screen:?}");
        for (other, at) in &found {
            let over = rect.intersect(*at);
            assert!(name == other || over.width() <= 0.5 || over.height() <= 0.5, "{name} lies over {other}: {over:?}");
        }
    }
}

/// Every text of `texts` that begins inside a box of an element named from `prefix` ends inside it.
fn held_in(w: &Window, texts: &[(String, Rect)], prefix: &str) {
    let rows: Vec<Rect> = w.state().elements().iter().filter(|e| e.name.starts_with(prefix)).map(|e| e.rect).collect();
    let mut seen = 0;
    for (text, at) in texts {
        if let Some(row) = rows.iter().find(|row| row.contains(at.min + vec2(0.5, at.height() / 2.0))) {
            seen += 1;
            assert!(at.right() <= row.right() + 0.5, "{text:?} runs past its row: {at:?} in {row:?}");
        }
    }
    assert!(seen > 0, "no text in a box named {prefix}");
}

/// The words the footer paints, which end inside it.
fn footer_words(w: &Window) -> String {
    let footer = rect_of(w, "sheet.footer");
    let (text, at) = boxes(w).into_iter().find(|(_, at)| footer.contains(pos2(at.left(), at.center().y))).expect("the footer paints words");
    assert!(at.right() <= footer.right() + 0.5, "{text:?} runs past the footer: {at:?} in {footer:?}");
    text
}

#[test]
fn a_long_translation_is_cut_or_held_inside_at_the_narrowest_width() {
    let long =
        "Eine Zeile ist markiert und kann mit den Befehlen der Gruppe Zeilen im Menüband bearbeitet, gelöscht oder um weitere Zeilen ergänzt werden";
    let rows = format!(
        "\tA row is selected\t{long}\n\tInsert Section\tNeuen Abschnitt in dieses ShapeSheet einfügen\n\tInsert Section...\tNeuen Abschnitt in dieses ShapeSheet einfügen...\n\
         \tCancel\tEingabe abbrechen\n"
    );
    install(Catalogs::from_owned("de", &rows));
    let mut w = sheet_in("de", LEAST);
    select(&mut w, json!({"section": "Scratch", "row": 1}));
    assert_eq!(footer_words(&w), long, "the footer is cut with an ellipsis and whole in its tip");
    let before = boxes(&w);
    let at = rect_of(&w, "sheet.row.Scratch.1").center();
    right_click(&mut w, at);
    let shown = since(&w, &before);
    assert!(shown.iter().any(|(t, _)| t == "Neuen Abschnitt in dieses ShapeSheet einfügen..."), "{shown:?}");
    inside_and_apart(&w, "sheet.menu.");
    held_in(&w, &shown, "sheet.menu.");
    escape(&mut w);
    let before = boxes(&w);
    run_command(&mut w, "window.sheetInsertSection", json!({}));
    w.rest();
    let shown = words(since(&w, &before));
    assert!(shown.iter().any(|t| t == "Neuen Abschnitt in dieses ShapeSheet einfügen"), "{shown:?}");
    assert!(shown.iter().any(|t| t == "Eingabe abbrechen"), "{shown:?}");
    inside_and_apart(&w, "sheet.card.insert.");
}

#[test]
fn at_the_narrowest_width_the_bar_the_tabs_and_the_cards_push_no_field_out() {
    let mut w = sheet_in("pseudo", LEAST);
    select_scratch_header(&mut w);
    let footer = footer_words(&w);
    assert!(footer.starts_with('⟦'), "the footer is looked up: {footer}");
    for part in [
        "sheet.bar.name",
        "sheet.bar.cancel",
        "sheet.bar.accept",
        "sheet.bar.formula",
        "sheet.bar.fx",
        "sheet.tab.0.close",
        "sheet.dock",
        "sheet.footer",
    ] {
        inside_and_apart(&w, part);
    }
    run_command(&mut w, "window.sheetInsertSection", json!({}));
    w.rest();
    inside_and_apart(&w, "sheet.card.insert.");
    run_command(&mut w, "window.sheetInsertSection", json!({"close": true}));
    select(&mut w, json!({"cell": "LocPinX"}));
    run_command(&mut w, "window.sheetEditFormula", json!({}));
    w.rest();
    inside_and_apart(&w, "sheet.card.formula.");
}
