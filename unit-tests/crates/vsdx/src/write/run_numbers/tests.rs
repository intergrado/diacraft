//! A save with the runs numbered, and the save again where the file cannot take the rows.

use std::cell::Cell as Counter;
use std::sync::Arc;

use diacraft_doc::{Cell, Document, Page, Row, Section, Shape, ShapeList, Text, TextPart, Value};

use super::{RunNumbers, saved};
use crate::write::WriteError;

/// A drawing whose one text names the row 1 before the row 0, or is in order.
fn drawing(marks: [u32; 2]) -> Document {
    let mut section = Section::new("Character", None);
    section.rows.extend((0..2).map(|ix| Row::indexed(ix, None, vec![("Style", Cell::constant(Value::from_text("1")))])));
    let mut shape = Shape::new(1);
    Arc::make_mut(&mut shape.sheet).sections = vec![Arc::new(section)];
    let parts = marks.into_iter().flat_map(|ix| [TextPart::Cp(ix), TextPart::Chars(Arc::from("a"))]).collect();
    shape.text = Some(Arc::new(Text { parts, ..Text::default() }));
    let mut doc = Document::empty();
    doc.pages.push(Arc::new(Page { shapes: ShapeList::from_vec(vec![Arc::new(shape)]), ..Page::new(1, "P") }));
    doc
}

/// What a save says that is refused with `why` while it gives numbers, and how many saves were made.
fn refused_with(why: &WriteError, doc: &Document) -> (WriteError, u32) {
    let saves = Counter::new(0);
    let said = saved(|numbers: &RunNumbers| {
        saves.set(saves.get() + 1);
        let gave = numbers.fit(doc, None, None).is_some();
        Err(if gave || saves.get() == 1 { why.clone() } else { WriteError::SelfCheck("without numbers".to_owned()) })
    });
    (said.expect_err("each save is refused"), saves.get())
}

#[test]
fn a_file_that_cannot_take_the_rows_is_made_again_with_the_numbers_of_the_drawing() {
    for why in [WriteError::Limit("a part is too large"), WriteError::Unsupported("a change"), WriteError::Mismatch("a part")] {
        let without = WriteError::SelfCheck("without numbers".to_owned());
        assert_eq!(refused_with(&why, &drawing([1, 0])), (without, 2), "{why}");
    }
}

#[test]
fn a_save_that_gave_no_numbers_or_is_refused_for_another_reason_is_not_made_again() {
    let limit = WriteError::Limit("a part is too large");
    assert_eq!(refused_with(&limit, &drawing([0, 0])).1, 2, "two runs side by side on one row are one");
    let mut plain = drawing([0, 0]);
    plain.pages = Document::empty().pages;
    assert_eq!(refused_with(&limit, &plain), (limit.clone(), 1));
    assert_eq!(refused_with(&WriteError::MacroProject, &drawing([1, 0])), (WriteError::MacroProject, 1));
}
