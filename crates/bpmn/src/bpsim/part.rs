//! One `BPSimData` that is taken of a file.

use diacraft_container::xml::{El, Node};

use crate::kept::{Needs, node_bytes};

/// One `BPSimData` that is taken, where it stands.
#[derive(Debug)]
pub(super) struct Part<'a> {
    pub(super) el: &'a El,
    /// The same, as what holds it has it.
    pub(super) node: &'a Node,
    /// The declarations from further out that its content uses.
    pub(super) needs: Needs<'a>,
    /// Each `elementRef` in it, and the id in this file that it names, when it names one here.
    pub(super) references: Vec<(&'a str, Option<&'a str>)>,
}

impl Part<'_> {
    /// How many bytes of memory a copy of it takes.
    pub(super) fn bytes(&self) -> usize {
        node_bytes(self.node).saturating_add(self.needs.bytes())
    }
}
