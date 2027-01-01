//! The runs of the texts of a drawing with their numbers, where the walk over it decides: shapes that the file holds as they are, rows that are deleted, twice there or named by a formula, and the ends of
//! the work and of the cells.

use std::cell::Cell as Counter;
use std::sync::Arc;

use diacraft_doc::lang::{KeptStyles, fallback_language};
use diacraft_doc::whole_row::Unsaid;
use diacraft_doc::{Cell, CellName, Document, Master, Page, Resolver, Row, RowKey, Section, SectionKey, Shape, ShapeList, Text, TextPart, Value};

use super::each_kind::EachKind;
use super::{MOST_CELLS, Walk, named_rows::NamedRows, text_runs};

const UNSAID: Unsaid<'static> = Unsaid { face: "0", language: "en-US" };

const BOLD_AND_PLAIN: [(u32, &str); 2] = [(0, "1"), (1, "0")];

fn text(value: &str) -> Cell {
    Cell::constant(Value::from_text(value))
}

/// A section with a row for each of `rows`: its number and the value of its cell `cell`.
fn section(name: &str, cell: &str, rows: &[(u32, &str)]) -> Arc<Section> {
    let mut section = Section::new(name, None);
    section.rows.extend(rows.iter().map(|(ix, value)| Row::indexed(*ix, None, vec![(cell, text(value))])));
    Arc::new(section)
}

fn words(marks: &[u32]) -> Arc<Text> {
    let parts = marks.iter().flat_map(|ix| [TextPart::Cp(*ix), TextPart::Chars(Arc::from("a"))]).collect();
    Arc::new(Text { parts, ..Text::default() })
}

/// A shape whose words stand on the rows `marks` of letters, of which it holds these.
fn shape(id: u32, rows: &[(u32, &str)], marks: &[u32]) -> Shape {
    let mut shape = Shape::new(id);
    if !rows.is_empty() {
        Arc::make_mut(&mut shape.sheet).sections = vec![section("Character", "Style", rows)];
    }
    if !marks.is_empty() {
        shape.text = Some(words(marks));
    }
    shape
}

fn page(id: u32, shapes: Vec<Shape>) -> Arc<Page> {
    Arc::new(Page { id, shapes: ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect()), ..Page::new(1, "P") })
}

fn drawing(masters: Vec<Shape>, shapes: Vec<Shape>) -> Document {
    let mut doc = Document::empty();
    for (id, shape) in (1u32..).zip(masters) {
        doc.masters.push(Arc::new(Master { id, shapes: ShapeList::from_vec(vec![Arc::new(shape)]), ..Master::default() }));
    }
    doc.pages.push(page(1, shapes));
    doc
}

fn instance(shape: Shape) -> Shape {
    Shape { master: Some(1), ..shape }
}

fn on_page(doc: &Document, place: usize) -> &Shape {
    doc.pages.get(0).and_then(|page| page.shapes.get(place)).expect("a shape of the page")
}

fn marks(shape: &Shape) -> Vec<u32> {
    let parts = shape.text.as_deref().map(|text| text.parts.as_slice()).unwrap_or_default();
    parts.iter().filter_map(|part| if let TextPart::Cp(ix) = part { Some(*ix) } else { None }).collect()
}

/// The rows of letters that the shape holds: the number and the `Style` of each.
fn rows(shape: &Shape) -> Vec<(u32, String)> {
    let section = shape.sheet.section(&SectionKey::new("Character", None));
    let said = |row: &Row| row.cells.get("Style").and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned()).unwrap_or_default();
    section.into_iter().flat_map(|section| section.rows.iter()).map(|row| (row.ix.unwrap_or(u32::MAX), said(row))).collect()
}

fn is(rows: &[(u32, &str)]) -> Vec<(u32, String)> {
    rows.iter().map(|(ix, style)| (*ix, (*style).to_owned())).collect()
}

#[test]
fn a_drawing_whose_texts_are_numbered_is_not_copied() {
    let doc = drawing(Vec::new(), vec![shape(1, &BOLD_AND_PLAIN, &[0, 1, 0])]);
    let numbered = text_runs(&doc, None, || UNSAID).expect("one text to number");
    assert_eq!(rows(on_page(&numbered, 0)), is(&[(0, "1"), (1, "0"), (2, "1")]));
    assert!(text_runs(&numbered, None, || UNSAID).is_none(), "its rows are whole and in order");
}

#[test]
fn a_shape_that_the_file_holds_stays_and_one_beside_it_is_numbered() {
    let held = drawing(Vec::new(), vec![shape(1, &BOLD_AND_PLAIN, &[0, 1, 0]), shape(2, &BOLD_AND_PLAIN, &[0, 1])]);
    assert!(text_runs(&held, Some(&held), || UNSAID).is_none());
    let now = drawing(Vec::new(), vec![shape(1, &BOLD_AND_PLAIN, &[0, 1, 0]), shape(2, &BOLD_AND_PLAIN, &[1, 0]), shape(3, &BOLD_AND_PLAIN, &[1])]);
    let numbered = text_runs(&now, Some(&held), || UNSAID).expect("two texts to number");
    assert_eq!([0, 1, 2].map(|place| marks(on_page(&numbered, place))), [vec![0, 1, 0], vec![0, 1], vec![0]]);
}

/// The file holds one row past the first that states a part of its cells, as a file of another program may.
#[test]
fn the_rows_of_the_file_are_made_whole_only_where_the_shape_is_written_anew() {
    let held = drawing(Vec::new(), vec![shape(1, &BOLD_AND_PLAIN, &[0, 1])]);
    let mut now = held.clone();
    Arc::make_mut(Arc::make_mut(now.pages.get_mut(0).expect("a page")).shapes.get_mut(0).expect("a shape")).text = Some(words(&[0, 1, 0]));
    let numbered = text_runs(&now, Some(&held), || UNSAID).expect("the words changed");
    let section = on_page(&numbered, 0).sheet.section(&SectionKey::new("Character", None)).cloned().expect("rows");
    let cells = |ix: u32| section.row(&RowKey::Ix(ix)).map_or(0, |row| row.cells.len());
    assert_eq!([0, 1, 2].map(cells), [1, 17, 17]);
}

/// A file of another program can hold the rows of a section in any order.
#[test]
fn rows_that_are_made_whole_stay_where_they_stand() {
    let doc = drawing(Vec::new(), vec![shape(1, &[(2, "2"), (0, "0"), (1, "1")], &[0, 1, 2])]);
    let whole = text_runs(&doc, None, || UNSAID).expect("the rows 1 and 2 lack cells");
    assert_eq!(rows(on_page(&whole, 0)), is(&[(2, "2"), (0, "0"), (1, "1")]));
    let section = on_page(&whole, 0).sheet.section(&SectionKey::new("Character", None)).cloned().expect("rows");
    assert_eq!(section.rows.iter().map(|row| row.cells.len()).collect::<Vec<_>>(), [17, 1, 17]);
}

#[test]
fn a_formula_that_names_a_row_which_would_be_another_keeps_the_marks() {
    let mut named = shape(1, &BOLD_AND_PLAIN, &[1, 0]);
    Arc::make_mut(&mut named.sheet).cells.insert(CellName::new("Width"), Cell::with_formula("Char.Style[2]", None));
    let doc = drawing(Vec::new(), vec![named, shape(2, &BOLD_AND_PLAIN, &[1, 0])]);
    let numbered = text_runs(&doc, None, || UNSAID).expect("the second shape is numbered");
    assert_eq!(marks(on_page(&numbered, 0)), [1, 0]);
    assert_eq!(rows(on_page(&numbered, 0)), is(&BOLD_AND_PLAIN));
    assert_eq!(marks(on_page(&numbered, 1)), [0, 1]);
    assert_eq!(rows(on_page(&numbered, 1)), is(&[(0, "0"), (1, "1")]));
}

#[test]
fn a_section_that_is_deleted_or_twice_there_keeps_its_marks() {
    let mut deleted = shape(1, &BOLD_AND_PLAIN, &[1, 0]);
    Arc::make_mut(&mut Arc::make_mut(&mut deleted.sheet).sections[0]).del = true;
    let mut twice = shape(2, &BOLD_AND_PLAIN, &[1, 0]);
    let again = Arc::clone(&twice.sheet.sections[0]);
    Arc::make_mut(&mut twice.sheet).sections.push(again);
    let doc = drawing(Vec::new(), vec![deleted, twice]);
    assert!(text_runs(&doc, None, || UNSAID).is_none());
}

#[test]
fn two_pages_of_one_number_are_written_as_they_are() {
    let mut doc = drawing(Vec::new(), vec![shape(1, &BOLD_AND_PLAIN, &[1, 0])]);
    doc.pages.push(page(1, vec![shape(1, &BOLD_AND_PLAIN, &[1, 0])]));
    assert!(text_runs(&doc, None, || UNSAID).is_none());
}

/// The words of the master stand on the rows 1 and 0, so its rows change places. The shapes hold a row 0, a row 1, words of their own, and a row that is deleted.
#[test]
fn the_rows_of_a_shape_follow_the_rows_of_its_master() {
    let master = shape(5, &[(0, "1"), (1, "2")], &[1, 0]);
    let mut deletes = instance(shape(4, &[], &[]));
    let gone = Row { ix: Some(1), del: true, ..Row::default() };
    let mut section = Section::new("Character", None);
    section.rows.push(Arc::new(gone));
    Arc::make_mut(&mut deletes.sheet).sections = vec![Arc::new(section)];
    let shapes = vec![instance(shape(1, &[(0, "4")], &[])), instance(shape(2, &[(1, "8")], &[])), instance(shape(3, &[], &[0, 1])), deletes];
    let doc = drawing(vec![master], shapes);
    let numbered = text_runs(&doc, None, || UNSAID).expect("the master is numbered");
    assert_eq!(rows(on_page(&numbered, 0)), is(&[(1, "4")]), "the second word is on the shape's own row");
    assert_eq!(rows(on_page(&numbered, 1)), is(&[(0, "8")]), "and here the first");
    assert_eq!(rows(on_page(&numbered, 2)), is(&[(0, "1"), (1, "2")]), "its own words keep the looks that the rows of the master had");
    let resolver = Resolver::new(&numbered);
    let master = resolver.master(1).and_then(|master| master.shapes.get(0)).expect("the master shape");
    assert_eq!((marks(master), rows(master)), (vec![0, 1], is(&[(0, "2"), (1, "1")])));
}

/// The words of the master stand on the row 1, which becomes its first one. Words of a shape's own that no mark stands before read the first row, and keep the look that it gave them, also where a mark
/// for that row comes later.
#[test]
fn words_with_no_mark_keep_their_look_over_another_first_row() {
    let word = || TextPart::Chars(Arc::from("a"));
    for parts in [vec![word()], vec![word(), TextPart::Cp(0)], vec![word(), TextPart::Cp(0), word()]] {
        let unmarked = || Shape { text: Some(Arc::new(Text { parts: parts.clone(), ..Text::default() })), ..instance(shape(1, &[], &[])) };
        for (held, style) in [(&[(0, "1"), (1, "2")][..], "1"), (&[(1, "2")], "0")] {
            let doc = drawing(vec![shape(5, held, &[1])], vec![unmarked(), instance(shape(2, &[], &[]))]);
            let numbered = text_runs(&doc, None, || UNSAID).expect("the master is numbered");
            assert_eq!(rows(on_page(&numbered, 0)), is(&[(0, style)]), "{parts:?}");
            assert_eq!(rows(on_page(&numbered, 1)), [], "the words of the master have its row");
        }
    }
}

/// The pass is given `cells` cells and `looks` looks at the most.
fn within(doc: &Document, looks: usize, cells: usize) -> (usize, Option<usize>) {
    let given = Resolver::new(doc);
    let named = NamedRows::of(&given, |_| true).expect("the formulas are read");
    let mut walk = Walk {
        given,
        held: None,
        named,
        masters: Default::default(),
        styles_past_first: false,
        unsaid: UNSAID,
        language: fallback_language(),
        kept: KeptStyles::default(),
        looks: Counter::new(looks),
        cells: Counter::new(cells),
    };
    let masters = walk.masters().map_or(0, |changes| changes.len());
    (masters, walk.pages(doc).map(|changes| changes.len()))
}

#[test]
fn the_shapes_after_the_end_of_the_cells_are_written_as_they_are() {
    let shapes = (1..=10).map(|id| shape(id, &BOLD_AND_PLAIN, &[1, 0])).collect();
    let doc = drawing(Vec::new(), shapes);
    // Two rows of 17 cells for each shape, and one more look at each row.
    assert_eq!(within(&doc, usize::MAX, 36 * 4), (0, Some(4)));
    assert_eq!(within(&doc, 0, MOST_CELLS), (0, Some(0)));
}

/// A row past the first that no word is on is made whole too, and its cells are counted as those of the others are.
#[test]
fn the_cells_of_the_rows_that_no_word_uses_are_counted() {
    let rows = [(0, "1"), (1, "0"), (2, "0")];
    let doc = drawing(Vec::new(), (1..=10).map(|id| shape(id, &rows, &[0])).collect());
    assert_eq!(within(&doc, usize::MAX, 36 * 4), (0, Some(4)));
}

/// A shape that cannot be made to follow its master would take a look that it never had, so no shape and no master is numbered then.
#[test]
fn nothing_is_numbered_when_the_cells_end_among_the_shapes_of_a_master() {
    let master = shape(5, &[(0, "1"), (1, "2")], &[1, 0]);
    let doc = drawing(vec![master], (1..=10).map(|id| instance(shape(id, &[], &[0, 1]))).collect());
    assert_eq!(within(&doc, usize::MAX, 36 * 4), (1, None));
    assert_eq!(within(&doc, usize::MAX, MOST_CELLS), (1, Some(10)));
}

#[test]
fn every_kind_has_its_own_answer() {
    let each = EachKind::of(|kind| kind.section().len());
    assert!(each.any(|len| *len == "Tabs".len()) && !each.any(|len| *len == 0));
}
