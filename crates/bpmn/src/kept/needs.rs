//! Which declarations from further out an element needs to stand alone.

use std::collections::{HashMap, HashSet};

use diacraft_container::xml::{El, Node, name_char, name_start_char};

use super::attribute_bytes;
use crate::names::{INSTANCE, Names, declared};

/// The declarations that a setting needs, found in one walk of it: for the prefix of each name, for each prefix that a value or a text holds directly before a colon, and for a name without a
/// prefix. A prefix that the setting declares itself is not among them where that one is in scope.
#[derive(Debug, Default)]
pub(crate) struct Needs<'a> {
    /// The prefixes and what each stands for, in the order of their first use. An empty prefix is the default namespace.
    found: Vec<(&'a str, &'a str)>,
    seen: HashSet<&'a str>,
    /// How many declarations of each prefix in the setting itself are in scope.
    inner: HashMap<&'a str, usize>,
}

impl<'a> Needs<'a> {
    /// What the attribute `name` needs, with the declarations of its element in `names`.
    pub(crate) fn attribute(&mut self, name: &'a str, value: &'a str, names: &mut Names<'a>) {
        if let Some((prefix, _)) = name.split_once(':') {
            self.need(prefix, names);
        }
        self.words(value, names);
    }

    /// What `el` needs, with the declarations round it in `names`. The tree is no deeper than the limit of a setting.
    pub(crate) fn element(&mut self, el: &'a El, names: &mut Names<'a>) {
        names.enter(el);
        el.attrs.iter().filter_map(|(name, _)| declared(name)).for_each(|prefix| self.declare(prefix));
        self.need(el.prefix(), names);
        for (name, value) in el.attrs.iter().filter(|(name, _)| declared(name).is_none()) {
            self.attribute(name, value, names);
            // The type that a value names is in the default namespace when it has no prefix.
            if names.expand(name, true) == Some((INSTANCE, "type")) && !value.contains(':') {
                self.need("", names);
            }
        }
        for child in &el.children {
            match child {
                Node::El(child) => self.element(child, names),
                Node::Text(text) | Node::CData(text) => self.words(text, names),
                Node::Comment(_) | Node::Pi { .. } => {}
            }
        }
        el.attrs.iter().filter_map(|(name, _)| declared(name)).for_each(|prefix| self.undeclare(prefix));
        names.leave(el);
    }

    /// Notes that an element in the setting declares `prefix` itself, until [`Needs::undeclare`].
    pub(crate) fn declare(&mut self, prefix: &'a str) {
        let count = self.inner.entry(prefix).or_default();
        *count = count.saturating_add(1);
    }

    pub(crate) fn undeclare(&mut self, prefix: &str) {
        if let Some(count) = self.inner.get_mut(prefix) {
            *count = count.saturating_sub(1);
        }
    }

    /// A copy of `el`, whose needs these are, with the declarations before its own attributes.
    pub(crate) fn copy_of(self, el: &El) -> El {
        let mut attrs = self.declarations();
        attrs.extend(el.attrs.iter().cloned());
        El { name: el.name.clone(), attrs, children: el.children.clone() }
    }

    /// The declarations, as attributes.
    pub(crate) fn declarations(self) -> Vec<(String, String)> {
        let name = |prefix: &str| if prefix.is_empty() { "xmlns".to_owned() } else { format!("xmlns:{prefix}") };
        self.found.into_iter().map(|(prefix, uri)| (name(prefix), uri.to_owned())).collect()
    }

    /// How many bytes of memory the declarations take.
    pub(crate) fn bytes(&self) -> usize {
        self.found.iter().fold(0, |sum, (prefix, uri)| attribute_bytes(prefix, uri).saturating_add("xmlns:".len()).saturating_add(sum))
    }

    /// Notes `prefix`, unless the setting declares it here itself, nothing declares it, or it is noted already. No default namespace is an empty one.
    pub(crate) fn need(&mut self, prefix: &'a str, names: &mut Names<'a>) {
        if prefix == "xml" || self.seen.contains(prefix) || self.inner.get(prefix).is_some_and(|count| *count > 0) {
            return;
        }
        let Some(uri) = names.binding(prefix).or(prefix.is_empty().then_some("")) else { return };
        self.seen.insert(prefix);
        self.found.push((prefix, uri));
    }

    /// Notes each prefix that `text` holds directly before a colon: the run of characters of a name that ends there. A word before a colon by chance does no harm.
    pub(crate) fn words(&mut self, text: &'a str, names: &mut Names<'a>) {
        for (at, _) in text.match_indices(':') {
            let before = text.get(..at).unwrap_or_default();
            let word = before.char_indices().rev().take_while(|(_, c)| *c != ':' && name_char(*c)).last().and_then(|(from, _)| before.get(from..));
            let word = word.unwrap_or_default().trim_start_matches(|c: char| !name_start_char(c));
            if !word.is_empty() {
                self.need(word, names);
            }
        }
    }
}
