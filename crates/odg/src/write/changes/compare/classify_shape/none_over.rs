//! A text with no face of its own, or with no bullet, over a face or a bullet that a master, a style sheet or a style of the file gives, and one whose own cells a reader takes from the style above.

use diacraft_doc::SheetRef;

use crate::write::WriteWork;
use crate::write::changes::compare::Pair;
use crate::write::elements::own;
use crate::write::paragraphs::runs::{says_no_face_where_none_was_read, says_none_over_another};

/// Puts the text of the shape in `delta` with its rows where one of them says "none" over another value ([`says_none_over_another`], [`says_no_face_where_none_was_read`]) and **the words, their
/// rows or what they inherit changed**: no attribute says a "none", so the file would show the other value when it is read again. So does a row with a value that a reader leaves out
/// ([`LeftOut`](crate::write::styling::left_out::LeftOut)). A text that is as the file has it is left alone, and the text of a
/// group is not looked at, since the group's entry in DiaCraft's document file holds its rows.
///
/// The look above comes first, as it takes fewer steps than the comparison of the rows, and nearly every text has nothing there.
pub(super) fn carry_none_over(pair: &Pair<'_>, delta: &mut Option<own::Tier2Delta>, work: &mut WriteWork) {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    if own::is_drawn_group(d) || delta.as_ref().is_some_and(|delta| delta.text) {
        return;
    }
    let Some(at) = pair.places.at(pair.page, d.id).map(SheetRef::Shape) else { return };
    let steps = &mut work.cells_compared;
    if !says_none_over_another((pair.resolver, &at), &d.sheet, Some(&b.sheet), steps)
        && !says_no_face_where_none_was_read(pair.fills.document, &d.sheet, b.text.as_deref(), steps)
        && !work.left_out.of_the_text((pair.resolver, &at), (&d.sheet, work.style_looks.get(&(pair.page.id, d.id))), steps)
    {
        return;
    }
    let inherits_the_same = b.sheet.links == d.sheet.links && b.master == d.master && b.master_shape == d.master_shape;
    if !(inherits_the_same && own::words_same(b, d, &mut work.cells_compared)) {
        own::carry_whole(&b.sheet, &d.sheet, delta.get_or_insert_with(Default::default));
    }
}
