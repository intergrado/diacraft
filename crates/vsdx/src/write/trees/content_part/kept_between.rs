//! The nodes that an element keeps between its typed children, as the element is written child by child.

use diacraft_doc::{Kept, Placed};
use diacraft_sort::SharedSort as _;

use crate::passthrough::node_to_tree;
use crate::write::R;
use crate::write::trees::part_out::PartOut;

/// The nodes that an element keeps between its typed children: each is written after as many of them as it followed, and one that followed more than there are is written last, as
/// [`weave`](diacraft_sheetxml::build::weave) puts them in a tree.
pub(super) struct KeptBetween<'k> {
    left: std::iter::Peekable<std::vec::IntoIter<&'k Placed>>,
    /// The typed children written so far.
    typed: usize,
}

impl<'k> KeptBetween<'k> {
    /// The nodes of `kept`, of an element of which nothing is written yet.
    pub(super) fn of(kept: Option<&'k Kept>) -> KeptBetween<'k> {
        let mut nodes: Vec<&Placed> = kept.map_or_else(Vec::new, |kept| kept.kept.iter().collect());
        nodes.shared_sort_by_key(|placed| placed.after);
        KeptBetween { left: nodes.into_iter().peekable(), typed: 0 }
    }

    /// Writes the nodes that stand before the next typed child, which the caller writes after them.
    pub(super) fn before_next(&mut self, out: &mut PartOut) -> R<()> {
        let typed = self.typed;
        while let Some(placed) = self.left.next_if(|placed| usize::try_from(placed.after).is_ok_and(|after| after <= typed)) {
            out.put(&node_to_tree(&placed.node))?;
        }
        self.typed = typed.saturating_add(1);
        Ok(())
    }

    /// Writes the nodes that stand after the last typed child.
    pub(super) fn after_last(self, out: &mut PartOut) -> R<()> {
        for placed in self.left {
            out.put(&node_to_tree(&placed.node))?;
        }
        Ok(())
    }
}
