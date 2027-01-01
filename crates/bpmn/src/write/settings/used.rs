//! The prefixes that a setting takes from its own start tag, in the order of their first use.

use std::collections::{HashMap, HashSet};

use diacraft_container::xml::El;

use super::words::before_colons;
use crate::model::{Piece, pieces};
use crate::names::{INSTANCE, Names, declared};

/// The prefixes that a setting takes from its own start tag, in the order of their first use: that of each name in it, each that a value or a text holds directly before a colon, and the empty
/// one for the default namespace. What an element further in declares otherwise is not among them there.
#[derive(Default)]
pub(super) struct Used<'a> {
    found: Vec<&'a str>,
    seen: HashSet<&'a str>,
    /// What the start tag of the setting declares.
    top: HashMap<&'a str, &'a str>,
    /// What the elements further in declare otherwise.
    inner: Names<'a>,
}

impl<'a> Used<'a> {
    /// Those of the setting `el`, which is no deeper than a setting may be.
    pub(super) fn of(el: &'a El) -> Vec<&'a str> {
        let top = el.attrs.iter().filter_map(|(name, uri)| declared(name).map(|prefix| (prefix, uri.as_str()))).collect();
        let mut used = Used { top, ..Used::default() };
        used.element(el);
        used.found
    }

    fn element(&mut self, el: &'a El) {
        let mut hidden: Vec<&'a str> = Vec::new();
        for (name, uri) in &el.attrs {
            // One that says again what is in scope is not written, and so hides nothing.
            if let Some(prefix) = declared(name)
                && self.binding(prefix) != Some(uri.as_str())
            {
                self.inner.bind(prefix, uri);
                hidden.push(prefix);
            }
        }
        self.need(el.prefix());
        for (name, value) in el.attrs.iter().filter(|(name, _)| declared(name).is_none()) {
            let prefix = name.split_once(':').map(|(prefix, _)| prefix);
            if let Some(prefix) = prefix {
                self.need(prefix);
            }
            self.words(value);
            // The type that a value names is in the default namespace when it has no prefix.
            let is_type = name.ends_with(":type") && prefix.is_some_and(|prefix| self.binding(prefix) == Some(INSTANCE));
            if is_type && !value.contains(':') {
                self.need("");
            }
        }
        for piece in pieces(&el.children) {
            match piece {
                Piece::El(child) => self.element(child),
                Piece::Text(text) => self.words(&text),
                Piece::Comment(_) | Piece::Pi(..) => {}
            }
        }
        for prefix in hidden {
            self.inner.unbind(prefix);
        }
    }

    fn words(&mut self, text: &str) {
        before_colons(text).for_each(|word| self.need(word));
    }

    /// Notes `prefix`, unless an element further in declares it otherwise. One that nothing declares is only a word, but for the empty one: a name without a prefix is in no namespace then.
    fn need(&mut self, prefix: &str) {
        if self.inner.binding(prefix).is_some() {
            return;
        }
        let known = self.top.get_key_value(prefix).map(|(prefix, _)| *prefix).or_else(|| prefix.is_empty().then_some(""));
        if let Some(prefix) = known.filter(|prefix| self.seen.insert(*prefix)) {
            self.found.push(prefix);
        }
    }

    /// What `prefix` stands for where the walk is.
    fn binding(&mut self, prefix: &str) -> Option<&'a str> {
        self.inner.binding(prefix).or_else(|| self.top.get(prefix).copied())
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/bpmn/src/write/settings/used/tests.rs"]
mod tests;
