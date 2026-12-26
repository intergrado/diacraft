use diacraft_testkit::package::{PageSpec, VsdxBuilder};

use super::*;

const TIME: &str = "/coreProperties[0]/modified[0]";

/// A VSDX package whose core properties hold `inner`.
fn written(inner: &str) -> Vec<u8> {
    let core = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" xmlns:dcterms=\"http://purl.org/dc/terms/\">{inner}</cp:coreProperties>"
    );
    VsdxBuilder::new().core(&core).page(PageSpec::new(1, "A")).build()
}

fn difference(part: &str, path: &str, found: Found) -> Difference {
    Difference { part: part.to_owned(), path: path.to_owned(), found }
}

/// What is left to count, and how many differences were taken as the time.
fn left(shown: Vec<Difference>, file: &[u8]) -> (u64, usize) {
    let count = shown.len() as u64;
    let (rest, expected) = split(Format::Vsdx, ContentDiff { shown, count, keyed_orders: 0 }, file);
    assert_eq!(rest.count, rest.shown.len() as u64);
    (rest.count, expected.len())
}

#[test]
fn the_time_of_the_save_is_taken_out_and_a_second_difference_is_counted() {
    let file = written("<dcterms:modified>2031-05-01T08:00:00Z</dcterms:modified>");
    let core = "/docProps/core.xml";
    assert_eq!(left(vec![difference(core, TIME, Found::Element)], &file), (0, 1));
    assert_eq!(left(vec![difference(core, &format!("{TIME}/#text[0]"), Found::Text)], &file), (0, 1));
    let page = difference("/pages/page1.xml", "/PageContents[0]/Shapes[0]", Found::Element);
    assert_eq!(left(vec![difference(core, TIME, Found::Element), page], &file), (1, 1));
    // Another property, an attribute of the element, and the same path in another part are counted.
    assert_eq!(left(vec![difference(core, "/coreProperties[0]/created[0]", Found::Element)], &file), (1, 0));
    assert_eq!(left(vec![difference(core, &format!("{TIME}/@type"), Found::Attribute)], &file), (1, 0));
    assert_eq!(left(vec![difference("/docProps/app.xml", TIME, Found::Element)], &file), (1, 0));
}

#[test]
fn a_time_the_written_file_does_not_hold_is_counted() {
    // The element is on one side only here too, but it is the written file that lacks it: the save lost the time.
    let none = written("<dcterms:created>2031-05-01T08:00:00Z</dcterms:created>");
    assert_eq!(left(vec![difference("/docProps/core.xml", TIME, Found::Element)], &none), (1, 0));
    assert_eq!(left(vec![difference("/docProps/core.xml", TIME, Found::Element)], b"not a package"), (1, 0));
}

#[test]
fn the_count_past_the_shown_differences_stays() {
    let file = written("<dcterms:modified>2031-05-01T08:00:00Z</dcterms:modified>");
    let diff = ContentDiff { shown: vec![difference("/docProps/core.xml", TIME, Found::Element)], count: 500, keyed_orders: 3 };
    let (rest, _) = split(Format::Vsdx, diff, &file);
    // The time is no order of cells: that count stays as it was.
    assert_eq!((rest.count, rest.keyed_orders), (499, 3));
}
