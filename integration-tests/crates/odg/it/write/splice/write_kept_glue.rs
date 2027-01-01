//! A connection that no element of the file can say, put on a drawing of a file: the save keeps it in DiaCraft's data and tells of it.

mod number_left_free;
mod shared_id;

use std::sync::Arc;

use diacraft_doc::{Connect, Document};
use diacraft_odg::SaveNote;

use crate::package::flat::Flat;
use crate::package::flat_write::second_save_is_no_edit;
use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{custom, has_part, open, open_bytes, part, real};
use crate::write::shapes::write_new::connector;

/// Two shapes, 1 and 2, and the connector 3 glued from the first to the second.
const JOINED: &str = concat!(
    r#"<draw:custom-shape xml:id="a" draw:name="A" svg:x="2cm" svg:y="3cm" svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle"/></draw:custom-shape>"#,
    r#"<draw:custom-shape xml:id="b" draw:name="B" svg:x="10cm" svg:y="3cm" svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle"/></draw:custom-shape>"#,
    r#"<draw:connector draw:name="c" draw:start-shape="a" draw:start-glue-point="1" draw:end-shape="b" draw:end-glue-point="3" svg:x1="6cm" svg:y1="4cm" svg:x2="10cm" svg:y2="4cm" svg:d="M 6000 4000 h 4000" svg:viewBox="0 0 4001 1"/>"#
);

/// Two groups with no name, each with a glue point of its own, which the file's markup says.
const UNNAMED: &str = concat!(
    r#"<draw:g><draw:glue-point draw:id="4" svg:x="1cm" svg:y="1cm"/><draw:rect svg:x="1cm" svg:y="7cm" svg:width="2cm" svg:height="2cm"/><draw:rect svg:x="4cm" svg:y="7cm" svg:width="2cm" svg:height="2cm"/></draw:g>"#,
    r#"<draw:g><draw:glue-point draw:id="4" svg:x="1cm" svg:y="1cm"/><draw:rect svg:x="1cm" svg:y="11cm" svg:width="2cm" svg:height="2cm"/><draw:rect svg:x="4cm" svg:y="11cm" svg:width="2cm" svg:height="2cm"/></draw:g>"#
);

/// A line, 1, and a connector, 2.
const LINES: &str = concat!(
    r#"<draw:line svg:x1="1cm" svg:y1="2cm" svg:x2="5cm" svg:y2="4cm"/>"#,
    r#"<draw:connector draw:type="line" svg:x1="3cm" svg:y1="20cm" svg:x2="9cm" svg:y2="22cm" svg:d="M3000 20000L9000 22000" svg:viewBox="0 0 6000 2000"/>"#
);

/// The two shapes of each connection of the page, in order of their `ID`s.
fn joined(doc: &Document) -> Vec<(u32, u32)> {
    let mut rows: Vec<(u32, u32)> = doc.pages.get(0).unwrap().connects.iter().map(|c| (c.from_sheet, c.to_sheet)).collect();
    rows.sort_unstable();
    rows
}

/// **A connection from a shape that has no ends** (a shape held by the side of another) is in the file read again beside those of the connector, whose element is as it was; a second save is no edit, and one
/// after the connection is taken off leaves nothing of it.
#[test]
fn a_connection_no_element_can_say_is_kept_and_told_until_it_is_taken_off() {
    let mut o = open(&Drawing::a4().page(JOINED));
    let held =
        Connect { from_sheet: 1, from_cell: Some(Arc::from("AlignLeft")), to_sheet: 2, to_cell: Some(Arc::from("AlignRight")), ..Connect::default() };
    Arc::make_mut(o.doc.pages.get_mut(0).unwrap()).connects.push(held);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap();
    assert!(saved.notes.contains(&SaveNote::GlueByData { page: 0, rows: 1 }), "{:?}", saved.notes);
    let connector = |bytes: &[u8]| {
        let content = part(bytes, "content.xml");
        let from = content.find("<draw:connector ").unwrap();
        content[from..].split("/>").next().unwrap().to_owned()
    };
    assert_eq!(connector(&saved.bytes), connector(&o.bytes), "the connector's element is as it was");
    let mut back = open_bytes(saved.bytes.clone());
    assert_eq!(joined(&back.doc), [(1, 2), (3, 1), (3, 2)]);
    let again = real(&back.doc, &saved.bytes, &back.index).unwrap();
    assert!(!again.edited && again.notes.is_empty(), "{:?}", again.notes);
    // Taken off: the rows are the connector's own, and the file says no other.
    let page = Arc::make_mut(back.doc.pages.get_mut(0).unwrap());
    let own: Vec<Connect> = page.connects.iter().filter(|c| c.from_sheet == 3).cloned().collect();
    page.connects = diacraft_doc::Connects::from_vec(own);
    let taken = real(&back.doc, &saved.bytes, &back.index).unwrap();
    assert!(taken.edited && taken.notes.is_empty(), "{:?}", taken.notes);
    assert_eq!(joined(&open_bytes(taken.bytes).doc), [(3, 1), (3, 2)]);
}

/// **A flat drawing has no place for such a connection**: each save says that it leaves it out, the shapes that it names get no number for it, and a second save is no edit.
#[test]
fn a_connection_that_a_flat_drawing_leaves_out_makes_no_second_edit() {
    let mut o = open_bytes(Flat::of(&Drawing::a4().page(JOINED)).bytes());
    let held =
        Connect { from_sheet: 1, from_cell: Some(Arc::from("AlignLeft")), to_sheet: 2, to_cell: Some(Arc::from("AlignRight")), ..Connect::default() };
    Arc::make_mut(o.doc.pages.get_mut(0).unwrap()).connects.push(held);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap();
    assert!(saved.notes.contains(&SaveNote::GlueLeftOut { page: 0, rows: 1 }), "{:?}", saved.notes);
    assert!(!saved.edited && saved.bytes == o.bytes, "nothing of the connection is in the file");
    second_save_is_no_edit(&o.doc, &saved);
}

/// **A connection to a shape that the page does not hold** is in the file read again as it was, although the shape taken away leaves its number free: no other shape of the file reads under it. A
/// second save is no edit.
#[test]
fn the_number_of_a_missing_shape_that_a_connection_names_stays_free() {
    let mut o = open(&Drawing::a4().page(&format!("{JOINED}{}{}", custom("d", "15cm"), custom("e", "17cm"))));
    let page = Arc::make_mut(o.doc.pages.get_mut(0).unwrap());
    page.shapes.remove(0);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap();
    let again = real(&o.doc, &saved.bytes, &saved.index).unwrap();
    assert!(!again.edited && again.bytes == saved.bytes, "the same drawing, saved into the file it made");
    let back = open_bytes(saved.bytes.clone());
    assert!(back.doc.pages.get(0).unwrap().shapes.iter().all(|shape| shape.id != 1), "a shape took the number 1");
    assert_eq!(joined(&back.doc), [(3, 1), (3, 2)]);
    assert!(!real(&back.doc, &saved.bytes, &back.index).unwrap().edited, "the file read again is no edit");
}

/// **A group with no name holds its number too**, though the markup says all the rest of it, so that it does not take the number of the missing shape: its entry holds the number alone. An edit of the
/// file after that is saved as any other.
#[test]
fn a_group_with_no_name_takes_no_number_of_a_missing_shape() {
    let mut o = open(&Drawing::a4().page(&format!("{JOINED}{UNNAMED}")));
    assert_eq!(o.doc.pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect::<Vec<_>>(), [1, 2, 3, 4, 7]);
    Arc::make_mut(o.doc.pages.get_mut(0).unwrap()).shapes.remove(2);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap();
    let data = part(&saved.bytes, "DiaCraft/document.xml");
    let again = real(&o.doc, &saved.bytes, &saved.index).unwrap();
    assert!(!again.edited && again.bytes == saved.bytes, "the same drawing, saved into the file it made: {data}");
    let mut back = open_bytes(saved.bytes.clone());
    assert!(back.doc.pages.get(0).unwrap().shapes.iter().all(|shape| shape.id != 3), "a shape took the number 3: {data}");
    assert_eq!(joined(&back.doc), [(3, 1), (3, 2)], "{data}");
    assert!(!data.contains(r#"N="Connection""#), "the markup says the points of the group: {data}");
    // A shape is taken away after that: the group keeps its number.
    Arc::make_mut(back.doc.pages.get_mut(0).unwrap()).shapes.remove(3);
    let edited = real(&back.doc, &saved.bytes, &back.index).unwrap();
    let last = open_bytes(edited.bytes);
    assert_eq!((last.doc.pages.get(0).unwrap().shapes.get(2).map(|shape| shape.id), joined(&last.doc)), (Some(4), vec![(3, 1), (3, 2)]));
}

/// **The number of such a group follows it to a page of another name**, so that the group does not take the number of the missing shape then. A second save is no edit.
#[test]
fn a_group_with_no_name_keeps_its_number_on_a_page_that_is_renamed() {
    let mut o = open(&Drawing::a4().page(&format!("{JOINED}{UNNAMED}")));
    Arc::make_mut(o.doc.pages.get_mut(0).unwrap()).shapes.remove(2);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap();
    Arc::make_mut(o.doc.pages.get_mut(0).unwrap()).name = Arc::from("Another");
    let renamed = real(&o.doc, &saved.bytes, &saved.index).unwrap();
    let data = part(&renamed.bytes, "DiaCraft/document.xml");
    let again = real(&o.doc, &renamed.bytes, &renamed.index).unwrap();
    assert!(!again.edited && again.bytes == renamed.bytes, "the same drawing, saved into the file it made: {data}");
    let back = open_bytes(renamed.bytes);
    let page = back.doc.pages.get(0).unwrap();
    assert_eq!((&*page.name, page.shapes.iter().map(|shape| shape.id).collect::<Vec<_>>()), ("Another", vec![1, 2, 4, 7]), "{data}");
    assert_eq!(joined(&back.doc), [(3, 1), (3, 2)], "{data}");
}

/// **A connection onto a connector is spelled as the drawing has it**: the file says it by the element, at the place that the end is drawn, and DiaCraft's data holds its cells and parts. A second save is
/// no edit.
#[test]
fn a_connection_onto_a_connector_keeps_its_spelling() {
    for (cell, part_named) in [("PinX", 101), ("PinX", 3), ("Connections.X2", 101)] {
        let mut o = open(&Drawing::a4().page(JOINED));
        let page = Arc::make_mut(o.doc.pages.get_mut(0).unwrap());
        page.shapes.push(Arc::new(connector(4, (3.0, 12.0, 11.0, 20.0))));
        for (from_cell, from_part, to) in [("BeginX", 9, 3), ("EndX", 12, 2)] {
            page.connects.push(Connect {
                from_sheet: 4,
                from_cell: Some(Arc::from(from_cell)),
                from_part: Some(from_part),
                to_sheet: to,
                to_cell: Some(Arc::from(cell)),
                to_part: Some(part_named),
                ..Connect::default()
            });
        }
        let saved = real(&o.doc, &o.bytes, &o.index).unwrap();
        let content = part(&saved.bytes, "content.xml");
        let again = real(&o.doc, &saved.bytes, &saved.index).unwrap();
        let back = open_bytes(saved.bytes.clone());
        let mut rows: Vec<_> = back
            .doc
            .pages
            .get(0)
            .unwrap()
            .connects
            .iter()
            .filter(|row| row.from_sheet == 4)
            .map(|r| (r.to_sheet, r.to_cell.clone(), r.to_part))
            .collect();
        rows.sort();
        assert!(!again.edited && again.bytes == saved.bytes, "{cell} {part_named}: {rows:?}\n{content}");
        assert_eq!(
            rows,
            [(2, Some(Arc::from(cell)), Some(part_named)), (3, Some(Arc::from(cell)), Some(part_named))],
            "{cell} {part_named}: {content}"
        );
    }
}

/// **A connector of the file that a new one is glued to keeps its number** when a shape before it is taken away in the same save: the glue rides in DiaCraft's data, which names the connector by its number
/// alone. A second save is no edit.
#[test]
fn a_connector_that_a_new_one_is_glued_to_keeps_its_number_when_a_shape_before_it_is_taken_away() {
    let first = r#"<draw:rect svg:x="2cm" svg:y="22cm" svg:width="2cm" svg:height="2cm"/>"#;
    let mut o = open(&Drawing::a4().page(&format!("{first}{JOINED}")));
    let page = Arc::make_mut(o.doc.pages.get_mut(0).unwrap());
    assert_eq!(page.shapes.iter().map(|shape| shape.id).collect::<Vec<_>>(), [1, 2, 3, 4]);
    page.shapes.remove(0);
    page.shapes.push(Arc::new(connector(5, (3.0, 12.0, 11.0, 20.0))));
    for (from_cell, from_part, to) in [("BeginX", 9, 4), ("EndX", 12, 3)] {
        page.connects.push(Connect {
            from_sheet: 5,
            from_cell: Some(Arc::from(from_cell)),
            from_part: Some(from_part),
            to_sheet: to,
            to_cell: Some(Arc::from("Connections.X2")),
            to_part: Some(101),
            ..Connect::default()
        });
    }
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap();
    let content = part(&saved.bytes, "content.xml");
    let again = real(&o.doc, &saved.bytes, &saved.index).unwrap();
    assert!(!again.edited && again.bytes == saved.bytes, "the same drawing, saved into the file it made: {content}");
    assert_eq!(joined(&open_bytes(saved.bytes).doc), [(4, 2), (4, 3), (5, 3), (5, 4)], "{content}");
}

/// **A new connector glued to a line or a connector of the file by a row with cells or parts of its own** (a VSDX file may name the pin beside a connection point) makes one edit: the same drawing saved
/// again is none, though a read of the file glues an end on a connector where it stands. The row in another form is an edit, and the data then holds that.
#[test]
fn a_row_with_a_spelling_of_its_own_to_a_line_or_a_connector_makes_no_second_edit() {
    for (to, begin) in [(1, true), (1, false), (2, true), (2, false)] {
        for (cell, to_part, spelled) in [("PinX", 103, true), ("PinX", 101, true), ("Connections.X2", 101, false), ("PinX", 3, false)] {
            let case = format!("{cell} {to_part} to {to}, begin {begin}");
            let mut o = open(&Drawing::a4().page(LINES));
            let page = Arc::make_mut(o.doc.pages.get_mut(0).unwrap());
            page.shapes.push(Arc::new(connector(3, (1.0, 20.0, 12.0, 3.0))));
            let row = |cell: &str| Connect {
                from_sheet: 3,
                from_cell: Some(Arc::from(if begin { "BeginX" } else { "EndX" })),
                from_part: Some(if begin { 9 } else { 12 }),
                to_sheet: to,
                to_cell: Some(Arc::from(cell)),
                to_part: Some(to_part),
                ..Connect::default()
            };
            page.connects.push(row(cell));
            let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|refused| panic!("{case}: {refused}"));
            let kept = |bytes: &[u8]| has_part(bytes, "DiaCraft/document.xml") && part(bytes, "DiaCraft/document.xml").contains(":connect ");
            assert_eq!(kept(&saved.bytes), spelled, "{case}");
            let again = real(&o.doc, &saved.bytes, &saved.index).unwrap();
            assert!(!again.edited && again.notes.is_empty() && again.bytes == saved.bytes, "{case}: {:?}", again.notes);
            if spelled {
                // The same glue as the file's element says it: the data lets go of the row.
                let page = Arc::make_mut(o.doc.pages.get_mut(0).unwrap());
                page.connects = diacraft_doc::Connects::from_vec(vec![row(&format!("Connections.X{}", to_part - 99))]);
                let plain = real(&o.doc, &again.bytes, &again.index).unwrap();
                assert!(plain.edited && !kept(&plain.bytes), "{case}");
                assert!(!real(&o.doc, &plain.bytes, &plain.index).unwrap().edited, "{case}: the last save");
            }
        }
    }
}
