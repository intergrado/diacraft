//! What the read that gave an entry of the index can say of its page and a read that leaves shapes out cannot: what the shapes cost, and whether the file is still as it was then.

/// What a read said of a page beside its shapes: what the children of the page cost it, and whether what the entry says of them is still what the file gives.
///
/// The figures are the read's own and say nothing of the elements, so **two of these are always equal**: indexes are compared by what they say of the file.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PageRead {
    /// The items that the children of the page were charged, and what is made of them for the page ([`crate::ReadWork::items`]).
    pub(crate) items: u64,
    /// Those of them that go with the shapes ([`crate::ReadWork::shape_items`]).
    pub(crate) let_go: u64,
    /// The most of those that one child cost ([`crate::ReadWork::largest_shape_items`]).
    pub(crate) largest: u64,
    /// The most nodes of parsed trees that the read held at once while it read one of the children ([`crate::ReadCost::tree_nodes`]).
    pub(crate) tree_nodes: u64,
    /// The bytes of the pictures that the children were charged ([`crate::ReadWork::media_bytes`]).
    pub(crate) media_bytes: u64,
    /// A save has since changed something of the file that shapes are read by, a style sheet or DiaCraft's document file, and no shape of the page.
    pub(crate) beside_changed: bool,
}

impl PageRead {
    /// These figures with those of one child more.
    pub(crate) fn add(&mut self, child: PageRead) {
        self.items = self.items.saturating_add(child.items);
        self.let_go = self.let_go.saturating_add(child.let_go);
        self.largest = self.largest.max(child.largest);
        self.tree_nodes = self.tree_nodes.max(child.tree_nodes);
        self.media_bytes = self.media_bytes.saturating_add(child.media_bytes);
    }
}

impl PartialEq for PageRead {
    fn eq(&self, _: &PageRead) -> bool {
        true
    }
}

impl Eq for PageRead {}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/index/page_read/tests.rs"]
mod tests;
