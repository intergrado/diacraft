use diacraft_doc::data_sets::{Column, Key, NewDataSet};
use diacraft_doc::print_header_footer::HeaderFooterEdit;
use diacraft_doc::{CustomProp, Format, Page, RawAttrs};

use super::*;

/// A drawing of one page that holds one of each thing the element holds but a style's shell: a header, a data set, the first word of the shape data sets, a rule property, a part name of the page
/// and a custom property of another format.
fn full() -> Document {
    let mut doc = Document::empty();
    doc.title = Arc::from("Plan");
    doc.pages.push(Arc::new(Page { part_name: Some(Arc::from("/pages/page1.xml")), ..Page::new(0, "Page-1") }));
    let mut edit = HeaderFooterEdit::default();
    edit.text[0][0] = Some("Sheet 1".to_owned());
    assert!(doc.edit_print_header_footer(&edit));
    let costs = NewDataSet {
        name: "costs".to_owned(),
        source: None,
        columns: vec![Column::new("ID", "_VisDM_ID")],
        rows: vec![vec![Some(Box::from("1"))], vec![None]],
        key: Key::RowOrder,
        time_refreshed: None,
    };
    Arc::make_mut(&mut doc.data_sets).add(costs).unwrap();
    Arc::make_mut(&mut doc.shape_data_sets).version = Some(Arc::from("11.0"));
    Arc::make_mut(&mut doc.validation).properties_mut().show_ignored = Some(true);
    let (name, value_type, value) = (Arc::from("Client"), Arc::from("vt:lpwstr"), Arc::from("Ann"));
    Arc::make_mut(&mut doc.props).custom.push(CustomProp { format: Format::Vsdx, name, value_type, value, raw: RawAttrs::default() });
    doc
}

/// What the markup of a flat drawing gives of `doc`: its title, its pages and its custom properties as `office:meta` says them.
fn markup_of(doc: &Document) -> Document {
    let mut read = Document::empty();
    read.title = Arc::clone(&doc.title);
    read.pages = SharedVec::from_vec(doc.pages.iter().map(|page| Arc::new(Page::new(page.id, &page.name))).collect());
    let custom = doc.props.custom.iter().map(|c| CustomProp { format: Format::Odf, value_type: Arc::from("string"), ..c.clone() });
    Arc::make_mut(&mut read.props).custom = custom.collect();
    read
}

fn write(doc: &Document, old: Option<&str>) -> Result<Option<String>, WriteError> {
    text(doc, old.map(str::as_bytes), &Limits::default(), &mut WriteWork::default())
}

/// The drawing `doc` is over the element `text`, read by the reader, and what the read said of the items.
fn read_over(mut doc: Document, text: &str) -> (Document, crate::ReadReport) {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let element = xml::parse_with(text.as_bytes(), &limits.container.xml).unwrap();
    read(&mut r, &mut doc, &element, &Sc::empty()).unwrap();
    (doc, r.report)
}

#[test]
fn what_the_element_holds_comes_back_over_the_markup() {
    let doc = full();
    let text = write(&doc, None).unwrap().unwrap();
    assert!(text.starts_with(&format!("<diacraft:document xmlns:diacraft=\"{}\" version=\"2\"><diacraft:vsdx ", names::URN)), "{text}");
    let markup = markup_of(&doc);
    assert!(differs(&doc, &markup));
    let (back, report) = read_over(markup, &text);
    assert!(!differs(&doc, &back));
    assert_eq!(back.print_header_footer().text[0][0], "Sheet 1");
    assert_eq!(back.props.custom, doc.props.custom, "the property with its own type");
    assert_eq!((report.carry.items, report.carry.kept, report.carry.left_out), (6, 6, 0));
    assert_eq!(write(&back, Some(&text)).unwrap().unwrap(), text, "written again, it is the same text");
}

#[test]
fn a_drawing_with_nothing_for_it_has_no_element() {
    assert_eq!(write(&Document::empty(), None).unwrap(), None);
    let held = write(&full(), None).unwrap().unwrap();
    assert_eq!(write(&Document::empty(), Some(&held)).unwrap(), None, "and what an earlier save wrote goes");
}

/// The document's item is judged by the title and the properties: with another title in the file, the file's words win. A drawing whose own title changes says so in a new stamp.
#[test]
fn the_stamp_goes_with_the_title() {
    let doc = full();
    let text = write(&doc, None).unwrap().unwrap();
    let mut retitled = markup_of(&doc);
    retitled.title = Arc::from("Another");
    let (back, report) = read_over(retitled.clone(), &text);
    assert_eq!((back.print_header_footer().text[0][0].as_str(), report.carry.stale), ("", 1));
    assert!(!back.data_sets.is_unused(), "a data set has no stamp");
    let mut renamed = doc.clone();
    renamed.title = Arc::from("Another");
    assert!(differs(&renamed, &doc), "the title is a part of what the element says");
    let (back, _) = read_over(retitled, &write(&renamed, Some(&text)).unwrap().unwrap());
    assert_eq!(back.print_header_footer().text[0][0], "Sheet 1");
}

#[test]
fn an_element_of_another_version_is_not_read() {
    let doc = full();
    let text = write(&doc, None).unwrap().unwrap();
    for other in ["version=\"99\"", "version=\"1\"", ""] {
        let (back, report) = read_over(markup_of(&doc), &text.replacen("version=\"2\"", other, 1));
        assert!(back.data_sets.is_unused() && back.props.custom.iter().all(|c| c.format == Format::Odf), "{other}");
        assert!(report.carry.other_version && report.carry.items == 0, "{other}");
        assert_eq!((report.kept("flat_document"), report.warned("diacraft_version")), (1, 1), "{other}");
    }
}

/// The attributes and the children this build does not know stay, in their places round the items, whatever prefix the file has for the namespace.
#[test]
fn what_this_build_does_not_know_keeps_its_place() {
    let mut doc = Document::empty();
    Arc::make_mut(&mut doc.shape_data_sets).version = Some(Arc::from("11.0"));
    let new = write(&doc, None).unwrap().unwrap();
    let item = new.split_once("version=\"2\">").unwrap().1.strip_suffix("</diacraft:document>").unwrap();
    // The prefix `x` is bound on the root of the drawing.
    let old = concat!(
        r#"<x:document later="1" version="2"><x:first/><!-- a note --><x:vsdx of="validation"/><x:middle/>"#,
        r#"<x:vsdx of="shape-data-sets"/><x:vsdx of="group" name="g"/><x:vsdx of="later"/></x:document>"#
    );
    let expected = format!(
        r#"<diacraft:document xmlns:diacraft="{}" version="2" later="1"><x:first/><!-- a note -->{item}<x:middle/><x:vsdx of="group" name="g"/><x:vsdx of="later"/></diacraft:document>"#,
        names::URN
    );
    assert_eq!(write(&doc, Some(old)).unwrap().unwrap(), expected);
    let kept = write(&Document::empty(), Some(old)).unwrap().unwrap();
    assert_eq!(kept, expected.replacen(item, "", 1), "an element with nothing of this build's in it is still the file's");
}

#[test]
fn an_element_that_gives_our_prefix_to_another_namespace_is_refused() {
    let old = format!(r#"<x:document xmlns:x="{}" xmlns:diacraft="urn:other" version="2"><diacraft:a/></x:document>"#, names::URN);
    assert_eq!(write(&full(), Some(&old)).unwrap_err().to_string(), WriteError::Unsupported(WORDS_PREFIX).to_string());
}

/// Each cap refuses the save in words before a text is given.
#[test]
fn an_element_past_a_cap_of_the_reader_is_refused_whole() {
    let doc = full();
    let refused = |limits: &Limits, work: &mut WriteWork| text(&doc, None, limits, work).unwrap_err().to_string();
    let mut narrow = Limits::default();
    narrow.container.xml.max_attr_bytes = 4;
    assert!(refused(&narrow, &mut WriteWork::default()).contains("too long for an attribute"));
    let mut shallow = Limits::default();
    shallow.container.xml.max_depth = 2;
    assert!(refused(&shallow, &mut WriteWork::default()).contains("nested deeper"));
    let few = Limits { max_items: 5, ..Limits::default() };
    assert!(refused(&few, &mut WriteWork::default()).contains("items to read DiaCraft's document file with"));
    let mut full_tree = WriteWork { tree_room: 5, ..WriteWork::default() };
    assert!(refused(&Limits::default(), &mut full_tree).contains("items in a part"));
    let mut no_memory = WriteWork { memory_cap: 100, memory_room: 100, ..WriteWork::default() };
    assert!(refused(&Limits::default(), &mut no_memory).contains("bytes of memory a save holds"));
    assert_eq!(no_memory.memory_room, 100, "nothing stays held");
}

#[test]
fn the_memory_held_for_the_trees_is_given_back() {
    let mut work = WriteWork { memory_cap: 1 << 30, memory_room: 1 << 30, ..WriteWork::default() };
    assert!(text(&full(), None, &Limits::default(), &mut work).unwrap().is_some());
    assert_eq!(work.memory_room, 1 << 30);
}
