//! Whether the shapes and groups of the file hide their text, in the drawing and in the file.

use diacraft_doc::{CellAddr, Resolver, ShapeRef, SheetRef};

use super::Pair;
use crate::write::WriteWork;
use crate::write::elements::hidden_text::{HIDE_TEXT, hides_text};

/// Whether the text of the shape of `pair` is hidden in the drawing.
pub(super) fn is_hidden(pair: &Pair<'_>, work: &WriteWork) -> bool {
    hides_text(pair.doc.shape, &work.hidden_text, Some(pair.page.id))
}

/// Whether the file hides the text of the shape of `pair`, by a cell of the shape's own there or by its master's.
pub(super) fn was_hidden(pair: &Pair<'_>, work: &mut WriteWork) -> bool {
    work.cells_compared = work.cells_compared.saturating_add(1);
    pair.shadows.asks_the_file(pair.base.id, comes_to_hide)
}

/// Whether the shape of `pair` hides its text now and did not in the file, or did there and does not now, as the cells of its own and of its master say in the two alike: `Some` of whether it hides it
/// now, and `None` where nothing changed.
pub(super) fn hides_otherwise(pair: &Pair<'_>, work: &mut WriteWork) -> Option<bool> {
    let was = was_hidden(pair, work);
    let now = pair.places.at(pair.page, pair.doc.shape.id).is_some_and(|at| comes_to_hide(pair.resolver, at));
    (was != now).then_some(now)
}

/// Whether `HideText` of the shape at `at`, its own or its master's, comes to a number that is not 0.
fn comes_to_hide(resolver: &Resolver<'_>, at: ShapeRef) -> bool {
    let found = resolver.resolve_or_root(&SheetRef::Shape(at), &CellAddr::direct(HIDE_TEXT));
    found.and_then(|found| found.value.cell?.value.as_ref()?.number()).is_some_and(|hidden| hidden != 0.0)
}
