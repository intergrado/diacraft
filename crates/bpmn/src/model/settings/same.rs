//! Whether two entries say the same.

use std::borrow::Cow;

use diacraft_container::xml::{El, Node};

use super::{Part, Settings};
use crate::names::{Names, declared};

/// A child of an element, with text and CDATA side by side as one text.
pub(crate) enum Piece<'a> {
    El(&'a El),
    Text(Cow<'a, str>),
    Comment(&'a str),
    Pi(&'a str, &'a str),
}

/// An attribute by its namespace, its local name and its value.
type Attribute<'a> = (&'a str, &'a str, &'a str);

/// Whether `a` and `b` hold the same settings and details on the same elements and name the same root elements, compared as trees of XML: the names by namespace and local name, the attributes as a set with their values, and the children
/// in their order with their texts, comments and instructions. Prefixes, the order of the attributes, the place of a declaration and CDATA are only ways to write one thing.
pub fn same(a: &Settings, b: &Settings) -> bool {
    let is_same = |a: &Part, b: &Part| (a.of, &a.was, &a.beside) == (b.of, &b.was, &b.beside) && says_the_same(a, b);
    a.parts.len() == b.parts.len() && a.names == b.names && a.parts.iter().zip(&b.parts).all(|(a, b)| is_same(a, b))
}

/// Whether `a` and `b` say the same of the element that each stands on, whichever part of its entry it is, and whatever the drawing said of it beside.
pub(super) fn says_the_same(a: &Part, b: &Part) -> bool {
    let (mut here, mut there) = (Names::default(), Names::default());
    here.declare(&a.attributes);
    there.declare(&b.attributes);
    attributes(&a.attributes, &mut here) == attributes(&b.attributes, &mut there)
        && are_same(&a.content, &b.content, &mut Names::default(), &mut Names::default())
        && match (&a.details, &b.details) {
            (Some(a), Some(b)) => is_same_element(a, b, &mut Names::default(), &mut Names::default()),
            (a, b) => a.is_none() && b.is_none(),
        }
}

/// Whether the children `a` and `b` say the same, each where its own declarations are in scope.
fn are_same<'a, 'b>(a: &'a [Node], b: &'b [Node], here: &mut Names<'a>, there: &mut Names<'b>) -> bool {
    let (a, b) = (pieces(a), pieces(b));
    a.len() == b.len()
        && a.iter().zip(&b).all(|pair| match pair {
            (Piece::El(a), Piece::El(b)) => is_same_element(a, b, here, there),
            (Piece::Text(a), Piece::Text(b)) => a == b,
            (Piece::Comment(a), Piece::Comment(b)) => a == b,
            (Piece::Pi(a, said), Piece::Pi(b, other)) => a == b && said == other,
            _ => false,
        })
}

fn is_same_element<'a, 'b>(a: &'a El, b: &'b El, here: &mut Names<'a>, there: &mut Names<'b>) -> bool {
    here.enter(a);
    there.enter(b);
    let is_same = here.expand(&a.name, false).unwrap_or(("", a.name.as_str())) == there.expand(&b.name, false).unwrap_or(("", b.name.as_str()))
        && attributes(&a.attrs, here) == attributes(&b.attrs, there)
        && are_same(&a.children, &b.children, here, there);
    here.leave(a);
    there.leave(b);
    is_same
}

/// The attributes that are no declarations, in an order that does not follow the file's. One whose prefix stands for nothing is known by its whole name, which no other has.
fn attributes<'a>(written: &'a [(String, String)], names: &mut Names<'a>) -> Vec<Attribute<'a>> {
    let mut found: Vec<Attribute<'a>> = Vec::new();
    for (name, value) in written.iter().filter(|(name, _)| declared(name).is_none()) {
        let (space, local) = names.expand(name, true).unwrap_or(("", name.as_str()));
        found.push((space, local, value.as_str()));
    }
    found.sort_unstable();
    found
}

/// The children `nodes` as they are compared. A text of no characters is none.
pub(crate) fn pieces(nodes: &[Node]) -> Vec<Piece<'_>> {
    let mut found: Vec<Piece<'_>> = Vec::with_capacity(nodes.len());
    for node in nodes {
        match node {
            Node::El(el) => found.push(Piece::El(el)),
            Node::Comment(text) => found.push(Piece::Comment(text)),
            Node::Pi { target, data } => found.push(Piece::Pi(target, data)),
            Node::Text(text) | Node::CData(text) if text.is_empty() => {}
            Node::Text(text) | Node::CData(text) => {
                if let Some(Piece::Text(held)) = found.last_mut() {
                    held.to_mut().push_str(text);
                } else {
                    found.push(Piece::Text(Cow::Borrowed(text.as_str())));
                }
            }
        }
    }
    found
}
