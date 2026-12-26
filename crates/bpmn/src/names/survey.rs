//! The walk of a whole tree before anything of it is read: every prefix has to stand for something, and the foreign namespaces that are used are collected.

use std::collections::BTreeSet;

use diacraft_container::xml::{El, Node};

use super::{Colored, Holder, Names, Space, declared, is_extension, is_foreign};
use crate::error::{Error, ErrorKind};
use crate::limits::{MAX_DECLARATIONS, MAX_DECLARATIONS_EACH};

/// The namespace of `xsi:type` and `xsi:schemaLocation`, which every schema's file may use.
pub(crate) const INSTANCE: &str = "http://www.w3.org/2001/XMLSchema-instance";

/// The walk of a whole tree before anything of it is read: every prefix has to stand for something, and the foreign namespaces that are used are collected.
#[derive(Default)]
pub(crate) struct Survey<'a> {
    pub(crate) names: Names<'a>,
    /// The namespaces of the file's own elements. `None` for those of BPMN.
    own: Option<[&'a str; 2]>,
    declarations: usize,
    /// The namespaces of other programs, in the order they are met, each once.
    pub(crate) foreign: Vec<&'a str>,
    /// Whether a BPMN file holds anything that is not the standard's or DiaCraft's own: a name of another program, one with the prefix `xml`, or text directly in an extension element.
    pub(crate) has_settings: bool,
    seen: BTreeSet<&'a str>,
}

impl<'a> Survey<'a> {
    /// The survey of a file whose own elements are in the namespaces `own`.
    pub(crate) fn of(own: [&'a str; 2]) -> Survey<'a> {
        Survey { own: Some(own), ..Survey::default() }
    }

    /// Walks `el` and what is in it. The tree is no deeper than the XML reader's limit.
    pub(crate) fn walk(&mut self, el: &'a El) -> Result<(), Error> {
        let own = self.names.enter(el);
        self.declarations = self.declarations.saturating_add(own);
        if own > MAX_DECLARATIONS_EACH {
            return Err(Error::too_large(format!("an element declares more than {MAX_DECLARATIONS_EACH} namespaces")));
        }
        if self.declarations > MAX_DECLARATIONS {
            return Err(Error::too_large(format!("the file declares more than {MAX_DECLARATIONS} namespaces")));
        }
        let uri = self.resolve(el.prefix())?;
        self.meet(uri, Holder::Element);
        let space = Space::of(uri);
        if is_extension(space, el.local()) {
            self.has_settings |= el.children.iter().any(|child| matches!(child, Node::Text(text) | Node::CData(text) if !text.trim().is_empty()));
        }
        let on = Colored::of(space, el.local());
        for (name, value) in el.attrs.iter().filter(|(name, _)| declared(name).is_none()) {
            if let Some((prefix, local)) = name.split_once(':') {
                let uri = self.resolve(prefix)?;
                self.has_settings |= prefix == "xml";
                self.meet(uri, Holder::Attribute { on, name: local, value });
            }
        }
        for child in el.elements() {
            self.walk(child)?;
        }
        self.names.leave(el);
        Ok(())
    }

    /// What `prefix` stands for, or a refusal: XML with a prefix that stands for nothing is malformed. No prefix and no default namespace is no namespace.
    fn resolve(&mut self, prefix: &str) -> Result<&'a str, Error> {
        if prefix == "xml" {
            return Ok(INSTANCE);
        }
        match self.names.binding(prefix) {
            Some(uri) => Ok(uri),
            None if prefix.is_empty() => Ok(""),
            None => {
                let shown: String = prefix.chars().take(40).flat_map(char::escape_debug).collect();
                Err(Error::new(ErrorKind::NotXml, format!("the namespace prefix `{shown}` is declared nowhere")))
            }
        }
    }

    fn meet(&mut self, uri: &'a str, holder: Holder<'_>) {
        let is_other = self.own.map_or_else(|| is_foreign(uri, holder), |own| uri != INSTANCE && !own.contains(&uri));
        if is_other && self.seen.insert(uri) {
            self.has_settings = true;
            self.foreign.push(uri);
        }
    }
}
