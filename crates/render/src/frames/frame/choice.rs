//! Which top shapes of a page a frame draws, each with what is in it.

use std::ops::Range;
use std::sync::Arc;

use diacraft_doc::ShapeList;

/// Which top shapes of a page a frame draws, each with what is in it. The lists hold `ID`s, sorted and once each.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum Choice {
    /// The whole page, over its backgrounds.
    #[default]
    All,
    /// These shapes alone: the walk leaves the page's other shapes and its background pages off.
    Only(Arc<[u32]>),
    /// The page over its backgrounds, with all its shapes but these. A background's shape with the `ID` of one of them is drawn: the `ID`s are the page's own.
    Without(Arc<[u32]>),
}

impl Choice {
    /// The shapes `ids` alone, in any order.
    pub(crate) fn only(ids: &[u32]) -> Choice {
        Choice::Only(sorted(ids))
    }

    /// The page without the shapes `ids`, in any order.
    pub(crate) fn without(ids: &[u32]) -> Choice {
        Choice::Without(sorted(ids))
    }

    /// Whether some shapes are drawn alone, with no background page.
    pub(crate) fn is_some_alone(&self) -> bool {
        matches!(self, Choice::Only(_))
    }

    /// The choice for a page behind the one that is drawn, which has none of its shapes left out.
    pub(crate) fn of_background(&self) -> Choice {
        match self {
            Choice::Without(_) => Choice::All,
            other => other.clone(),
        }
    }

    /// Where in `top`, among the places of `range`, the shapes drawn stand: the first `room` of them, and how many there are past those.
    pub(crate) fn places(&self, top: &ShapeList, range: Range<usize>, room: usize) -> (Vec<usize>, usize) {
        if *self == Choice::All {
            return (range.clone().take(room).collect(), range.len().saturating_sub(room));
        }
        let mut chosen = range.filter(|&at| top.get(at).is_some_and(|shape| self.takes(shape.id)));
        (chosen.by_ref().take(room).collect(), chosen.count())
    }

    /// Whether the shape `id` is drawn, one at the top of the page or, in a frame of one group's members, a member of it.
    pub(super) fn takes(&self, id: u32) -> bool {
        match self {
            Choice::All => true,
            Choice::Only(ids) => ids.binary_search(&id).is_ok(),
            Choice::Without(ids) => ids.binary_search(&id).is_err(),
        }
    }
}

fn sorted(ids: &[u32]) -> Arc<[u32]> {
    let mut sorted = ids.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    Arc::from(sorted)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/frames/frame/choice/tests.rs"]
mod tests;
