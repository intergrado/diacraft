use diacraft_doc::{Cell, CellName, Value};

use super::*;
use crate::test_support::{entries, whole_reads};

const ROOT: &str = concat!(
    r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
    r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
    r#"xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3""#
);

/// A flat drawing of two pages: boxes with words, a group with a box, an ellipse and an element of another program in it, a connector glued to a box, and an ellipse and an object on the second page.
fn drawing() -> Vec<u8> {
    let at = |x: usize| format!(r#"svg:x="{x}cm" svg:y="2cm" svg:width="1cm" svg:height="1cm""#);
    let boxes: String = (1..=6).map(|k| format!(r#"<draw:rect draw:id="b{k}" {}><text:p>box {k}</text:p></draw:rect>"#, at(k))).collect();
    let group = format!(r#"<draw:g draw:name="two"><draw:rect {}/><x:mark xmlns:x="urn:x"/><draw:ellipse {}/></draw:g>"#, at(8), at(9));
    let line = r##"<draw:connector svg:x1="2cm" svg:y1="2cm" svg:x2="3cm" svg:y2="3cm" draw:start-shape="b1" draw:end-shape="b2"/>"##;
    let object = format!(r#"<draw:frame {}><draw:object><math xmlns="http://www.w3.org/1998/Math/MathML"/></draw:object></draw:frame>"#, at(3));
    let pages = format!(
        r#"<draw:page draw:name="one">{boxes}{group}{line}</draw:page><draw:page draw:name="two"><draw:ellipse {}/>{object}</draw:page>"#,
        at(1)
    );
    format!("<office:document {ROOT}><office:body><office:drawing>{pages}</office:drawing></office:body></office:document>").into_bytes()
}

fn open(bytes: &[u8]) -> (Document, ShapeIndex) {
    let (doc, report) = crate::read(bytes, &Limits::default()).unwrap_or_else(|e| panic!("not read: {e}"));
    (doc, report.index)
}

/// Reads the file that `doc` is saved into.
fn old(doc: &Document, bytes: &[u8], index: &ShapeIndex, limits: &Limits, work: &mut WriteWork) -> Result<Arc<OldFile>, WriteError> {
    OldFile::of(doc, &OriginalPackage { bytes, index }, Beside::flat(bytes, index, 0), limits, work)
}

/// `doc` with the shape at `at` of the first page moved.
fn moved(doc: &Document, at: usize) -> Document {
    let mut doc = doc.clone();
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let sheet = &mut Arc::make_mut(page.shapes.get_mut(at).unwrap()).sheet;
    Arc::make_mut(sheet).cells.insert(CellName::new("PinX"), Cell::constant(Value::from_number(9.0).unwrap()));
    doc
}

/// The drawing, the index and the cost of the file are what a read of the whole of it gives, whichever shapes the drawing has changed since, and only those are built.
#[test]
fn the_read_that_lets_go_of_the_shapes_gives_what_a_whole_read_does() {
    let bytes = drawing();
    let (doc, index) = open(&bytes);
    let limits = Limits::default();
    let whole = whole_reads::of(|| old(&doc, &bytes, &index, &limits, &mut WriteWork::default())).unwrap();
    assert_eq!(whole.kept, OldModel::Whole);
    for (edited, built) in [(doc.clone(), 0), (moved(&doc, 2), 1), (moved(&moved(&doc, 0), 6), 4)] {
        let mut work = WriteWork::default();
        let thin = old(&edited, &bytes, &index, &limits, &mut work).unwrap();
        assert!(matches!(thin.kept, OldModel::Thin { beside, kept, bare: 0, .. } if kept <= beside), "{:?}", thin.kept);
        assert_eq!((work.old_reads, work.shapes_from_the_file), (1, built));
        assert!(*thin.doc == *whole.doc, "another drawing, with {built} shapes built");
        assert_eq!(entries::same(&thin.report.index, &whole.report.index), Ok(()));
        assert_eq!(thin.cost, ReadCost { shape_figures: thin.cost.shape_figures, ..whole.cost });
    }
}

/// The writings of one save share the read. Another save reads the file anew.
#[test]
fn the_file_is_read_once_for_one_save() {
    let bytes = drawing();
    let (doc, index) = open(&bytes);
    let limits = Limits::default();
    let mut work = WriteWork::default();
    let written =
        |work: &WriteWork| Ok(Written { bytes: Vec::new(), index: ShapeIndex::default(), notes: Vec::new(), edited: true, work: work.clone() });
    for saves in 1..=2 {
        let made = for_one_save(&mut work, |work| {
            let first = old(&doc, &bytes, &index, &limits, work)?;
            let again = old(&moved(&doc, 1), &bytes, &index, &limits, work)?;
            assert!(Arc::ptr_eq(&first, &again));
            written(work)
        });
        assert!(made.unwrap().work.old_file.is_none() && work.old_file.is_none(), "the file is let go of with the save");
        assert_eq!(work.old_reads, saves);
    }
    let refused = for_one_save(&mut work, |work| old(&doc, &bytes, &index, &limits, work).and_then(|_| Err(WriteError::Unsupported("no"))));
    assert!(refused.is_err() && work.old_file.is_none());
}

/// The save is refused at one byte under what it holds, with nothing read, and made at it.
#[test]
fn a_save_that_holds_more_than_it_may_reads_nothing() {
    let bytes = drawing();
    let (doc, index) = open(&bytes);
    let mut work = WriteWork::default();
    old(&doc, &bytes, &index, &Limits::default(), &mut work).unwrap();
    let holds = work.estimated_memory;
    assert_eq!(work.memory_room, Limits::default().max_write_memory - holds);
    let at = |max_write_memory: u64| {
        let mut work = WriteWork::default();
        let read = old(&doc, &bytes, &index, &Limits { max_write_memory, ..Limits::default() }, &mut work);
        (read.is_ok(), work.old_reads)
    };
    assert_eq!(at(holds), (true, 1));
    assert_eq!(at(holds - 1), (false, 0));
}

/// An index of other shape elements than the file has is refused in the same words by the read as by the comparison.
#[test]
fn an_index_of_other_elements_is_refused() {
    let bytes = drawing();
    let (doc, index) = open(&bytes);
    let text = String::from_utf8(bytes).unwrap();
    let (from, to) = (text.find(r#"<draw:rect draw:id="b3""#).unwrap(), text.find(r#"<draw:rect draw:id="b4""#).unwrap());
    let fewer = format!("{}{}", &text[..from], &text[to..]);
    let refused = old(&doc, fewer.as_bytes(), &index, &Limits::default(), &mut WriteWork::default());
    assert!(matches!(refused.err(), Some(WriteError::Mismatch(words)) if words == WORDS_OTHER_ELEMENTS));
}

/// A page that a save made is read for the little that a save asks of its shapes, which the estimate made before the read counts too.
#[test]
fn a_page_as_it_was_saved_is_held_by_its_bare_shapes() {
    let bytes = drawing();
    let (doc, mut index) = open(&bytes);
    let page = Arc::clone(doc.pages.get(0).unwrap());
    let entry = index.pages_mut().get_mut(0).unwrap();
    *entry = entry.clone().with_saved(page);
    let mut work = WriteWork::default();
    let thin = old(&doc, &bytes, &index, &Limits::default(), &mut work).unwrap();
    let (OldModel::Thin { bare, .. }, OldModel::Thin { bare: before, .. }) = (thin.kept, expected(&doc, &index)) else { panic!("read whole") };
    assert!(bare > 0 && before == bare, "{before} before the read and {bare} after it");
    let shapes = |doc: &Document| doc.pages.get(0).unwrap().shapes.iter().map(|shape| (shape.id, shape.children.len())).collect::<Vec<_>>();
    assert_eq!(shapes(&thin.doc), shapes(&doc));
    assert!(thin.doc.pages.get(0).unwrap().shapes.iter().all(|shape| shape.text.is_none()));
}

/// Once the save is made it holds nothing of the file any more, however it read that: the room is what the drawing, the files and the walks leave of the memory.
#[test]
fn the_room_after_the_save_still_counts_the_drawing() {
    let bytes = drawing();
    let (doc, index) = open(&bytes);
    let limits = Limits::default();
    let beside = Beside::flat(&bytes, &index, 0);
    let counted = |whole: bool| {
        let mut work = WriteWork::default();
        let mut read = || old(&doc, &bytes, &index, &limits, &mut work).unwrap().cost;
        let cost = if whole { whole_reads::of(read) } else { read() };
        assert!(work.hold(1_000, "what a save takes to write").is_ok());
        let gate = super::super::gate::Gate::of(&cost, &beside);
        (limits.max_write_memory - work.room_after(), gate.model + gate.grown + 2 * gate.file, cost)
    };
    for whole in [true, false] {
        let (left, still_held, cost) = counted(whole);
        assert_eq!(left, still_held, "read whole: {whole}");
        assert!(still_held > cost.model_bytes());
    }
}

/// What the next save counts is what a read of the whole file costs, the note of the objects on the pages that a save made among it.
#[test]
fn a_page_as_it_was_saved_costs_what_a_whole_read_of_it_does() {
    let bytes = drawing();
    let (doc, mut index) = open(&bytes);
    for at in 0..2 {
        let entry = index.pages_mut().get_mut(at).unwrap();
        *entry = entry.clone().with_saved(Arc::clone(doc.pages.get(at).unwrap()));
    }
    let limits = Limits::default();
    let thin = old(&doc, &bytes, &index, &limits, &mut WriteWork::default()).unwrap();
    let whole = whole_reads::of(|| old(&doc, &bytes, &index, &limits, &mut WriteWork::default())).unwrap();
    assert!(matches!(thin.kept, OldModel::Thin { .. }) && whole.kept == OldModel::Whole);
    assert_eq!(thin.cost.items, whole.cost.items);
}

/// A writing that is given the read of the one before it has the room that one had, though the read passed over every shape and held less than it was taken for.
#[test]
fn each_writing_of_a_save_has_the_same_room() {
    let bytes = drawing();
    let (doc, index) = open(&bytes);
    let limits = Limits::default();
    let (mut first, mut second) = (WriteWork::default(), WriteWork::default());
    let read = old(&doc, &bytes, &index, &limits, &mut first).unwrap();
    second.carry_consumed(&first);
    let shared = old(&doc, &bytes, &index, &limits, &mut second).unwrap();
    assert!(Arc::ptr_eq(&read, &shared) && second.old_reads == 1);
    assert_eq!((second.estimated_memory, second.memory_room), (first.estimated_memory, first.memory_room));
}

/// A writing that may hold less than the one that read the file, as one with another file beside it, is given no memory for the reads of what it makes above that: what the first was taken to hold is
/// past it.
#[test]
fn a_later_writing_that_may_hold_less_gives_its_reads_no_more_than_that() {
    let bytes = drawing();
    let (doc, index) = open(&bytes);
    let mut work = WriteWork::default();
    let read = old(&doc, &bytes, &index, &Limits::default(), &mut work).unwrap();
    let known = Beside { old: read.kept, ..Beside::flat(&bytes, &index, 0) };
    let (holds, once_made) = (known.holds(&read.cost), known.holds_once_made(&read.cost));
    assert!(once_made < holds && holds < read.estimated, "{once_made} of {holds}, taken for {}", read.estimated);
    for max_write_memory in [holds, read.estimated - 1, read.estimated, read.estimated + 1_000] {
        let shared = old(&doc, &bytes, &index, &Limits { max_write_memory, ..Limits::default() }, &mut work).unwrap();
        assert!(Arc::ptr_eq(&read, &shared));
        assert_eq!(work.memory_room, max_write_memory.saturating_sub(read.estimated));
        assert_eq!(work.room_of_a_read(), max_write_memory - once_made, "of {max_write_memory} bytes");
    }
}
