//! **The second stamp of a table's cell** (`docs/diacraft-format.md`, the stamps of the items): the item of a cell also says the shape without its words, so that a program that changes only those leaves it a cell.

use diacraft_doc::{CellMark, MemberMark};

use super::*;

/// The mark of the first cell of a table.
const CELL: MemberMark = MemberMark::Cell(CellMark { row: 0, column: 0, rows_spanned: 1, columns_spanned: 1, old_height: None });

/// The drawing of [`base_bytes`] with data of the other format on shapes 1 and 2 of its first page; `marks` gives those two their marks of a table.
fn marked(marks: [Option<MemberMark>; 2]) -> Document {
    let (mut doc, _) = read_ok(&base_bytes());
    for (id, mark) in [1, 2].into_iter().zip(marks) {
        let data = shape_mut(&mut doc, 0, id).ext.make_mut();
        data.odf.kept = kept(&[("draw:layer", "layout")]);
        data.odf.held.extend(mark.map(MemberMark::held));
    }
    doc
}

/// The data of the other format that the shape `id` of the first page holds.
fn odf_of(doc: &Document, id: u32) -> OdfShape {
    let shape = doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == id).unwrap();
    shape.ext.get().map(|data| data.odf.clone()).unwrap_or_default()
}

#[test]
fn only_the_item_of_a_table_cell_also_says_its_shape_without_the_words() {
    let said = |marks| solution(&write(&marked(marks), false).bytes).matches("fp-but-words=").count();
    // A drawing with no table says nothing new, and the mark of a table's lines is no cell's.
    let counts = (said([None, None]), said([Some(MemberMark::Lines), None]), said([Some(MemberMark::Lines), Some(CELL)]));
    assert_eq!(counts, (0, 0, 1));
}

#[test]
fn when_only_the_words_changed_the_mark_of_the_cell_comes_back_and_nothing_else() {
    let written = write(&marked([None, Some(CELL)]), false);
    let (back, report) = read_back(&edit(&written.bytes, PAGE1, |page| page.replacen(">abcd<", ">fig<", 1)));
    let cell = odf_of(&back, 2);
    assert_eq!((MemberMark::of(&cell), cell.kept, report.carry.stale), (Some(CELL), Kept::default(), 1), "{:?}", report.carry);
    // The shape that was not changed keeps all it had.
    assert_eq!(odf_of(&back, 1).kept, kept(&[("draw:layer", "layout")]));
}

#[test]
fn a_cell_changed_beside_its_words_loses_its_mark() {
    let written = write(&marked([None, Some(CELL)]), false);
    for (from, to) in [("N=\"PinX\" V=\"2\"", "N=\"PinX\" V=\"9\""), (">abcd<", ">ab<cp IX=\"0\"/>cd<")] {
        let edited = edit(&written.bytes, PAGE1, |page| page.replacen(from, to, 1).replacen(">abcd<", ">fig<", 1));
        let (back, report) = read_back(&edited);
        assert_eq!((MemberMark::of(&odf_of(&back, 2)), report.carry.stale), (None, 1), "{to}: {:?}", report.carry);
    }
}
