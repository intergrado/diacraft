//! The Spelling window over two shapes that hold one `ID` on a page: it shows and changes the shape the word is in.

use diacraft_engine::doc::{Owner, ShapeRef, TextPart};
use diacraft_engine::draw::shown_parts_with;
use diacraft_proof::{Load, Sources};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, cell, shape_with};
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::edit::text::editing::{edit_window_with, key};
use crate::support::{Rest, TempDir, Window, click, run_command};
use diacraft_engine::draw::worked::Worked;

const WORDS: &[&str] = &["a", "cat", "dog", "good", "mat", "the"];
/// The `ID` both shapes hold.
const ID: u32 = 5;

fn box_of(pin_x: f64, text: &str) -> String {
    let cells = [("PinX", pin_x), ("PinY", 4.0), ("Width", 2.0), ("Height", 1.0), ("LocPinX", 1.0), ("LocPinY", 0.5)];
    let cells: String = cells.iter().map(|(name, value)| cell(name, &value.to_string())).collect();
    shape_with(ID, r#" Type="Shape""#, &format!("{cells}<Text>{text}</Text>"))
}

/// A window on a drawing of one page with two shapes of `ID` 5, at the left `first` and at the right `second`.
fn twins(first: &str, second: &str) -> (Window, TempDir) {
    let words = format!("{}\n{}\n", WORDS.len(), WORDS.join("\n"));
    let english = diacraft_engine::doc::lang::parse("en-US").unwrap();
    Sources::new(Load::Now).register(&english, b"SET UTF-8\n", words.as_bytes()).unwrap();
    let sheet = format!("{}{}", cell("PageWidth", "8.5"), cell("PageHeight", "11"));
    let page = PageSpec::new(1, "Page-1").sheet(&sheet).shapes(&(box_of(2.0, first) + &box_of(6.0, second)));
    let dir = TempDir::new("twins");
    let path = dir.file("twins.vsdx");
    std::fs::write(&path, VsdxBuilder::new().page(page).build()).unwrap();
    let mut w = edit_window_with([1280.0, 800.0], |app| app);
    run_command(&mut w, "file.open", json!({"path": path.to_str().unwrap()}));
    (w, dir)
}

/// The characters of each of the page's shapes, back to front.
fn texts(w: &Window) -> Vec<String> {
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let worked = Worked::new(doc);
    let count = doc.shapes_of(Owner::Page(page)).map_or(0, |shapes| shapes.len());
    (0..u32::try_from(count).unwrap())
        .map(|at| {
            shown_parts_with(&worked, &ShapeRef::top(Owner::Page(page), at))
                .iter()
                .filter_map(|part| if let TextPart::Chars(c) = part { Some(c.to_string()) } else { None })
                .collect()
        })
        .collect()
}

fn f7(w: &mut Window) {
    key(w, Key::F7, Modifiers::NONE);
    w.rest();
}

fn pick(w: &mut Window, name: &str) {
    let element = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).clone();
    assert!(element.enabled, "{name} is greyed");
    click(w, element.rect.center());
    w.rest();
}

fn word(w: &Window) -> Option<&str> {
    w.state().spelling_dialog_word()
}

#[test]
fn change_at_the_second_shape_of_an_id_changes_that_shape_alone() {
    let (mut w, _dir) = twins("teh good", "teh cat");
    f7(&mut w);
    assert_eq!(word(&w), Some("teh"));
    pick(&mut w, "spelling.ignore");
    assert_eq!(word(&w), Some("teh"), "the second shape's word");
    pick(&mut w, "spelling.change");
    assert_eq!(texts(&w), ["teh good", "the cat"]);
}

#[test]
fn delete_at_the_second_shape_of_an_id_deletes_in_that_shape_alone() {
    let (mut w, _dir) = twins("the the dog", "cat the the");
    f7(&mut w);
    pick(&mut w, "spelling.ignore");
    pick(&mut w, "spelling.delete");
    assert_eq!(texts(&w), ["the the dog", "cat the"]);
}

#[test]
fn the_window_shows_the_line_of_the_second_shape_and_opens_no_view_of_the_first() {
    let (mut w, _dir) = twins("teh good", "teh cat");
    f7(&mut w);
    assert_eq!(w.state().edited_text_shape(), Some(ID), "the first shape of the ID is open for reading");
    pick(&mut w, "spelling.ignore");
    w.get_by_label("teh cat");
    assert_eq!(w.state().edited_text_shape(), None, "no view of a shape that an ID alone would open");
    assert!(w.state().element("spelling.card").is_some());
}
