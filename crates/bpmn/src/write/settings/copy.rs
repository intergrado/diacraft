//! A setting as it goes into the file.

use diacraft_container::xml::{El, Node};

use super::prefixes::Prefixes;
use crate::limits::MAX_DECLARATIONS_EACH;
use crate::model::{Piece, pieces};
use crate::names::{Names, declared};

/// The maker of a setting as it goes into the file: the tree that the drawing holds, without each declaration that says what is in scope already, and with CDATA as the text it stands for.
/// Nothing else of it changes.
pub(super) struct Copy<'a, 'p> {
    root: &'p Prefixes,
    /// What the setting declares itself where the walk is.
    inner: Names<'a>,
    /// How many declarations it has.
    pub(super) declarations: usize,
    /// Whether an element of it declares more than the reader takes.
    pub(super) is_past: bool,
}

impl<'a, 'p> Copy<'a, 'p> {
    pub(super) fn new(root: &'p Prefixes) -> Copy<'a, 'p> {
        Copy { root, inner: Names::default(), declarations: 0, is_past: false }
    }

    /// The setting `el`, which is no deeper than a setting may be. `needs_none` says that a name in it has no prefix and that nothing is declared for such a name: it is in no namespace, and the
    /// file says so, for the root has a default namespace of its own.
    pub(super) fn setting(&mut self, el: &'a El, needs_none: bool) -> El {
        if needs_none {
            self.inner.bind("", "");
        }
        let mut copy = self.element(el);
        if needs_none {
            copy.attrs.insert(0, ("xmlns".to_owned(), String::new()));
            self.count(1);
        }
        self.is_past |= copy.attrs.iter().filter(|(name, _)| declared(name).is_some()).count() > MAX_DECLARATIONS_EACH;
        copy
    }

    fn element(&mut self, el: &'a El) -> El {
        let mut attrs = Vec::with_capacity(el.attrs.len());
        let mut own: Vec<&'a str> = Vec::new();
        for (name, value) in &el.attrs {
            if let Some(prefix) = declared(name) {
                if self.is_in_scope(prefix, value) {
                    continue;
                }
                self.inner.bind(prefix, value);
                own.push(prefix);
            }
            attrs.push((name.clone(), value.clone()));
        }
        self.count(own.len());
        self.is_past |= own.len() > MAX_DECLARATIONS_EACH;
        let children = pieces(&el.children).into_iter().map(|piece| self.child(piece)).collect();
        for prefix in own {
            self.inner.unbind(prefix);
        }
        El { name: el.name.clone(), attrs, children }
    }

    fn child(&mut self, piece: Piece<'a>) -> Node {
        match piece {
            Piece::El(el) => Node::El(self.element(el)),
            Piece::Text(text) => Node::Text(text.into_owned()),
            Piece::Comment(text) => Node::Comment(text.to_owned()),
            Piece::Pi(target, data) => Node::Pi { target: target.to_owned(), data: data.to_owned() },
        }
    }

    /// Whether `prefix` stands for `uri` here without a word. The default namespace of the root is the file's own, which no setting counts on.
    fn is_in_scope(&mut self, prefix: &str, uri: &str) -> bool {
        match self.inner.binding(prefix) {
            Some(bound) => bound == uri,
            None => self.root.has(prefix, uri),
        }
    }

    fn count(&mut self, more: usize) {
        self.declarations = self.declarations.saturating_add(more);
    }
}
