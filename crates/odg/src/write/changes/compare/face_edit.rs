//! What a save does to the figure that a group of the file draws itself.

use super::{FaceEdit, FaceNow, Pair, hidden_texts};
use crate::write::elements::{self, own};
use crate::write::{WriteError, WriteWork};

/// What a save does to the figure the group of `pair` draws itself ([`FaceEdit`]), whose element in the file is `file`: **nothing for a group that no cell of its own, of a group round it or
/// of the page changed, and that shows the shadow and the words it showed** (a save with no edit writes the file's bytes), the element written again (or anew) from the model for one that changed and draws a figure
/// now, and taken out for one that changed and draws none. `given`: the master of the group gives it other words than in the file. The group's cells are compared as a save compares a shape's ([`own::shape_change`]), its pose with the rest.
pub(super) fn face_edit(
    pair: &Pair<'_>,
    (file, figure, given): (Option<u32>, Option<std::sync::Arc<diacraft_doc::Shape>>, bool),
    work: &mut WriteWork,
) -> Result<Option<FaceEdit>, WriteError> {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    // (The words a group hides are none of its face: its entry in DiaCraft's document file holds them.)
    let hidden = hidden_texts::is_hidden(pair, work);
    let now = elements::groups::face_of(d, figure.as_deref(), hidden);
    if file.is_none() && now.is_none() && elements::groups::words_of(d, figure.as_deref(), hidden).is_none() {
        return Ok(None);
    }
    let palette = |index: i64| pair.fills.palette(index);
    // The group's own text is no edit of the group's element (`own::shape_change` gives a group none): its words changing, or how they are set, is a change of its face.
    let same = matches!(own::shape_change(b, d, false, &palette, &mut work.cells_compared, &mut work.memory_room), own::ShapeChange::Same)
        && own::words_same(b, d, &mut work.cells_compared);
    // (Only a figure says a shadow: a face of the words alone has none.)
    let other_shadow = same && now.as_ref().is_some_and(|face| face.path.is_some()) && shows_another_shadow(pair, work);
    // A master that hides the words of its instances, or shows them again, or whose words were edited (`given`), changes no cell of the group.
    let other_words = same && (given || hidden_texts::hides_otherwise(pair, work).is_some());
    if same && !pair.pose_may_differ && !other_shadow && !other_words {
        return Ok(None);
    }
    // Words that no face can hold (a group whose frame is not numbers) are refused, and never dropped.
    if now.is_none() && elements::groups::words_of(d, figure.as_deref(), hidden).is_some() {
        return Err(WriteError::Unsupported(elements::groups::WORDS_GROUP_TEXT_NO_FACE));
    }
    Ok(Some(FaceEdit {
        group: pair.doc.ord,
        file,
        now: now.map(|face| {
            let at = pair.places.at(pair.page, d.id);
            FaceNow { group: std::sync::Arc::new(d.clone()), figure, outer: pair.doc.outer, outer_turn: pair.doc.outer_turn, face, at }
        }),
        words: None,
    }))
}

/// Whether the group shows another shadow than in the file with its own cells as they were, because its page, its master or its style sheet changed: its figure says the shadow, for the programs that
/// read nothing else.
fn shows_another_shadow(pair: &Pair<'_>, work: &mut WriteWork) -> bool {
    pair.shadows.asks(pair.base.shape, pair.doc.shape)
        && pair.places.at(pair.page, pair.doc.shape.id).is_some_and(|at| pair.shadows.followed(pair, &at, work).is_some())
}
