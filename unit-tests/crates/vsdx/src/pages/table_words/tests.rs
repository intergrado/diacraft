//! The stamp of the words of an `.odg`'s table, in a drawing whose texts a writer numbers.

use std::sync::Arc;

use diacraft_doc::whole_row::Unsaid;
use diacraft_doc::{
    Cell, CellMark, Document, MemberMark, Page, Row, Section, Shape, ShapeList, ShapeType, Stamp, TableMark, Text, TextPart, Value, words_stamp,
};

use crate::pages::text_rows::text_rows;
use crate::pages::text_runs::text_runs;

const UNSAID: Unsaid<'static> = Unsaid { face: "0", language: "en-US" };

/// The cell in the column `column` of a table of one row, with these rows of letters and these words: a mark and characters, one after the other.
fn cell(column: u32, rows: &[(u32, &str)], words: &[(Option<u32>, &str)]) -> Shape {
    let mut shape = Shape::new(column + 2);
    let mut section = Section::new("Character", None);
    section.rows.extend(rows.iter().map(|(ix, size)| Row::indexed(*ix, None, vec![("Size", Cell::constant(Value::from_text(size)))])));
    Arc::make_mut(&mut shape.sheet).sections = vec![Arc::new(section)];
    let parts = words.iter().flat_map(|(mark, chars)| mark.map(TextPart::Cp).into_iter().chain([TextPart::Chars(Arc::from(*chars))])).collect();
    shape.text = Some(Arc::new(Text { parts, ..Text::default() }));
    let mark = CellMark { row: 0, column, rows_spanned: 1, columns_spanned: 1, old_height: None };
    shape.ext.make_mut().odf.held.push(MemberMark::Cell(mark).held());
    shape
}

fn words_of(table: &Shape) -> Stamp {
    words_stamp(table.children.iter().map(|member| &**member))
}

/// The table of the cells, in a group on the only page, stamped as an open of its `.odg` stamps it.
fn drawing(cells: Vec<Shape>) -> Document {
    let mut table = Shape::new(1);
    table.kind = ShapeType::Group;
    let widths = vec![1.0; cells.len()];
    table.children = ShapeList::from_vec(cells.into_iter().map(Arc::new).collect());
    let mark = TableMark {
        rows: 1,
        columns: u32::try_from(widths.len()).expect("a few"),
        column_widths: widths,
        row_heights: vec![1.0],
        row_growth: Vec::new(),
        open_columns: Vec::new(),
        open_rows: false,
        looks: Stamp(7),
        words: words_of(&table),
    };
    table.ext.make_mut().odf.held.extend(mark.held());
    let mut group = Shape::new(9);
    group.kind = ShapeType::Group;
    group.children = ShapeList::from_vec(vec![Arc::new(table)]);
    let mut doc = Document::empty();
    doc.pages.push(Arc::new(Page { shapes: ShapeList::from_vec(vec![Arc::new(group)]), ..Page::new(1, "P") }));
    doc
}

fn table(doc: &Document) -> &Shape {
    doc.pages.get(0).and_then(|page| page.shapes.get(0)?.children.get(0)).expect("the table")
}

fn mark(doc: &Document) -> TableMark {
    table(doc).ext.get().and_then(|data| TableMark::of(&data.odf)).expect("the mark of the table")
}

#[test]
fn a_table_whose_cells_are_given_marks_is_still_the_table_of_its_file() {
    let one_run = cell(0, &[(0, "0.25")], &[(None, "one")]);
    let three_runs = cell(1, &[(0, "0.25"), (1, "0.5")], &[(Some(0), "a"), (Some(1), "b"), (Some(0), "c")]);
    let doc = drawing(vec![one_run, three_runs]);
    let written = text_runs(&doc, None, || UNSAID).expect("both cells are given marks");
    assert_ne!(words_of(table(&written)), words_of(table(&doc)), "the marks and the rows are others");
    assert_eq!(
        mark(&written),
        TableMark { words: words_of(table(&written)), ..mark(&doc) },
        "and the stamp is right again, with the tracks as they were"
    );
}

#[test]
fn a_table_whose_words_changed_before_is_no_table_of_its_file_after() {
    let mut doc = drawing(vec![cell(0, &[(0, "0.25")], &[(None, "one")])]);
    let before = mark(&doc);
    let page = Arc::make_mut(doc.pages.get_mut(0).expect("a page"));
    let words = &mut super::shape_mut(&mut page.shapes, &[0, 0, 0]).expect("the cell").text;
    *words = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from("another"))], ..Text::default() }));
    let written = text_runs(&doc, None, || UNSAID).expect("the cell is given a mark");
    assert_eq!(mark(&written), before);
    assert_ne!(mark(&written).words, words_of(table(&written)));
}

#[test]
fn a_table_that_loses_a_row_that_no_word_uses_is_still_the_table_of_its_file() {
    let doc = drawing(vec![cell(0, &[(0, "0.25"), (1, "0.5")], &[(Some(0), "one")])]);
    let written = text_rows(&doc, None).expect("the row 1 goes");
    assert_ne!(words_of(table(&written)), words_of(table(&doc)));
    assert_eq!(mark(&written).words, words_of(table(&written)));
}
