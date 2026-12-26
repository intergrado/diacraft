//! What the elements of a file get from the entries of a drawing, and what is told of the others.

use diacraft_bpmn::model::{Of, Part};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;
use crate::solutions::process::settings::name_entries;

/// Settings of the attribute `acme:topic` with the value `value`.
fn topic(value: &str) -> Settings {
    let attributes = vec![("xmlns:acme".to_owned(), "urn:example:acme".to_owned()), ("acme:topic".to_owned(), value.to_owned())];
    Settings { parts: vec![Part { attributes, content: Vec::new(), ..Part::new(Of::Element) }], ..Settings::default() }
}

/// Page 0 with the shapes 1, 2 and 3, and page 5 with the shape 1.
fn drawing() -> Document {
    let shape = ShapeBuilder::new;
    let first = PageBuilder::new().shape(shape(1)).shape(shape(2)).shape(shape(3));
    DocBuilder::new().page(0, first).page(5, PageBuilder::new().shape(shape(1))).build()
}

/// Gives the drawing the entry of `settings` and makes each of `holders` name it.
fn hold(doc: &mut Document, settings: &Settings, holders: &[Holder]) {
    let keys = Store::add(doc, std::slice::from_ref(settings));
    let named: Vec<(Holder, Arc<str>)> = holders.iter().map(|holder| (*holder, Arc::clone(&keys[0]))).collect();
    name_entries(doc, &named);
}

fn shape(page: u32, id: u32) -> Holder {
    Holder::Shape { page, id }
}

fn said(told: &Told) -> Vec<String> {
    crate::bpmnfile::written::words(&told.written("a.bpmn".to_owned(), 1, true)).split_off(1)
}

#[test]
fn shapes_that_name_one_entry_get_one_arc() {
    let mut doc = drawing();
    hold(&mut doc, &topic("a"), &[shape(0, 1), shape(0, 2)]);
    let mut entries = Entries::of(&doc);
    let (one, other) = (entries.take(shape(0, 1)).unwrap(), entries.take(shape(0, 2)).unwrap());
    assert!(Arc::ptr_eq(&one, &other));
    assert_eq!(*one, topic("a"));
    assert_eq!(entries.take(shape(0, 3)), None, "a shape without a row names nothing");
}

#[test]
fn a_holder_whose_entry_is_gone_and_one_that_no_element_takes_are_told_apart() {
    let mut doc = drawing();
    hold(&mut doc, &topic("a"), &[shape(0, 1)]);
    name_entries(&mut doc, &[(shape(0, 2), Arc::from("gone"))]);
    let mut entries = Entries::of(&doc);
    assert_eq!(entries.take(shape(0, 2)), None);
    let (lacked, held) = entries.untaken(&HashSet::from([0]));
    assert_eq!(lacked, [Key::Shape { page: 0, shape: 2 }]);
    assert_eq!((held.settings, held.details), (vec![Key::Shape { page: 0, shape: 1 }], Vec::new()));
    entries.take(shape(0, 1)).unwrap();
    let (_, held) = entries.untaken(&HashSet::from([0]));
    assert!(held.settings.is_empty() && held.details.is_empty(), "{held:?}");
}

#[test]
fn a_holder_of_a_page_that_is_not_asked_for_is_not_told() {
    let mut doc = drawing();
    hold(&mut doc, &topic("a"), &[shape(5, 1), Holder::Page(5), Holder::Document]);
    let entries = Entries::of(&doc);
    let (lacked, held) = entries.untaken(&HashSet::from([0]));
    assert_eq!(lacked, []);
    assert_eq!(held.settings, [Key::Definitions], "what the document's sheet holds is every file's");
}

/// The entries of a drawing past the most are not read.
#[test]
fn past_the_most_entries_no_other_is_read() {
    let mut doc = drawing();
    hold(&mut doc, &topic("a"), &[shape(0, 1)]);
    let taken: Vec<String> = (0..KEEP_LIMITS.entries).map(|at| format!("k{at}")).collect();
    let mut entries = Entries::of(&doc);
    entries.read = taken.iter().map(|key| (key.as_str(), None)).collect();
    assert_eq!(entries.take(shape(0, 1)), None);
    assert_eq!(entries.untaken(&HashSet::from([0])).1.settings, [Key::Shape { page: 0, shape: 1 }]);
}

#[test]
fn what_the_documents_sheet_holds_is_named_once_and_each_holder_is_counted() {
    let doc = drawing();
    let mut told = Told::default();
    let holders = vec![Key::Resource(2), Key::Definitions, Key::Resource(1)];
    count(&doc, Class::SettingsLeftOut, holders, &mut told).unwrap();
    let sentence = "The settings of other programs on 3 shapes or pages were not all saved, because they have no place in the file or are too large: the drawing.";
    assert_eq!(said(&told), [sentence]);
}

#[test]
fn past_the_cases_kept_the_holders_are_counted_and_not_named() {
    let doc = drawing();
    let mut told = Told::default();
    let holders = vec![Key::Diagram(0); CASES_KEPT + 3];
    count(&doc, Class::SettingsMissing, holders, &mut told).unwrap();
    assert_eq!(told.count(Class::SettingsMissing), u64::try_from(CASES_KEPT + 3).unwrap());
    let cases = vec![doc.page(0).unwrap().name.to_string(); CASES_KEPT].join(", ");
    assert!(said(&told)[0].ends_with(&format!("{cases}, \u{2026}.")), "{:?}", said(&told));
}

#[test]
fn no_holder_counts_nothing() {
    let doc = drawing();
    let mut told = Told::default();
    count(&doc, Class::SettingsNames, Vec::new(), &mut told).unwrap();
    assert_eq!(told, Told::default());
}
