//! The letters of a file are formatted as they are here. A shape is written to a VSDX file with the rows of letters that its words use, whatever left another one there: a card of an org chart that
//! shows one line of the two its kind can have, and words that a person types over a text in two formats. In the files of the program that opens ours, every row past the first is named by the text.

use std::collections::BTreeSet;

use diacraft_doc::{Document, Owner, Resolver, RowKey, SectionKey, ShapeList, ShapeRef, SheetRef, Text, TextPart};
use diacraft_engine::Session;
use diacraft_engine::stencil::all_masters;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::native_common::Dir;
use crate::{blank_session, run};

/// The sections whose rows the markers of a text name.
const SECTIONS: [&str; 3] = ["Character", "Paragraph", "Tabs"];

fn clean() -> Value {
    json!({ "done": true, "classes": [], "as_values": false, "reason": null })
}

fn save_as(s: &mut Session, dir: &Dir, file: &str) -> Value {
    run(s, "file.save_as", json!({ "path": dir.path(file) }))
}

fn file_of(dir: &Dir, name: &str) -> Document {
    diacraft_vsdx::read(&dir.read(name), &diacraft_vsdx::Limits::default()).unwrap().0
}

/// The rows of `section` that the markers of `text` name.
fn named_rows(text: Option<&Text>, section: &str) -> BTreeSet<u32> {
    let parts = text.into_iter().flat_map(|text| &text.parts);
    parts
        .filter_map(|part| match part {
            TextPart::Cp(ix) if section == "Character" => Some(*ix),
            TextPart::Pp(ix) if section == "Paragraph" => Some(*ix),
            TextPart::Tp(ix) if section == "Tabs" => Some(*ix),
            _ => None,
        })
        .collect()
}

/// The rows of letters that the markers of `text` name.
fn letter_rows(text: Option<&Text>) -> BTreeSet<u32> {
    named_rows(text, "Character")
}

/// The rows past the first that no words of their shape use, in the masters and on the pages of `d`: the shape's own and the ones of its master that it does not delete.
pub(crate) fn spare_rows(d: &Document) -> Vec<String> {
    fn walk(resolver: &Resolver<'_>, shapes: &ShapeList, owner: Owner, above: &[u32], out: &mut Vec<String>) {
        for (place, shape) in shapes.iter().enumerate() {
            let mut path = above.to_vec();
            path.push(u32::try_from(place).unwrap());
            let at = ShapeRef { owner, path };
            let master = resolver.master_step(&at).ok().flatten().and_then(|step| resolver.shape(&step.shape));
            let text = shape.text.as_deref().or_else(|| master.and_then(|master| master.text.as_deref()));
            for section in SECTIONS {
                let used = named_rows(text, section);
                let rows = resolver.effective_rows(&SheetRef::Shape(at.clone()), &SectionKey::new(section, None)).into_iter().flatten();
                for row in rows.map(|row| row.key).filter(|key| matches!(key, RowKey::Ix(ix) if *ix > 0 && !used.contains(ix))) {
                    out.push(format!("{owner:?} shape {}: {section} {row:?}", shape.id));
                }
            }
            walk(resolver, &shape.children, owner, &at.path, out);
        }
    }
    let resolver = Resolver::new(d);
    let mut out = Vec::new();
    for master in d.masters.iter() {
        walk(&resolver, &master.shapes, Owner::Master(master.id), &[], &mut out);
    }
    for page in d.pages.iter() {
        walk(&resolver, &page.shapes, Owner::Page(page.id), &[], &mut out);
    }
    out
}

/// What the Font group shows for shape `id`.
fn letters(s: &mut Session, id: u32) -> Value {
    run(s, "shape.formatting", json!({"ids": [id], "page": 1}))["shapes"][0].clone()
}

#[test]
fn a_staff_card_and_a_compact_card_are_written_with_one_row_of_letters() {
    let masters: Vec<&str> = all_masters().map(|master| master.id).filter(|id| id.starts_with("orgchart") && id.ends_with(".staff")).collect();
    assert_eq!(masters.len(), 11, "one in each family: {masters:?}");
    for master in masters.into_iter().chain(["orgchart-compact.executive", "orgchart-compact.manager"]) {
        let dir = Dir::new();
        let mut s = blank_session();
        let id = drop_shape(&mut s, master, 4.0, 5.0);
        let saved = save_as(&mut s, &dir, "card.vsdx");
        assert_eq!(saved["checked"], clean(), "{master}: {saved}");
        let file = file_of(&dir, "card.vsdx");
        assert_eq!(spare_rows(&file), Vec::<String>::new(), "{master}");
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path": dir.path("card.vsdx")}));
        assert_eq!(letters(&mut back, id), letters(&mut s, id), "{master}: the letters are the ones that were drawn");
    }
}

/// A rectangle whose words stand in two formats, and its `ID`.
fn two_formats() -> (Session, u32) {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 4.0, 5.0);
    run(&mut s, "shape.set_text", json!({"id": id, "page": 1, "text": "Bold plain"}));
    run(&mut s, "text.format", json!({"ids": [id], "page": 1, "start": 0, "end": 4, "bold": true}));
    (s, id)
}

#[test]
fn words_typed_over_two_formats_are_written_without_the_row_of_the_second() {
    let dir = Dir::new();
    let (mut s, id) = two_formats();
    save_as(&mut s, &dir, "two.vsdx");
    assert_eq!(spare_rows(&file_of(&dir, "two.vsdx")), Vec::<String>::new());
    run(&mut s, "shape.set_text", json!({"id": id, "page": 1, "text": "One"}));
    assert_ne!(spare_rows(doc(&s)), Vec::<String>::new(), "the drawing keeps the row of the words that went");
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(saved["checked"], clean(), "{saved}");
    assert_eq!(spare_rows(&file_of(&dir, "two.vsdx")), Vec::<String>::new(), "a save into the file");
    let saved = save_as(&mut s, &dir, "one.vsdx");
    assert_eq!(saved["checked"], clean(), "{saved}");
    assert_eq!(spare_rows(&file_of(&dir, "one.vsdx")), Vec::<String>::new(), "a new file");
}

#[test]
fn an_instance_with_fewer_formats_than_its_master_can_be_given_two_again_after_the_file_is_opened() {
    let dir = Dir::new();
    let mut s = blank_session();
    // The words of the master are in two formats, each a row of its own.
    let id = drop_shape(&mut s, "c4.boundary", 4.0, 5.0);
    let at = doc(&s).find_shape(Owner::Page(1), id).unwrap();
    let rows = |d: &Document| {
        let rows = Resolver::new(d).effective_rows(&SheetRef::Shape(at.clone()), &SectionKey::new("Character", None));
        rows.into_iter().flatten().filter(|row| row.key != RowKey::Ix(0)).count()
    };
    assert_eq!(rows(doc(&s)), 1, "the master has two rows of letters");
    run(&mut s, "shape.set_text", json!({"id": id, "page": 1, "text": "Entirely other"}));
    let saved = save_as(&mut s, &dir, "one.vsdx");
    assert_eq!(saved["checked"], clean(), "{saved}");
    let file = file_of(&dir, "one.vsdx");
    assert_eq!((spare_rows(&file), rows(&file)), (Vec::new(), 0));

    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": dir.path("one.vsdx")}));
    run(&mut back, "text.format", json!({"ids": [id], "page": 1, "start": 0, "end": 8, "italic": true}));
    let saved = run(&mut back, "file.save", json!({}));
    assert_eq!(saved["checked"], clean(), "{saved}");
    let file = file_of(&dir, "one.vsdx");
    assert_eq!(spare_rows(&file), Vec::<String>::new());
    let text = file.shape(&at).unwrap().text.clone().unwrap();
    assert_eq!(letter_rows(Some(&text)).len(), 2, "two formats again: {:?}", text.parts);
}

#[test]
fn the_cards_of_every_organization_chart_style_are_written_with_no_row_their_words_do_not_use() {
    let mut cards: Vec<&str> = all_masters().map(|master| master.id).filter(|id| id.starts_with("orgchart") && id.ends_with(".staff")).collect();
    assert_eq!(cards.len(), 11, "a staff card in each style: {cards:?}");
    for style in ["orgchart", "orgchart-raised", "orgchart-shaded", "orgchart-tab", "orgchart-underline"] {
        assert!(cards.contains(&format!("{style}.staff").as_str()), "{style}: {cards:?}");
    }
    cards.extend(["orgchart-compact.executive", "orgchart-compact.manager", "orgchart.manager"]);
    let dir = Dir::new();
    let mut s = blank_session();
    // A page for each card, in the card's own style: a card dropped on a page takes the style of the page's chart.
    for (place, card) in cards.iter().enumerate() {
        let page = if place == 0 { 1 } else { run(&mut s, "page.add", json!({}))["id"].as_u64().unwrap() };
        let style = card.split('.').next().unwrap();
        run(&mut s, "orgchart.change_family", json!({"family": style, "page": page, "layout": false}));
        run(&mut s, "shape.drop", json!({"master": card, "page": page, "x": 4.0, "y": 5.0}));
    }
    let saved = save_as(&mut s, &dir, "cards.vsdx");
    assert_eq!(saved["checked"], clean(), "{saved}");
    let file = file_of(&dir, "cards.vsdx");
    let used: BTreeSet<u32> = file.pages.iter().filter_map(|page| page.shapes.get(0).and_then(|shape| shape.master)).collect();
    assert_eq!(used.len(), cards.len(), "each page holds the card of its style, from a master of its own");
    assert_eq!(spare_rows(&file), Vec::<String>::new());
    // The next save of the same drawing, which still holds the rows, leaves them out again.
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(saved["checked"], clean(), "{saved}");
    assert_eq!(spare_rows(&file_of(&dir, "cards.vsdx")), Vec::<String>::new());
}

/// A file of another program: a master whose words stand in two formats, and an instance of it (1) that shows them as they are.
fn card_of_two_formats() -> Vec<u8> {
    let card = concat!(
        r#"<Shape ID="5" Type="Shape"><Cell N="Width" V="2"/><Cell N="Height" V="1"/>"#,
        r#"<Section N="Character"><Row IX="0"><Cell N="Size" V="0.3333"/></Row><Row IX="1"><Cell N="Size" V="0.1667"/></Row></Section>"#,
        r#"<Text><cp IX="0"/>Name <cp IX="1"/>role</Text></Shape>"#
    );
    let instance = r#"<Shape ID="1" Type="Shape" Master="1"><Cell N="PinX" V="4"/><Cell N="PinY" V="5"/></Shape>"#;
    VsdxBuilder::new()
        .master(MasterSpec::new(1, "Card").shapes(card))
        .page(PageSpec::new(1, "P").sheet(r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#).shapes(instance))
        .build()
}

#[test]
fn a_shape_retyped_over_a_master_of_two_formats_is_saved_opened_and_one_word_made_bold() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.write("card.vsdx", &card_of_two_formats())}));
    run(&mut s, "shape.set_text", json!({"id": 1, "page": 1, "text": "Entirely other"}));
    let saved = save_as(&mut s, &dir, "typed.vsdx");
    assert_eq!(saved["checked"], clean(), "{saved}");
    assert_eq!(spare_rows(&file_of(&dir, "typed.vsdx")), Vec::<String>::new());

    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": dir.path("typed.vsdx")}));
    run(&mut back, "text.format", json!({"ids": [1], "page": 1, "start": 0, "end": 8, "bold": true}));
    let saved = run(&mut back, "file.save", json!({}));
    assert_eq!(saved["checked"], clean(), "{saved}");
    let file = file_of(&dir, "typed.vsdx");
    assert_eq!(spare_rows(&file), Vec::<String>::new());
    let at = file.find_shape(Owner::Page(1), 1).unwrap();
    let text = file.shape(&at).unwrap().text.clone().unwrap();
    assert_eq!(named_rows(Some(&text), "Character").len(), 2, "the bold word and the rest: {:?}", text.parts);
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": dir.path("typed.vsdx")}));
    let shown = run(&mut again, "shape.formatting", json!({"ids": [1], "page": 1, "start": 0, "end": 8}))["shapes"][0].clone();
    assert_eq!(shown["bold"], true, "{shown}");
}

/// A file of another program: a master with one row of letters, and an instance of it (1) that holds a second row of its own, which its second word is in.
fn a_row_of_its_own() -> Vec<u8> {
    let card = concat!(
        r#"<Shape ID="5" Type="Shape"><Cell N="Width" V="2"/><Cell N="Height" V="1"/>"#,
        r#"<Section N="Character"><Row IX="0"><Cell N="Size" V="0.1667"/></Row></Section></Shape>"#
    );
    let instance = concat!(
        r#"<Shape ID="1" Type="Shape" Master="1"><Cell N="PinX" V="4"/><Cell N="PinY" V="5"/>"#,
        r#"<Section N="Character"><Row IX="1"><Cell N="Style" V="1"/></Row></Section><Text><cp IX="0"/>Plain <cp IX="1"/>bold</Text></Shape>"#
    );
    VsdxBuilder::new()
        .master(MasterSpec::new(1, "Card").shapes(card))
        .page(PageSpec::new(1, "P").sheet(r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#).shapes(instance))
        .build()
}

#[test]
fn a_section_that_goes_with_the_words_it_formatted_is_nothing_to_tell_after_a_save() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.write("card.vsdx", &a_row_of_its_own())}));
    run(&mut s, "shape.set_text", json!({"id": 1, "page": 1, "text": "Other"}));
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(saved["checked"], clean(), "{saved}");
    let file = file_of(&dir, "card.vsdx");
    assert_eq!(spare_rows(&file), Vec::<String>::new());
    let at = file.find_shape(Owner::Page(1), 1).unwrap();
    let section = file.shape(&at).unwrap().sheet.section(&SectionKey::new("Character", None)).cloned();
    assert!(section.is_none(), "the only row of the shape's own went, and its section with it: {section:?}");
}
