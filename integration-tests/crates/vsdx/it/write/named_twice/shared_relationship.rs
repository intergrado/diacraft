//! A save into a file whose index names one relationship in two rows: what taking out or changing one of the two pages or masters does to the other.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Value};
use diacraft_testkit::package::{CT_DRAWING, CT_MASTER, CT_MASTERS, CT_PAGE, CT_PAGES, DIR, NS_2012, NS_R, Pkg, VIS, cell, shape, shape_with};
use diacraft_vsdx::{OriginalBytes, WriteOptions, Written, write_with};

use crate::write::model::model_writer::{parts, text_of};
use crate::{direct, read_ok};

/// A drawing of two pages and two masters. The two rows of each index hold the same relationship `Id`, so the two pages read one part, and so do the two masters.
fn rows_that_name_one_relationship() -> Vec<u8> {
    pages_and_masters_on_one_part_each(&shape(1, &cell("PinX", "1")))
}

/// The same with the shapes `on_the_page` in the part of the pages.
fn pages_and_masters_on_one_part_each(on_the_page: &str) -> Vec<u8> {
    let root = |name: &str, inner: &str| format!("<{name} xmlns=\"{NS_2012}\" xmlns:r=\"{NS_R}\" xml:space=\"preserve\">{inner}</{name}>");
    let rows =
        |name: &str| -> String { (1..=2).map(|id| format!("<{name} ID=\"{id}\" Name=\"{name}{id}\"><Rel r:id=\"rId1\"/></{name}>")).collect() };
    let shapes = format!("<Shapes>{}</Shapes>", shape(1, &cell("PinX", "1")));
    let (document, pages, masters) = (format!("{DIR}/document.xml"), format!("{DIR}/pages/pages.xml"), format!("{DIR}/masters/masters.xml"));
    Pkg::new()
        .default_type("rels", "application/vnd.openxmlformats-package.relationships+xml")
        .default_type("xml", "application/xml")
        .part(&document, CT_DRAWING, root("VisioDocument", "<StyleSheets><StyleSheet ID=\"0\" NameU=\"No Style\"/></StyleSheets>"))
        .rel("/", "rId1", &format!("{VIS}document"), &document)
        .part(&pages, CT_PAGES, root("Pages", &rows("Page")))
        .rel(&document, "rId1", &format!("{VIS}pages"), "pages/pages.xml")
        .part(&format!("{DIR}/pages/page1.xml"), CT_PAGE, root("PageContents", &format!("<Shapes>{on_the_page}</Shapes>")))
        .rel(&pages, "rId1", &format!("{VIS}page"), "page1.xml")
        .part(&masters, CT_MASTERS, root("Masters", &rows("Master")))
        .rel(&document, "rId2", &format!("{VIS}masters"), "masters/masters.xml")
        .part(&format!("{DIR}/masters/master1.xml"), CT_MASTER, root("MasterContents", &shapes))
        .rel(&masters, "rId1", &format!("{VIS}master"), "master1.xml")
        .build()
}

/// The shapes on each page and in each master of the file a save of `edited` over `original` writes.
fn shapes_after_a_save(edited: &Document, original: &[u8], baseline: &Document) -> (Vec<usize>, Vec<usize>) {
    let written = write_with(edited, Some(&OriginalBytes { bytes: original, baseline: Some(baseline) }), &WriteOptions::default())
        .unwrap_or_else(|e| panic!("the save refused: {e}"));
    counts(&read_ok(&written.bytes).0)
}

fn counts(doc: &Document) -> (Vec<usize>, Vec<usize>) {
    (doc.pages.iter().map(|p| p.shapes.len()).collect(), doc.masters.iter().map(|m| m.shapes.len()).collect())
}

#[test]
fn a_page_taken_out_leaves_the_part_to_the_page_that_names_the_same_relationship() {
    let original = rows_that_name_one_relationship();
    let (doc, _) = read_ok(&original);
    assert_eq!(counts(&doc), (vec![1, 1], vec![1, 1]), "each row reads the part");
    let mut edited = doc.clone();
    edited.pages.remove(1).unwrap();
    assert_eq!(shapes_after_a_save(&edited, &original, &doc), (vec![1], vec![1, 1]));
}

#[test]
fn a_master_taken_out_leaves_the_part_to_the_master_that_names_the_same_relationship() {
    let original = rows_that_name_one_relationship();
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    edited.masters.remove(1).unwrap();
    assert_eq!(shapes_after_a_save(&edited, &original, &doc), (vec![1, 1], vec![1]));
}

/// The numbers of the shapes of the masters of a file.
fn numbers_of_the_masters(bytes: &[u8]) -> Vec<u32> {
    read_ok(bytes).0.masters.iter().flat_map(|m| m.shapes.iter().map(|s| s.id)).collect()
}

/// Two masters on one relationship, their shape numbered 1, are numbered from 5, each in a part of its own.
#[test]
fn masters_that_share_a_relationship_are_numbered_anew_in_a_part_each() {
    let original = rows_that_name_one_relationship();
    let (doc, _) = read_ok(&original);
    let written = save(&doc, &original, &doc);
    assert_eq!(numbers_of_the_masters(&written.bytes), [5, 5]);
    let named = parts_of_the_masters(&written.bytes);
    assert_ne!(named[0], named[1]);
    assert!(!written.warnings.iter().any(|w| w.contains("numbered under 4")), "{:?}", written.warnings);
}

/// The members on two pages that read one part cannot follow the new numbers of the shapes they stand for: the save is made all the same, with the numbers as they were, and says so.
#[test]
fn a_master_keeps_its_numbers_when_two_pages_that_show_its_members_share_a_part_and_the_save_says_so() {
    let member = shape_with(11, " MasterShape=\"1\"", "");
    let original = pages_and_masters_on_one_part_each(&shape_with(10, " Type=\"Group\" Master=\"1\"", &format!("<Shapes>{member}</Shapes>")));
    let (doc, _) = read_ok(&original);
    let written = save(&doc, &original, &doc);
    assert_eq!(numbers_of_the_masters(&written.bytes), [1, 1]);
    assert!(written.warnings.iter().any(|w| w.contains("numbered under 4")), "{:?}", written.warnings);
}

// ---- a master that is changed ------------------------------------------------------------------------------------------------------------

/// The masters index of the fixtures below.
fn masters_index() -> String {
    format!("{DIR}/masters/masters.xml")
}

/// The one master part of the fixtures below.
fn the_part() -> String {
    format!("{DIR}/masters/master1.xml")
}

/// A drawing whose masters, one for each of `rows` (an `ID` and the relationship its row names), all have the one master part, a shape 1 wide and 1 high. Page `n` shows master `n` of the list.
/// `rel` writes the `Rel` of a row.
fn masters_on_one_part(rows: &[(u32, &str)], rel: fn(&str) -> String) -> Vec<u8> {
    let root = |name: &str, inner: &str| format!("<{name} xmlns=\"{NS_2012}\" xmlns:r=\"{NS_R}\" xml:space=\"preserve\">{inner}</{name}>");
    let (document, pages, masters) = (format!("{DIR}/document.xml"), format!("{DIR}/pages/pages.xml"), masters_index());
    let page_rows: String = (1..=rows.len()).map(|n| format!("<Page ID=\"{n}\" Name=\"P{n}\"><Rel r:id=\"rId{n}\"/></Page>")).collect();
    let master_rows: String = rows
        .iter()
        .enumerate()
        .map(|(at, (id, name))| format!("<Master ID=\"{id}\" Name=\"M{at}\" NameU=\"M{at}\">{}</Master>", rel(name)))
        .collect();
    let square = shape(5, &format!("{}{}", cell("Width", "1"), cell("Height", "1")));
    let mut package = Pkg::new()
        .default_type("rels", "application/vnd.openxmlformats-package.relationships+xml")
        .default_type("xml", "application/xml")
        .part(&document, CT_DRAWING, root("VisioDocument", "<StyleSheets><StyleSheet ID=\"0\" NameU=\"No Style\"/></StyleSheets>"))
        .rel("/", "rId1", &format!("{VIS}document"), &document)
        .part(&pages, CT_PAGES, root("Pages", &page_rows))
        .rel(&document, "rId1", &format!("{VIS}pages"), "pages/pages.xml")
        .part(&masters, CT_MASTERS, root("Masters", &master_rows))
        .rel(&document, "rId2", &format!("{VIS}masters"), "masters/masters.xml")
        .part(&the_part(), CT_MASTER, root("MasterContents", &format!("<Shapes>{square}</Shapes>")));
    for (at, (id, _)) in rows.iter().enumerate() {
        let page = format!("{DIR}/pages/page{}.xml", at + 1);
        let instance = shape_with(1, &format!(" Master=\"{id}\""), &cell("PinX", "2"));
        package = package
            .part(&page, CT_PAGE, root("PageContents", &format!("<Shapes>{instance}</Shapes>")))
            .rel(&pages, &format!("rId{}", at + 1), &format!("{VIS}page"), &format!("page{}.xml", at + 1))
            .rel(&page, "rId1", &format!("{VIS}master"), "../masters/master1.xml");
    }
    let mut named: Vec<&str> = rows.iter().map(|(_, name)| *name).collect();
    named.sort_unstable();
    named.dedup();
    for name in named {
        package = package.rel(&masters, name, &format!("{VIS}master"), "master1.xml");
    }
    package.build()
}

/// The `Rel` of a row as the files hold it.
fn plain_rel(id: &str) -> String {
    format!("<Rel r:id=\"{id}\"/>")
}

/// Sets the cell `name` of the shape of the master at `place` of the list.
fn set(doc: &mut Document, place: usize, name: &str, value: &str) {
    let master = Arc::make_mut(doc.masters.get_mut(place).unwrap());
    let sheet = Arc::make_mut(&mut Arc::make_mut(master.shapes.get_mut(0).unwrap()).sheet);
    sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
}

/// The width and the height of the shape of each master, in the order of the list.
fn sizes(doc: &Document) -> Vec<(String, String)> {
    let text = |sheet: &diacraft_doc::Sheet, name: &str| direct(sheet, name).value.as_ref().map(|v| v.text().to_owned()).unwrap_or_default();
    doc.masters
        .iter()
        .map(|m| m.shapes.get(0).expect("the master has its shape"))
        .map(|s| (text(&s.sheet, "Width"), text(&s.sheet, "Height")))
        .collect()
}

fn as_pairs(sizes: &[(&str, &str)]) -> Vec<(String, String)> {
    sizes.iter().map(|(w, h)| ((*w).to_owned(), (*h).to_owned())).collect()
}

fn save(edited: &Document, original: &[u8], baseline: &Document) -> Written {
    write_with(edited, Some(&OriginalBytes { bytes: original, baseline: Some(baseline) }), &WriteOptions::default())
        .unwrap_or_else(|e| panic!("the save refused: {e}"))
}

/// The values of the attribute that `lead` starts, in the order of the text.
fn values(text: &str, lead: &str) -> Vec<String> {
    text.split(lead).skip(1).filter_map(|rest| rest.split('"').next()).map(str::to_owned).collect()
}

/// The relationships part of `part`.
fn rels_of(part: &str) -> String {
    let (folder, name) = part.rsplit_once('/').unwrap();
    format!("{folder}/_rels/{name}.rels")
}

/// The `Id` and the `Target` of each relationship of `part`.
fn relationships(bytes: &[u8], part: &str) -> Vec<(String, String)> {
    let text = text_of(bytes, &rels_of(part));
    values(&text, " Id=\"").into_iter().zip(values(&text, " Target=\"")).collect()
}

/// The part each row of the masters index names, in the order of the rows. **Every relationship of the index has one row, and every row has a relationship.**
fn parts_of_the_masters(bytes: &[u8]) -> Vec<String> {
    let named = values(&text_of(bytes, &masters_index()), ":id=\"");
    let leads: BTreeMap<String, String> = relationships(bytes, &masters_index()).into_iter().collect();
    let mut once = named.clone();
    once.sort();
    once.dedup();
    assert_eq!(once.len(), named.len(), "two rows name one relationship: {named:?}");
    assert_eq!(once, leads.keys().cloned().collect::<Vec<_>>(), "the relationships of the index and the rows that name them");
    named.iter().map(|id| format!("{DIR}/masters/{}", leads[id])).collect()
}

/// The master parts that page `n` leads to.
fn masters_of_page(bytes: &[u8], n: usize) -> Vec<String> {
    let page = format!("{DIR}/pages/page{n}.xml");
    relationships(bytes, &page).into_iter().map(|(_, target)| target.replacen("..", DIR, 1)).collect()
}

#[test]
fn a_changed_master_gets_a_relationship_of_its_own_and_the_master_that_named_the_same_one_keeps_its_bytes() {
    let original = masters_on_one_part(&[(1, "rId1"), (2, "rId1")], plain_rel);
    let (doc, _) = read_ok(&original);
    assert_eq!(sizes(&doc), as_pairs(&[("1", "1"), ("1", "1")]), "both masters read the part");
    for changed in 0..2 {
        let mut edited = doc.clone();
        set(&mut edited, changed, "Width", "3");
        let written = save(&edited, &original, &doc);
        assert_eq!(sizes(&read_ok(&written.bytes).0), sizes(&edited), "the edit is on master {changed} alone");
        let named = parts_of_the_masters(&written.bytes);
        assert_eq!(named[1 - changed], the_part(), "the other master keeps the part");
        assert_eq!(parts(&written.bytes)[&the_part()], parts(&original)[&the_part()], "and the part its bytes");
        // Each page leads to the part of the master it shows, and to no other.
        assert_eq!(masters_of_page(&written.bytes, 1), [named[0].clone()]);
        assert_eq!(masters_of_page(&written.bytes, 2), [named[1].clone()]);
    }
}

#[test]
fn two_masters_that_name_one_relationship_and_are_both_changed_have_a_part_each() {
    let original = masters_on_one_part(&[(1, "rId1"), (2, "rId1")], plain_rel);
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    set(&mut edited, 0, "Width", "3");
    set(&mut edited, 1, "Height", "4");
    let written = save(&edited, &original, &doc);
    assert_eq!(sizes(&read_ok(&written.bytes).0), as_pairs(&[("3", "1"), ("1", "4")]));
    let named = parts_of_the_masters(&written.bytes);
    assert_ne!(named[0], named[1]);
    assert_eq!((masters_of_page(&written.bytes, 1), masters_of_page(&written.bytes, 2)), (vec![named[0].clone()], vec![named[1].clone()]));
}

#[test]
fn a_change_taken_back_after_the_save_is_saved_into_the_part_the_master_was_given() {
    let original = masters_on_one_part(&[(1, "rId1"), (2, "rId1")], plain_rel);
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    set(&mut edited, 0, "Width", "3");
    let first = save(&edited, &original, &doc);
    let second = save(&doc, &first.bytes, &first.document);
    assert_eq!(sizes(&read_ok(&second.bytes).0), as_pairs(&[("1", "1"), ("1", "1")]));
    assert_eq!(parts_of_the_masters(&second.bytes), parts_of_the_masters(&first.bytes), "each master stays in its part");
    assert_eq!(parts(&second.bytes)[&the_part()], parts(&original)[&the_part()]);
}

#[test]
fn a_relationship_that_every_master_leaves_is_kept_by_the_last_of_them() {
    // Masters 1 and 2 name one relationship and master 3 another, all to one part: 1 and 2 change and 3 keeps the part, so no relationship may be left that no row names.
    let original = masters_on_one_part(&[(1, "rId1"), (2, "rId1"), (3, "rId2")], plain_rel);
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    set(&mut edited, 0, "Width", "3");
    set(&mut edited, 1, "Width", "4");
    let written = save(&edited, &original, &doc);
    assert_eq!(sizes(&read_ok(&written.bytes).0), as_pairs(&[("3", "1"), ("4", "1"), ("1", "1")]));
    assert_eq!(parts_of_the_masters(&written.bytes)[2], the_part());
    // The same when the master that named the relationship too is taken out in the save.
    let mut edited = doc.clone();
    set(&mut edited, 0, "Width", "3");
    edited.masters.remove(1).unwrap();
    edited.pages.remove(1).unwrap();
    let written = save(&edited, &original, &doc);
    assert_eq!(sizes(&read_ok(&written.bytes).0), as_pairs(&[("3", "1"), ("1", "1")]));
    assert_eq!(parts_of_the_masters(&written.bytes)[1], the_part());
}

#[test]
fn the_new_relationship_goes_to_the_row_by_its_place_when_two_masters_have_one_number() {
    let original = masters_on_one_part(&[(1, "rId1"), (1, "rId1")], plain_rel);
    let (doc, _) = read_ok(&original);
    for changed in 0..2 {
        let mut edited = doc.clone();
        set(&mut edited, changed, "Width", "3");
        let written = save(&edited, &original, &doc);
        assert_eq!(sizes(&read_ok(&written.bytes).0), sizes(&edited), "the edit is on the master at place {changed}");
        // A page finds the first master of the number, whichever of the two was changed.
        let named = parts_of_the_masters(&written.bytes);
        assert_eq!(masters_of_page(&written.bytes, 1), [named[0].clone()], "place {changed}");
    }
}

#[test]
fn the_new_relationship_is_written_with_the_prefix_the_row_has() {
    let rel = |id: &str| format!("<Rel xmlns:q=\"{NS_R}\" id=\"kept\" q:id=\"{id}\"/>");
    let original = masters_on_one_part(&[(1, "rId1"), (2, "rId1")], rel);
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    set(&mut edited, 0, "Width", "3");
    let written = save(&edited, &original, &doc);
    assert_eq!(sizes(&read_ok(&written.bytes).0), as_pairs(&[("3", "1"), ("1", "1")]));
    let index = text_of(&written.bytes, &masters_index());
    assert!(index.contains(&rel("rId1")), "the row of the master that was not changed: {index}");
    assert!(index.contains(&rel("rId2")), "the row of the changed master, and nothing else of it: {index}");
}
