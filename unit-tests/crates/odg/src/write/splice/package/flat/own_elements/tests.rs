use super::super::super::super::super::bookkeeping::meta::{FlatMeta, plan_flat};
use super::*;

const OFFICE: &str = "urn:oasis:names:tc:opendocument:xmlns:office:1.0";
const DATA: &str = r#"<d:Data n="1"/>"#;
const NEW_DATA: &str = r#"<d:Data n="2"/>"#;
const DOCUMENT: &str = r#"<d:document version="2"/>"#;
const NEW_DOCUMENT: &str = r#"<d:document version="2"><d:vsdx/></d:document>"#;

/// The drawing whose root holds `children`.
fn drawing(children: &str) -> String {
    format!(r#"<office:document xmlns:office="{OFFICE}" xmlns:d="{}">{children}</office:document>"#, diacraft_doc::DIACRAFT_URN)
}

fn is(text: &str) -> Change {
    Change::of(Some(text.to_owned()))
}

/// The children of the root once the two changes are made in the drawing that holds `children`.
fn put_in(children: &str, changes: (Change, Change)) -> String {
    let text = drawing(children);
    let (limits, mut work) = (Limits::default(), WriteWork::default());
    let mut plan = plan_flat(text.as_bytes(), FlatMeta::default(), &limits, &mut work).unwrap().unwrap();
    let places = Places { data: plan.extension, document: plan.document, close: plan.root_close_start };
    put(&mut plan.splicer, text.as_bytes(), &places, changes);
    let made = String::from_utf8(plan.splicer.apply(&mut work, &limits).unwrap()).unwrap();
    let empty = drawing("|");
    let (head, tail) = empty.split_once('|').unwrap();
    made[head.len()..made.len() - tail.len()].to_owned()
}

#[test]
fn new_elements_are_the_last_children_the_data_first() {
    assert_eq!(put_in("<a/>", (is(DATA), is(DOCUMENT))), format!("<a/>{DATA}{DOCUMENT}"));
    assert_eq!(put_in("\n <a/>\n", (is(DATA), is(DOCUMENT))), format!("\n <a/>\n {DATA}\n {DOCUMENT}\n"), "each on a line of its own");
    assert_eq!(put_in("<a/>", (Change::Stays, is(DOCUMENT))), format!("<a/>{DOCUMENT}"));
}

#[test]
fn a_new_element_stands_beside_the_one_the_drawing_has() {
    let with_data = format!("\n  {DATA}\n  <a/>\n");
    assert_eq!(put_in(&with_data, (Change::Stays, is(DOCUMENT))), format!("\n  {DATA}\n  {DOCUMENT}\n  <a/>\n"));
    assert_eq!(put_in(&with_data, (is(NEW_DATA), is(DOCUMENT))), format!("\n  {NEW_DATA}\n  {DOCUMENT}\n  <a/>\n"));
    let with_document = format!("\n  <a/>\n  {DOCUMENT}\n");
    assert_eq!(put_in(&with_document, (is(DATA), Change::Stays)), format!("\n  <a/>\n  {DATA}\n  {DOCUMENT}\n"));
    assert_eq!(put_in(&with_document, (is(DATA), is(NEW_DOCUMENT))), format!("\n  <a/>\n  {DATA}\n  {NEW_DOCUMENT}\n"));
    assert_eq!(put_in(&with_document, (is(DATA), Change::Goes)), format!("\n  <a/>\n  {DATA}\n"));
}

#[test]
fn an_element_is_replaced_where_it_is_and_taken_out_with_the_space_before_it() {
    let both = format!("\n  {DATA}\n  {DOCUMENT}\n  <a/>\n");
    assert_eq!(put_in(&both, (is(NEW_DATA), is(NEW_DOCUMENT))), format!("\n  {NEW_DATA}\n  {NEW_DOCUMENT}\n  <a/>\n"));
    assert_eq!(put_in(&both, (Change::Stays, Change::Goes)), format!("\n  {DATA}\n  <a/>\n"));
    assert_eq!(put_in(&both, (Change::Goes, Change::Stays)), format!("\n  {DOCUMENT}\n  <a/>\n"));
    assert_eq!(put_in(&both, (Change::Goes, Change::Goes)), "\n  <a/>\n");
    assert_eq!(put_in(&both, (Change::Stays, Change::Stays)), both);
    let data_alone = format!("\n  {DATA}\n  <a/>\n");
    assert_eq!(put_in(&data_alone, (Change::Goes, is(DOCUMENT))), format!("\n  <a/>\n {DOCUMENT}\n"));
}

#[test]
fn the_document_made_holds_the_element_as_it_was_written_or_the_save_is_refused() {
    let checked = |children: &str, wrote: Wrote| check(drawing(children).as_bytes(), wrote, &Limits::default(), &mut WriteWork::default());
    assert!(checked(DOCUMENT, is(DOCUMENT).wrote()).is_ok());
    assert!(checked(DATA, Change::Goes.wrote()).is_ok(), "the data is another element");
    assert!(checked("<a/>", Change::Stays.wrote()).is_ok());
    let words = |children: &str, change: Change| checked(children, change.wrote()).unwrap_err().to_string();
    assert!(words(NEW_DOCUMENT, is(DOCUMENT)).contains("is not in the flat drawing as it was written"));
    assert!(words(DATA, is(DOCUMENT)).contains("is not in the flat drawing as it was written"));
    assert!(words(DOCUMENT, Change::Goes).contains("was not taken out"));
}
