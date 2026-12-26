use std::sync::Arc;

use diacraft_doc::{Document, Rel, VsdxHeld};

use super::{LeadsTo, Rows};

const OF_A_PART: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/";
const STRICT: &str = "http://purl.oclc.org/ooxml/officeDocument/relationships/";

fn row(source: &str, id: &str, kind: &str, external: bool) -> Rel {
    Rel { source: Arc::from(source), id: Arc::from(id), kind: Arc::from(kind), target: Arc::from("anywhere"), external }
}

/// A document whose file holds `rels`.
fn holding(rels: Vec<Rel>) -> Document {
    let mut doc = Document::new_blank();
    doc.vsdx = Some(Arc::new(VsdxHeld { rels, ..VsdxHeld::default() }));
    doc
}

#[test]
fn a_row_is_told_by_the_last_word_of_its_type_and_by_where_it_leads() {
    let cases = [
        (format!("{OF_A_PART}image"), false, LeadsTo::Picture),
        (format!("{STRICT}image"), false, LeadsTo::Picture),
        (format!("{OF_A_PART}image"), true, LeadsTo::Outside),
        (format!("{OF_A_PART}hyperlink"), true, LeadsTo::Outside),
        (format!("{OF_A_PART}oleObject"), false, LeadsTo::Object),
        // A linked object is an object, though it is outside the file.
        (format!("{OF_A_PART}oleObject"), true, LeadsTo::Object),
        (format!("{STRICT}package"), false, LeadsTo::Object),
        (format!("{OF_A_PART}control"), false, LeadsTo::Control),
        ("http://example.com/2006/relationships/activeXControlBinary".to_owned(), false, LeadsTo::Control),
        (format!("{OF_A_PART}chart"), false, LeadsTo::Other),
        (String::new(), false, LeadsTo::Other),
    ];
    for (kind, external, expected) in cases {
        let mut rows = Rows::default();
        rows.read(&holding(vec![row("/m/master1.xml", "rId1", &kind, external)]));
        assert_eq!(rows.find("/m/master1.xml", "rId1"), Some(expected), "{kind}, external: {external}");
    }
}

#[test]
fn a_row_is_found_by_its_part_and_id_in_any_case_and_the_first_of_two_is_the_one() {
    let mut rows = Rows::default();
    rows.read(&holding(vec![
        row("/M/Master1.xml", "RID1", &format!("{OF_A_PART}image"), false),
        row("/m/master1.xml", "rId1", &format!("{OF_A_PART}chart"), false),
        row("/m/master2.xml", "rId1", &format!("{OF_A_PART}chart"), false),
    ]));
    assert_eq!(rows.find("/m/master1.xml", "rId1"), Some(LeadsTo::Picture));
    assert_eq!(rows.find("/m/master2.xml", "rId1"), Some(LeadsTo::Other), "another part has relationships of its own");
    assert_eq!(rows.find("/m/master1.xml", "rId2"), None);
    assert_eq!(rows.find("/m/master3.xml", "rId1"), None);
}

#[test]
fn the_rows_of_another_file_take_the_place_of_the_rows_read() {
    let mut rows = Rows::default();
    let one = holding(vec![row("/m/master1.xml", "rId1", &format!("{OF_A_PART}chart"), false)]);
    rows.read(&one);
    rows.read(&one.clone());
    assert_eq!(rows.find("/m/master1.xml", "rId1"), Some(LeadsTo::Other));
    rows.read(&holding(Vec::new()));
    assert_eq!(rows.find("/m/master1.xml", "rId1"), None);
    rows.read(&one);
    rows.read(&Document::new_blank());
    assert_eq!(rows.find("/m/master1.xml", "rId1"), None, "a document from no file has none");
}
