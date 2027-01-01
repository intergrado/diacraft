//! What an element that is kept whole holds, and the one that an edit put in its place does not.

use std::collections::HashSet;
use std::mem::size_of;
use std::sync::Arc;

use diacraft_doc::{RawElement, RawNode};

use super::{ARC, NODE_BYTES};

/// An allocation of an element that a copy of it holds too: a name or a text, or the list of its attributes.
enum Shared<'a> {
    Text(&'a Arc<str>),
    Attrs(&'a Arc<Vec<(Arc<str>, Arc<str>)>>),
}

impl Shared<'_> {
    fn address(&self) -> usize {
        match self {
            Shared::Text(text) => Arc::as_ptr(text).cast::<u8>().addr(),
            Shared::Attrs(list) => Arc::as_ptr(list).addr(),
        }
    }

    fn bytes(&self) -> u64 {
        match self {
            Shared::Text(text) => ARC.saturating_add(text.len() as u64),
            Shared::Attrs(list) => list
                .iter()
                .map(|(name, value)| NODE_BYTES.saturating_add(name.len() as u64).saturating_add(value.len() as u64))
                .fold(ARC, u64::saturating_add),
        }
    }
}

/// The bytes that `old` holds and `new`, the element in its place in the next version of the drawing, does not: every node of it, for no two versions share one, and the names, the texts and
/// the lists of attributes that `new` has not behind the same pointers. One look at each node of the two.
pub(super) fn unshared_element(old: &RawElement, new: Option<&RawElement>) -> u64 {
    let mut held: HashSet<usize> = HashSet::new();
    if let Some(new) = new {
        each_shared(new, |shared| {
            held.insert(shared.address());
        });
    }
    let mut bytes = ARC.saturating_add(size_of::<RawElement>() as u64);
    let nodes = each_shared(old, |shared| {
        if held.insert(shared.address()) {
            bytes = bytes.saturating_add(shared.bytes());
        }
    });
    bytes.saturating_add(nodes.saturating_mul(ARC.saturating_add(size_of::<RawNode>() as u64)))
}

/// Gives `each` what a copy of `root` would share with it, in one walk with no recursion. → how many nodes are in it.
fn each_shared<'a>(root: &'a RawElement, mut each: impl FnMut(Shared<'a>)) -> u64 {
    let mut nodes = 0_u64;
    let mut open = vec![root];
    while let Some(el) = open.pop() {
        each(Shared::Text(&el.name));
        if let Some(list) = el.attrs.shared_list() {
            each(Shared::Attrs(list));
        }
        nodes = nodes.saturating_add(el.children.len() as u64);
        for node in &el.children {
            match node {
                RawNode::Element(el) => open.push(el),
                RawNode::Text(text) | RawNode::Comment(text) => each(Shared::Text(text)),
                RawNode::Pi { target, data } => {
                    each(Shared::Text(target));
                    each(Shared::Text(data));
                }
            }
        }
    }
    nodes
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/hold/kept_element/tests.rs"]
mod tests;
