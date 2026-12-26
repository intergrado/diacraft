//! The comparison with a file in parts against the one with all of it: what each counts, and the steps each takes.

use diacraft_doc::{CellName, Connect, Document, ForeignData, NewComment, Rel, Shape, Value, VsdxHeld};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::super::super::ALL;
use super::super::super::class::Class;
use super::super::super::seams::parts_of;
use super::super::budget;
use super::*;

/// What a comparison counted, and the steps it took.
type Found = (Result<(), Stop>, Vec<(Class, u64)>, u64);

fn found(walk: &Compare<'_, '_>, ran: Result<(), Stop>) -> Found {
    (ran, ALL.into_iter().map(|class| (class, walk.tally.count(class))).filter(|(_, count)| *count > 0).collect(), walk.steps())
}

fn whole(before: &Document, after: &Document) -> Found {
    let mut walk = Compare::new(before, after, false, budget(before, after));
    let ran = walk.run();
    found(&walk, ran)
}

/// The comparison of `before` with `after` in parts of one shape.
fn in_parts(before: &Document, after: &Document) -> Found {
    let (bare, rolls, parts) = parts_of(after);
    let mut walk = InParts::new(Compare::new(before, &bare, false, budget(before, &bare)), &rolls);
    let _ = parts.into_iter().try_for_each(|part| walk.part(part));
    let (walk, ran) = walk.finish();
    found(&walk, ran)
}

/// What the comparison counts, which is the same whole and in parts.
#[track_caller]
fn counted(before: &Document, after: &Document) -> Vec<(Class, u64)> {
    let (whole, parts) = (whole(before, after), in_parts(before, after));
    assert_eq!((whole.0, parts.0), (Ok(()), Ok(())), "both run to the end");
    assert_eq!(parts.1, whole.1, "in parts, and whole");
    parts.1
}

/// Pages of `counts` shapes, numbered on from page to page, each with a few cells, words, and a group for each seventh.
fn drawing(counts: &[u32]) -> Document {
    let mut doc = DocBuilder::new();
    let mut id = 0;
    for (at, count) in counts.iter().enumerate() {
        let mut page = PageBuilder::new().name(&format!("P{at}"));
        for _ in 0..*count {
            id += 1;
            let mut shape = ShapeBuilder::new(id).cell("PinX", &id.to_string()).cell("PinY", "2").cell("FillForegnd", "#336699").text("words");
            if id % 7 == 0 {
                id += 1;
                shape = shape.child(ShapeBuilder::new(id).cell("PinX", "1").text("inner"));
            }
            page = page.shape(shape);
        }
        doc = doc.page(u32::try_from(at).unwrap() + 1, page);
    }
    doc.build()
}

/// The shapes of the page at `page`, changed by `change`.
fn changed(doc: &Document, page: usize, change: impl FnOnce(&mut Vec<Arc<Shape>>)) -> Document {
    let mut doc = doc.clone();
    let page = Arc::make_mut(doc.pages.get_mut(page).unwrap());
    let mut shapes: Vec<Arc<Shape>> = page.shapes.iter().cloned().collect();
    change(&mut shapes);
    page.shapes = ShapeList::from_vec(shapes);
    doc
}

fn set(shape: &mut Arc<Shape>, cell: &str, value: &str) {
    let sheet = Arc::make_mut(&mut Arc::make_mut(shape).sheet);
    sheet.cells.insert(CellName::new(cell), diacraft_doc::Cell::constant(Value::from_text(value)));
}

#[test]
fn a_file_that_holds_the_drawing_differs_in_nothing() {
    for counts in [&[][..], &[0], &[1], &[0, 3, 0], &[30, 1, 12]] {
        let doc = drawing(counts);
        assert_eq!(counted(&doc, &doc.clone()), [], "{counts:?}");
    }
}

/// Each change is made to the middle page of three, so that a page was begun before it and one is after it.
#[test]
fn each_change_of_a_page_is_counted_as_the_whole_comparison_counts_it() {
    let doc = drawing(&[5, 20, 5]);
    let shapes = |count| vec![(Class::Shapes, count)];
    assert_eq!(counted(&doc, &changed(&doc, 1, |list| drop(list.remove(9)))), shapes(1), "a shape gone from the middle");
    assert_eq!(counted(&doc, &changed(&doc, 1, |list| list.insert(9, Arc::new(Shape::new(900))))), shapes(1), "one added");
    assert_eq!(counted(&doc, &changed(&doc, 1, |list| list.swap(3, 12))), shapes(2), "two in the other order");
    assert_eq!(counted(&doc, &changed(&doc, 1, Vec::clear)), whole(&doc, &changed(&doc, 1, Vec::clear)).1, "a page with no shape left");
    let coloured = changed(&doc, 1, |list| {
        for at in [0, 9, 19] {
            set(&mut list[at], "FillForegnd", "#ff0000");
        }
    });
    let of = counted(&doc, &coloured);
    assert!(of.len() == 1 && of[0].1 == 3, "a colour of the first shape, of one in the middle and of the last: {of:?}");
}

/// A page more and a page less, each with its shapes, are told as pages.
#[test]
fn a_page_that_only_one_of_the_two_has_is_told_as_it_is_of_a_whole_file() {
    let (two, three) = (drawing(&[3, 4]), drawing(&[3, 4, 5]));
    assert_eq!(counted(&two, &three), [(Class::Pages, 1)], "the shapes of a page the drawing does not have are not asked for");
    let lost = counted(&three, &two);
    assert!(lost.contains(&(Class::Pages, 1)) && lost.contains(&(Class::Shapes, 5)), "{lost:?}");
}

/// What joins two shapes is asked for when every shape of the page has its pair, also when the parts hold them apart.
#[test]
fn a_connection_whose_shapes_are_in_two_parts_is_compared_by_both() {
    let glued = |to: u32| {
        let mut doc = drawing(&[12, 2]);
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        page.connects.push(Connect {
            from_sheet: 1,
            from_cell: Some(Arc::from("BeginX")),
            to_sheet: to,
            to_cell: Some(Arc::from("PinX")),
            ..Connect::default()
        });
        doc
    };
    assert_eq!(counted(&glued(12), &glued(12)), []);
    let other = counted(&glued(12), &glued(11));
    assert_eq!(other.len(), 1, "a connection to another shape: {other:?}");
}

/// Two pages, each with two linked objects, whose relationships have the same `Id`s on both and lead to `targets`.
fn leading(targets: [[&str; 2]; 2]) -> Document {
    let ids = ["rId1", "rId2"];
    let mut doc = drawing(&[9, 9]);
    let mut rels = Vec::new();
    for (page, targets) in targets.into_iter().enumerate() {
        let part: Arc<str> = Arc::from(format!("/visio/pages/page{}.xml", page + 1));
        doc = changed(&doc, page, |list| {
            for (at, id) in [2, 7].into_iter().zip(ids) {
                let mut foreign = ForeignData { rel_id: Some(Arc::from(id)), ..ForeignData::default() };
                foreign.attrs.push("ForeignType", "Object");
                Arc::make_mut(&mut list[at]).foreign = Some(Arc::new(foreign));
            }
        });
        Arc::make_mut(doc.pages.get_mut(page).unwrap()).part_name = Some(Arc::clone(&part));
        rels.extend(ids.into_iter().zip(targets).map(|(id, target)| Rel {
            source: Arc::clone(&part),
            id: Arc::from(id),
            kind: Arc::from("http://schemas.openxmlformats.org/officeDocument/2006/relationships/oleObject"),
            target: Arc::from(target),
            external: true,
        }));
    }
    doc.vsdx = Some(Arc::new(VsdxHeld { rels, ..VsdxHeld::default() }));
    doc
}

/// Where a shape leads is said by the rows of its page, which the file has beside the part that holds the shape.
#[test]
fn a_shape_that_leads_elsewhere_in_the_file_is_an_object_that_differs() {
    let saved = leading([["a.docx", "b.docx"], ["b.docx", "a.docx"]]);
    assert_eq!(counted(&saved, &leading([["a.docx", "b.docx"], ["b.docx", "a.docx"]])), []);
    assert_eq!(counted(&saved, &leading([["a.docx", "b.docx"], ["b.docx", "b.docx"]])), [(Class::Objects, 1)], "the last of the second page");
    assert_eq!(counted(&saved, &leading([["b.docx", "a.docx"], ["a.docx", "b.docx"]])), [(Class::Objects, 4)], "each to the other's");
}

/// The place of a commented shape among all of its page is asked for, which no part holds.
#[test]
fn a_comment_that_moved_to_another_shape_differs() {
    let commented = |shape: u32| {
        let mut doc = drawing(&[12, 9]);
        let author = doc.comments.author_for("Ann Lee", "AL").unwrap();
        let comment =
            NewComment { parent: None, page: 1, shape: Some(shape), author, text: Arc::from("look"), date: Arc::from("2031-03-07T20:05:09Z") };
        doc.comments.add(comment).unwrap();
        doc
    };
    assert_eq!(counted(&commented(8), &commented(8)), [], "the comment is on the member of a group");
    assert_eq!(counted(&commented(8), &commented(9)), [(Class::Comments, 1)]);
}

/// The steps of a comparison in parts of one shape are at most twice those of the whole one, and grow as the drawing does.
#[test]
fn four_hundred_shapes_in_parts_take_no_more_than_twice_the_steps() {
    let doc = drawing(&[400]);
    let (whole, parts) = (whole(&doc, &doc.clone()), in_parts(&doc, &doc.clone()));
    assert_eq!(parts.0, Ok(()));
    assert!(whole.2 > 400 && parts.2 <= whole.2 * 2, "{} steps whole, and {} in parts", whole.2, parts.2);
}

/// A comparison may take more steps with each part, by what the part holds: once all have come, those of the whole file.
#[test]
fn the_items_of_each_part_count_for_the_steps() {
    let (before, after) = (drawing(&[9, 30]), drawing(&[8, 31]));
    let (bare, rolls, parts) = parts_of(&after);
    let mut walk = InParts::new(Compare::new(&before, &bare, false, budget(&before, &bare)), &rolls);
    let mut last = walk.items;
    assert!(last < items_of(&before) + items_of(&after));
    for part in parts {
        assert!(walk.part(part).is_continue());
        assert!(walk.items > last, "{} items after {last}", walk.items);
        last = walk.items;
    }
    assert_eq!(last, items_of(&before) + items_of(&after));
}

/// A comparison that is past its steps takes no part more, and says so at the end.
#[test]
fn a_comparison_past_its_steps_stops_the_read() {
    let doc = drawing(&[40]);
    let (bare, rolls, parts) = parts_of(&doc);
    let mut walk = InParts::new(Compare::new(&doc, &bare, false, budget(&doc, &bare)), &rolls);
    let mut parts = parts.into_iter();
    assert!(walk.part(parts.next().unwrap()).is_continue());
    walk.walk.meter.charge(usize::MAX);
    assert!(walk.part(parts.next().unwrap()).is_break());
    assert!(walk.part(parts.next().unwrap()).is_break(), "and stays stopped");
    assert_eq!(walk.finish().1, Err(Stop));
}
