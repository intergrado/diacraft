//! What a `.drawio` save changes, and what it says of what the file cannot keep: the text block of a shape that a paste scaled, a shape past the edge of its page, a dashed
//! line with flat ends and the titles of the phases of vertical swimlanes. Each drawing is made by commands, saved, opened again and compared by what is drawn and by the
//! save's notes.

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef, Value};
use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use serde_json::{Value as Json, json};

use crate::io::formats::drawiofile::drawio_save_shapes::{attr, cell, key_of};
use crate::support::native_common::Dir;
use crate::{blank_session, run};

/// The name of the file every drawing here is saved as.
const FILE: &str = "walk.drawio";

/// The centre of the word `word` in every `<text>` of `svg`, in px of the picture.
fn places(svg: &str, word: &str) -> Vec<(f64, f64)> {
    let end = format!(">{word}</text>");
    let mut found: Vec<(f64, f64)> = svg
        .match_indices(&end)
        .map(|(at, _)| {
            let start = svg[..at].rfind("<text").expect("a text element");
            let element = &svg[start..=at];
            let matrix = attr(element, "transform").expect("a transform");
            let matrix: Vec<f64> =
                matrix.trim_start_matches("matrix(").trim_end_matches(')').split_whitespace().map(|n| n.parse().expect("a number")).collect();
            let [a, b, c, d, e, f] = matrix.as_slice() else { panic!("not a matrix: {matrix:?}") };
            // A rotated run lists where each letter stands; the first says where the word begins.
            let own = |name: &str| attr(element, name).and_then(|n| n.split_whitespace().next()?.parse::<f64>().ok()).unwrap_or(0.0);
            let (x, y) = (own("x"), own("y"));
            (a * x + c * y + e, b * x + d * y + f)
        })
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    found
}

/// The page `page` of the drawing `s` holds, as SVG.
fn picture(s: &mut Session, dir: &Dir, name: &str, page: u32) -> String {
    let path = dir.path(name);
    run(s, "file.export", json!({"path": path, "page": page}));
    String::from_utf8(dir.read(name)).expect("an SVG in UTF-8")
}

fn save(s: &mut Session, dir: &Dir) -> Json {
    run(s, "file.save_as", json!({"path": dir.path(FILE)}))
}

/// The file [`save`] wrote, opened in a session of its own.
fn reopened(dir: &Dir) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.path(FILE)}));
    s
}

fn written_xml(dir: &Dir) -> String {
    String::from_utf8(dir.read(FILE)).expect("a file in UTF-8")
}

/// How many times the note `class` counts in the answer of a save.
fn counted(answer: &Json, class: &str) -> u64 {
    answer["written"]["notes"].as_array().expect("notes").iter().find(|n| n["class"] == class).map_or(0, |n| n["count"].as_u64().expect("a count"))
}

fn id_of(answer: &Json) -> u32 {
    u32::try_from(answer["id"].as_u64().expect("an id")).unwrap()
}

fn drop_on(s: &mut Session, page: u32, (x, y): (f64, f64)) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": "rectangle", "page": page, "x": x, "y": y})))
}

fn page_cell(s: &Session, page: u32, name: &str) -> f64 {
    let doc = s.document().expect("a document");
    let held = doc.page(page).expect("the page").sheet.cell(name).expect("the cell");
    held.value.as_ref().and_then(Value::number).expect("a number")
}

/// The number the cell `name` of shape `id` of `page` holds, by inheritance.
fn shape_cell(s: &Session, page: u32, id: u32, name: &str) -> f64 {
    let doc = s.document().expect("a document");
    let at = doc.find_shape(Owner::Page(page), id).expect("the shape");
    let resolver = Resolver::new(doc);
    let found = resolver.resolve(&SheetRef::Shape(at), &CellAddr::direct(name)).expect("the cell");
    found.value.cell.and_then(|held| held.value.as_ref()).and_then(Value::number).expect("a number")
}

// ---- the text block of a shape that a paste scaled ----------------------------------------------------------------------------------------------

#[test]
fn a_word_in_a_block_of_plain_numbers_stays_on_one_line_after_a_paste_onto_a_scaled_page_and_a_drawio_round_trip() {
    let dir = Dir::new();
    let mut s = blank_session();
    let (a, b) = (drop_on(&mut s, 1, (2.0, 6.0)), drop_on(&mut s, 1, (6.0, 3.0)));
    let line = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": a}, "to": {"id": b}})));
    let card = drop_on(&mut s, 1, (2.0, 2.0));
    // A block moved or sized by hand holds plain numbers, which no formula ties to the shape.
    for (id, x, y) in [(line, 3.0, 4.0), (card, 1.7, 1.8)] {
        run(&mut s, "shape.set_text", json!({"id": id, "text": "Yes"}));
        run(&mut s, "text.block_resize", json!({"id": id, "page": 1, "x": x, "y": y, "width": 0.6, "height": 0.3}));
    }
    let page = id_of(&run(&mut s, "page.add", json!({})));
    run(&mut s, "page.scale", json!({"page": page, "paper": 1, "paper_unit": "mm", "drawing": 20, "drawing_unit": "mm"}));
    run(&mut s, "edit.copy", json!({"ids": [a, b, line, card], "page": 1}));
    let made = run(&mut s, "edit.paste", json!({ "page": page }));
    let new: Vec<u32> = made["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect();

    assert_eq!(places(&picture(&mut s, &dir, "session.svg", page), "Yes").len(), 2, "one line each in the session");
    for id in [new[2], new[3]] {
        let width = shape_cell(&s, page, id, "TxtWidth");
        assert!((width - 12.0).abs() < 1.0e-6, "the block keeps its width on the paper: shape {id} has {width}");
    }
    save(&mut s, &dir);
    let mut back = reopened(&dir);
    assert_eq!(places(&picture(&mut back, &dir, "back.svg", page), "Yes").len(), 2, "one line each when opened again");
}

// ---- a page that comes back larger ----------------------------------------------------------------------------------------------------------------

#[test]
fn a_new_swimlane_structure_lies_on_its_page_and_comes_back_on_a_page_of_the_same_size() {
    for (orientation, paper, phases) in [
        ("horizontal", "landscape", 2),
        ("horizontal", "portrait", 2),
        ("vertical", "landscape", 2),
        ("vertical", "portrait", 0),
        ("horizontal", "landscape", 0),
    ] {
        let what = format!("{orientation} lanes, {phases} phases, a {paper} page");
        let dir = Dir::new();
        let mut s = blank_session();
        run(&mut s, "page.orientation", json!({ "orientation": paper }));
        run(&mut s, "swimlane.create", json!({"orientation": orientation, "lanes": 2, "phases": phases}));
        let (width, height) = (page_cell(&s, 1, "PageWidth"), page_cell(&s, 1, "PageHeight"));
        let doc = s.document().expect("a document");
        for shape in doc.page(1).expect("the page").shapes.iter() {
            let corners = shape_corners(doc, 1, shape.id).expect("corners");
            for (x, y) in corners {
                assert!(x > -1.0e-6 && x < width + 1.0e-6 && y > -1.0e-6 && y < height + 1.0e-6, "{what}: shape {} at {corners:?}", shape.id);
            }
        }
        let saved = save(&mut s, &dir);
        assert_eq!(counted(&saved, "drawio_write_page_grown"), 0, "{what}: {saved}");
        let back = reopened(&dir);
        assert!((page_cell(&back, 1, "PageHeight") - height).abs() < 1.0e-3, "{what}: the page comes back as high");
        assert!((page_cell(&back, 1, "PageWidth") - width).abs() < 1.0e-3, "{what}: the page comes back as wide");
    }
}

#[test]
fn a_page_saved_larger_than_it_is_says_so() {
    let dir = Dir::new();
    let mut s = blank_session();
    let (width, height) = (page_cell(&s, 1, "PageWidth"), page_cell(&s, 1, "PageHeight"));
    // A shape on the edges of the page is on it.
    let edge = drop_on(&mut s, 1, (width / 2.0, height / 2.0));
    let (w, h) = (shape_cell(&s, 1, edge, "Width"), shape_cell(&s, 1, edge, "Height"));
    run(&mut s, "shape.resize", json!({"id": edge, "x": 0.0, "y": height - h, "width": w, "height": h}));
    let saved = save(&mut s, &dir);
    assert_eq!(counted(&saved, "drawio_write_page_grown"), 0, "on the edge: {saved}");

    // One that reaches above the top, and one that reaches past the left side of the next page.
    drop_on(&mut s, 1, (width / 2.0, height));
    let next = id_of(&run(&mut s, "page.add", json!({})));
    drop_on(&mut s, next, (0.0, 3.0));
    let saved = save(&mut s, &dir);
    assert_eq!(counted(&saved, "drawio_write_page_grown"), 2, "{saved}");
    let back = reopened(&dir);
    assert!(page_cell(&back, 1, "PageHeight") > height + 1.0, "the page did come back larger");
}

// ---- a dashed line with flat ends ---------------------------------------------------------------------------------------------------------------

#[test]
fn a_dashed_line_with_flat_ends_is_written_as_the_page_draws_it_and_the_ends_are_named() {
    let dir = Dir::new();
    let mut s = blank_session();
    // Under a flat cap the page draws each mark a weight longer and each gap a weight shorter than the pattern's list; each reads back as the same pattern.
    let cases = [(2, "8 4"), (3, "1 4"), (9, "4 2"), (10, "1 2")];
    let ids: Vec<u32> = cases
        .iter()
        .zip([1.5, 3.0, 4.5, 6.0])
        .map(|(&(pattern, _), x)| {
            let id = drop_on(&mut s, 1, (x, 6.0));
            run(&mut s, "shape.format", json!({"ids": [id], "pattern": pattern, "weight": 3}));
            run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "LineCap", "formula": "1"}));
            id
        })
        .collect();
    let round = drop_on(&mut s, 1, (7.0, 3.0));
    run(&mut s, "shape.format", json!({"ids": [round], "pattern": 2, "weight": 3}));
    let saved = save(&mut s, &dir);
    let xml = written_xml(&dir);
    for (&(_, want), &id) in cases.iter().zip(&ids) {
        assert_eq!(key_of(&xml, &format!("s{id}"), "dashPattern").as_deref(), Some(want), "shape {id}");
    }
    assert_eq!(key_of(&xml, &format!("s{round}"), "dashPattern").as_deref(), Some("7 5"), "a round cap is written as the list");
    assert_eq!(counted(&saved, "drawio_write_effect_dropped"), 4, "{saved}");
    let back = reopened(&dir);
    let doc = back.document().expect("a document");
    let got: Vec<f64> = doc.page(1).expect("the page").shapes.iter().map(|shape| shape_cell(&back, 1, shape.id, "LinePattern")).collect();
    assert_eq!(got, [2.0, 3.0, 9.0, 10.0, 2.0], "each reads back as the pattern it was");
}

#[test]
fn a_dashed_line_that_a_theme_gives_flat_ends_is_written_as_the_page_draws_it() {
    let dir = Dir::new();
    let mut s = blank_session();
    let id = drop_on(&mut s, 1, (3.0, 6.0));
    run(&mut s, "shape.format", json!({"ids": [id], "pattern": 2, "weight": 3}));
    run(&mut s, "theme.apply", json!({"theme": "plumline", "variant": 3}));
    let saved = save(&mut s, &dir);
    assert_eq!(key_of(&written_xml(&dir), &format!("s{id}"), "dashPattern").as_deref(), Some("8 4"));
    assert_eq!(counted(&saved, "drawio_write_effect_dropped"), 1, "{saved}");
}

// ---- the titles of the phases of vertical swimlanes ---------------------------------------------------------------------------------------------

#[test]
fn the_titles_of_the_phases_of_vertical_swimlanes_stay_in_their_strip() {
    let dir = Dir::new();
    let mut s = blank_session();
    let made = run(&mut s, "swimlane.create", json!({"orientation": "vertical", "lanes": 2, "phases": 2}));
    let phases: Vec<u64> = made["phases"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
    let want = places(&picture(&mut s, &dir, "session.svg", 1), "Phase");
    assert_eq!(want.len(), 2, "the control: two titles");
    let saved = save(&mut s, &dir);
    assert_eq!(counted(&saved, "drawio_write_text_moved"), 0, "{saved}");
    let xml = written_xml(&dir);
    for id in phases {
        let words = cell(&xml, &format!("s{id}_text"));
        assert_eq!(attr(words, "parent").as_deref(), Some(format!("s{id}").as_str()), "{words}");
        assert_eq!(attr(words, "value").as_deref(), Some("Phase"), "{words}");
    }
    let mut back = reopened(&dir);
    let got = places(&picture(&mut back, &dir, "back.svg", 1), "Phase");
    assert_eq!(got.len(), want.len(), "{got:?}");
    for (got, want) in got.iter().zip(&want) {
        assert!((got.0 - want.0).abs() < 1.0 && (got.1 - want.1).abs() < 1.0, "a title moved: {got:?} from {want:?}");
    }
}
