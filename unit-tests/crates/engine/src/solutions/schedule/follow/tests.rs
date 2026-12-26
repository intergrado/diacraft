use super::lie::Lie;
use super::mark::Mark;
use super::stand::Stand;
use super::*;
use crate::draw::page_index::{InUse, KeptPageIndex};
use crate::draw::route::P;
use crate::draw::{require_shape, settle, write_cells};
use crate::schedule::{parts, timeline};
use crate::tally::draw::shapes_read;
use diacraft_testkit::fixtures::blank_document;
use jiff::civil::Date;

/// A line whose upper edge is on the left of the way from `begin` to `end`.
fn line(begin: P, end: P) -> Lie {
    Lie::between(begin, end, (begin.1 - end.1, end.0 - begin.0)).unwrap()
}

/// The same line, the other side up.
fn flipped(begin: P, end: P) -> Lie {
    Lie::between(begin, end, (end.1 - begin.1, begin.0 - end.0)).unwrap()
}

/// A mark with no date and no turn at `pin`.
fn stand(pin: P) -> Stand {
    Stand { pin, way: (1.0, 0.0), size: (0.5, 0.25) }
}

fn assert_near(got: P, wanted: P, of: &str) {
    assert!((got.0 - wanted.0).abs() < 1e-9 && (got.1 - wanted.1).abs() < 1e-9, "{of}: {got:?}, not {wanted:?}");
}

#[test]
fn a_line_with_no_length_or_no_place_is_none() {
    assert!(Lie::between((1.0, 2.0), (1.0, 2.0), (0.0, 1.0)).is_none());
    assert!(Lie::between((1.0, 2.0), (f64::NAN, 2.0), (0.0, 1.0)).is_none());
    assert!(Lie::between((1.0, 2.0), (f64::INFINITY, 2.0), (0.0, 1.0)).is_none());
}

#[test]
fn a_mark_keeps_its_share_of_a_longer_line_and_its_distance_from_it() {
    let (was, is) = (line((1.0, 4.0), (10.0, 4.0)), line((1.0, 4.0), (11.0, 4.0)));
    let mark = stand((3.25, 3.5));
    let goal = Mark::default().goal((&was, &is), (&mark, &mark), false, NEAR);
    assert_near(goal.pin, (3.5, 3.5), "a quarter of the way, half an inch under the line");
    assert_eq!(goal.width, None, "a mark covers no stretch");
}

#[test]
fn a_mark_with_a_date_goes_to_its_date_and_an_interval_is_as_long_as_its_dates() {
    let (was, is) = (line((0.0, 0.0), (10.0, 0.0)), line((0.0, 0.0), (20.0, 0.0)));
    let mark = stand((9.0, 0.0));
    let goal = Mark { is_stretch: true, shares: Some((0.25, 0.5)) }.goal((&was, &is), (&mark, &mark), false, NEAR);
    assert_near(goal.pin, (7.5, 0.0), "the middle of its dates");
    assert_near((goal.width.unwrap(), 0.0), (5.0, 0.0), "a quarter of the line");
    let undated = Mark { is_stretch: true, shares: None }.goal((&was, &is), (&mark, &mark), false, NEAR);
    assert_near(undated.pin, (18.0, 0.0), "the share it stood at");
    assert_near((undated.width.unwrap(), 0.0), (1.0, 0.0), "the share it covered");
}

#[test]
fn a_mark_turns_with_the_line() {
    let (was, is) = (line((0.0, 0.0), (10.0, 0.0)), line((0.0, 0.0), (0.0, 10.0)));
    let mark = stand((2.0, 1.0));
    let goal = Mark::default().goal((&was, &is), (&mark, &mark), false, NEAR);
    assert_near(goal.pin, (-1.0, 2.0), "a fifth of the way, on the side it was on");
    assert_near(goal.way, (0.0, 1.0), "the way of the line");
}

#[test]
fn a_mirror_takes_a_mark_to_the_other_side_and_leaves_its_words_the_right_way_up() {
    let was = line((0.0, 0.0), (10.0, 0.0));
    let mark = stand((2.0, 1.0));
    for (is, pin) in [(flipped((0.0, 0.0), (10.0, 0.0)), (2.0, -1.0)), (flipped((10.0, 0.0), (0.0, 0.0)), (8.0, 1.0))] {
        let goal = Mark::default().goal((&was, &is), (&mark, &mark), false, NEAR);
        assert_near(goal.pin, pin, "mirrored");
        assert_near(goal.way, (1.0, 0.0), "no turn");
    }
}

#[test]
fn a_mark_the_edit_moved_itself_keeps_the_distance_it_was_given_unless_the_page_grew() {
    let (was, is) = (line((0.0, 0.0), (10.0, 0.0)), line((0.0, 5.0), (10.0, 5.0)));
    let (stood, stands) = (stand((2.0, 1.0)), stand((2.0, 5.0)));
    let by_hand = Mark::default().goal((&was, &is), (&stood, &stands), false, NEAR);
    assert_near(by_hand.pin, (2.0, 5.0), "on the line, where the edit put it");
    let carried = Mark::default().goal((&was, &is), (&stood, &stands), true, NEAR);
    assert_near(carried.pin, (2.0, 6.0), "as far from the line as before");
}

/// A block timeline of the page, `marks` milestones on it, and `boxes` boxes before them. → the drawing and the `ID` of the timeline.
fn timeline_after(boxes: usize, marks: u32) -> (Document, u32) {
    let mut doc = blank_document();
    write_cells(&mut doc, vec![(SheetRef::Page(1), CellAddr::direct("PageWidth"), CellEdit::Cell(parts::length(20.0)))]).unwrap();
    let list = &mut Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes;
    for id in 1..=u32::try_from(boxes).unwrap() {
        list.push(Arc::new(Shape::new(id)));
    }
    let line = put(&mut doc, "timeline.block-timeline", timeline::Role::Timeline);
    let first = put(&mut doc, "timeline.diamond-milestone", timeline::Role::Milestone);
    let mark = Shape::clone(doc.shape(&require_shape(&doc, 1, first).unwrap()).unwrap());
    let list = &mut Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes;
    for copy in 1..marks {
        list.push(Arc::new(Shape { id: first + 100 * copy, ..mark.clone() }));
    }
    (doc, line)
}

/// Drops the master `master` of the Timeline stencil in the middle of the page, as a drop of the window does. → its `ID`.
fn put(doc: &mut Document, master: &str, role: timeline::Role) -> u32 {
    let above = parts::highest(doc, 1, 0);
    let id = parts::drop_part(doc, 1, "timeline", master, (10.0, 4.0), above).unwrap();
    timeline::on_drop(doc, 1, id, role, (10.0, 4.0), Date::constant(2027, 1, 1), id).unwrap();
    id
}

/// The shapes that the page's index read while the marks went along with a timeline moved by an inch, and how many marks went.
fn reads_of_a_move(boxes: usize, marks: u32) -> (usize, usize) {
    let (before, line) = timeline_after(boxes, marks);
    let kept = KeptPageIndex::default();
    let _in_use = InUse::enter(&kept);
    let mut after = before.clone();
    let at = require_shape(&after, 1, line).unwrap();
    let sheet = SheetRef::Shape(at.clone());
    let ends = {
        let reader = Reader::new(&after);
        ["BeginX", "EndX"].map(|name| (sheet.clone(), CellAddr::direct(name), CellEdit::Cell(parts::length(reader.number(&sheet, name) + 1.0))))
    };
    write_cells(&mut after, ends.into()).unwrap();
    settle(&mut after, &before, 1, &[line], &[]).unwrap();
    page_index::find_shape(&after, 1, line).unwrap();
    let moved = after.clone();
    let start = shapes_read();
    follow(&mut after, &before).unwrap();
    let read = shapes_read() - start;
    let (old, new) = (&moved.page(1).unwrap().shapes, &after.page(1).unwrap().shapes);
    (read, old.iter().zip(new.iter()).filter(|(old, new)| !Arc::ptr_eq(old, new)).count())
}

/// The marks of a timeline are found through the page's index: the shapes of the page that are none of them are not read again, however many they are.
#[test]
fn a_move_of_a_timeline_reads_no_more_shapes_on_a_page_of_ten_thousand_than_on_one_of_a_thousand() {
    let (few, many) = (reads_of_a_move(16 * 64, 200), reads_of_a_move(160 * 64, 200));
    assert!(few.1 >= 200, "every milestone and every interim mark went along: {}", few.1);
    assert_eq!(few, many, "the shapes read and the marks moved on the two pages");
}

#[test]
fn an_edit_of_another_shape_beside_a_timeline_reads_none_and_moves_none() {
    let (before, _) = timeline_after(1_000, 1);
    let kept = KeptPageIndex::default();
    let _in_use = InUse::enter(&kept);
    let mut after = before.clone();
    let sheet = SheetRef::Shape(require_shape(&after, 1, 500).unwrap());
    write_cells(&mut after, vec![(sheet, CellAddr::direct("PinX"), CellEdit::Cell(parts::length(1.0)))]).unwrap();
    let edited = after.clone();
    let start = shapes_read();
    let said = follow(&mut after, &before).unwrap();
    assert_eq!((shapes_read() - start, said.notes.len()), (0, 0));
    assert_eq!(after, edited, "nothing goes along");
}
