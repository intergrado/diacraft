//! **The words of a run that another program hid** (`text:display="none"`, ODF 1.4). The model keeps them as `TextPart::Hidden`, which is no shown word. While the reader and the
//! writer work, such a run has the number of its `Character` row with [`HIDDEN_ROW`] added, so that it is a run of its own and its style says that it is hidden. A row of the sheet is looked up by the
//! number without it.

use std::rc::Rc;
use std::sync::Arc;

use diacraft_doc::{Digest, HeldStyleValue, OdfTextStyle, Stamp};

use crate::read::Reader;
use crate::read::styling::props::{Serves, View};
use crate::read::styling::styles::{Kind, P, Resolved, StyleSet};
use crate::write::paragraphs::runs::{Props, hidden_part, with_groups};

/// The bit of a `Character` row number that says the words on it are hidden. No row of a sheet is numbered so high: a number with it is read as the row without it.
pub(crate) const HIDDEN_ROW: u32 = 1 << 31;

/// The row of the sheet that `ix` names, without the mark of hidden words.
pub(crate) fn row_of(ix: u32) -> u32 {
    ix & !HIDDEN_ROW
}

/// Whether the words on the row `ix` are hidden.
pub(crate) fn is_hidden(ix: u32) -> bool {
    ix & HIDDEN_ROW != 0
}

/// The stamp of a row of hidden words, from the stamp of the row. **Hidden and shown words on one row must not stamp alike**: a span, or a paragraph's own text, of the one would stand for the other,
/// and the words would be written shown, or hidden, as the other is.
pub(crate) fn stamp(row: Stamp) -> Stamp {
    let mut digest = Digest::new("hidden-run");
    digest.bytes(&row.0.to_le_bytes());
    digest.finish()
}

/// What the run on the row `ix` says, `props` being what its row's cells say: with `text:display="none"` beside them when its words are hidden.
pub(crate) fn said(ix: u32, props: Option<Arc<Props>>) -> Option<Arc<Props>> {
    if !is_hidden(ix) {
        return props;
    }
    Some(with_groups(props.as_deref(), vec![hidden_part()]))
}

/// The number of a run's row, with [`HIDDEN_ROW`] when the chain `layers` hides the run's words.
pub(crate) fn marked(row: u32, r: &mut Reader, set: &StyleSet, layers: &[(Rc<Resolved>, Serves)]) -> u32 {
    let view = View { set, layers: layers.to_vec() };
    if view.value(r, Kind::Text, P::TextDisplay) == Some("none") { row | HIDDEN_ROW } else { row }
}

/// The style of a span as read, its stamp that of hidden words when the span's row `row` is one of hidden words.
pub(crate) fn restamped(mut style: OdfTextStyle, row: Option<u32>) -> OdfTextStyle {
    if row.is_some_and(is_hidden) {
        style.stamp = style.stamp.map(stamp);
    }
    style
}

/// The held values of a paragraph's style, those of its text properties stamped as of hidden words when the paragraph's own words, on the row `own`, are hidden.
pub(crate) fn own_values(mut values: Vec<HeldStyleValue>, own: Option<u32>) -> Vec<HeldStyleValue> {
    if own.is_some_and(is_hidden) {
        for value in values.iter_mut().filter(|value| !value.group.is_paragraph()) {
            value.stamp = value.stamp.map(stamp);
        }
    }
    values
}
