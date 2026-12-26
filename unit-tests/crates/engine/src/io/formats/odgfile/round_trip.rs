//! What a person set on a drawing comes back from the file a save writes, or the save says what does not.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellName, Document, Links, Page, Passthrough, Placed, RawAttrs, RawElement, RawNode, Shape, ShapeList, Sheet, Style, Value,
};
use serde_json::{Value as Json, json};

use super::super::flatten::{Flattened, Look, flatten_model};
use super::drawings::drawing_with_masters;
use super::{DRAWING, NS};
use crate::Session;
use crate::io::check::{self, Class, seams::with_tamper};

/// A session whose files are in memory, for as long as it is held.
struct Trip(Session);

/// A change made to what a page holds of its master page.
type ChangeOfPage = fn(&mut diacraft_doc::OdfPage);

impl Trip {
    fn new() -> Trip {
        crate::memfs::use_on_this_thread(true);
        let mut s = Session::new();
        s.pin_clock(Some(1_900_000_000));
        s.execute("file.new", &json!({ "units": "us" })).unwrap();
        Trip(s)
    }

    fn run(&mut self, command: &str, params: Json) -> Json {
        self.0.execute(command, &params).unwrap_or_else(|why| panic!("{command}: {why}"))
    }

    fn draw(&mut self, tool: &str, points: Json) {
        self.run("shape.draw", json!({ "page": 1, "tool": tool, "points": points }));
    }

    fn set(&mut self, id: u32, cell: &str, formula: &str) {
        self.run("sheet.set_cell", json!({ "id": id, "cell": cell, "formula": formula }));
    }

    /// Saves the drawing under this name and opens the file. → what the save answered.
    fn saved_and_opened(&mut self, name: &str) -> Json {
        let path = format!("/web/{name}");
        let saved = self.run("file.save_as", json!({ "path": path }));
        self.run("file.open", json!({ "path": path }));
        saved
    }

    fn value(&mut self, id: u32, cell: &str) -> Json {
        self.run("sheet.cell", json!({ "id": id, "cell": cell }))["value"].clone()
    }
}

impl Drop for Trip {
    fn drop(&mut self) {
        crate::memfs::use_on_this_thread(false);
    }
}

#[test]
fn the_text_margins_and_place_of_a_new_line_come_back_from_an_odg() {
    let mut trip = Trip::new();
    trip.draw("line", json!([[1.0, 1.0], [4.0, 1.0]]));
    trip.run("shape.set_text", json!({ "id": 1, "text": "yes" }));
    trip.set(1, "LeftMargin", "0.3 in");
    trip.set(1, "VerticalAlign", "2");
    let held = [trip.value(1, "LeftMargin"), trip.value(1, "VerticalAlign")];
    let saved = trip.saved_and_opened("line.odg");
    let back = [trip.value(1, "LeftMargin"), trip.value(1, "VerticalAlign")];
    assert_eq!(back, held, "and the save said {}", saved["warnings"]);
}

#[test]
fn the_line_end_of_a_new_shape_with_an_open_outline_comes_back_from_an_odg() {
    let mut trip = Trip::new();
    trip.draw("rectangle", json!([[1.0, 1.0], [3.0, 2.0]]));
    // Three sides of the rectangle: an open path, which draws its line ends.
    trip.run("sheet.delete_row", json!({ "id": 1, "section": "Geometry1", "row": 5 }));
    trip.set(1, "Geometry1.NoFill", "1");
    trip.set(1, "EndArrow", "4");
    let saved = trip.saved_and_opened("path.odg");
    assert_eq!(trip.value(1, "EndArrow"), json!(4.0), "and the save said {}", saved["warnings"]);
}

#[test]
fn a_drawing_with_a_guide_saved_as_an_odg_has_no_difference_to_tell() {
    let mut trip = Trip::new();
    trip.run("guide.add", json!({ "page": 1, "orientation": "vertical", "at": 2.5 }));
    let saved = trip.saved_and_opened("guide.odg");
    assert_eq!(trip.run("guide.list", json!({ "page": 1 }))["guides"].as_array().map(Vec::len), Some(1), "the guide came back");
    assert_eq!(saved["checked"]["classes"], json!([]));
}

#[test]
fn properties_set_on_a_drawing_opened_from_an_odg_are_in_the_file_of_another_type() {
    for name in ["other.diacraft", "other.vsdx"] {
        let mut trip = Trip::new();
        trip.draw("rectangle", json!([[1.0, 1.0], [3.0, 2.0]]));
        trip.saved_and_opened("plain.odg");
        trip.run("document.set_properties", json!({ "title": "Plan", "author": "Ann" }));
        let saved = trip.saved_and_opened(name);
        let back = trip.run("document.properties", json!({}));
        assert_eq!(
            (&back["title"], &back["author"]),
            (&json!("Plan"), &json!("Ann")),
            "{name}: the save said {} and {}",
            saved["warnings"],
            saved["checked"]["classes"]
        );
    }
}

#[test]
fn a_comment_of_an_odg_is_saved_in_a_vsdx_file_with_nothing_to_warn_of() {
    let mut trip = Trip::new();
    trip.draw("rectangle", json!([[1.0, 1.0], [3.0, 2.0]]));
    trip.run("comment.add", json!({ "id": 1, "text": "look here" }));
    trip.saved_and_opened("noted.odg");
    let saved = trip.saved_and_opened("noted.vsdx");
    assert_eq!(trip.run("comment.list", json!({}))["comments"][0]["text"], json!("look here"), "the comment is in the file whole");
    assert_eq!(saved["warnings"], json!([]));
}

#[test]
fn a_second_line_in_one_text_and_a_changed_field_in_another_are_saved_in_an_odg() {
    let mut trip = Trip::new();
    trip.draw("rectangle", json!([[1.0, 1.0], [3.0, 2.0]]));
    trip.draw("rectangle", json!([[4.0, 1.0], [6.0, 2.0]]));
    trip.run("text.insert_field", json!({ "id": 2, "category": "geometry", "field": "width" }));
    trip.saved_and_opened("field.odg");
    trip.run("shape.set_text", json!({ "id": 1, "text": "a\nb" }));
    trip.run("shape.resize", json!({ "id": 2, "x": 4.0, "y": 1.0, "width": 3.0, "height": 1.0 }));
    let saved = trip.0.execute("file.save", &json!({}));
    assert!(saved.is_ok(), "{}", saved.unwrap_err());
}

#[test]
fn a_hidden_text_of_a_drawing_opened_from_an_odg_can_be_changed_and_saved() {
    let graph = r#"<graphml xmlns="http://graphml.graphdrawing.org/xmlns" xmlns:y="http://www.yworks.com/xml/graphml">
        <key for="node" id="d0" yfiles.type="nodegraphics"/><graph id="G" edgedefault="directed"><node id="a"><data key="d0"><y:ShapeNode>
        <y:Geometry height="60" width="90" x="0" y="0"/><y:NodeLabel visible="false">old</y:NodeLabel><y:Shape type="rectangle"/>
        </y:ShapeNode></data></node></graph></graphml>"#;
    let mut trip = Trip::new();
    crate::memfs::write(std::path::Path::new("/web/hidden.graphml"), graph.as_bytes()).unwrap();
    trip.run("file.open", json!({ "path": "/web/hidden.graphml" }));
    trip.saved_and_opened("hidden.odg");
    trip.run("shape.set_text", json!({ "id": 1, "text": "new" }));
    let saved = trip.0.execute("file.save", &json!({}));
    assert!(saved.is_ok(), "{}", saved.unwrap_err());
}

/// The characters of the first shape of the drawing.
fn words(trip: &Trip) -> String {
    let shape = trip.0.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap();
    let parts = shape.text.iter().flat_map(|text| &text.parts);
    parts.filter_map(|part| if let diacraft_doc::TextPart::Chars(chars) = part { Some(chars.as_ref()) } else { None }).collect()
}

/// The bytes of the file at `path`.
fn held_file(path: &str) -> Vec<u8> {
    let path = std::path::Path::new(path);
    let (bytes, _) = crate::memfs::read(path, u64::MAX).unwrap();
    crate::memfs::put(path, bytes.clone(), crate::memfs::Keep::Held).unwrap();
    bytes.to_vec()
}

/// The text of the part `name` of the package at `path`.
fn part(path: &str, name: &str) -> String {
    let file = diacraft_odg::package::Package::read(&held_file(path), &Default::default()).unwrap();
    String::from_utf8(file.part(name).unwrap().to_vec()).unwrap()
}

/// Whether a paragraph of the drawing in the file holds these characters.
fn markup_holds(path: &str, characters: &str) -> bool {
    part(path, "content.xml").contains(&format!(">{characters}</text:"))
}

#[test]
fn a_hidden_text_is_kept_out_of_the_markup_until_it_is_shown_again() {
    let graph = r#"<graphml xmlns="http://graphml.graphdrawing.org/xmlns" xmlns:y="http://www.yworks.com/xml/graphml">
        <key for="node" id="d0" yfiles.type="nodegraphics"/><graph id="G" edgedefault="directed"><node id="a"><data key="d0"><y:ShapeNode>
        <y:Geometry height="60" width="90" x="0" y="0"/><y:NodeLabel visible="false">old</y:NodeLabel><y:Shape type="rectangle"/>
        </y:ShapeNode></data></node></graph></graphml>"#;
    let mut trip = Trip::new();
    crate::memfs::write(std::path::Path::new("/web/shown.graphml"), graph.as_bytes()).unwrap();
    trip.run("file.open", json!({ "path": "/web/shown.graphml" }));
    trip.saved_and_opened("shown.odg");
    trip.run("shape.set_text", json!({ "id": 1, "text": "new" }));
    trip.run("file.save", json!({}));
    assert!(!markup_holds("/web/shown.odg", "new"), "a hidden text is written as no characters");
    trip.run("file.open", json!({ "path": "/web/shown.odg" }));
    assert_eq!(words(&trip), "new");
    trip.set(1, "HideText", "0");
    let saved = trip.run("file.save", json!({}));
    assert_eq!(saved["checked"]["classes"], json!([]));
    assert!(markup_holds("/web/shown.odg", "new"), "a text that is shown is written");
    trip.run("file.open", json!({ "path": "/web/shown.odg" }));
    assert_eq!(words(&trip), "new");
}

/// The `ID` of each page of the drawing, in order.
fn page_ids(trip: &Trip) -> Vec<u32> {
    trip.0.document().unwrap().pages.iter().map(|page| page.id).collect()
}

/// Each page's name, whether it is a background page and the name of the page behind it, in the order of the names (a file puts the background pages last).
fn page_ties(trip: &Trip) -> Vec<(String, bool, Option<String>)> {
    let doc = trip.0.document().unwrap();
    let name = |id: u32| doc.pages.iter().find(|page| page.id == id).map(|page| page.name.to_string());
    let mut ties: Vec<_> = doc.pages.iter().map(|page| (page.name.to_string(), page.background, page.back_page.and_then(name))).collect();
    ties.sort();
    ties
}

/// Makes the page at `back` a background page and the page behind the one at `front`, each by its place among the pages.
fn give_background(trip: &mut Trip, front: usize, back: usize) {
    let ids = page_ids(trip);
    trip.run("page.type", json!({ "page": ids[back], "type": "background" }));
    trip.run("page.background", json!({ "page": ids[front], "background": ids[back] }));
}

/// Saves into the file, and has the save tell no difference and give no warning.
fn save_says_nothing(trip: &mut Trip, case: &str) {
    let saved = trip.run("file.save", json!({}));
    assert_eq!(told(&saved), Vec::<Json>::new(), "{case}: {}", saved["checked"]);
    assert_eq!(saved["warnings"], json!([]), "{case}");
}

#[test]
fn a_background_page_given_to_a_page_of_an_odg_is_no_difference_to_tell() {
    for (case, turn) in [("two sizes", true), ("one size", false)] {
        let mut trip = Trip::new();
        trip.draw("rectangle", json!([[1.0, 1.0], [3.0, 2.0]]));
        trip.run("page.add", json!({ "like": 1 }));
        if turn {
            // A background page of another size than page 1, which the file gives a master page of its own.
            trip.run("page.orientation", json!({ "page": 2, "orientation": "landscape" }));
        }
        trip.saved_and_opened("pages.odg");
        give_background(&mut trip, 0, 1);
        save_says_nothing(&mut trip, case);
        trip.run("file.open", json!({ "path": "/web/pages.odg" }));
        let expected = [("Page-1".to_owned(), false, Some("Page-2".to_owned())), ("Page-2".to_owned(), true, None)];
        assert_eq!(page_ties(&trip), expected, "{case}");
    }
}

#[test]
fn a_background_page_taken_off_a_page_of_an_odg_again_is_no_difference_to_tell() {
    let mut trip = Trip::new();
    trip.run("page.add", json!({ "like": 1 }));
    trip.saved_and_opened("off.odg");
    give_background(&mut trip, 0, 1);
    save_says_nothing(&mut trip, "given");
    trip.run("page.background", json!({ "page": 1, "background": null }));
    save_says_nothing(&mut trip, "taken off");
    trip.run("page.type", json!({ "page": 2, "type": "foreground" }));
    save_says_nothing(&mut trip, "a foreground page again");
}

#[test]
fn a_background_page_beside_a_third_page_of_an_odg_is_no_difference_to_tell() {
    // Pages 1 and 3 share a master page; page 2 is turned, so it has one of its own.
    for (front, back) in [(0, 2), (2, 0), (0, 1)] {
        let mut trip = Trip::new();
        trip.run("page.add", json!({ "like": 1 }));
        trip.run("page.add", json!({ "like": 1 }));
        trip.run("page.orientation", json!({ "page": 2, "orientation": "landscape" }));
        trip.saved_and_opened("three.odg");
        give_background(&mut trip, front, back);
        let given = page_ties(&trip);
        let case = format!("page {back} behind page {front}");
        save_says_nothing(&mut trip, &case);
        trip.run("file.open", json!({ "path": "/web/three.odg" }));
        assert_eq!(page_ties(&trip), given, "{case}");
    }
}

/// Gives each master page and each page layout of the file a name of its own.
fn assert_each_name_once(path: &str) {
    let styles = part(path, "styles.xml");
    for tag in ["<style:master-page style:name=\"", "<style:page-layout style:name=\""] {
        let names: Vec<&str> = styles.split(tag).skip(1).map(|rest| rest.split('"').next().unwrap()).collect();
        assert_eq!(names.iter().collect::<HashSet<_>>().len(), names.len(), "{path}: {names:?}");
    }
}

/// A drawing of one rectangle, changed by `pages`, saved as an `.odg` and opened, changed by `after`, saved as a drawing of DiaCraft's own and opened, and then saved as a whole new `.odg`:
/// nothing is refused or told, and the pages of the new file are as they were.
fn save_a_whole_new_odg(case: &str, pages: &[(&str, Json)], after: impl FnOnce(&mut Trip)) {
    let mut trip = Trip::new();
    trip.draw("rectangle", json!([[1.0, 1.0], [3.0, 2.0]]));
    for (command, params) in pages {
        trip.run(command, params.clone());
    }
    trip.saved_and_opened("first.odg");
    after(&mut trip);
    let ties = page_ties(&trip);
    trip.saved_and_opened("kept.diacraft");
    let saved = trip.run("file.save_as", json!({ "path": "/web/whole.odg" }));
    assert_eq!(told(&saved), Vec::<Json>::new(), "{case}: {}", saved["checked"]);
    assert_eq!(saved["warnings"], json!([]), "{case}");
    assert_each_name_once("/web/whole.odg");
    trip.run("file.open", json!({ "path": "/web/whole.odg" }));
    assert_eq!(page_ties(&trip), ties, "{case}");
}

#[test]
fn a_background_page_named_by_a_new_page_saves_into_a_whole_new_odg() {
    for (case, turn) in [("one size", false), ("two sizes", true)] {
        save_a_whole_new_odg(case, &[], |trip| {
            trip.run("page.add", json!({ "like": 1 }));
            if turn {
                trip.run("page.orientation", json!({ "page": 2, "orientation": "landscape" }));
            }
            give_background(trip, 1, 0);
        });
    }
}

#[test]
fn a_background_page_of_pages_that_shared_a_master_page_saves_into_a_whole_new_odg() {
    let two = [("page.add", json!({ "like": 1 }))];
    let three = [("page.add", json!({ "like": 1 })), ("page.add", json!({ "like": 1 }))];
    save_a_whole_new_odg("page 2 behind page 1", &two, |trip| give_background(trip, 0, 1));
    save_a_whole_new_odg("page 1 behind page 2", &two, |trip| give_background(trip, 1, 0));
    save_a_whole_new_odg("page 1 behind page 2, a third page beside", &three, |trip| give_background(trip, 1, 0));
}

#[test]
fn a_background_page_of_another_size_saves_into_a_whole_new_odg() {
    let turned = [("page.add", json!({ "like": 1 })), ("page.orientation", json!({ "page": 2, "orientation": "landscape" }))];
    save_a_whole_new_odg("the turned page behind", &turned, |trip| give_background(trip, 0, 1));
    save_a_whole_new_odg("the turned page in front", &turned, |trip| give_background(trip, 1, 0));
}

#[test]
fn a_whole_new_odg_of_pages_that_are_all_new_names_each_master_page_once() {
    save_a_whole_new_odg("the first page taken away", &[], |trip| {
        trip.run("page.add", json!({ "like": 1 }));
        trip.run("page.delete", json!({ "id": 1 }));
    });
}

/// A flat drawing of two pages that name one blank master page.
fn flat_two_pages() -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><office:document {NS} office:version=\"1.3\" office:mimetype=\"{DRAWING}\"><office:styles/><office:automatic-styles><style:page-layout style:name=\"PM1\"><style:page-layout-properties fo:page-width=\"21cm\" fo:page-height=\"29.7cm\" style:print-orientation=\"portrait\"/></style:page-layout></office:automatic-styles><office:master-styles><draw:layer-set><draw:layer draw:name=\"layout\"/></draw:layer-set><style:master-page style:name=\"Default\" style:page-layout-name=\"PM1\"/></office:master-styles><office:body><office:drawing><draw:page draw:name=\"p1\" draw:master-page-name=\"Default\"/><draw:page draw:name=\"p2\" draw:master-page-name=\"Default\"/></office:drawing></office:body></office:document>"
    )
}

#[test]
fn a_drawing_of_a_flat_file_takes_a_background_page_once_it_is_a_package() {
    let mut trip = Trip::new();
    let flat = flat_two_pages();
    // Held, not read once: the test opens it twice.
    crate::memfs::put(std::path::Path::new("/web/two.fodg"), flat.clone().into_bytes(), crate::memfs::Keep::Held).unwrap();
    trip.run("file.open", json!({ "path": "/web/two.fodg" }));
    trip.saved_and_opened("two.odg");
    give_background(&mut trip, 0, 1);
    save_says_nothing(&mut trip, "a package made of a flat drawing");
    // The flat file itself has no place for a page change: its save says so, and writes nothing.
    trip.run("file.open", json!({ "path": "/web/two.fodg" }));
    give_background(&mut trip, 0, 1);
    let why = trip.0.execute("file.save", &json!({})).unwrap_err().to_string();
    assert!(why.contains("cannot add the change to"), "{why}");
    assert_eq!(held_file("/web/two.fodg"), flat.into_bytes());
}

/// A drawing as another program writes one: a master page with a shape, and a blank one with a page fill and an element of its own, which both pages name.
fn drawing_of_another_program() -> Vec<u8> {
    let rect = r#"<draw:rect draw:layer="layout" svg:x="1cm" svg:y="1cm" svg:width="2cm" svg:height="1cm"/>"#;
    let forms = r#"<office:forms xmlns:form="urn:oasis:names:tc:opendocument:xmlns:form:1.0" form:apply-design-mode="false"/>"#;
    let masters = format!(
        "<style:master-page style:name=\"Other\" style:page-layout-name=\"PM1\" draw:style-name=\"Mdp0\">{rect}</style:master-page><style:master-page style:name=\"Default\" style:page-layout-name=\"PM1\" draw:style-name=\"Mdp1\">{forms}</style:master-page>"
    );
    let pages = "<draw:page draw:name=\"p1\" draw:master-page-name=\"Default\"/><draw:page draw:name=\"p2\" draw:master-page-name=\"Default\"/>";
    let looks = "<style:style style:name=\"Mdp0\" style:family=\"drawing-page\"><style:drawing-page-properties draw:fill=\"none\"/></style:style><style:style style:name=\"Mdp1\" style:family=\"drawing-page\"><style:drawing-page-properties draw:fill=\"solid\" draw:fill-color=\"#ff0000\"/></style:style>";
    drawing_with_masters(&masters, pages, looks)
}

/// The session on [`drawing_of_another_program`] with its second page behind its first.
fn drawing_of_another_program_given_a_background() -> Trip {
    let mut trip = Trip::new();
    crate::memfs::write(std::path::Path::new("/web/other.odg"), &drawing_of_another_program()).unwrap();
    trip.run("file.open", json!({ "path": "/web/other.odg" }));
    give_background(&mut trip, 0, 1);
    trip
}

#[test]
fn a_background_page_keeps_what_the_blank_master_page_it_takes_over_held() {
    let mut trip = drawing_of_another_program_given_a_background();
    save_says_nothing(&mut trip, "the drawing of another program");
    let styles = part("/web/other.odg", "styles.xml");
    let from = styles.find("<style:master-page style:name=\"Default\"").unwrap();
    let taken_over = &styles[from..from + styles[from..].find("</style:master-page>").unwrap()];
    assert!(taken_over.contains("draw:style-name=\"Mdp1\""), "the page fill: {taken_over}");
    assert!(taken_over.contains("<office:forms"), "the element of its own: {taken_over}");
    assert!(styles.contains("draw:fill-color=\"#ff0000\""), "the style of the page fill");
    trip.run("file.open", json!({ "path": "/web/other.odg" }));
    let expected = [("Other".to_owned(), true, None), ("p1".to_owned(), false, Some("p2".to_owned())), ("p2".to_owned(), true, None)];
    assert_eq!(page_ties(&trip), expected);
}

#[test]
fn a_copy_of_a_new_background_page_for_another_size_names_its_page_fill() {
    // Page 1 is landscape on a master page of its own, listed first; page 2 is on one that names a red fill.
    let looks = "<style:page-layout style:name=\"PM2\"><style:page-layout-properties fo:page-width=\"29.7cm\" fo:page-height=\"21cm\" style:print-orientation=\"landscape\"/></style:page-layout><style:style style:name=\"Mdp0\" style:family=\"drawing-page\"><style:drawing-page-properties draw:fill=\"none\"/></style:style><style:style style:name=\"Mdp1\" style:family=\"drawing-page\"><style:drawing-page-properties draw:fill=\"solid\" draw:fill-color=\"#ff0000\"/></style:style>";
    let masters = "<style:master-page style:name=\"Side\" style:page-layout-name=\"PM2\" draw:style-name=\"Mdp0\"/><style:master-page style:name=\"Default\" style:page-layout-name=\"PM1\" draw:style-name=\"Mdp1\"/>";
    let pages = "<draw:page draw:name=\"p1\" draw:master-page-name=\"Side\"/><draw:page draw:name=\"p2\" draw:master-page-name=\"Default\"/>";
    let mut trip = Trip::new();
    crate::memfs::write(std::path::Path::new("/web/sizes.odg"), &drawing_with_masters(masters, pages, looks)).unwrap();
    trip.run("file.open", json!({ "path": "/web/sizes.odg" }));
    give_background(&mut trip, 0, 1);
    save_says_nothing(&mut trip, "a copy for another size");
    let (content, styles) = (part("/web/sizes.odg", "content.xml"), part("/web/sizes.odg", "styles.xml"));
    let named = content.split("draw:name=\"p1\"").nth(1).unwrap().split("draw:master-page-name=\"").nth(1).unwrap().split('"').next().unwrap();
    let copy = styles.split(&format!("<style:master-page style:name=\"{named}\"")).nth(1).unwrap().split('>').next().unwrap();
    assert!(copy.contains("draw:style-name=\"Mdp1\""), "the master page of page 1: {copy}");
}

/// Changes what the background page `p2` of the drawing holds of its master page.
fn change_master_of_p2(doc: &mut Document, change: fn(&mut diacraft_doc::OdfPage)) {
    for at in 0..doc.pages.len() {
        let Some(page) = doc.pages.get(at).filter(|page| page.background && &*page.name == "p2") else { continue };
        let mut own = Page::clone(page);
        change(&mut own.ext.make_mut().odf);
        let _ = doc.pages.set(at, Arc::new(own));
    }
}

#[test]
fn a_master_page_that_a_background_page_does_not_hold_whole_is_still_told() {
    let losses: [(&str, ChangeOfPage); 2] =
        [("its page fill", |odf| odf.master_page_attrs = RawAttrs::new()), ("its element", |odf| odf.kept.kept = Passthrough::default())];
    for (lost, change) in losses {
        let mut trip = drawing_of_another_program_given_a_background();
        let saved = with_tamper(move |doc| change_master_of_p2(doc, change), || trip.run("file.save", json!({})));
        assert!(told(&saved).contains(&json!("style-content")), "{lost}: {}", saved["checked"]);
    }
}

#[test]
fn a_copy_of_an_organization_chart_position_in_an_odg_is_no_difference_to_tell() {
    let mut trip = Trip::new();
    trip.run("shape.drop", json!({ "stencil": "orgchart", "master": "orgchart.executive", "page": 1, "x": 3.0, "y": 5.0 }));
    trip.saved_and_opened("chart.odg");
    trip.run("shape.duplicate", json!({ "ids": [1], "page": 1 }));
    let saved = trip.run("file.save", json!({}));
    assert_eq!(saved["checked"]["classes"], json!([]));
}

#[test]
fn a_new_vsdx_file_saved_as_an_odg_has_no_difference_to_tell() {
    let mut trip = Trip::new();
    trip.draw("rectangle", json!([[1.0, 1.0], [3.0, 2.0]]));
    trip.saved_and_opened("plain.vsdx");
    let saved = trip.saved_and_opened("plain.odg");
    assert_eq!(saved["checked"]["classes"], json!([]));
}

/// Applies `change` to each shape of the drawing's first page, members of groups among them: a loss planted in the drawing that a save reads back.
fn damage(doc: &mut Document, change: fn(&mut Shape)) {
    fn damaged(list: &ShapeList, change: fn(&mut Shape)) -> ShapeList {
        let shapes = list.iter().map(|shape| {
            let mut own = Shape::clone(shape);
            change(&mut own);
            own.children = damaged(&own.children, change);
            Arc::new(own)
        });
        ShapeList::from_vec(shapes.collect())
    }
    let mut page = Page::clone(doc.pages.get(0).unwrap());
    page.shapes = damaged(&page.shapes, change);
    let _ = doc.pages.set(0, Arc::new(page));
}

/// The classes a save said differ.
fn told(saved: &Json) -> Vec<Json> {
    saved["checked"]["classes"].as_array().unwrap().iter().map(|class| class["class"].clone()).collect()
}

#[test]
fn a_fill_of_its_own_that_a_guide_loses_is_still_told() {
    let mut trip = Trip::new();
    let guide = trip.run("guide.add", json!({ "page": 1, "orientation": "vertical", "at": 2.5 }))["id"].as_u64().unwrap();
    trip.set(u32::try_from(guide).unwrap(), "FillForegnd", "RGB(1,2,3)");
    let saved = with_tamper(
        |doc| damage(doc, |shape| drop(Arc::make_mut(&mut shape.sheet).remove_cell(&CellAddr::direct("FillForegnd")))),
        || trip.run("file.save_as", json!({ "path": "/web/guide-fill.odg" })),
    );
    assert!(told(&saved).contains(&json!("style-content")), "{}", saved["checked"]);
}

/// A session on a drawing opened from an `.odg` that holds one guide, and the guide's `ID`.
fn guide_of_an_odg(name: &str) -> (Trip, u32) {
    let mut trip = Trip::new();
    let added = trip.run("guide.add", json!({ "page": 1, "orientation": "vertical", "at": 2.5 }));
    trip.saved_and_opened(name);
    (trip, u32::try_from(added["id"].as_u64().unwrap()).unwrap())
}

#[test]
fn a_fill_of_its_own_that_a_guide_loses_in_a_save_into_the_file_is_still_told() {
    let (mut trip, guide) = guide_of_an_odg("guide-lost.odg");
    trip.set(guide, "FillForegnd", "RGB(1,2,3)");
    let saved = with_tamper(
        |doc| damage(doc, |shape| drop(Arc::make_mut(&mut shape.sheet).remove_cell(&CellAddr::direct("FillForegnd")))),
        || trip.run("file.save", json!({})),
    );
    assert!(told(&saved).contains(&json!("style-content")), "{}", saved["checked"]);
}

#[test]
fn a_fill_of_its_own_set_on_a_guide_is_in_the_file_after_a_save_into_it() {
    let (mut trip, guide) = guide_of_an_odg("guide-kept.odg");
    trip.set(guide, "FillForegnd", "RGB(1,2,3)");
    let held = trip.value(guide, "FillForegnd");
    let saved = trip.run("file.save", json!({}));
    assert_eq!(told(&saved), Vec::<Json>::new(), "{}", saved["checked"]);
    trip.run("file.open", json!({ "path": "/web/guide-kept.odg" }));
    assert_eq!(trip.value(guide, "FillForegnd"), held);
}

#[test]
fn a_group_name_that_is_neither_the_old_one_nor_the_given_one_is_still_told() {
    let mut trip = Trip::new();
    trip.run("shape.drop", json!({ "stencil": "orgchart", "master": "orgchart.executive", "page": 1, "x": 3.0, "y": 5.0 }));
    trip.saved_and_opened("renamed.odg");
    trip.run("shape.duplicate", json!({ "ids": [1], "page": 1 }));
    let rename = |shape: &mut Shape| {
        if shape.name_u.as_deref().is_some_and(|name| name.starts_with("Group_")) {
            shape.name_u = Some(Arc::from("Another"));
            shape.name = Some(Arc::from("Another"));
        }
    };
    let saved = with_tamper(move |doc| damage(doc, rename), || trip.run("file.save", json!({})));
    assert_eq!(told(&saved), [json!("shape-attributes")]);
}

#[test]
fn a_master_page_that_a_page_still_names_is_told_when_the_file_lacks_it() {
    let mut trip = Trip::new();
    trip.draw("rectangle", json!([[1.0, 1.0], [3.0, 2.0]]));
    trip.saved_and_opened("masters.odg");
    // The page stays on the master page the file gave it.
    trip.draw("rectangle", json!([[4.0, 1.0], [6.0, 2.0]]));
    let saved =
        with_tamper(|doc| doc.ext.make_mut().odf.styles.retain(|style| &*style.family != "master:master-page"), || trip.run("file.save", json!({})));
    assert_eq!(told(&saved), [json!("style-content")]);
}

#[test]
fn an_element_of_the_document_is_told_when_it_is_lost_beside_an_empty_list_of_snap_angles() {
    let element = |name: &str| RawNode::Element(RawElement { name: Arc::from(name), attrs: RawAttrs::new(), children: Vec::new() });
    let trip = Trip::new();
    let after = trip.0.document().unwrap().clone();
    let mut before = after.clone();
    before.passthrough = Passthrough::from_nodes(["SnapAngles", "Another"].map(|name| Placed { after: 0, node: element(name) }).to_vec());
    let check::Outcome::Checked(checked) = check::compare(&before, &after, false) else { panic!("the drawings were not compared") };
    let classes: Vec<Class> = checked.classes.iter().map(|differs| differs.class).collect();
    assert_eq!(classes, [Class::KeptData]);
}

/// Gives each shape of the drawing a style sheet of its own links for the line and the text, which holds these numbers.
fn styled(trip: &mut Trip, cells: &[(&str, f64)]) {
    trip.0
        .edit("Style", |doc| {
            let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
            for (name, value) in cells {
                sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_number(*value).unwrap()));
            }
            let (raw, passthrough, ext) = Default::default();
            doc.styles.push(Arc::new(Style { id: 7, name: Some(Arc::from("Own")), name_u: None, sheet: Arc::new(sheet), raw, passthrough, ext }));
            damage(doc, |shape| {
                let links = &mut Arc::make_mut(&mut shape.sheet).links;
                (links.line, links.text) = (Some(7), Some(7));
            });
            Ok(())
        })
        .unwrap();
}

#[test]
fn a_copy_for_an_odg_takes_what_a_style_sheet_gives_a_new_line_and_a_new_open_shape() {
    let mut trip = Trip::new();
    trip.draw("line", json!([[1.0, 1.0], [4.0, 1.0]]));
    trip.draw("rectangle", json!([[1.0, 2.0], [3.0, 3.0]]));
    trip.run("sheet.delete_row", json!({ "id": 2, "section": "Geometry1", "row": 5 }));
    trip.set(2, "Geometry1.NoFill", "1");
    styled(&mut trip, &[("LeftMargin", 0.25), ("EndArrow", 4.0), ("EndArrowSize", 3.0)]);
    let copy = flatten_model(trip.0.document().unwrap(), &Flattened::default(), u64::MAX, Look::Said).unwrap().doc.unwrap();
    let held = |id: u32, name: &str| {
        let shape = copy.pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == id).unwrap();
        shape.sheet.cells.get(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number)
    };
    assert_eq!(
        [held(1, "LeftMargin"), held(1, "EndArrow"), held(2, "EndArrow"), held(2, "EndArrowSize")],
        [Some(0.25), Some(4.0), Some(4.0), Some(3.0)]
    );
}

#[test]
fn the_size_of_a_line_end_that_a_new_line_has_none_of_comes_back_from_an_odg() {
    let mut trip = Trip::new();
    trip.draw("line", json!([[1.0, 1.0], [4.0, 1.0]]));
    trip.set(1, "BeginArrowSize", "4");
    let saved = trip.saved_and_opened("size.odg");
    assert_eq!(trip.value(1, "BeginArrowSize"), json!(4.0), "and the save said {}", saved["warnings"]);
}

#[test]
fn a_property_taken_away_before_a_save_of_another_type_stays_away() {
    for name in ["gone.diacraft", "gone.vsdx"] {
        let mut trip = Trip::new();
        trip.draw("rectangle", json!([[1.0, 1.0], [3.0, 2.0]]));
        trip.run("document.set_properties", json!({ "company": "Acme", "author": "Ann" }));
        trip.saved_and_opened("full.odg");
        trip.run("document.set_properties", json!({ "company": "" }));
        let saved = trip.saved_and_opened(name);
        let back = trip.run("document.properties", json!({}));
        assert_eq!(
            (back["company"].as_str().unwrap_or_default(), &back["author"]),
            ("", &json!("Ann")),
            "{name}: the save said {} and {}",
            saved["warnings"],
            saved["checked"]["classes"]
        );
    }
}
