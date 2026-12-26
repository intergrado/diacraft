//! The largest piece of a page or master part that a splice has in hand as a tree.

use diacraft_container::Work;
use diacraft_container::xml::Step;
use diacraft_container::xml::scan::{Tag, TagKind, scan_tags};
use diacraft_opc::xml::{El, XmlLimits};

use crate::limits::MAX_PART_ITEMS;
use crate::ns::Scope;
use crate::write::trees::part_walk::{PartWalk, text_of};

/// The pieces that the walk of a splice makes trees of, one at a time: a child of one of the two lists, any other child of the root, and what stands between two of them.
struct Pieces<'b> {
    bytes: &'b [u8],
    /// The scope inside the root.
    scope: Scope,
    /// The lists that were not met yet.
    lists: Vec<&'static str>,
    is_in_a_list: bool,
    /// Where the piece being passed begins.
    from: usize,
    largest: usize,
}

impl Pieces<'_> {
    /// Passes `tag`, the next one of the part.
    fn pass(&mut self, tag: &Tag<'_>) {
        let is_opened = match tag.depth {
            0 => true,
            1 => self.is_a_list(tag),
            2 if self.is_in_a_list => false,
            _ => return,
        };
        if is_opened || tag.kind != TagKind::Close {
            self.end_at(tag.start);
        }
        if is_opened || tag.kind != TagKind::Open {
            self.end_at(tag.end);
        }
    }

    /// Whether the walk opens the child of the root that `tag` begins or ends: it opens the first `Shapes` and the first `Connects` of ours. **One that declares a namespace is taken for one piece**,
    /// and so is each after it: a tag is not read here, and a file may say what it likes in it.
    fn is_a_list(&mut self, tag: &Tag<'_>) -> bool {
        if tag.kind == TagKind::Close {
            return std::mem::take(&mut self.is_in_a_list);
        }
        let el = El { name: tag.name.to_owned(), ..El::default() };
        let Some(at) = self.lists.iter().position(|local| el.is(local)) else { return false };
        let declares = self.bytes.get(tag.start..tag.end).is_none_or(|text| text.windows(5).any(|word| word == b"xmlns"));
        if !declares && !self.scope.is_ours(&el) {
            return false;
        }
        self.lists.remove(at);
        self.is_in_a_list = !declares && tag.kind == TagKind::Open;
        !declares
    }

    /// The piece ends at `place`, and the next one begins there.
    fn end_at(&mut self, place: usize) {
        self.largest = self.largest.max(place.saturating_sub(self.from));
        self.from = place;
    }
}

/// The bytes of the largest piece of the part `bytes`, from one pass over its tags that makes no tree. `None` for a part that is not scanned: one in UTF-16, or one that the patch refuses.
pub(super) fn largest_piece(bytes: &[u8]) -> Option<usize> {
    let text = text_of("", bytes).ok()?;
    let Ok(Some((Step::Enter(root), _))) = PartWalk::new("", &text).next(|_, _| true) else { return None };
    let scope = Scope::empty().enter(&root);
    let mut pieces = Pieces { bytes, scope, lists: vec!["Shapes", "Connects"], is_in_a_list: false, from: 0, largest: 0 };
    let limits = XmlLimits { max_nodes: MAX_PART_ITEMS, ..XmlLimits::default() };
    scan_tags::<()>(bytes, &limits, &mut Work::default(), |tag| {
        pieces.pass(tag);
        Ok(())
    })
    .ok()?;
    Some(pieces.largest)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/vsdx/src/write/trees/par/pieces/tests.rs"]
mod tests;
