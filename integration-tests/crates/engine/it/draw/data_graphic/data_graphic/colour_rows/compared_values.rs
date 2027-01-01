//! What a field's values are compared as, and what follows from it: a percent field compares 50 where the sheet holds 0.5 (`docs/commands/data.md`),
//! an open row's swatch holds its colour beside its formula, and a text whose theme colour comes from its master goes on following the theme.

use diacraft_doc::{CellAddr, FormulaSlot, RowKey, SectionKey, Shape};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::{doc, shape, user_of, value};
use crate::draw::shapes::edit::drop_shape;
use crate::{blank_session, check_session, run};

/// A square whose `Progress` is the percentage `typed`: a number held as a share of one, with the unit of a percentage.
fn percent_host(s: &mut Session, x: f64, typed: &str) -> u32 {
    let id = drop_shape(s, "rectangle", x, 4.0);
    run(s, "shapedata.define", json!({"id": id, "fields": [{"label": "Progress", "name": "Progress", "type": "number", "value": typed}]}));
    id
}

fn plain_host(s: &mut Session, x: f64, value: f64) -> u32 {
    let id = drop_shape(s, "rectangle", x, 4.0);
    run(s, "shapedata.define", json!({"id": id, "fields": [{"label": "Score", "name": "Score", "type": "number", "value": value}]}));
    id
}

/// The assignments of the first item of the drawing's first data graphic.
fn assignments(s: &mut Session) -> Vec<Json> {
    run(s, "data_graphic.list", json!({"page": 1}))["definitions"][0]["items"][0]["assignments"].as_array().unwrap().clone()
}

fn fill_of(s: &Session, id: u32) -> String {
    value(s, 1, id, &CellAddr::direct("FillForegnd")).map_or_else(String::new, |v| v.text().to_ascii_lowercase())
}

fn give(s: &mut Session, field: &str, method: &str) {
    run(s, "data_graphic.field", json!({"field": field, "on": true, "type": "color_by_value", "coloring_method": method}));
}

#[test]
fn a_percentage_is_compared_times_100_by_the_gallerys_color_by_value() {
    let mut s = blank_session();
    let half = percent_host(&mut s, 1.5, "50%");
    let odd = percent_host(&mut s, 4.0, "50.5%");
    give(&mut s, "Progress", "unique");
    let values: Vec<String> = assignments(&mut s).iter().map(|a| a["value"].as_str().unwrap().to_owned()).collect();
    assert_eq!(values, ["50", "50.5"], "the value a row compares, with no trailing zeros");
    for (id, row) in [(half, 0), (odd, 1)] {
        let fill = assignments(&mut s)[row]["fill"].as_str().unwrap().to_owned();
        let shown = diacraft_engine::draw::data_graphic::shown_fill(&fill).unwrap().hex();
        assert_eq!(fill_of(&s, id), shown.to_ascii_lowercase(), "shape {id} has the fill of its row");
    }
    check_session(&s).unwrap();
}

#[test]
fn the_ranges_of_a_percentage_are_offered_over_its_percent_values() {
    let mut s = blank_session();
    let half = percent_host(&mut s, 1.5, "50%");
    let _most = percent_host(&mut s, 4.0, "95%");
    give(&mut s, "Progress", "range");
    let rows = assignments(&mut s);
    let pairs: Vec<(String, String)> = rows.iter().map(|a| (a["from"].as_str().unwrap().to_owned(), a["to"].as_str().unwrap().to_owned())).collect();
    let want = [("75", "100"), ("50", "75"), ("25", "50"), ("0", "25")].map(|(a, b)| (a.to_owned(), b.to_owned()));
    assert_eq!(pairs, want, "0 to 100, from 95 percent");
    // 50 is in the second range: the theme's fill colour mixed with white by a third. A shape in no range keeps white.
    assert_ne!(fill_of(&s, half), "#ffffff", "50 percent is in a range");
    assert_eq!(fill_of(&s, half), open_fill(&s, 1));
}

fn open_fill(s: &Session, place: usize) -> String {
    diacraft_engine::draw::data_graphic::open_fills(doc(s), 1)[place].unwrap().hex().to_ascii_lowercase()
}

#[test]
fn a_plain_number_field_keeps_the_rows_it_had() {
    let mut s = blank_session();
    plain_host(&mut s, 1.5, 0.5);
    plain_host(&mut s, 4.0, 3.0);
    give(&mut s, "Score", "unique");
    let values: Vec<String> = assignments(&mut s).iter().map(|a| a["value"].as_str().unwrap().to_owned()).collect();
    assert_eq!(values, ["0.5", "3"]);
}

#[test]
fn the_swatch_of_an_open_row_holds_the_colour_the_theme_gives_now() {
    let mut s = blank_session();
    percent_host(&mut s, 1.5, "21%");
    give(&mut s, "Progress", "range");
    run(&mut s, "data_graphic.legend", json!({"direction": "vertical"}));
    let swatches = swatch_cells(&s);
    assert!(!swatches.is_empty(), "the legend has swatches");
    for (formula, value) in &swatches {
        assert!(formula.contains("BLEND"), "{formula}");
        assert!(value.as_deref().is_some_and(|v| v.starts_with('#')), "a value beside {formula}: {value:?}");
    }
    check_session(&s).unwrap();
}

/// The `FillForegnd` of every shape of the page whose formula is a mix of the theme's fill with white: its formula and saved value.
fn swatch_cells(s: &Session) -> Vec<(String, Option<String>)> {
    let page = doc(s).page(1).unwrap();
    let mut stack: Vec<&Shape> = page.shapes.iter().map(|s| &**s).collect();
    let mut found = Vec::new();
    while let Some(shape) = stack.pop() {
        stack.extend(shape.children.iter().map(|c| &**c));
        if let Some(cell) = shape.sheet.cell("FillForegnd")
            && let FormulaSlot::Local(f) = &cell.formula
            && f.source.contains("BLEND(THEMEVAL")
        {
            found.push((f.source.to_string(), cell.value.as_ref().map(|v| v.text().to_owned())));
        }
    }
    found
}

// ----: a theme colour of the text that comes from the master -----------------------------------------------------------

fn text_colour(s: &Session, id: u32) -> String {
    value(s, 1, id, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Color")).map_or_else(String::new, |v| v.text().to_ascii_lowercase())
}

/// A master whose text colour is `formula`, and two instances of it with the Status `Off`.
fn instances_of_a_master_with_text_colour(s: &mut Session, formula: &str) -> [u32; 2] {
    let source = drop_shape(s, "rectangle", 1.0, 1.0);
    run(s, "sheet.set_cell", json!({"id": source, "cell": "Char.Color", "formula": formula}));
    run(s, "master.from_shapes", json!({"page": 1, "shapes": [source], "name": "Themed words"}));
    run(s, "shape.delete", json!({"ids": [source]}));
    [2.5, 5.5].map(|x| {
        let id = run(s, "shape.drop", json!({"master": "Themed words", "stencil": "document", "page": 1, "x": x, "y": 4.0}))["id"].as_u64().unwrap();
        let id = u32::try_from(id).unwrap();
        run(s, "shapedata.define", json!({"id": id, "fields": [{"label": "Status", "name": "Status", "type": "string", "value": "Off"}]}));
        id
    })
}

/// Color by Value that sets the text colour of the value `On` alone, on `id`.
fn colour_words_of_on(s: &mut Session, id: u32) {
    let items =
        json!([{"type": "color_by_value", "field": "{Status}", "assignments": [{"value": "On", "fill": "#00aa00", "text_color": "#0070c0"}]}]);
    run(s, "data_graphic.define", json!({"name": "Words", "items": items}));
    run(s, "data_graphic.apply", json!({"graphic": "Words", "ids": [id]}));
}

#[test]
fn a_text_colour_of_the_theme_that_comes_from_the_master_goes_on_following_the_theme() {
    let mut s = blank_session();
    let [coloured, plain] = instances_of_a_master_with_text_colour(&mut s, "THEMEVAL(\"AccentColor\")");
    let (before, section) = (text_colour(&s, plain), character_section(&s, coloured));
    assert_eq!(text_colour(&s, coloured), before);
    colour_words_of_on(&mut s, coloured);
    assert_eq!(text_colour(&s, coloured), before, "Status Off: the colour it had");
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert_ne!(text_colour(&s, plain), before, "the new theme has another Accent 1");
    assert_eq!(text_colour(&s, coloured), text_colour(&s, plain), "the shape with the data graphic follows the theme too");
    run(&mut s, "data_graphic.remove", json!({"ids": [coloured]}));
    assert_eq!(character_section(&s, coloured), section, "the cell is as it was");
    check_session(&s).unwrap();
}

#[test]
fn a_plain_text_colour_of_the_master_is_kept_as_a_fixed_colour() {
    let mut s = blank_session();
    let [coloured, _] = instances_of_a_master_with_text_colour(&mut s, "RGB(10,20,30)");
    colour_words_of_on(&mut s, coloured);
    assert_eq!(text_colour(&s, coloured), "#0a141e");
    let square = shape(&s, coloured);
    let formula = square
        .sheet
        .section(&SectionKey::new("Character", None))
        .and_then(|c| c.rows.iter().find(|r| r.ix == Some(0)).and_then(|r| r.cells.get("Color")))
        .and_then(|c| match &c.formula {
            FormulaSlot::Local(f) => Some(f.source.to_string()),
            _ => None,
        })
        .expect("a formula over Status");
    assert!(formula.ends_with("RGB(10,20,30))"), "the last else is the colour frozen: {formula}");
    assert_eq!(user_of(&square, "visDGCBVFill").as_deref(), Some("#ffffff"));
}

fn character_section(s: &Session, id: u32) -> Option<diacraft_doc::Section> {
    shape(s, id).sheet.section(&SectionKey::new("Character", None)).map(|section| section.as_ref().clone())
}
