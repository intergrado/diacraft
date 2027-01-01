//! The namespaces of the data: which of them an element is in, whatever prefix the file gives it.
//!
//! Every prefix has its own stack of the declarations in scope, so a look-up is one step however many there are.

use std::collections::HashMap;

use diacraft_doc::{DIACRAFT_URN, RawElement};

/// The namespace of BPSim 2.0, the one that is read and written.
pub const BPSIM_URN: &str = "http://www.bpsim.org/schemas/2.0";

/// The prefix that DiaCraft gives it.
pub(crate) const PREFIX: &str = "bpsim";

/// The element that holds all of a tool's data.
pub(crate) const DATA: &str = "BPSimData";

/// What a namespace is to this crate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Space {
    /// BPSim 2.0.
    Bpsim,
    /// DiaCraft's own.
    Own,
    /// Every other one, and none.
    Other,
}

/// The declarations in scope where a walk of the tree stands.
pub(crate) struct Names<'a> {
    /// What each prefix stands for, the innermost declaration last. The empty prefix is the default namespace.
    bound: HashMap<&'a str, Vec<Space>>,
}

impl<'a> Names<'a> {
    /// The scope inside `data`, DiaCraft's `Data` element. Its own prefix is DiaCraft's even when the declaration stands further out.
    pub(crate) fn of_data(data: &'a RawElement) -> Names<'a> {
        let mut names = Names { bound: HashMap::new() };
        names.bound.insert(prefix(&data.name), vec![Space::Own]);
        names.enter(data);
        names
    }

    /// The scope round data that stands alone, in which `own` is DiaCraft's prefix.
    pub(crate) fn of_own(own: &'a str) -> Names<'a> {
        Names { bound: HashMap::from([(own, vec![Space::Own])]) }
    }

    /// Takes the declarations of `el` into scope, until [`Names::leave`].
    pub(crate) fn enter(&mut self, el: &'a RawElement) {
        for (name, uri) in el.attrs.iter() {
            if let Some(prefix) = declared(name) {
                let space = match uri {
                    BPSIM_URN => Space::Bpsim,
                    DIACRAFT_URN => Space::Own,
                    _ => Space::Other,
                };
                self.bound.entry(prefix).or_default().push(space);
            }
        }
    }

    /// Takes the declarations of `el` out of scope again.
    pub(crate) fn leave(&mut self, el: &'a RawElement) {
        for prefix in el.attrs.iter().filter_map(|(name, _)| declared(name)) {
            if let Some(stack) = self.bound.get_mut(prefix) {
                stack.pop();
            }
        }
    }

    /// The namespace `prefix` stands for here.
    pub(crate) fn space(&self, prefix: &str) -> Space {
        self.bound.get(prefix).and_then(|stack| stack.last()).copied().unwrap_or(Space::Other)
    }
}

/// The prefix of a name as written, empty when it has none.
pub(crate) fn prefix(name: &str) -> &str {
    name.split_once(':').map_or("", |(prefix, _)| prefix)
}

/// `local` with `prefix` before it.
pub(crate) fn prefixed(prefix: &str, local: &str) -> String {
    if prefix.is_empty() { local.to_owned() } else { format!("{prefix}:{local}") }
}

/// The prefix an attribute declares, when it is a declaration.
pub(crate) fn declared(attribute: &str) -> Option<&str> {
    if attribute == "xmlns" { Some("") } else { attribute.strip_prefix("xmlns:") }
}
