use std::ops::ControlFlow;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Page, Row, Section, Shape, SharedVec, Sheet, Value};

use super::*;
use crate::{OriginalPackage, WriteOptions, Written, read_frame, read_parts, write_with};

/// A drawing of one page with `count` rectangles, and the file of it.
fn rectangles(count: u32) -> (Document, Vec<u8>) {
    let cell = |value: f64| Cell::constant(Value::from_text(&value.to_string()));
    let mut page = Page::new(0, "Page");
    for (name, value) in [("PageWidth", 11.0), ("PageHeight", 8.5)] {
        Arc::make_mut(&mut page.sheet).cells.insert(CellName::new(name), cell(value));
    }
    for id in 1..=count {
        let mut sheet = Sheet::default();
        let place = f64::from(id % 40) / 5.0 + 0.5;
        for (name, value) in [("PinX", place), ("PinY", f64::from(id / 40) / 5.0 + 0.5), ("Width", 0.1), ("Height", 0.1)] {
            sheet.cells.insert(CellName::new(name), cell(value));
        }
        let mut shape = Shape::new(id);
        shape.sheet = Arc::new(sheet);
        page.shapes.push(Arc::new(shape));
    }
    let mut doc = Document::new_blank();
    doc.pages = SharedVec::from_vec(vec![Arc::new(page)]);
    let bytes = write_with(&doc, None, &WriteOptions::default()).unwrap().bytes;
    (doc, bytes)
}

/// The least of `0..=high` that `holds` is true of, which is true of all after it.
fn least(high: u64, holds: impl Fn(u64) -> bool) -> u64 {
    let (mut low, mut high) = (0, high);
    assert!(holds(high));
    while low < high {
        let middle = low + (high - low) / 2;
        if holds(middle) { high = middle } else { low = middle + 1 }
    }
    low
}

/// How many parts the file `bytes` comes in within `limits`, at most `most_bytes` of its shapes held at a time, and how many shapes.
fn in_parts(bytes: &[u8], (within, most_bytes): &(Limits, u64)) -> Result<(usize, usize), crate::OdgError> {
    let frame = read_frame(bytes, within)?.0;
    let (mut parts, mut shapes) = (0, 0);
    read_parts(bytes, within, &frame, *most_bytes, &mut |part| {
        parts += 1;
        shapes += part.places.len();
        ControlFlow::Continue(())
    })?;
    Ok((parts, shapes))
}

/// A second drawing beside the one that is held is made when half of the room holds it. With less the file is read in parts, and with no room for what it inflates to it is not read.
#[test]
fn a_file_is_read_whole_when_half_of_the_room_holds_it_and_in_parts_when_it_does_not() {
    let limits = Limits::default();
    let (doc, bytes) = rectangles(300);
    let of = |room| ReadBeside::of(&bytes, &doc, room, &limits);
    let (held, kept) = inflated(&bytes, &limits).unwrap();
    let whole = least(1 << 32, |room| of(room).whole.is_some());
    let items = crate::read(&bytes, &limits).unwrap().1.work.items;
    assert!(whole / 2 >= held + items * ITEM_BYTES / 4, "{whole} bytes of room for a file that a read takes {items} items of");
    let in_parts = least(1 << 32, |room| of(room).in_parts.is_some());
    assert_eq!(in_parts, held + kept, "what is inflated, and what the drawing keeps of it while the second read inflates it again");
    assert!(in_parts < whole, "{in_parts} and {whole}");
    let (within, most_bytes) = of(whole).in_parts.expect("a file that may be read whole may be read in parts");
    assert_eq!(
        (within.max_items, most_bytes),
        (limits.max_items, whole / 4),
        "it takes the items of the whole read, and a part a quarter of the room at the most"
    );
}

/// The two reads in parts have room where the read of the whole file is not made, and what they hold at once stays below that of all shapes.
#[test]
fn the_reads_in_parts_succeed_in_a_room_that_the_whole_read_is_refused() {
    let limits = Limits::default();
    let (doc, bytes) = rectangles(300);
    let room = least(1 << 32, |room| ReadBeside::of(&bytes, &doc, room, &limits).in_parts.is_some_and(|ways| in_parts(&bytes, &ways).is_ok()));
    let ways = ReadBeside::of(&bytes, &doc, room, &limits);
    assert!(ways.whole.is_none(), "{room} bytes hold no second drawing");
    let (parts, shapes) = in_parts(&bytes, &ways.in_parts.unwrap()).unwrap();
    assert_eq!(shapes, 300);
    assert!(parts > 1, "in the least room the shapes come in more than one part");
    let inflated = inflated(&bytes, &limits).unwrap().0;
    let alone = least(1 << 32, |room| within(inflated, room, &limits).is_some_and(|limits| crate::read(&bytes, &limits).is_ok()));
    assert!(room < alone, "{room} bytes in parts, and {alone} for the whole file");
}

/// **A save that has no more memory than it needs leaves enough to read its file in parts**: what it let go of is room for that.
#[test]
fn a_save_that_has_just_the_room_for_itself_leaves_the_room_to_read_its_file_in_parts() {
    let limits = Limits::default();
    let bytes = rectangles(300).1;
    let (mut doc, report) = crate::read(&bytes, &limits).unwrap();
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let sheet = &mut Arc::make_mut(page.shapes.get_mut(7).unwrap()).sheet;
    Arc::make_mut(sheet).cells.insert(CellName::new("PinX"), Cell::constant(Value::from_number(3.0).unwrap()));
    let original = OriginalPackage { bytes: &bytes, index: &report.index };
    let save = |memory| -> Option<Written> {
        let options = WriteOptions { limits: Limits { max_write_memory: memory, ..limits.clone() }, ..WriteOptions::default() };
        write_with(&doc, Some(&original), &options).ok()
    };
    let needs = least(limits.max_write_memory, |memory| save(memory).is_some());
    let written = save(needs).unwrap();
    let room = written.work.room_after();
    let ways = ReadBeside::of(&written.bytes, &doc, room, &limits);
    assert!(ways.whole.is_none(), "{room} of {needs} bytes hold no second drawing");
    assert_eq!(ways.in_parts.map(|ways| in_parts(&written.bytes, &ways).map(|(_, shapes)| shapes)), Some(Ok(300)), "{room} of {needs} bytes");
}

/// A file whose drawing DiaCraft's document file says the most of is refused in a room that does not hold the tree of that, and never read without it.
#[test]
fn a_read_that_is_short_of_room_leaves_no_part_of_the_drawing_out() {
    let limits = Limits::default();
    let mut doc = rectangles(1).0;
    let mut section = Section::new("User", None);
    for n in 0..400 {
        let mut row = Row { name: Some(Arc::from(format!("Row{n}"))), ..Row::default() };
        row.cells.insert(CellName::new("Value"), Cell::constant(Value::from_text("1")));
        section.rows.push(Arc::new(row));
    }
    Arc::make_mut(&mut doc.sheet).sections.push(Arc::new(section));
    let bytes = write_with(&doc, None, &WriteOptions::default()).unwrap().bytes;
    let sheet = crate::read(&bytes, &limits).unwrap().0.sheet;
    let rows = |sheet: &Sheet| sheet.sections.iter().map(|section| section.rows.len()).sum::<usize>();
    assert_eq!(rows(&sheet), 400);
    let mut refused = 0;
    for room in (1..200).map(|step| step * 5_000) {
        let ways = ReadBeside::of(&bytes, &doc, room, &limits);
        let reads = [
            ways.whole.map(|within| crate::read(&bytes, &within).map(|(doc, _)| doc)),
            ways.in_parts.map(|(within, _)| read_frame(&bytes, &within).map(|(frame, _)| frame.doc)),
        ];
        for read in reads.into_iter().flatten() {
            match read {
                Ok(doc) => assert_eq!(doc.sheet, sheet, "in {room} bytes"),
                Err(_) => refused += 1,
            }
        }
    }
    assert!(refused > 0, "some of the rooms are too small for it");
}

/// What is no package is read by no read: the refusal of the plain read says why.
#[test]
fn a_file_that_does_not_open_is_left_to_the_plain_read() {
    let ways = ReadBeside::of(b"no package", &Document::new_blank(), 1 << 30, &Limits::default());
    assert!(ways.whole.is_some() && ways.in_parts.is_none());
}
