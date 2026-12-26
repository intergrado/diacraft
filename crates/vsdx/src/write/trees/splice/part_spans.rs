//! Where the root, the two lists and their rows stand in the bytes of a page or master part.

use diacraft_container::xml::Step;
use diacraft_doc::{Connect, Shape};

use super::list_spans::ListSpans;
use super::tags::Tags;
use crate::ns::Scope;
use crate::write::trees::dropped_records::DroppedRecords;
use crate::write::trees::part_walk::{PartWalk, text_of};
use crate::write::{R, WriteError};

/// Where the root, the two lists and their rows stand in the bytes of a page or master part. Of the elements it holds the start tags of the root and of the lists.
pub(super) struct PartSpans {
    pub(super) root: Tags,
    /// The first `Shapes` and the first `Connects` in the root. Another one stands in the root as an unknown element does.
    pub(super) shapes: Option<ListSpans>,
    pub(super) connects: Option<ListSpans>,
    /// The items of everything in the root, as a tree of the part would count them.
    pub(super) items: usize,
}

impl PartSpans {
    /// Walks over the part `part`, whose root must be a `root` and whose rows are those of the model it was read into. The part is read to its end, so that a fault anywhere in it refuses the save
    /// before anything is written. `None` for a part in UTF-16.
    pub(super) fn read(part: &str, root: &str, bytes: &[u8], shapes: &[&Shape], connects: &[&Connect]) -> R<Option<PartSpans>> {
        const ANOTHER_ROOT: WriteError = WriteError::Mismatch("a page or master part has another root");
        let text = text_of(part, bytes)?;
        let mut walk = PartWalk::new(part, &text);
        if !walk.has_places() {
            return Ok(None);
        }
        let Some((Step::Enter(head), start)) = walk.next(|_, _| true)? else { return Err(ANOTHER_ROOT) };
        let of_the_root = walk.items();
        let scope = Scope::empty().enter(&head);
        let is_right = scope.is(&head, root);
        let end = start.end..start.end;
        let dropped = DroppedRecords::beside(connects.iter().copied());
        let mut spans = PartSpans { root: Tags { head, start, end }, shapes: None, connects: None, items: 0 };
        while let Some((step, place)) = walk.next(|el, depth| {
            let is_first = |list: &Option<ListSpans>, local: &str| list.is_none() && scope.enter(el).is(el, local);
            depth == 2 && (is_first(&spans.shapes, "Shapes") || is_first(&spans.connects, "Connects"))
        })? {
            match step {
                Step::Enter(head) if head.is("Shapes") => {
                    spans.shapes = Some(ListSpans::read(&mut walk, &scope, head, place, shapes, &|_, _| false)?);
                }
                Step::Enter(head) => {
                    spans.connects = Some(ListSpans::read(&mut walk, &scope, head, place, connects, &|el, sc| dropped.holds(el, sc))?);
                }
                Step::Leave => spans.root.end = place,
                Step::Whole(_) => {}
            }
        }
        spans.items = walk.items().saturating_sub(of_the_root);
        walk.finish()?;
        if is_right { Ok(Some(spans)) } else { Err(ANOTHER_ROOT) }
    }
}
