//! A shape is written with the rows of letters, paragraphs and tabs that its words use, and no others. In the files of the program that opens ours every row past the first is named by a marker of
//! the text, and an instance with fewer formats than its master marks the row as deleted. Words typed over a text of two formats leave the second row
//! behind here, and a master can state one that its words never use.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Document, Owner, Resolver, RowKey, Shape, SheetRef, Text, TextPart};
use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder};
use diacraft_vsdx::{OriginalBytes, WriteOptions, Written, largest_part, read, write_with};

const PAGE_XML: &str = concat!("/vis", "io/pages/page1.xml");
const MASTER_XML: &str = concat!("/vis", "io/masters/master1.xml");

/// Master 1: a card whose shape shows one word and holds a second row of letters that the word does not use, and whose member shows two words in two formats, on two paragraphs with their own tabs.
const CARD: &str = concat!(
    r#"<Shape ID="5" Type="Group"><Cell N="Width" V="2"/><Cell N="Height" V="1"/>"#,
    r#"<Section N="Character"><Row IX="0"><Cell N="Size" V="0.1"/></Row><Row IX="1"><Cell N="Size" V="0.2"/></Row></Section><Text><cp IX="0"/>Name</Text><Shapes>"#,
    r#"<Shape ID="6" Type="Shape"><Cell N="Width" V="2"/><Cell N="Height" V="0.5"/>"#,
    r#"<Section N="Character"><Row IX="0"><Cell N="Style" V="1"/></Row><Row IX="1"><Cell N="Style" V="2"/></Row></Section>"#,
    r#"<Section N="Paragraph"><Row IX="0"><Cell N="HorzAlign" V="0"/></Row><Row IX="1"><Cell N="HorzAlign" V="2"/></Row></Section>"#,
    r#"<Section N="Tabs"><Row IX="0"><Cell N="Position0" V="1"/></Row><Row IX="1"><Cell N="Position0" V="2"/></Row></Section>"#,
    "<Text><cp IX=\"0\"/><pp IX=\"0\"/><tp IX=\"0\"/>Role\n<cp IX=\"1\"/><pp IX=\"1\"/><tp IX=\"1\"/>Place</Text></Shape></Shapes></Shape>",
);

/// Page 1. Shape 1 is a card that shows the words of its master, shape 11 one whose member has words of its own, and shape 21 a card whose member holds its second row of letters itself. Shape 31 has no
/// master, three rows of letters, and words that use the first and the last. Shape 41 has a second row of letters that a file left there.
const SHAPES: &str = concat!(
    r#"<Shape ID="1" Type="Group" Master="1"><Shapes><Shape ID="2" MasterShape="6"/></Shapes></Shape>"#,
    r#"<Shape ID="11" Type="Group" Master="1"><Shapes><Shape ID="12" MasterShape="6"><Text><cp IX="0"/><pp IX="0"/><tp IX="0"/>Cook</Text></Shape></Shapes></Shape>"#,
    r#"<Shape ID="21" Type="Group" Master="1"><Shapes><Shape ID="22" MasterShape="6"><Section N="Character"><Row IX="1"><Cell N="Style" V="4"/></Row></Section><Text>Baker</Text></Shape></Shapes></Shape>"#,
    r#"<Shape ID="31" Type="Shape"><Section N="Character"><Row IX="0"><Cell N="Style" V="1"/></Row><Row IX="1"><Cell N="Style" V="2"/></Row><Row IX="2"><Cell N="Style" V="4"/></Row></Section><Text><cp IX="0"/>A<cp IX="2"/>B</Text></Shape>"#,
    r#"<Shape ID="41" Type="Shape"><Section N="Character"><Row IX="0"><Cell N="Style" V="1"/></Row><Row IX="1"><Cell N="Style" V="2"/></Row></Section><Text>Left</Text></Shape>"#,
);

fn drawing() -> Vec<u8> {
    VsdxBuilder::new()
        .master(MasterSpec::new(1, "Card").shapes(CARD))
        .page(PageSpec::new(1, "P").sheet(r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#).shapes(SHAPES))
        .build()
}

fn read_doc(bytes: &[u8]) -> Document {
    read(bytes, &diacraft_vsdx::Limits::default()).unwrap().0
}

fn part(bytes: &[u8], name: &str) -> Vec<u8> {
    Package::read(bytes, &Limits::default()).unwrap().part(name).unwrap().to_vec()
}

/// The shape `id` among `shapes`, at any depth.
fn shape_in<'d>(shapes: impl Iterator<Item = &'d Arc<Shape>>, id: u32) -> Shape {
    let mut stack: Vec<Arc<Shape>> = shapes.cloned().collect();
    while let Some(shape) = stack.pop() {
        if shape.id == id {
            return Shape::clone(&shape);
        }
        stack.extend(shape.children.iter().cloned());
    }
    panic!("no shape {id}")
}

/// The rows that a shape holds itself, by section: the `IX` of each, with a minus sign on a deleted one.
fn rows(shape: &Shape) -> BTreeMap<String, Vec<String>> {
    let texts = shape.sheet.sections.iter().filter(|section| ["Character", "Paragraph", "Tabs"].contains(&section.name.as_str()));
    texts
        .map(|section| {
            let said = section.rows.iter().map(|row| format!("{}{}", if row.del { "-" } else { "" }, row.ix.unwrap())).collect();
            (section.name.as_str().to_owned(), said)
        })
        .collect()
}

fn on_page(doc: &Document, id: u32) -> BTreeMap<String, Vec<String>> {
    rows(&shape_in(doc.pages.get(0).unwrap().shapes.iter(), id))
}

fn in_card(doc: &Document, id: u32) -> BTreeMap<String, Vec<String>> {
    rows(&shape_in(doc.master(1).unwrap().shapes.iter(), id))
}

fn held(expected: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
    expected.iter().map(|(name, rows)| ((*name).to_owned(), rows.iter().map(|row| (*row).to_owned()).collect())).collect()
}

/// `doc` after `edit` of the top-level shape `id` of its page.
fn edited(mut doc: Document, id: u32, edit: impl FnOnce(&mut Shape)) -> Document {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let at = page.shapes.iter().position(|shape| shape.id == id).unwrap();
    edit(Arc::make_mut(page.shapes.get_mut(at).unwrap()));
    doc
}

/// Types `words` over the text of `shape`, which leaves its rows as they are.
fn type_over(shape: &mut Shape, words: &str) {
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(words))], ..Text::default() }));
}

fn from_the_model(doc: &Document) -> Written {
    write_with(doc, None, &WriteOptions::default()).unwrap()
}

/// Saves `doc` into the file `original` that reads as `base`.
fn save_into(doc: &Document, original: &[u8], base: &Document) -> Written {
    write_with(doc, Some(&OriginalBytes { bytes: original, baseline: Some(base) }), &WriteOptions::default()).unwrap()
}

#[test]
fn a_row_of_letters_that_the_words_of_a_master_do_not_use_is_not_written() {
    let doc = read_doc(&from_the_model(&read_doc(&drawing())).bytes);
    assert_eq!(in_card(&doc, 5), held(&[("Character", &["0"])]));
    let both: &[&str] = &["0", "1"];
    assert_eq!(in_card(&doc, 6), held(&[("Character", both), ("Paragraph", both), ("Tabs", both)]), "its words use each row");
}

#[test]
fn a_row_that_no_words_use_goes_from_a_shape_with_no_master_and_the_named_ones_are_numbered_in_order() {
    let doc = read_doc(&from_the_model(&read_doc(&drawing())).bytes);
    assert_eq!(on_page(&doc, 31), held(&[("Character", &["0", "1"])]));
    assert_eq!(words_of(&doc, 31), [TextPart::Cp(0), TextPart::Chars(Arc::from("A")), TextPart::Cp(1), TextPart::Chars(Arc::from("B"))]);
    assert_eq!(cell_of_row(&doc, 31, 1, "Style"), "4", "the format that the words had on the third row");
    assert_eq!(on_page(&doc, 41), held(&[("Character", &["0"])]));
}

#[test]
fn an_instance_whose_own_words_use_fewer_rows_than_its_masters_marks_the_others_as_deleted() {
    let doc = read_doc(&from_the_model(&read_doc(&drawing())).bytes);
    let gone: &[&str] = &["-1"];
    assert_eq!(on_page(&doc, 12), held(&[("Character", gone), ("Paragraph", gone), ("Tabs", gone)]));
    assert_eq!(on_page(&doc, 22), held(&[("Character", gone), ("Paragraph", gone), ("Tabs", gone)]), "the row it held itself is its master's too");
    for id in [1, 2, 11, 21] {
        assert_eq!(on_page(&doc, id), held(&[]), "shape {id} shows the words of its master, or of a master whose spare row is not written");
    }
}

#[test]
fn a_row_that_the_file_holds_with_no_words_stays_when_its_shape_or_another_changes() {
    let original = drawing();
    let base = read_doc(&original);
    let moved = |shape: &mut Shape| {
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("PinX"), Cell::number(6.5));
    };
    let written = save_into(&edited(base.clone(), 31, moved), &original, &base);
    assert_eq!(part(&written.bytes, MASTER_XML), part(&original, MASTER_XML));
    let doc = read_doc(&written.bytes);
    for id in [12, 22, 31, 41] {
        assert_eq!(on_page(&doc, id), on_page(&base, id), "shape {id}");
    }
    let retyped = read_doc(&save_into(&edited(base.clone(), 41, |shape| type_over(shape, "Right")), &original, &base).bytes);
    assert_eq!(on_page(&retyped, 41), on_page(&base, 41), "the row is the file's: no words used it before");
}

#[test]
fn words_typed_over_two_formats_take_the_row_of_the_second_with_them() {
    let original = drawing();
    let base = read_doc(&original);
    let written = save_into(&edited(base.clone(), 31, |shape| type_over(shape, "One")), &original, &base);
    let doc = read_doc(&written.bytes);
    // Nothing used row 1 in the file; the words of row 2 are gone.
    assert_eq!(on_page(&doc, 31), held(&[("Character", &["0", "1"])]));
    let as_written = written.as_written.expect("the drawing without the row is handed back");
    assert_eq!(on_page(&as_written, 31), on_page(&doc, 31));

    let typed = edited(base.clone(), 1, |card| type_over(Arc::make_mut(card.children.get_mut(0).unwrap()), "Smith"));
    let doc = read_doc(&save_into(&typed, &original, &base).bytes);
    let gone: &[&str] = &["-1"];
    assert_eq!(on_page(&doc, 2), held(&[("Character", gone), ("Paragraph", gone), ("Tabs", gone)]));
}

#[test]
fn a_second_save_of_the_drawing_that_still_holds_the_rows_leaves_them_out_again() {
    let original = drawing();
    let base = read_doc(&original);
    let typed = edited(base.clone(), 1, |card| type_over(Arc::make_mut(card.children.get_mut(0).unwrap()), "Smith"));
    let typed = edited(typed, 31, |shape| type_over(shape, "One"));
    let first = save_into(&typed, &original, &base).bytes;
    let second = save_into(&typed, &first, &read_doc(&first)).bytes;
    assert_eq!(part(&second, PAGE_XML), part(&first, PAGE_XML), "what the file does not hold is no row of the file's");
}

#[test]
fn a_second_save_of_the_file_read_back_writes_the_same_parts() {
    let drawn = read_doc(&drawing());
    let first = from_the_model(&drawn).bytes;
    let again = read_doc(&first);
    let same = |bytes: &[u8]| assert_eq!((part(bytes, PAGE_XML), part(bytes, MASTER_XML)), (part(&first, PAGE_XML), part(&first, MASTER_XML)));
    same(&save_into(&again, &first, &again).bytes);
    same(&from_the_model(&again).bytes);
}

#[test]
fn a_page_is_asked_for_with_the_rows_that_the_save_writes() {
    let doc = read_doc(&drawing());
    let file = from_the_model(&doc).bytes;
    let read_again = read(&file, &diacraft_vsdx::Limits::default()).unwrap().1.stats.max_xml_items as u64;
    assert_eq!(largest_part(&doc, Some(false)).unwrap().0, read_again);
}

/// The shape 51 names a row of its master that the master's own words do not use, and holds none itself.
#[test]
fn a_row_of_a_master_that_only_the_words_of_its_shape_use_stays_in_the_master() {
    let shapes = concat!(
        r#"<Shape ID="51" Type="Group" Master="1"><Text><cp IX="0"/>Small<cp IX="1"/>Large</Text></Shape>"#,
        r#"<Shape ID="61" Type="Group" Master="1"><Text><cp IX="0"/>Small</Text></Shape>"#,
    );
    let file = VsdxBuilder::new().master(MasterSpec::new(1, "Card").shapes(CARD)).page(PageSpec::new(1, "P").shapes(shapes)).build();
    let doc = read_doc(&from_the_model(&read_doc(&file)).bytes);
    assert_eq!(in_card(&doc, 5), held(&[("Character", &["0", "1"])]), "the large letters are the master's");
    assert_eq!(on_page(&doc, 51), held(&[]));
    assert_eq!(on_page(&doc, 61), held(&[]), "a shape beside it is given no deleted row: the words of the master do not use it");
}

/// The XML of the shape `id`, which has no members, in the page part `page`.
fn xml_of(page: &[u8], id: u32) -> String {
    let page = std::str::from_utf8(page).unwrap();
    let from = page.find(&format!("<Shape  ID='{id}'")).unwrap_or_else(|| panic!("no shape {id}: {page}"));
    let end = page[from..].find("</Shape>").unwrap();
    page[from..from + end].to_owned()
}

/// The shapes of another program's file on two pages, each spelled its own way: a mark on a row that the words of the master do not name (1), no mark on one that they name (2), words in both rows of a
/// master whose own words use one (3), a row that nothing names beside one that the words of the master name (4), and a mark on a row that the words of the master name (5).
#[test]
fn the_rows_and_marks_of_another_programs_file_stay_byte_for_byte_when_its_other_shapes_change() {
    let row = |ix: u32| format!("<Row  IX='{ix}'><Cell N='Style' V='{ix}'/></Row>");
    let master =
        |words: &str| format!(r#"<Shape ID="5" Type="Shape"><Section N="Character">{}{}</Section><Text>{words}</Text></Shape>"#, row(0), row(1));
    let (one, both) = (r#"<cp IX="0"/>Name"#, r#"<cp IX="0"/>First<cp IX="1"/>Last"#);
    let instance = |id: u32, master: u32, rows: &str, text: &str| {
        format!("<Shape  ID='{id}' Type='Shape' Master='{master}'><Section  N='Character'>{rows}</Section>{text}</Shape>")
    };
    let (marked, word) = (format!("{}<Row  IX='1' Del='1'/>", row(0)), "<Text><cp IX='0'/>One</Text>");
    let shapes = [
        instance(1, 1, &marked, word),
        instance(2, 2, &row(0), word),
        instance(3, 1, &row(0), &format!("<Text>{both}</Text>")),
        instance(4, 2, &[row(0), row(1), row(2)].concat(), ""),
        instance(5, 2, &marked, word),
        "<Shape  ID='9' Type='Shape'><Cell N='PinX' V='1'/></Shape>".to_owned(),
    ]
    .concat();
    let page = |id: u32, name: &str| PageSpec::new(id, name).sheet(r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#).shapes(&shapes);
    let original = VsdxBuilder::new()
        .master(MasterSpec::new(1, "One").shapes(&master(one)))
        .master(MasterSpec::new(2, "Both").shapes(&master(both)))
        .master(MasterSpec::new(3, "Typed").shapes(&master(both)))
        .page(page(1, "P"))
        .page(page(2, "Q"))
        .build();
    let base = read_doc(&original);
    let pin = |shape: &mut Shape| {
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("PinX"), Cell::number(6.5));
    };
    // A shape beside them moves on the first page, their first master moves, and the words of a third one, which had two formats, are typed over.
    let mut doc = edited(base.clone(), 9, pin);
    let mut in_master = |at: usize, edit: &dyn Fn(&mut Shape)| {
        let master = Arc::make_mut(doc.masters.get_mut(at).unwrap());
        edit(Arc::make_mut(master.shapes.get_mut(0).unwrap()));
    };
    in_master(0, &pin);
    in_master(2, &|shape| type_over(shape, "One"));
    let written = save_into(&doc, &original, &base).bytes;
    let second = concat!("/vis", "io/pages/page2.xml");
    assert_eq!(String::from_utf8(part(&written, second)), String::from_utf8(part(&original, second)), "the page that no edit touched");
    let (now, before) = (part(&written, PAGE_XML), part(&original, PAGE_XML));
    assert_ne!(now, before, "shape 9 moved");
    for id in 1..=5 {
        assert_eq!(xml_of(&now, id), xml_of(&before, id));
    }
}

/// A shape that marks many rows of its master as deleted, on a section that holds many unknown nodes: the nodes are read once for the rows together, not once for each, and they stand where they
/// stood, the one before the rows and the ones after them.
#[test]
fn the_rows_marked_as_deleted_move_the_unknown_nodes_of_their_section_once() {
    let (formats, unknown) = (2_000_usize, 2_000_usize);
    let rows: String = (0..formats).map(|ix| format!(r#"<Row IX="{ix}"><Cell N="Style" V="1"/></Row>"#)).collect();
    let words: String = (0..formats).map(|ix| format!(r#"<cp IX="{ix}"/>a"#)).collect();
    let card = format!(r#"<Shape ID="5" Type="Shape"><Section N="Character">{rows}</Section><Text>{words}</Text></Shape>"#);
    let kept = "<Kept/>".repeat(unknown);
    let shape = format!(
        r#"<Shape ID="1" Type="Shape" Master="1"><Section N="Character"><Before/><Row IX="0"><Cell N="Style" V="2"/></Row>{kept}</Section><Text>One</Text></Shape>"#
    );
    let file = VsdxBuilder::new().master(MasterSpec::new(1, "Card").shapes(&card)).page(PageSpec::new(1, "P").shapes(&shape)).build();
    let doc = read_doc(&file);
    let before = diacraft_doc::test_support::work::places_read();
    let written = from_the_model(&doc).bytes;
    let read = diacraft_doc::test_support::work::places_read() - before;
    assert!(read < 10 * (formats + unknown) as u64, "{read} places of unknown nodes read for {formats} rows and {unknown} nodes");
    assert_eq!(on_page(&read_doc(&written), 1)["Character"].len(), formats, "the shape's own row and one for each other row of its master");
    let xml = String::from_utf8(part(&written, PAGE_XML)).unwrap();
    assert!(xml.find("<Before").unwrap() < xml.find("<Row ").unwrap(), "the node before the rows");
    assert!(xml.rfind("<Row ").unwrap() < xml.find("<Kept").unwrap(), "the nodes after the rows");
}

/// The section of a shape holds one row, which its words do not use and its master's do, and an unknown node. The row is marked where it stands, and the section keeps the node.
#[test]
fn a_section_whose_only_row_is_marked_as_deleted_keeps_its_unknown_nodes() {
    let card = concat!(
        r#"<Shape ID="5" Type="Shape"><Section N="Character"><Row IX="0"><Cell N="Style" V="1"/></Row><Row IX="1"><Cell N="Style" V="2"/></Row></Section>"#,
        r#"<Text><cp IX="0"/>First<cp IX="1"/>Last</Text></Shape>"#,
    );
    let shape = concat!(
        r#"<Shape ID="1" Type="Shape" Master="1"><Section N="Character"><Row IX="1"><Cell N="Style" V="4"/></Row><Kept/></Section>"#,
        r#"<Text><cp IX="0"/>One</Text></Shape>"#,
    );
    let file = VsdxBuilder::new().master(MasterSpec::new(1, "Card").shapes(card)).page(PageSpec::new(1, "P").shapes(shape)).build();
    let written = from_the_model(&read_doc(&file)).bytes;
    assert_eq!(on_page(&read_doc(&written), 1), held(&[("Character", &["-1"])]));
    let xml = String::from_utf8(part(&written, PAGE_XML)).unwrap();
    assert!(xml.find("<Row ").unwrap() < xml.find("<Kept").unwrap(), "the node after the row: {xml}");
}

/// A master with many formats and many shapes of it with a word of their own ask for the product of the two. The save marks as many rows as the limit takes, for whole shapes, and ends.
#[test]
fn the_rows_marked_as_deleted_have_a_limit() {
    let (formats, instances) = (6_000_usize, 20_u32);
    let rows: String = (0..formats).map(|ix| format!(r#"<Row IX="{ix}"><Cell N="Style" V="1"/></Row>"#)).collect();
    let words: String = (0..formats).map(|ix| format!(r#"<cp IX="{ix}"/>a"#)).collect();
    let card = format!(r#"<Shape ID="5" Type="Shape"><Section N="Character">{rows}</Section><Text>{words}</Text></Shape>"#);
    let shapes: String = (1..=instances).map(|id| format!(r#"<Shape ID="{id}" Type="Shape" Master="1"><Text>One</Text></Shape>"#)).collect();
    let file = VsdxBuilder::new().master(MasterSpec::new(1, "Card").shapes(&card)).page(PageSpec::new(1, "P").shapes(&shapes)).build();
    let doc = read_doc(&from_the_model(&read_doc(&file)).bytes);
    let marked: Vec<usize> = (1..=instances).map(|id| on_page(&doc, id).get("Character").map_or(0, Vec::len)).collect();
    assert_eq!(marked.iter().filter(|rows| **rows == formats - 1).count(), 16, "the shapes that the limit of 100,000 rows takes: {marked:?}");
    assert_eq!(marked.iter().filter(|rows| **rows == 0).count(), 4, "and the others are written as they are: {marked:?}");
}

/// Master 1: one shape with two rows of letters, of which its own words use the first alone. Shape 51 of page 1 has words that use the second, shape 61 shows the words of the master, and shape 71 has
/// words of its own in the first row.
fn taken_drawing() -> Vec<u8> {
    let card = concat!(
        r#"<Shape ID="5" Type="Shape"><Cell N="Width" V="2"/><Cell N="Height" V="1"/>"#,
        r#"<Section N="Character"><Row IX="0"><Cell N="Size" V="0.1"/></Row><Row IX="1"><Cell N="Size" V="0.2"/></Row></Section><Text><cp IX="0"/>Name</Text></Shape>"#
    );
    let shapes = concat!(
        r#"<Shape ID="51" Type="Shape" Master="1"><Text><cp IX="0"/>The <cp IX="1"/>Role</Text></Shape>"#,
        r#"<Shape ID="61" Type="Shape" Master="1"/>"#,
        r#"<Shape ID="71" Type="Shape" Master="1"><Text><cp IX="0"/>One</Text></Shape>"#
    );
    VsdxBuilder::new().master(MasterSpec::new(1, "Card").shapes(card)).page(PageSpec::new(1, "P").shapes(shapes)).build()
}

/// What the cell `name` of the row `ix` of letters resolves to for the shape `id` of the page.
fn cell_of_row(doc: &Document, id: u32, ix: u32, name: &str) -> String {
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let cell = CellAddr::in_row("Character", None, RowKey::Ix(ix), name);
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), &cell).unwrap();
    found.value.cell.and_then(|cell| cell.value.as_ref()).map_or_else(String::new, |value| value.text().to_owned())
}

fn words_of(doc: &Document, id: u32) -> Vec<TextPart> {
    shape_in(doc.pages.get(0).unwrap().shapes.iter(), id).text.map_or_else(Vec::new, |text| text.parts.clone())
}

#[test]
fn a_row_of_a_master_that_the_words_of_a_shape_of_a_page_use_stays_in_the_master() {
    let drawn = read_doc(&taken_drawing());
    for written in [from_the_model(&drawn).bytes, save_into(&drawn, &taken_drawing(), &drawn).bytes] {
        let doc = read_doc(&written);
        assert_eq!(in_card(&doc, 5), held(&[("Character", &["0", "1"])]), "the words of shape 51 take the second row");
        assert_eq!(cell_of_row(&doc, 51, 1, "Size"), "0.2", "the words of shape 51 keep their format");
        let words = [TextPart::Cp(0), TextPart::Chars(Arc::from("The ")), TextPart::Cp(1), TextPart::Chars(Arc::from("Role"))];
        assert_eq!(words_of(&doc, 51), words);
        for id in [51, 61, 71] {
            assert_eq!(on_page(&doc, id), held(&[]), "shape {id}: no row is deleted over a row the words of the master do not use");
        }
        // And the save of the file read back keeps it so.
        assert_eq!(part(&save_into(&doc, &written, &doc).bytes, PAGE_XML), part(&written, PAGE_XML));
        assert_eq!(in_card(&read_doc(&from_the_model(&doc).bytes), 5), held(&[("Character", &["0", "1"])]));
    }
}

#[test]
fn words_typed_over_a_shape_delete_no_row_that_the_words_of_its_master_do_not_use() {
    let original = taken_drawing();
    let base = read_doc(&original);
    let typed = edited(base.clone(), 51, |shape| type_over(shape, "Chef"));
    let written = save_into(&typed, &original, &base).bytes;
    let doc = read_doc(&written);
    assert_eq!(in_card(&doc, 5), held(&[("Character", &["0"])]), "the row that only the words of shape 51 used goes from the master with them");
    assert_eq!(on_page(&doc, 51), held(&[]), "a row deleted over a row the master's words do not use takes the words with it");
}
