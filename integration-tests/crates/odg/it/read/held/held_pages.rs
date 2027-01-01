//! **The index of a file holds the pages of the drawing beside it**: the page as the reader gave it, until a save makes or changes the page, and from then on the page as that save
//! had it. It says which of the two each page is, and goes with the file it was made for and with no other.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Page, Value};
use diacraft_odg::{HeldPage, Limits, OriginalPackage, ShapeIndex, WriteError, WriteOptions, read_partial, write_with};

use crate::ext::docfile_cost::file_of;
use crate::package::flat::Flat;
use crate::package::flat_write::save;
use crate::support::build::{DRAWING, package};
use crate::support::drawing::{Drawing, meta, settings};
use crate::write::plan::write_core::{custom, move_by, open_bytes};

const DOCFILE: &str = "DiaCraft/document.xml";

/// The items of the settings of a drawing of 1 to 50.
const FIFTY: &str = r#"<config:config-item config:name="ScaleNumerator" config:type="int">1</config:config-item><config:config-item config:name="ScaleDenominator" config:type="int">50</config:config-item>"#;

/// The two scales of the drawings: what each is called, and its items in the settings.
const SCALES: [(&str, &str); 2] = [("1 to 1", ""), ("1 to 50", FIFTY)];

/// A drawing of two pages and of a master page that holds a shape, which is read as a background page. It has every part that an index comes from, and settings with `items`.
fn drawing(items: &str) -> Drawing {
    let mut made = Drawing::a4().page(&custom("a", "2cm")).page(&custom("b", "3cm"));
    made.masters = made
        .masters
        .replace(r#"style:page-layout-name="PM1"/>"#, &format!(r#"style:page-layout-name="PM1">{}</style:master-page>"#, custom("behind", "4cm")));
    made.meta = Some(meta("Another program"));
    made.settings = Some(settings(items));
    made.files.push((DOCFILE.to_owned(), file_of(r#"<diacraft:page name="page1" id="7"/>"#).into_bytes()));
    made
}

/// The files of the drawing: a package and a flat document, in its own lengths and on paper.
fn files() -> Vec<(String, Vec<u8>)> {
    let both = |(scale, items): (&str, &str)| {
        let made = drawing(items);
        [(format!("a package, {scale}"), made.bytes()), (format!("a flat document, {scale}"), Flat::of(&made).bytes())]
    };
    SCALES.into_iter().flat_map(both).collect()
}

#[track_caller]
fn held<'i>(what: &str, index: &'i ShapeIndex, at: usize) -> &'i HeldPage {
    index.page(at).and_then(|entry| entry.held_page()).unwrap_or_else(|| panic!("{what}: the index holds no page {at}"))
}

/// The page at `at` is held as the reader gave it, and is the one allocation `page`.
#[track_caller]
fn assert_as_read(what: &str, index: &ShapeIndex, at: usize, page: &Arc<Page>) {
    assert!(matches!(held(what, index, at), HeldPage::AsRead(held) if Arc::ptr_eq(held, page)), "{what}: page {at} is the drawing's, as read");
}

/// The page at `at` is held as a save had it, and is the one allocation `page`.
#[track_caller]
fn assert_as_saved(what: &str, index: &ShapeIndex, at: usize, page: &Arc<Page>) {
    assert!(matches!(held(what, index, at), HeldPage::AsSaved(held) if Arc::ptr_eq(held, page)), "{what}: page {at} is the drawing's, as saved");
}

#[test]
fn a_read_gives_the_index_the_very_pages_of_the_drawing() {
    for (what, bytes) in files() {
        let o = open_bytes(bytes);
        assert_eq!((o.doc.pages.len(), o.index.pages(), o.index.held_pages().count()), (3, 3, 3), "{what}: two pages and the background page");
        for (at, page) in o.doc.pages.iter().enumerate() {
            assert_as_read(&what, &o.index, at, page);
        }
    }
}

/// A group may leave a member to its master (item 5): the file has an element for it, and the drawing no shape. The page is held without it, as the drawing has it.
#[test]
fn a_page_is_held_without_the_members_that_its_groups_leave_to_a_master() {
    let data = r#"<style:graphic-properties diacraft:version="1" diacraft:id="9" diacraft:master-shape="6"/>"#;
    let of_master = custom("of the master", "5cm").replace("<draw:custom-shape ", r#"<draw:custom-shape draw:style-name="of" "#);
    let mut made = Drawing::a4()
        .auto(&format!(r#"<style:style style:name="of" style:family="graphic">{data}</style:style>"#))
        .page(&format!(r#"<draw:g draw:name="Box">{}{of_master}</draw:g>"#, custom("own", "2cm")));
    let entry = r#"<diacraft:group page="page1" name="Box" nth="1"><diacraft:from-master place="1"/></diacraft:group>"#;
    made.files.push((DOCFILE.to_owned(), file_of(entry).into_bytes()));
    let o = open_bytes(made.bytes());
    let page = o.doc.pages.get(0).unwrap();
    let members: Vec<Option<&str>> = page.shapes.get(0).unwrap().children.iter().map(|member| member.name.as_deref()).collect();
    assert_eq!((members, o.index.page(0).unwrap().elements()), (vec![Some("own")], 3), "one member of its own, and an element for the other");
    assert_as_read("a member left to the master", &o.index, 0, page);
}

#[test]
fn a_page_that_a_save_changed_is_held_as_saved_and_any_other_as_it_was_read() {
    for (what, bytes) in files() {
        let mut o = open_bytes(bytes);
        let read: Vec<Arc<Page>> = o.doc.pages.iter().cloned().collect();
        move_by(&mut o.doc, 1, 1, 1.0, 0.5);
        let second = Arc::clone(o.doc.pages.get(1).unwrap());
        let one = save(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{what}: {e}"));
        assert!(one.edited, "{what}");
        // A save with no edit after it, which changes no page.
        let none = save(&o.doc, &one.bytes, &one.index).unwrap_or_else(|e| panic!("{what}, no edit: {e}"));
        assert!(!none.edited, "{what}");
        for index in [&one.index, &none.index] {
            assert_as_read(&what, index, 0, &read[0]);
            assert_as_saved(&what, index, 1, &second);
            assert_as_read(&what, index, 2, &read[2]);
        }
        // The other page changed: the second stays the page that the save before had.
        move_by(&mut o.doc, 0, 1, 1.0, 0.5);
        let two = save(&o.doc, &none.bytes, &none.index).unwrap_or_else(|e| panic!("{what}, the second edit: {e}"));
        assert_as_saved(&what, &two.index, 0, o.doc.pages.get(0).unwrap());
        assert_as_saved(&what, &two.index, 1, &second);
        assert_as_read(&what, &two.index, 2, &read[2]);
        // Written with no file, every page is one that the save made.
        let made = write_with(&o.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{what}, with no file: {e}"));
        for (at, page) in o.doc.pages.iter().enumerate() {
            assert_as_saved(&what, &made.index, at, page);
        }
    }
}

/// The package of `drawing` with a line break after the root of `part`: another part to a package's directory, and the same drawing.
fn with_a_break_after(drawing: &Drawing, part: &str) -> Vec<u8> {
    let mut files = drawing.files();
    let (_, bytes) = files.iter_mut().find(|(name, _)| name == part).unwrap_or_else(|| panic!("no {part}"));
    bytes.push(b'\n');
    package(DRAWING, files)
}

/// The index of a read is refused for another file, as the index of a save is, from the parts that the index and its pages come from.
#[test]
fn the_index_of_a_read_is_refused_for_a_file_with_another_part() {
    let refused = |what: &str, saved: Result<diacraft_odg::Written, WriteError>| match saved {
        Err(WriteError::Mismatch(words)) => assert!(words.contains("other bytes"), "{what}: {words}"),
        other => panic!("{what}: {:?}", other.map(|saved| saved.edited)),
    };
    for (scale, items) in SCALES {
        let own = drawing(items);
        let o = open_bytes(own.bytes());
        assert!(save(&o.doc, &o.bytes, &o.index).is_ok(), "{scale}: its own file");
        for part in ["content.xml", "styles.xml", "meta.xml", DOCFILE] {
            refused(&format!("{scale}, another {part}"), save(&o.doc, &with_a_break_after(&own, part), &o.index));
        }
        // Nothing of the index comes from the settings but the lengths, which are the same.
        assert!(save(&o.doc, &with_a_break_after(&own, "settings.xml"), &o.index).is_ok(), "{scale}: other settings");
        let flat = open_bytes(Flat::of(&own).bytes());
        assert!(save(&flat.doc, &flat.bytes, &flat.index).is_ok(), "{scale}: its own flat document");
        let longer = [&flat.bytes[..], b"\n"].concat();
        refused(&format!("{scale}, another flat document"), save(&flat.doc, &longer, &flat.index));
    }
}

/// A Save As with no edit writes the time into the file, and its index goes with the file that has it.
#[test]
fn the_index_of_an_unedited_save_as_goes_with_the_file_it_wrote_the_time_in() {
    let options = WriteOptions { modified: Some(Arc::from("2031-04-05T06:07:08Z")), save_as: true, ..WriteOptions::default() };
    for (what, bytes) in files() {
        let o = open_bytes(bytes);
        let saved =
            write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &options).unwrap_or_else(|e| panic!("{what}: {e}"));
        assert!(!saved.edited && saved.bytes != o.bytes, "{what}: the time and no edit");
        let again = save(&o.doc, &saved.bytes, &saved.index).unwrap_or_else(|e| panic!("{what}, the save after it: {e}"));
        assert!(!again.edited && again.bytes == saved.bytes, "{what}");
        assert!(matches!(save(&o.doc, &o.bytes, &saved.index), Err(WriteError::Mismatch(_))), "{what}: the file before it is another");
    }
}

/// A flat drawing with a scale has no place for another scale of one page: the save is refused in the words of that change, and not as one with the index of another file.
#[test]
fn another_scale_of_one_page_of_a_flat_drawing_is_refused_as_a_change_of_the_page() {
    let mut o = open_bytes(Flat::of(&drawing(FIFTY)).bytes());
    let page = Arc::make_mut(o.doc.pages.get_mut(1).unwrap());
    let hundred = Cell::constant(Value::from_number(100.0).unwrap()).with_unit("IN");
    for (name, cell) in [("PageScale", Cell::constant(Value::from_number(1.0).unwrap()).with_unit("IN")), ("DrawingScale", hundred)] {
        Arc::make_mut(&mut page.sheet).cells.insert(CellName::new(name), cell);
    }
    match save(&o.doc, &o.bytes, &o.index) {
        Err(WriteError::Unsupported(words)) => assert!(words.contains("a page's own fields"), "{words}"),
        other => panic!("{:?}", other.map(|saved| saved.edited)),
    }
}

/// The reports are compared without the pages, which are the drawings': these are compared once, as such.
#[test]
fn one_thread_and_eight_give_equal_reports_that_hold_equal_pages() {
    let many = (0..3).fold(Drawing::a4(), |made, page| made.page(&(1..=200).map(|k| custom(&format!("p{page}s{k}"), "2cm")).collect::<String>()));
    for (what, bytes) in files().into_iter().chain([("600 shapes".to_owned(), many.bytes())]) {
        let read = |threads: usize| read_partial(&bytes, &Limits { threads, ..Limits::default() });
        let ((one, report), (other, other_report)) = (read(1), read(8));
        assert_eq!(other_report, report, "{what}: the reports");
        assert_eq!(other, one, "{what}: the drawings");
        for (at, (page, other)) in one.unwrap().pages.iter().zip(&other.unwrap().pages).enumerate() {
            assert_as_read(&what, &report.index, at, page);
            assert_as_read(&what, &other_report.index, at, other);
        }
    }
}
