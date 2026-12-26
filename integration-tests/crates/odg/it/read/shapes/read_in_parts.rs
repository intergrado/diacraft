//! **A file read in parts** ([`diacraft_odg::read_frame`], [`diacraft_odg::read_parts`]): the drawing without its shapes, and then the shapes, as many at a time as there is room for.
//!
//! Every test compares what the two reads give together with the plain read of the same file.

use std::ops::ControlFlow;
use std::sync::Arc;

use diacraft_doc::alt_text::{TITLE_ROW, standard_row};
use diacraft_doc::{Connect, Document, Links, Master, NewComment, Row, Section, SectionKey, Shape, ShapeList, Style};
use diacraft_odg::{Limits, OdgError, ReadBeside, ReadReport, ShapesPart, read, read_frame, read_parts};

use crate::ext::carry::written;
use crate::ext::tier3::{OUTLINE, edited, saved, without_the_document_file};
use crate::read::shapes::del_markers::page_marker;
use crate::read::shapes::drawing_scale::one_to_fifty;
use crate::read::shapes::read_scopes::{plain, samples};
use crate::support::drawing::{Drawing, page};
use crate::write::model::document::model_write::blank;
use crate::write::plan::write_core::{custom, open, real};
use crate::write::shapes::write_groups::{group, member};
use crate::write::shapes::write_new::{cell, push_shape, rectangle};

/// How much a part may hold: one shape, some shapes, and all of a page.
const SIZES: [u64; 3] = [1, 64 * 1024, u64::MAX];

/// What the two reads of a file gave: the drawing put together again, and how many shapes at the top level of a page each part had.
struct Together {
    doc: Document,
    sizes: Vec<usize>,
    reports: [ReadReport; 2],
}

/// The frame of `bytes`, and the drawing of the frame and of the parts that hold `most` bytes.
fn together(bytes: &[u8], limits: &Limits, most: u64) -> Result<Together, OdgError> {
    let (frame, first) = read_frame(bytes, limits)?;
    assert!(frame.doc.pages.iter().all(|page| page.shapes.is_empty()), "a shape stays in the frame");
    assert_eq!(frame.rolls().len(), frame.doc.pages.len(), "a roll for each page");
    let mut found: Vec<Vec<(usize, Arc<Shape>)>> = vec![Vec::new(); frame.rolls().len()];
    let mut sizes = Vec::new();
    let second = read_parts(bytes, limits, &frame, most, &mut |part: ShapesPart| {
        assert!(!part.places.is_empty(), "a part holds a shape");
        assert_eq!(part.places.len(), part.shapes.len(), "a place for each shape");
        assert!(part.places.is_sorted(), "in the order of the page: {:?}", part.places);
        sizes.push(part.places.len());
        found[part.page].extend(part.places.iter().copied().zip(part.shapes.iter().cloned()));
        ControlFlow::Continue(())
    })?;
    let mut doc = frame.doc.clone();
    for (at, mut shapes) in found.into_iter().enumerate() {
        shapes.sort_by_key(|(place, _)| *place);
        let places: Vec<usize> = shapes.iter().map(|(place, _)| *place).collect();
        assert_eq!(places, (0..frame.rolls()[at].heads().len()).collect::<Vec<_>>(), "page {at}: each place of the roll once");
        Arc::make_mut(doc.pages.get_mut(at).unwrap()).shapes = ShapeList::from_vec(shapes.into_iter().map(|(_, shape)| shape).collect());
    }
    Ok(Together { doc, sizes, reports: [first, second] })
}

#[track_caller]
fn read_together(what: &str, bytes: &[u8], most: u64) -> Together {
    together(bytes, &Limits::default(), most).unwrap_or_else(|e| panic!("{what}: not read in parts of {most} bytes: {e}"))
}

/// That `parts` is the drawing `whole`, told by the first thing that is not the same.
#[track_caller]
fn assert_same(what: &str, parts: &Document, whole: &Document) {
    assert_eq!(parts.pages.len(), whole.pages.len(), "{what}: pages");
    for (at, (a, b)) in parts.pages.iter().zip(whole.pages.iter()).enumerate() {
        let ids = |list: &ShapeList| list.iter().map(|shape| shape.id).collect::<Vec<_>>();
        assert_eq!(ids(&a.shapes), ids(&b.shapes), "{what}: the order of page {at}");
        for (a, b) in a.shapes.iter().zip(b.shapes.iter()) {
            assert_eq!(a, b, "{what}: a shape of page {at}");
        }
        assert_eq!(a.connects, b.connects, "{what}: the connections of page {at}");
        assert_eq!(a, b, "{what}: page {at}");
    }
    assert!(parts.comments == whole.comments, "{what}: the comments");
    assert!(parts == whole, "{what}: what the drawing holds beside its pages");
}

/// The first page's shapes, each at the place it has in the list, with `count` rectangles between the first and the last, and a connector glued from the first to the last.
fn a_long_page(count: usize) -> Vec<u8> {
    let rect = |name: &str, x: usize, y: usize| {
        format!(r#"<draw:rect xml:id="{name}" draw:name="{name}" svg:x="{x}mm" svg:y="{y}mm" svg:width="5mm" svg:height="4mm"/>"#)
    };
    let between: String = (0..count).map(|k| rect(&format!("r{k}"), k % 20 * 8, 20 + k / 20 * 6)).collect();
    let glued = r#"<draw:connector draw:start-shape="first" draw:start-glue-point="1" draw:end-shape="last" draw:end-glue-point="3" svg:x1="1cm" svg:y1="1cm" svg:x2="2cm" svg:y2="2cm"/>"#;
    let members: String = (0..7).map(|k| rect(&format!("m{k}"), 100 + k, 200 + k)).collect();
    Drawing::a4().page(&format!("{glued}{}{between}<draw:g>{members}</draw:g>{}", rect("first", 10, 10), rect("last", 180, 280))).bytes()
}

/// A drawing with a connection that no element says, from a rectangle to a member of a group: DiaCraft's data holds it.
fn connected_by_data() -> Vec<u8> {
    let shapes = format!(
        r#"{}<draw:g draw:name="pair"><draw:rect draw:name="in" svg:x="1cm" svg:y="9cm" svg:width="2cm" svg:height="1cm"/><draw:rect svg:x="5cm" svg:y="9cm" svg:width="2cm" svg:height="1cm"/></draw:g>{}"#,
        custom("s1", "1cm"),
        custom("s2", "9cm")
    );
    let mut o = open(&Drawing::a4().page(&shapes));
    let ids: Vec<u32> = page_ids(&o.doc);
    let within = page(&o.doc, 0).shapes.get(1).unwrap().children.get(0).unwrap().id;
    let connects = &mut Arc::make_mut(o.doc.pages.get_mut(0).unwrap()).connects;
    for (from_sheet, to_sheet) in [(ids[0], within), (ids[2], ids[0])] {
        let (from_cell, to_cell) = (Some(Arc::from("AlignLeft")), Some(Arc::from("AlignRight")));
        connects.push(Connect { from_sheet, from_cell, to_sheet, to_cell, ..Connect::default() });
    }
    real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}")).bytes
}

/// A rectangle whose pin is glued to a point of another by formula, for which an `.odg` has no glue: the read works the connection out.
fn glued_by_a_formula() -> Vec<u8> {
    let mut doc = blank(2);
    let mut glued = rectangle(3, "Glued", (2.0, 10.0, 2.0, 1.0));
    let sheet = Arc::make_mut(&mut glued.sheet);
    let formula = "LOCTOPAR(PNT(Sheet.2!Connections.X1,Sheet.2!Connections.Y1),Sheet.2!EventXFMod,EventXFMod)";
    for name in ["PinX", "PinY"] {
        let value = sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).unwrap();
        sheet.cells.put(name, cell(Some(formula), value, Some("IN")));
    }
    // (It is the page's first shape, and what it is glued to its last.)
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let mut shapes = vec![Arc::new(glued)];
    shapes.extend(page.shapes.iter().cloned());
    page.shapes = ShapeList::from_vec(shapes);
    written(&doc)
}

/// Comments on a shape, on a member of a group and on the page.
fn commented() -> Vec<u8> {
    let mut doc = blank(2);
    let members = vec![member(11, "A", (2.0, 1.0), (1.0, 0.5)), member(12, "B", (2.0, 1.0), (5.0, 0.5))];
    push_shape(&mut doc, group(10, (2.0, 12.0, 8.0, 13.0), members));
    let page = doc.pages.get(0).unwrap().id;
    let author = doc.comments.author_for("Ann Lee", "AL").unwrap();
    for shape in [Some(12), Some(1), None] {
        let comment = NewComment { parent: None, page, shape, author, text: Arc::from("look"), date: Arc::from("2031-03-07T20:05:09Z") };
        doc.comments.add(comment).unwrap();
    }
    written(&doc)
}

/// A style sheet whose `ID` is not its place, and a shape in a group that has it.
fn with_a_gap_in_the_styles() -> Vec<u8> {
    let mut doc = blank(1);
    let name = || Some(Arc::from("Box"));
    let mut style = Style { id: 7, name: name(), name_u: name(), ..Style::default() };
    Arc::make_mut(&mut style.sheet).links = Links { line: Some(0), fill: Some(0), text: Some(0) };
    doc.styles.push(Arc::new(style));
    let mut inner = member(11, "A", (2.0, 1.0), (1.0, 0.5));
    Arc::make_mut(&mut inner.sheet).links = Links { line: Some(7), fill: Some(7), text: Some(7) };
    push_shape(&mut doc, group(10, (2.0, 12.0, 8.0, 13.0), vec![inner]));
    written(&doc)
}

/// An instance that has a user row of its own and shows the title of its master.
fn titled_by_its_master() -> Vec<u8> {
    let user = |row: Row| {
        let mut user = Section::new("User", None);
        user.rows.push(Arc::new(row));
        Arc::new(user)
    };
    let mut doc = blank(1);
    let mut body = Shape::new(1);
    Arc::make_mut(&mut body.sheet).sections.push(user(standard_row(TITLE_ROW, "Valve")));
    doc.add_master(Master { id: 5, shapes: ShapeList::from_vec(vec![Arc::new(body)]), ..Master::default() }).unwrap();
    let mut instance = rectangle(2, "Valve.2", (2.0, 7.0, 2.0, 2.0));
    instance.master = Some(5);
    Arc::make_mut(&mut instance.sheet).sections.push(user(Row { name: Some(Arc::from("Key")), ..Row::default() }));
    push_shape(&mut doc, instance);
    written(&doc)
}

/// A drawing whose shape another program that keeps the document file drew another outline: its link to the master is stale.
fn with_a_stale_link() -> Vec<u8> {
    edited(&saved(), |c| c.replace(OUTLINE, "draw:enhanced-path=\"M 0 21600 L 10800 0 21600 21600 Z N\""))
}

/// The drawings in which one shape's reading needs another, or needs what is beside the pages.
fn leaning_on_the_rest() -> Vec<(String, Vec<u8>)> {
    let stale = with_a_stale_link();
    let alone = without_the_document_file(&stale);
    [
        ("a scale and a shape of the master page", one_to_fifty().bytes()),
        ("a stale link to a master", stale),
        ("a stale link to a master that is gone", alone),
        ("a deleted-member marker on the page", written(&page_marker())),
        ("connections in DiaCraft's data", connected_by_data()),
        ("a glue formula with no connection", glued_by_a_formula()),
        ("comments on shapes", commented()),
        ("style sheets with a gap", with_a_gap_in_the_styles()),
        ("a title of the master's", titled_by_its_master()),
        ("a long page", a_long_page(60)),
    ]
    .map(|(what, bytes)| (what.to_owned(), bytes))
    .into()
}

fn page_ids(doc: &Document) -> Vec<u32> {
    page(doc, 0).shapes.iter().map(|shape| shape.id).collect()
}

fn whole(bytes: &[u8]) -> Document {
    plain("a sample", bytes).0
}

// ------------------------------------------------------------------------------------------------------------------------------------ the same drawing

#[test]
fn a_file_read_in_parts_is_the_drawing_of_the_plain_read() {
    let mut in_more_than_one = 0;
    for (what, bytes) in samples().into_iter().chain(leaning_on_the_rest()) {
        let (doc, report) = plain(&what, &bytes);
        for most in SIZES {
            let parts = read_together(&what, &bytes, most);
            let what = format!("{what}, in parts of {most} bytes");
            assert_same(&what, &parts.doc, &doc);
            for (which, read) in ["frame", "parts"].iter().zip(&parts.reports) {
                assert_eq!(read.work.items, report.work.items, "{what}: the items that the {which} cost");
                assert_eq!(read.warnings, report.warnings, "{what}: what is told of the {which}");
            }
            in_more_than_one += usize::from(parts.sizes.len() > doc.pages.len());
        }
    }
    assert!(in_more_than_one > 20, "the samples are read in more than one part: {in_more_than_one}");
}

/// The files of the test above hold what each is there for.
#[test]
fn each_of_those_files_holds_what_one_shape_alone_does_not_say() {
    assert!(whole(&one_to_fifty().bytes()).pages.iter().any(|page| page.background), "a page of the master page's shape");
    let shape = |bytes: &[u8], name: &str| {
        let doc = whole(bytes);
        let found = page(&doc, 0).shapes.iter().find(|shape| shape.name_u.as_deref() == Some(name)).map(|shape| Shape::clone(shape));
        found.unwrap_or_else(|| panic!("no shape {name}"))
    };
    let stale = shape(&with_a_stale_link(), "rect.1");
    assert!(stale.master.is_none() && stale.sheet.section(&SectionKey::new("Property", None)).is_some(), "the copies of the master's rows");
    assert!(page(&whole(&written(&page_marker())), 0).shapes.iter().any(|shape| shape.del), "a marker");
    let kept = whole(&connected_by_data());
    let sides = page(&kept, 0).connects.iter().filter(|row| row.from_cell.as_deref() == Some("AlignLeft")).count();
    assert_eq!(sides, 2, "connections of the data");
    assert!(page(&whole(&glued_by_a_formula()), 0).connects.iter().any(|row| row.derived), "a connection worked out of a formula");
    let on: Vec<Option<u32>> = whole(&commented()).comments.iter().map(|comment| comment.shape).collect();
    assert_eq!(on.iter().flatten().count(), 2, "comments on shapes: {on:?}");
    let gap = whole(&with_a_gap_in_the_styles());
    assert!(page(&gap, 0).shapes.iter().flat_map(|shape| shape.children.iter()).any(|shape| shape.sheet.links.fill == Some(7)), "a link to sheet 7");
    let titled = shape(&titled_by_its_master(), "Valve.2");
    assert_eq!(titled.master, Some(5));
    let user = titled.sheet.section(&SectionKey::new("User", None)).expect("a row of its own");
    assert_eq!(user.rows.iter().map(|row| row.name.as_deref()).collect::<Vec<_>>(), [Some("Key")], "the title is the master's to give");
}

#[test]
fn the_roll_of_a_page_says_which_shape_stands_at_each_place() {
    for (what, bytes) in samples().into_iter().chain(leaning_on_the_rest()) {
        let (doc, _) = plain(&what, &bytes);
        let (frame, _) = read_frame(&bytes, &Limits::default()).unwrap_or_else(|e| panic!("{what}: not read: {e}"));
        for (roll, page) in frame.rolls().iter().zip(doc.pages.iter()) {
            // (Field by field, and not by `RollHead::of`, which makes the roll.)
            let said: Vec<_> = roll.heads().iter().map(|head| (head.id, &head.kind, &head.name, &head.name_u, head.del)).collect();
            let stand: Vec<_> = page.shapes.iter().map(|shape| (shape.id, &shape.kind, &shape.name, &shape.name_u, shape.del)).collect();
            assert_eq!(said, stand, "{what}");
            let commented = doc.comments.iter().any(|comment| comment.page == page.id && comment.shape.is_some());
            assert_eq!(roll.ids(), commented.then(|| all_ids(&page.shapes)).as_deref(), "{what}: the ID of each shape, members too");
        }
    }
}

/// The `ID` of each shape of `list`, each before its members.
fn all_ids(list: &ShapeList) -> Vec<u32> {
    list.iter().flat_map(|shape| std::iter::once(shape.id).chain(all_ids(&shape.children))).collect()
}

// ----------------------------------------------------------------------------------------------------------------------------------- how much is held

#[test]
fn no_more_is_held_than_one_part() {
    let bytes = a_long_page(200);
    let (_, report) = plain("a long page", &bytes);
    assert_eq!(report.work.most_shapes_held, 211, "all of the page: 200 and two rectangles, a connector, and a group of seven");
    let ones = read_together("a long page", &bytes, 1);
    assert_eq!(ones.reports.each_ref().map(|report| report.work.most_shapes_held), [8, 8], "the group and its members");
    assert!(ones.sizes.iter().all(|size| *size == 1) && ones.sizes.len() == 204, "{:?}", ones.sizes);
    let some = read_together("a long page", &bytes, 64 * 1024);
    let held = some.reports[1].work.most_shapes_held;
    assert!((9..100).contains(&held), "some shapes at a time: {held}");
    assert!(some.sizes.len() > 2 && some.sizes.len() < 100, "{:?}", some.sizes);
}

/// The connector is the page's first shape and in the first part; what its end is glued to comes with the last.
#[test]
fn a_connector_of_the_first_part_has_its_end_at_a_shape_of_the_last() {
    let bytes = a_long_page(40);
    let doc = whole(&bytes);
    let (frame, _) = read_frame(&bytes, &Limits::default()).unwrap();
    let mut parts = Vec::new();
    read_parts(&bytes, &Limits::default(), &frame, 1, &mut |part| {
        parts.push(part);
        ControlFlow::Continue(())
    })
    .unwrap();
    let (first, last) = (parts.first().unwrap(), parts.last().unwrap());
    assert_eq!((first.places.as_slice(), last.places.as_slice()), (&[0][..], &[43][..]));
    let (line, end) = (first.shapes.get(0).unwrap(), last.shapes.get(0).unwrap());
    assert_eq!(line, only_first(&doc));
    let rows: Vec<(u32, u32)> = page(&frame.doc, 0).connects.iter().map(|row| (row.from_sheet, row.to_sheet)).collect();
    assert!(rows.contains(&(line.id, end.id)), "{rows:?}");
}

fn only_first(doc: &Document) -> &Arc<Shape> {
    page(doc, 0).shapes.get(0).unwrap()
}

#[test]
fn a_caller_that_has_seen_enough_ends_the_read() {
    let bytes = a_long_page(40);
    let (frame, first) = read_frame(&bytes, &Limits::default()).unwrap();
    let mut seen = 0;
    let report = read_parts(&bytes, &Limits::default(), &frame, 1, &mut |_| {
        seen += 1;
        if seen == 3 { ControlFlow::Break(()) } else { ControlFlow::Continue(()) }
    });
    let report = report.expect("a read that is stopped is no failure");
    assert_eq!(seen, 3, "no part after the one that was enough");
    assert!(report.work.items < first.work.items, "and the rest is not read");
}

// ------------------------------------------------------------------------------------------------------------------------------------------- hostile files

#[test]
fn shapes_that_claim_one_number_or_one_place_are_those_of_the_plain_read() {
    let own = r#"<style:style style:name="own" style:family="graphic"><style:graphic-properties draw:fill="none" diacraft:version="1" diacraft:id="4"/></style:style>"#;
    let rect =
        |k: usize| format!(r#"<draw:rect draw:style-name="own" draw:z-index="3" svg:x="{k}cm" svg:y="1cm" svg:width="1cm" svg:height="1cm"/>"#);
    let shapes: String = (0..12).map(rect).collect();
    let bytes = Drawing::a4().auto(own).page(&shapes).bytes();
    let doc = whole(&bytes);
    assert!(page_ids(&doc).contains(&4), "one of them has the number: {:?}", page_ids(&doc));
    for most in SIZES {
        assert_same("one number and one place", &read_together("one number", &bytes, most).doc, &doc);
    }
}

#[test]
fn groups_nested_as_deep_as_they_may_be_are_those_of_the_plain_read() {
    let nested = |depth: usize| {
        let rect = r#"<draw:rect svg:width="1cm" svg:height="1cm"/>"#;
        Drawing::a4().page(&format!("{}{rect}{}{rect}", "<draw:g>".repeat(depth), "</draw:g>".repeat(depth))).bytes()
    };
    let bytes = nested(190);
    let parts = read_together("nested groups", &bytes, 1);
    assert!(parts.doc == whole(&bytes), "another drawing");
    assert_eq!(parts.sizes, [1, 1]);
    let refused = together(&nested(1_000), &Limits::default(), 1).err().map(|e| e.class());
    assert_eq!(refused, Some("xml_too_complex"));
}

/// The two reads refuse what the plain read refuses, and nothing else.
#[test]
fn a_file_past_a_limit_is_refused_as_the_plain_read_refuses_it() {
    for (what, bytes) in [("a long page", a_long_page(40)), ("connections", connected_by_data()), ("a glue formula", glued_by_a_formula())] {
        let (_, report) = plain(what, &bytes);
        let within = Limits { max_items: usize::try_from(report.work.items).unwrap(), ..Limits::default() };
        for most in SIZES {
            assert!(together(&bytes, &within, most).is_ok(), "{what}: the items of the plain read are enough");
        }
        let less = Limits { max_items: within.max_items - 1, ..Limits::default() };
        let class = read(&bytes, &less).err().map(|e| e.class());
        assert!(class.is_some(), "{what}: one item less is not");
        assert_eq!(read_frame(&bytes, &less).err().map(|e| e.class()), class, "{what}: the frame");
        let (frame, _) = read_frame(&bytes, &within).unwrap();
        let second = read_parts(&bytes, &less, &frame, 1, &mut |_| ControlFlow::Continue(()));
        assert_eq!(second.err().map(|e| e.class()), class, "{what}: the parts");
    }
}

/// The files that nothing reads are bytes the drawing keeps, whatever their names end in: the room the check of a save gives a read has them, and a picture that shapes show, in both ways of reading.
#[test]
fn a_file_with_parts_that_nothing_reads_is_read_whole_and_in_parts_beside_its_drawing() {
    let shown = r#"<draw:frame svg:x="1cm" svg:y="1cm" svg:width="2cm" svg:height="2cm"><draw:image xlink:href="Pictures/a.png"/></draw:frame>"#;
    let mut drawing = Drawing::a4().page(shown);
    drawing.files = vec![
        ("Pictures/a.png".to_owned(), b"\x89PNG\r\n\x1a\n and the rest".to_vec()),
        ("META-INF/documentsignatures.xml".to_owned(), b"<signatures/>".to_vec()),
        ("Configurations2/toolbar/own.xml".to_owned(), vec![b' '; 5_000]),
        ("Other/data.bin".to_owned(), vec![7; 3_000]),
    ];
    let bytes = drawing.bytes();
    let (whole, _) = plain("kept files", &bytes);
    assert_eq!(whole.parts.iter().filter(|part| part.bytes.len() >= 3_000).count(), 2, "the drawing keeps them");
    let ways = ReadBeside::of(&bytes, &whole, 1 << 30, &Limits::default());
    let read_whole = read(&bytes, &ways.whole.unwrap()).unwrap_or_else(|e| panic!("whole: {e}")).0;
    assert_same("whole", &read_whole, &whole);
    let (within, most) = ways.in_parts.unwrap();
    let parts = together(&bytes, &within, most).unwrap_or_else(|e| panic!("in parts: {e}"));
    assert_same("in parts", &parts.doc, &whole);
}

/// What is read the second time is not what was read the first: a file that is cut, and another file.
#[test]
fn a_file_that_changes_between_the_two_reads_is_refused_or_read_and_never_a_crash() {
    let bytes = a_long_page(40);
    let (frame, _) = read_frame(&bytes, &Limits::default()).unwrap();
    let again = |bytes: &[u8]| {
        let mut places = Vec::new();
        let read = read_parts(bytes, &Limits::default(), &frame, 1, &mut |part| {
            places.extend(part.places);
            ControlFlow::Continue(())
        });
        (read.err().map(|e| e.class()), places)
    };
    let cut = &bytes[..bytes.len() / 2];
    let class = read(cut, &Limits::default()).err().map(|e| e.class());
    assert!(class.is_some(), "a file that is cut is no drawing");
    assert_eq!(again(cut), (class, Vec::new()));
    let known = frame.rolls()[0].heads().len();
    for (what, other) in [("a longer page", a_long_page(90)), ("a shorter one", a_long_page(3)), ("two pages", one_to_fifty().bytes())] {
        let (_, places) = again(&other);
        assert!(places.iter().all(|place| *place < known), "{what}: a place that the roll does not have: {places:?}");
        assert!(places.iter().collect::<std::collections::HashSet<_>>().len() == places.len(), "{what}: a place twice: {places:?}");
    }
}
